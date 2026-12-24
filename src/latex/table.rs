//! Line up the columns of tables, by adding blanks only where there are some.

use std::collections::HashMap;

use super::scan::{Chunk, Gap};

/// A line with columns: the cells, each with the index of the chunk it starts
/// with and its length.
struct Row {
    cells: Vec<(usize, usize)>,
    /// The last cell is the `\\` that ends the row.
    has_end: bool,
    /// The row ends in this line, maybe with a `\\` right after a word.
    is_ended: bool,
}

/// The number of blanks before chunks in tables that can be lined up.
pub fn blanks_before(chunks: &[Chunk], line_width: usize) -> HashMap<usize, usize> {
    let mut rows_by_table: HashMap<usize, Option<Vec<Row>>> = HashMap::new();
    let mut start = 0;
    while start < chunks.len() {
        let end = (start + 1..chunks.len())
            .find(|&at| !matches!(chunks[at].gap, Gap::Same(_)))
            .unwrap_or(chunks.len());
        // A line may start in a table, e.g. `\hline`, or open one.
        if let Some(table) = chunks[start].table {
            let rows = rows_by_table.entry(table).or_insert(Some(Vec::new()));
            match (row(chunks, start, end, table), &mut *rows) {
                (Ok(Some(row)), Some(rows)) => rows.push(row),
                (Ok(_), _) => {}
                (Err(Unaligned), rows) => *rows = None,
            }
        }
        start = end;
    }
    let mut n_blank = HashMap::new();
    for rows in rows_by_table.into_values().flatten() {
        line_up(chunks, &rows, line_width, &mut n_blank);
    }
    n_blank
}

/// The source does not put blanks around `&`, or splits rows over lines.
struct Unaligned;

fn row(chunks: &[Chunk], start: usize, end: usize, table: usize) -> Result<Option<Row>, Unaligned> {
    let mut row = Row {
        cells: vec![(start, 0)],
        has_end: false,
        is_ended: false,
    };
    for at in start..end {
        let Chunk { gap, text, .. } = chunks[at];
        let is_direct = chunks[at].table == Some(table);
        if text.starts_with('%') {
            break;
        }
        if text.starts_with("\\multicolumn") {
            return Ok(None);
        }
        if is_direct && has_later_column(text) {
            return Err(Unaligned);
        }
        let is_end = is_direct && text.starts_with("\\\\");
        if is_direct && !row.is_ended && (is_end || text.starts_with('&')) {
            row.cells.push((at, 0));
            row.has_end = is_end;
        }
        row.is_ended |= is_direct && text.contains("\\\\");
        let is_cell_start = row.cells.last().is_some_and(|&(first, _)| first == at);
        let is_after_column = at > start && chunks[at - 1].text == "&";
        let n_blank = match gap {
            _ if is_cell_start => 0,
            _ if is_after_column => 1,
            Gap::Same(blanks) => blanks.chars().count(),
            _ => 0,
        };
        if let Some((_, n_char)) = row.cells.last_mut() {
            *n_char += n_blank + text.chars().count();
        }
    }
    let n_column = row.cells.len() - usize::from(row.has_end);
    if n_column < 2 {
        return Ok(None);
    }
    Ok(Some(row))
}

/// Whether there is an `&` after the start of `text`.
fn has_later_column(text: &str) -> bool {
    text.bytes()
        .zip(text.bytes().skip(1))
        .any(|(before, byte)| byte == b'&' && before != b'\\')
}

fn line_up(chunks: &[Chunk], rows: &[Row], line_width: usize, n_blank: &mut HashMap<usize, usize>) {
    // Every row but the last must end, or its next line would look like a row.
    let Some((_, all_but_last)) = rows.split_last() else {
        return;
    };
    if rows.len() < 2 || !all_but_last.iter().all(|row| row.is_ended) {
        return;
    }
    let n_column = |row: &Row| row.cells.len() - usize::from(row.has_end);
    let mut widths = vec![0; rows.iter().map(n_column).max().unwrap_or(0)];
    for row in rows {
        for (width, &(_, n_char)) in widths.iter_mut().zip(&row.cells[..n_column(row)]) {
            *width = n_char.max(*width);
        }
    }
    let indent = chunks[rows[0].cells[0].0].depth.min(super::fill::MAX_DEPTH) * super::fill::INDENT;
    let n_aligned = indent + widths.iter().map(|width| width + 1).sum::<usize>() + 2;
    let n_longest = rows
        .iter()
        .map(|row| {
            indent
                + row
                    .cells
                    .iter()
                    .map(|&(_, n_char)| n_char + 1)
                    .sum::<usize>()
        })
        .max();
    // Few long cells would push all others far apart.
    if 2 * n_aligned > 3 * line_width.max(n_longest.unwrap_or(0)) {
        return;
    }
    for row in rows {
        let mut n_missing = 0;
        for (column, &(first, n_char)) in row.cells.iter().enumerate() {
            if column > 0 {
                let is_end = row.has_end && column + 1 == row.cells.len();
                if is_end {
                    n_missing += widths[column..]
                        .iter()
                        .map(|width| width + 1)
                        .sum::<usize>();
                }
                n_blank.insert(first, n_missing + 1);
            }
            if chunks[first].text == "&" && first + 1 < chunks.len() {
                if let Gap::Same(_) = chunks[first + 1].gap {
                    n_blank.entry(first + 1).or_insert(1);
                }
            }
            n_missing = widths
                .get(column)
                .map_or(0, |width| width - n_char.min(*width));
        }
    }
}
