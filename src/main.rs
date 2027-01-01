use std::{
    fs::{self, File},
    io::*,
    path::{Path, PathBuf},
};

use anyhow::{bail, ensure, Context, Result};
use clap::Parser;
use fmtt::*;
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(stderr)
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let mut app = App::parse();
    app.filename = app.filename.or(app.file.take());
    if let Some(warning) = app.wrong_mode() {
        if app.change_in_place && !app.force {
            bail!("{warning} Nothing was written; `--force` writes it anyway.");
        }
        eprintln!("fmtt: warning: {warning}");
    }
    let input = if let Some(filename) = &app.filename {
        read_all(File::open(filename).with_context(|| format!("Open `{}`.", filename.display()))?)?
    } else {
        read_all(stdin())?
    };

    let formatted = if app.latex_friendly {
        format_latex_bytes(&input, app.line_width).unwrap_or_else(|why| {
            eprintln!("fmtt: left as is: {why}.");
            input.clone()
        })
    } else {
        format(
            std::str::from_utf8(&input)?,
            app.line_width,
            app.hanging_config(),
            &app.paragraph_starts()?,
        )
        .concat()
        .into_bytes()
    };

    if let (true, Some(filename)) = (app.change_in_place, &app.filename) {
        if formatted != input {
            replace_file(filename, &formatted)
                .with_context(|| format!("Rewrite `{}`.", filename.display()))?;
        }
    } else {
        write_all(stdout(), &formatted)?;
    }

    Ok(())
}

fn read_all(from: impl Read) -> Result<Vec<u8>> {
    let mut input = Vec::with_capacity(4096);
    let mut from = BufReader::new(from);
    from.read_to_end(&mut input)?;
    Ok(input)
}

fn write_all(to: impl Write, formatted: &[u8]) -> Result<()> {
    let mut to = BufWriter::new(to);
    to.write_all(formatted)?;
    to.flush()?;

    Ok(())
}

/// Replace the content of `path` so that a failure leaves it as it was:
/// write a temporary file next to the file `path` resolves to,
/// then rename it over that file, keeping symlinks and permissions.
/// Hard-linked files are refused because renaming would split them,
/// and writing in place could leave half a file.
fn replace_file(path: &Path, formatted: &[u8]) -> Result<()> {
    let path = path.canonicalize()?;
    let metadata = path.metadata()?;
    ensure!(metadata.is_file(), "Not a regular file.");
    #[cfg(unix)]
    ensure!(
        std::os::unix::fs::MetadataExt::nlink(&metadata) == 1,
        "File has other hard links; redirect the output instead."
    );
    let mut temporary = path.clone().into_os_string();
    temporary.push(format!(".fmtt-{}", std::process::id()));
    let temporary = PathBuf::from(temporary);
    let file = File::options()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let replaced = (|| {
        file.set_permissions(metadata.permissions())?;
        write_all(&file, formatted)?;
        file.sync_all()?;
        fs::rename(&temporary, &path)?;
        Ok(())
    })();
    if replaced.is_err() {
        _ = fs::remove_file(&temporary);
    }
    replaced
}

#[derive(Parser)]
#[command(
    version,
    about,
    long_about = r#"
ForMaT Text diff-friendly,
breaking lines on sensible punctuations and words to fit a line width.

Like fmt, FMTT is a text formatter;
it formats its input to have lines shorter than the line width limit
(if possible).
It reads an input file or StdIn and prints the formatted text to StdOut.
Like LaTeX,
FMTT does not distinguish different whitespaces or their amount except for
double line breaks; it only preserves leading spaces and tabs.

FMTT takes very little CPU, memory, and disk I/O:
it is one process with one thread and holds its input in memory.
Most files take a few milliseconds;
with `--latex-friendly`, a very large one takes up to 3 s and
60 MB of memory per MB of text.

This help message is formatted using FMTT itself as an example.
"#
)]
struct App {
    #[arg(
        short = 'w',
        long,
        default_value = "80",
        help = "Maximum line width limit."
    )]
    line_width: usize,

    #[arg(help = "Input file path; if omitted, read from StdIn.")]
    file: Option<PathBuf>,

    #[arg(short, long, conflicts_with = "file", help = "Same as `[FILE]`.")]
    filename: Option<PathBuf>,

    #[arg(
        short,
        long,
        default_value = "false",
        help = "If input file is provided, write output to it."
    )]
    change_in_place: bool,

    #[arg(
        long,
        default_value = "false",
        requires = "change_in_place",
        help = "Also write to LaTeX files without `-l`, and to Markdown files, which damages many."
    )]
    force: bool,

    #[arg(
        short = 'p',
        long,
        value_enum,
        help = r#"Treatment for hanging paragraphs. Default: disallow."#
    )]
    hanging_config: Option<Hanging>,

    #[arg(
        short,
        long,
        default_value = "false",
        help = r#"Keep `# `/…/`###### `-started lines and `---`/`===`-only lines unwrapped;
treat `- `/`* `/`+ `/`>`/regex`\d+[.)] `-started lines as paragraph starts.
Never start a wrapped line with any of these.
For plain text with simple lists and headings, not for real Markdown:
lines of code blocks and tables are joined. Use FMTM for that."#
    )]
    markdown_friendly: bool,

    #[arg(
        short,
        long,
        default_value = "false",
        conflicts_with_all = ["markdown_friendly", "hanging_config"],
        help = r#"Format LaTeX: indent groups and environments and refill running text.
Only change blanks that TeX reads the same, so the PDF stays the same.
Leave lines between `% fmtt: off` and `% fmtt: on` alone."#
    )]
    latex_friendly: bool,
}

impl App {
    /// Formatting a file in the wrong mode can change what it means.
    fn wrong_mode(&self) -> Option<&'static str> {
        let extension = self.filename.as_ref()?.extension()?.to_str()?;
        match extension.to_ascii_lowercase().as_str() {
            "tex" if !self.latex_friendly => {
                Some("Without `-l`, text after a LaTeX comment becomes part of it.")
            }
            "md" | "markdown" => {
                Some("Code blocks and tables in Markdown get joined; use FMTM instead.")
            }
            _ => None,
        }
    }

    fn paragraph_starts(&self) -> Result<ParagraphStarts> {
        ParagraphStarts::preset(self.markdown_friendly)
            .context("Failed to build special paragraph starts handler.")
    }

    fn hanging_config(&self) -> Hanging {
        match (self.hanging_config, self.markdown_friendly) {
            (Some(config), _) => config,
            (_, true) => Hanging::Hang,
            _ => Hanging::Disallow,
        }
    }
}
