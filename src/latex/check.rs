//! Check that TeX reads the same before and after formatting.
//! Shares no code with the formatter, so that a mistake there shows here.

const VERBATIM_URL: &[&str] = &["url", "href", "path", "nolinkurl"];
const VERBATIM_CODE: &[&str] = &["verb", "Verb", "tcboxverb", "piton", "mint"];

/// What TeX reads, under the usual character categories.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Token<'a> {
    Command(&'a str),
    Char(char),
    Space,
    Paragraph,
}

/// Where TeX is in a line, as in The TeXbook, chapter 8.
#[derive(Clone, Copy, Eq, PartialEq)]
enum State {
    NewLine,
    MidLine,
    SkipBlanks,
}

pub fn reads_same(before: &str, after: &str) -> bool {
    tokens(before) == tokens(after)
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::with_capacity(text.len() / 2);
    for line in text.lines() {
        read_line(line.trim_end_matches([' ', '\t', '\r']), &mut tokens);
    }
    while matches!(tokens.last(), Some(Token::Space)) {
        tokens.pop();
    }
    tokens
}

fn read_line<'a>(line: &'a str, tokens: &mut Vec<Token<'a>>) {
    let mut state = State::NewLine;
    let mut ends_input = false;
    let mut rest = line;
    while let Some(char) = rest.chars().next() {
        let mut n_byte = char.len_utf8();
        match char {
            '%' => break,
            ' ' | '\t' => {
                if state == State::MidLine {
                    push_space(tokens);
                    state = State::SkipBlanks;
                }
            }
            '\\' => {
                let name = &rest[1..];
                let n_letter = name.bytes().take_while(u8::is_ascii_alphabetic).count();
                n_byte = 1 + match n_letter {
                    0 => name.chars().next().map_or(0, char::len_utf8),
                    _ => n_letter,
                };
                n_byte += verbatim_len(&name[..n_letter], &rest[n_byte..]);
                tokens.push(Token::Command(&rest[..n_byte]));
                ends_input |= &name[..n_letter] == "endinput";
                state = match n_letter > 0 || name.starts_with([' ', '\t']) {
                    true => State::SkipBlanks,
                    false => State::MidLine,
                };
            }
            _ => {
                tokens.push(Token::Char(char));
                state = State::MidLine;
            }
        }
        rest = &rest[n_byte..];
    }
    if ends_input {
        // TeX does not read the next line.
        tokens.push(Token::Char('\n'));
        return;
    }
    if rest.starts_with('%') {
        return;
    }
    match state {
        State::NewLine if tokens.last() != Some(&Token::Paragraph) => {
            tokens.push(Token::Paragraph);
        }
        State::MidLine => push_space(tokens),
        State::NewLine | State::SkipBlanks => {}
    }
}

/// Length of the argument that `command` reads as it is, where `%` is text.
fn verbatim_len(command: &str, after: &str) -> usize {
    let is_url = VERBATIM_URL.contains(&command);
    if !is_url && !VERBATIM_CODE.contains(&command) && !command.ends_with("inline") {
        return 0;
    }
    let mut rest = after;
    if !is_url && command != "verb" {
        rest = rest.trim_start_matches([' ', '\t', '*']);
        if rest.starts_with('[') {
            rest = rest.find(']').map_or(rest, |end| &rest[end + 1..]);
        }
        if command.contains("mint") && rest.starts_with('{') {
            // The language, as in `\mintinline{c}{int a}`.
            rest = match rest.find('}') {
                Some(end) if rest[end + 1..].starts_with(['{', '|', '!', '+']) => &rest[end + 1..],
                _ => rest,
            };
        }
    }
    match argument_len(is_url, rest) {
        0 => 0,
        n_byte => after.len() - rest.len() + n_byte,
    }
}

fn argument_len(is_url: bool, after: &str) -> usize {
    let mut n_open = 0;
    let skips_blanks = !is_url || after.trim_start_matches([' ', '\t']).starts_with('{');
    let mut chars = after
        .char_indices()
        .skip_while(|&(_, char)| char == '*' || skips_blanks && " \t".contains(char));
    let Some((_, first)) = chars.next() else {
        return 0;
    };
    let mut is_end = |char| match first {
        '{' => {
            n_open += i32::from(char == '{') - i32::from(char == '}');
            n_open < 0
        }
        _ => char == first,
    };
    if first.is_alphanumeric() || " \t%}\\".contains(first) || is_url && !"{|".contains(first) {
        return 0;
    }
    chars
        .find(|&(_, char)| is_end(char))
        .map_or(0, |(at, char)| at + char.len_utf8())
}

fn push_space<'a>(tokens: &mut Vec<Token<'a>>) {
    if !matches!(tokens.last(), Some(Token::Space)) {
        tokens.push(Token::Space);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{reads_same, VERBATIM_CODE, VERBATIM_URL};
    use crate::latex::names;

    #[test]
    fn knows_the_same_verbatim_commands_as_the_scanner() {
        let here: BTreeSet<_> = VERBATIM_URL.iter().chain(VERBATIM_CODE).collect();
        assert_eq!(here, names::VERBATIM.iter().collect());
    }

    /// Code shared with the scanner would hide its mistakes.
    #[test]
    fn shares_no_code_with_the_formatter() {
        let (code, _) = include_str!("check.rs")
            .split_once("#[cfg(test)]")
            .expect("Tests.");
        for path in ["use ", "super::", "crate::"] {
            assert!(!code.contains(path), "`{path}` in the check");
        }
        for formatter in [
            include_str!("scan.rs"),
            include_str!("fill.rs"),
            include_str!("table.rs"),
            include_str!("names.rs"),
        ] {
            assert!(
                !formatter.contains("check::"),
                "The formatter uses the check"
            );
        }
    }

    #[test]
    fn sees_what_tex_sees() {
        for (before, after) in [
            ("a b\n", "a\nb\n"),
            ("a b\n", "a\n    b  \n"),
            ("\\foo a\n", "\\foo\na\n"),
            ("a\n\n\n\nb\n", "a\n\nb\n"),
            ("a% x\n  b\n", "a% x\nb\n"),
            ("a & b\n", "a   & b\n"),
            ("\\url{a%b} c d\n", "\\url{a%b} c\nd\n"),
            ("\\verb|a% b| c d\n", "\\verb|a% b| c\nd\n"),
            ("\\mintinline{c}{%s} a b\n", "\\mintinline{c}{%s} a\nb\n"),
            ("\\lstinline[a=b]{%s} a b\n", "\\lstinline[a=b]{%s} a\nb\n"),
        ] {
            assert!(reads_same(before, after), "{before:?} {after:?}");
        }
        for (before, after) in [
            ("a b\n", "ab\n"),
            ("a\nb\n", "a\n\nb\n"),
            ("a % x\nb\n", "a % x b\n"),
            ("\\endinput\nb\n", "\\endinput b\n"),
            ("a%\nb\n", "a %\nb\n"),
            ("\\\\\na\n", "\\\\a\n"),
            ("% x\n\nb\n", "% x\nb\n"),
            ("\\verb|a  b|\n", "\\verb|a b|\n"),
            ("a& b\n", "a & b\n"),
        ] {
            assert!(!reads_same(before, after), "{before:?} {after:?}");
        }
    }
}
