//! Choose which free gaps become line ends.

use std::{collections::HashMap, iter::repeat_n, ops::Range};

use super::{
    scan::{Chunk, Gap},
    table::blanks_before,
};
use crate::words::{word_sentence_position, SentencePosition};

pub const INDENT: usize = 4;
/// Text with thousands of open groups would become huge.
pub const MAX_DEPTH: usize = 40;

/// Chunks that stay on one line, and how good it is to end the line before them.
struct Piece {
    first: usize,
    n_chunk: usize,
    n_char: usize,
    rank: Rank,
}

/// How good a line end is, worst first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Rank {
    Math,
    Word,
    Clause,
    Sentence,
}

pub fn write(chunks: &[Chunk], ends_with_empty_line: bool, line_width: usize) -> String {
    let n_blank = blanks_before(chunks, line_width);
    let mut out = String::with_capacity(chunks.iter().map(|chunk| chunk.text.len() + 1).sum());
    let is_line_end = |chunk: &Chunk| matches!(chunk.gap, Gap::Paragraph { .. } | Gap::Line);
    let mut start = 0;
    while start < chunks.len() {
        let end = (start + 1..chunks.len())
            .find(|&at| is_line_end(&chunks[at]))
            .unwrap_or(chunks.len());
        match chunks[start].gap {
            Gap::Paragraph { .. } if start == 0 => out.push('\n'),
            Gap::Paragraph { is_double: false } => out.push_str("\n\n"),
            Gap::Paragraph { is_double: true } => out.push_str("\n\n\n"),
            Gap::Line => out.push('\n'),
            Gap::Start | Gap::Same(_) | Gap::Free { .. } => {}
        }
        write_filled(&mut out, chunks, &n_blank, start..end, line_width);
        start = end;
    }
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    if ends_with_empty_line {
        out.push('\n');
    }
    out
}

/// Fill lines with `chunks[range]`. End a full line after its last
/// sentence, else at its last clause, else after its last word.
fn write_filled(
    out: &mut String,
    chunks: &[Chunk],
    n_blank: &HashMap<usize, usize>,
    range: Range<usize>,
    line_width: usize,
) {
    let pieces = pieces(chunks, range);
    let mut line = 0;
    while line < pieces.len() {
        let indent = chunks[pieces[line].first].depth.min(MAX_DEPTH) * INDENT;
        let mut n_char = indent + pieces[line].n_char;
        let mut next = line + 1;
        while next < pieces.len() && n_char + 1 + pieces[next].n_char <= line_width {
            n_char += 1 + pieces[next].n_char;
            next += 1;
        }
        // A piece that fits no line does not make the line before it shorter.
        let is_next_too_long = pieces
            .get(next)
            .is_some_and(|piece| chunks[piece.first].depth * INDENT + piece.n_char > line_width);
        if next < pieces.len() && !is_next_too_long {
            next = (line + 1..=next)
                .max_by_key(|&at| pieces[at].rank)
                .unwrap_or(next);
        }
        if line > 0 {
            out.push('\n');
        }
        let n_empty_cell = n_blank.get(&pieces[line].first).copied().unwrap_or(0);
        out.extend(repeat_n(' ', indent + n_empty_cell));
        for (index, piece) in pieces[line..next].iter().enumerate() {
            if index > 0 {
                out.push(' ');
            }
            write_piece(out, chunks, n_blank, piece);
        }
        line = next;
    }
}

fn write_piece(out: &mut String, chunks: &[Chunk], n_blank: &HashMap<usize, usize>, piece: &Piece) {
    let chunks = chunks.iter().enumerate();
    for (at, chunk) in chunks.skip(piece.first).take(piece.n_chunk) {
        match (chunk.gap, n_blank.get(&at)) {
            _ if at == piece.first => {}
            (_, Some(&n_blank)) => out.extend(repeat_n(' ', n_blank)),
            (Gap::Same(blanks), None) => out.push_str(blanks),
            _ => {}
        }
        match chunk.text.starts_with('%') {
            true => out.push_str(chunk.text.trim_end_matches([' ', '\t'])),
            false => out.push_str(chunk.text),
        }
    }
}

fn pieces(chunks: &[Chunk], range: Range<usize>) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::with_capacity(range.len());
    for at in range {
        // No other line end would make a comment shorter.
        let is_comment = chunks[at].text.starts_with('%');
        let n_char = match is_comment {
            true => 0,
            false => chunks[at].text.chars().count(),
        };
        match (pieces.last_mut(), chunks[at].gap) {
            (Some(piece), Gap::Same(blanks)) => {
                piece.n_chunk += 1;
                if !is_comment {
                    piece.n_char += blanks.chars().count() + n_char;
                }
            }
            (last, gap) => {
                let rank = match (last, gap) {
                    (Some(_), Gap::Free { in_math: false }) => {
                        rank(chunks[at - 1].text, chunks[at].text)
                    }
                    _ => Rank::Math,
                };
                pieces.push(Piece {
                    first: at,
                    n_chunk: 1,
                    n_char,
                    rank,
                });
            }
        }
    }
    pieces
}

fn rank(word: &str, next_word: &str) -> Rank {
    let is_abbreviation = |word: &str| {
        let word = word.trim_start_matches(['(', '{', '[', '~', '`']);
        matches!(
            word,
            "e.g." | "i.e." | "etc." | "cf." | "vs." | "al." | "resp." | "w.r.t."
        )
    };
    if word.ends_with('.') && is_abbreviation(word) {
        return Rank::Word;
    }
    match word_sentence_position(word) {
        SentencePosition::End => Rank::Sentence,
        // A footnote or a quote may close after the sentence.
        SentencePosition::SubEnd
            if word
                .trim_end_matches(['}', '\'', '"', ')'])
                .ends_with(['.', '?', '!'])
                && !is_abbreviation(word.trim_end_matches(['}', '\'', '"', ')'])) =>
        {
            Rank::Sentence
        }
        SentencePosition::SubEnd | SentencePosition::ConnectionWord => Rank::Clause,
        SentencePosition::SubStart | SentencePosition::Other => {
            match word_sentence_position(next_word) {
                _ if next_word.starts_with(['(', '[', '{', '`', '"', '\u{201c}', '$']) => {
                    Rank::Clause
                }
                SentencePosition::SubStart => Rank::Clause,
                _ => Rank::Word,
            }
        }
    }
}
