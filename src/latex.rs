//! Format LaTeX by changing only blanks that TeX reads the same:
//! a space instead of a line end or the other way around, blanks at the start
//! and the end of lines, and repeated empty lines.

use std::sync::LazyLock;

use regex::Regex;

mod check;
mod fill;
mod names;
mod scan;
mod table;

/// Why a text was left as it is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Unformattable {
    /// This command may change which blanks TeX reads.
    ChangesBlanks(String),
    /// A mistake in this formatter: TeX would read the result differently.
    ReadsDifferently,
}

impl std::fmt::Display for Unformattable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChangesBlanks(command) => {
                write!(f, "`{command}` may change how TeX reads blanks")
            }
            Self::ReadsDifferently => write!(f, "TeX would read the result differently"),
        }
    }
}

/// Indent LaTeX by its groups and environments, and refill its running text.
/// Formatting the result again returns it unchanged.
pub fn format_latex(text: &str, line_width: usize) -> Result<String, Unformattable> {
    if text.replace("\r\n", "").contains('\r') {
        // TeX does not read the rest of the line.
        return Err(Unformattable::ChangesBlanks("carriage return".into()));
    }
    if let Some(command) = changes_blanks(text) {
        return Err(Unformattable::ChangesBlanks(command));
    }
    let has_carriage_return = text.contains("\r\n");
    let text = text.replace("\r\n", "\n");
    let (chunks, ends_with_empty_line) = scan::scan(&text);
    let formatted = fill::write(&chunks, ends_with_empty_line, line_width);
    if !check::reads_same(&text, &formatted) {
        return Err(Unformattable::ReadsDifferently);
    }
    Ok(match has_carriage_return {
        true => formatted.replace('\n', "\r\n"),
        false => formatted,
    })
}

static CHANGES_BLANKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\\(?:obeylines|obeyspaces|obeycr|endlinechar|inputlineno)\b|\\begin\s*\{obey|\\@vobey|\\catcode\s*`\s*\\?(?:[ \t%]|\^\^[MI])|\\catcode\s*(?:9|13|32|37)\b",
    )
    .expect("Valid regex.")
});

fn changes_blanks(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let found = CHANGES_BLANKS.find(line)?;
        // Not in a comment.
        let before = line[..found.start()].replace("\\%", "");
        (!before.contains('%')).then(|| found.as_str().to_owned())
    })
}
