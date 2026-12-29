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
    /// Neither UTF-8 nor known to have one byte per character.
    UnknownEncoding,
    /// A mistake in this formatter: TeX would read the result differently.
    ReadsDifferently,
}

impl std::fmt::Display for Unformattable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChangesBlanks(command) => {
                write!(f, "`{command}` may change how TeX reads blanks")
            }
            Self::UnknownEncoding => write!(f, "unknown text encoding"),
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

/// Like `format_latex`, also for old encodings with one byte per character.
pub fn format_latex_bytes(text: &[u8], line_width: usize) -> Result<Vec<u8>, Unformattable> {
    if text.contains(&0) {
        // UTF-16, or no text at all.
        return Err(Unformattable::UnknownEncoding);
    }
    if let Ok(text) = std::str::from_utf8(text) {
        return format_latex(text, line_width).map(String::into_bytes);
    }
    let text = decode_single_bytes(text).ok_or(Unformattable::UnknownEncoding)?;
    let formatted = format_latex(&text, line_width)?;
    Ok(formatted.chars().map(encode_single_byte).collect())
}

/// Characters for private use stand for the bytes that are not ASCII, so that
/// none of them is mistaken for a blank.
const FIRST_NON_ASCII: u32 = 0xf780;

fn decode_single_bytes(text: &[u8]) -> Option<String> {
    // Chinese and Japanese encodings use `\` and `{` as halves of characters.
    // Only they and other alphabets have many such bytes in a row.
    let has_long_run = text
        .split(|&byte| byte == b'\n')
        .flat_map(|line| without_comment(line).split(u8::is_ascii))
        .any(|not_ascii| not_ascii.len() > 3);
    let is_known = !has_long_run || SINGLE_BYTE_ENCODING.is_match(text);
    is_known.then(|| {
        text.iter()
            .map(|&byte| match byte.is_ascii() {
                true => char::from(byte),
                false => char::from_u32(FIRST_NON_ASCII - 0x80 + u32::from(byte))
                    .expect("For private use."),
            })
            .collect()
    })
}

fn without_comment(line: &[u8]) -> &[u8] {
    let is_comment = |&at: &usize| line[at] == b'%' && (at == 0 || line[at - 1] != b'\\');
    &line[..(0..line.len()).find(is_comment).unwrap_or(line.len())]
}

fn encode_single_byte(char: char) -> u8 {
    match char.is_ascii() {
        true => char as u8,
        false => (u32::from(char) - FIRST_NON_ASCII + 0x80) as u8,
    }
}

static SINGLE_BYTE_ENCODING: LazyLock<regex::bytes::Regex> = LazyLock::new(|| {
    regex::bytes::Regex::new(
        r"\\(?:usepackage|RequirePackage)\s*\[[^\]]*\b(?:latin\d+|ansinew|applemac|cp12\d\d|cp4\d\d|cp8\d\d|koi8-.|iso88595|maccyr|decmulti|next)\b[^\]]*\]\s*\{inputenc\}",
    )
    .expect("Valid regex.")
});

/// Tab, line end, blank and `%`, in each way to write a character code.
static CHANGES_BLANKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\\(?:obeylines|obeyspaces|obeycr|endlinechar|inputlineno)\b|\\begin\s*\{obey|\\@vobey|\\@makeother\s*\\(?:\^\^I|\t)|\\catcode\s*`\s*\\?(?:[ \t%]|\^\^(?:[MI`]|09|0d|20|25|e(?:[^0-9a-f]|$)))|\\catcode\s*(?:0*(?:9|13|32|37)|\x220*(?:9|D|20|25)|'0*(?:11|15|40|45))\b",
    )
    .expect("Valid regex.")
});

/// Bibliographies of REVTeX define this for links, which are kept anyway.
static SANITIZE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\providecommand\s*\\@sanitize@url\s*\[0\]\s*\{[^{}]*\}").expect("Valid regex.")
});

fn changes_blanks(text: &str) -> Option<String> {
    let text = SANITIZE_URL.replace(text, "");
    text.lines().find_map(|line| {
        let found = CHANGES_BLANKS.find(line)?;
        // Not in a comment.
        let before = line[..found.start()].replace("\\%", "");
        (!before.contains('%')).then(|| found.as_str().to_owned())
    })
}
