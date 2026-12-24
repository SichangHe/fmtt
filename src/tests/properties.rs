//! Seeded random texts, checked under every option and many widths.

use super::*;

const WORDS: &[&str] = &[
    "a",
    "be",
    "and",
    "of",
    "the",
    "word,",
    "end.",
    "(sub",
    "so)",
    "Mr.",
    "U.S.",
    "`code`",
    "“q”",
    "é",
    "宽字符。",
    "…",
    "\0",
    "\u{b}",
    "\u{a0}",
    "antidisestablishmentarianism_antidisestablishmentarianism",
];
/// Words that are markup in Markdown.
const MARKDOWN: &[&str] = &[
    "-", "*", "+", "#", "##", "1.", "2)", "---", "===", "=", "***", ">", ">=",
];
/// Left to LaTeX mode, which does not promise a stable result with them.
const LATEX: &[&str] = &["%", "%note", "\\item", "\\\\"];
const INDENTATIONS: &[&str] = &["", "", "", " ", "  ", "    ", "\t", "  \t", "\r", "\u{c}"];
const BREAKS: &[&str] = &[
    " ",
    " ",
    " ",
    " ",
    "  ",
    "\t",
    "\n",
    "\n",
    "\r\n",
    "\n\n",
    "\n  \n",
    "\n\t\n",
    "\r\n\r\n",
    "\n\u{c}\n",
];
const WIDTHS: &[usize] = &[0, 1, 2, 3, 5, 8, 13, 20, 40, 80, 600, usize::MAX];

/// Xorshift.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.below(from.len())]
    }
}

fn random_text(random: &mut Random, latex_words: bool) -> String {
    let mut text = String::new();
    let deep = " ".repeat(700);
    if random.below(8) == 0 {
        text.push_str(random.pick(BREAKS));
    }
    text.push_str(random.pick(INDENTATIONS));
    for _ in 0..random.below(40) {
        let pool = match random.below(10) {
            0 | 1 => MARKDOWN,
            2 if latex_words => LATEX,
            _ => WORDS,
        };
        text.push_str(random.pick(pool));
        let separator = random.pick(BREAKS);
        text.push_str(separator);
        if separator.ends_with('\n') {
            match random.below(40) {
                0 => text.push_str(&deep),
                _ => text.push_str(random.pick(INDENTATIONS)),
            }
        }
    }
    text
}

fn words(text: &str) -> Vec<&str> {
    text.split_ascii_whitespace().collect()
}

/// Words of each blank-line-separated block.
fn blocks(text: &str) -> Vec<Vec<&str>> {
    let lines: Vec<_> = text.split('\n').map(words).collect();
    lines
        .split(|line| line.is_empty())
        .filter(|block| !block.is_empty())
        .map(<[_]>::concat)
        .collect()
}

fn check(latex: bool, seeds: std::ops::Range<u64>) {
    let starts: Vec<_> = [false, true]
        .map(|markdown| ParagraphStarts::preset(markdown, latex).expect("Preset."))
        .into();
    for seed in seeds {
        let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let latex_words = latex && seed % 2 == 0;
        let text = random_text(&mut random, latex_words);
        let width = WIDTHS[random.below(WIDTHS.len())];
        for (markdown, starts) in starts.iter().enumerate() {
            for hanging in [Hanging::Disallow, Hanging::Flatten, Hanging::Hang] {
                let once = format(&text, width, hanging, starts).concat();
                let case = format_args!(
                    "seed {seed} width {width} {hanging:?} markdown {markdown} latex {latex}\n{text:?}\n{once:?}"
                );
                assert_eq!(words(&text), words(&once), "{case}");
                assert_eq!(blocks(&text), blocks(&once), "{case}");
                if latex_words {
                    continue;
                }
                let twice = format(&once, width, hanging, starts).concat();
                assert_eq!(once, twice, "{case}");
                for line in once.lines() {
                    let indentation = line.len() - line.trim_start_matches([' ', '\t']).len();
                    let unsplittable = words(line).len() <= 1
                        || indentation.saturating_sub(1) > width
                        || words(line).iter().any(|w| MARKDOWN.contains(w));
                    assert!(
                        line.chars().count() <= width || unsplittable,
                        "{line:?} {case}"
                    );
                }
            }
        }
    }
}

#[test]
fn properties_plain_and_markdown() {
    check(false, 1..1_500);
}

#[test]
fn properties_latex() {
    check(true, 1..1_500);
}

#[test]
fn markdown_blocks_survive() {
    let text = "## A rather long heading here\nx = 1 - 2 + 3 # 4 1. 5 > 6\n\t+ a\n> b\n> c\n---\n";
    let once = format(text, 8, Hanging::Hang, &markdown_paragraph_starts()).concat();
    assert_eq!(
        once,
        "## A rather long heading here\nx = 1 -\n2 +\n3 #\n4 1.\n5 > 6\n\t+ a\n> b\n> c\n---\n"
    );
}

#[test]
fn comments_are_never_wrapped() {
    let comment = "  % a comment longer than the width\n";
    for text in [
        comment.to_owned(),
        format!("{comment}\nb\n"),
        format!("{comment}    b\n"),
    ] {
        let once = format(&text, 8, Hanging::Disallow, &latex_paragraph_starts()).concat();
        assert!(once.starts_with(comment), "{once:?}");
    }
}
