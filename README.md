# FMTT: ForMaT Text

FMTT formats plain text and LaTeX so that small edits give small Git diffs.
It breaks lines at the ends of sentences, at commas and at words like `and`,
within a line width. Short sentences share a line if they fit.
The Unix command `fmt` fills every line instead, so that
one new word can move all the lines after it.

For Markdown, use [FMTM](https://github.com/SichangHe/fmtm), which is built on
FMTT.

## Example

This input is one long line:

```text
The server keeps each upload until the client confirms it, so a lost connection no longer loses data. Old clients work as before, but they cannot resume an upload.
```

`fmtt notes.txt` prints:

```text
The server keeps each upload until the client confirms it, so
a lost connection no longer loses data.
Old clients work as before, but they cannot resume an upload.
```

LaTeX is also indented. This

```latex
\begin{itemize}
\item Old clients work as before, but they cannot resume an upload. Update them when you can.
\end{itemize}
```

becomes, with `fmtt -l paper.tex`,

```latex
\begin{itemize}
    \item Old clients work as before, but they cannot resume an upload.
    Update them when you can.
\end{itemize}
```

## Install

With Rust 1.85 or newer:

```sh
cargo install fmtt
```

Without Rust, download a program for Linux, macOS or Windows from
[the latest release](https://github.com/SichangHe/fmtt/releases/latest),
unpack it, and put `fmtt` in a folder on your `PATH`:

| computer            | file                                    |
| ------------------- | --------------------------------------- |
| Linux               | `fmtt-x86_64-unknown-linux-musl.tar.gz` |
| Mac with Apple chip | `fmtt-aarch64-apple-darwin.tar.gz`      |
| Mac with Intel chip | `fmtt-x86_64-apple-darwin.tar.gz`       |
| Windows             | `fmtt-x86_64-pc-windows-msvc.zip`       |

For Linux or Windows on ARM, take `aarch64` instead of `x86_64`.

## Use

```sh
fmtt notes.txt        # print the formatted text
fmtt -c notes.txt     # write it to the file
fmtt < notes.txt      # read from standard input, e.g. in an editor
fmtt -w 100 notes.txt # lines of up to 100 characters instead of 80
fmtt -l paper.tex     # format LaTeX
fmtt -m notes.txt     # plain text with simple lists and headings
```

`fmtt --help` lists all options.

## Good to know

- Without `-m` or `-l`, FMTT joins all lines of a paragraph, so
    a list becomes running text.
    An empty line or a change of indentation starts a new paragraph.
- Always use `-l` for LaTeX.
    Without it, text after a `% comment` is joined to the comment, and is then
    missing from the PDF. `fmtt -c` refuses to write such a file.
- Do not use FMTT for real Markdown, even with `-m`: it joins the lines of
    code blocks and tables. Use FMTM.
    `fmtt -c` refuses to write Markdown files, too.
- Formatting twice gives the same as formatting once.
- Abbreviations such as `Mr.` are recognized by simple rules, which
    can be wrong.
- `fmtt -l` is made to keep the PDF the same, and checks its own result.
    No PDF changed in the last test, on 788 papers, theses and slides that
    it had not been developed with.
    [Format LaTeX](docs/latex.md) says what it leaves alone, and how to
    work with coauthors who use `latexindent` or `tex-fmt`.

## More

- [Changes in each version](CHANGELOG.md)
- [Design of LaTeX mode](docs/latex-design.md)
- [Past problems](docs/past-problems.md): read before you change, test or
    release FMTT
- The Python package `fmtt` on PyPI is a much older version.

## License

[Universal Permissive License 1.0](LICENSE)
