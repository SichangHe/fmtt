use super::*;

pub struct ParagraphsIter<'a> {
    text: &'a str,
    hanging_config: Hanging,
    paragraph_starts: &'a ParagraphStarts,
}

/// Options to treat hanging paragraphs such as:
/// ```markdown
/// This paragraph has its
///     second line hanging.
/// ```
#[derive(clap::ValueEnum, Copy, Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hanging {
    /// Disallow hanging. Any indentation change starts a new paragraph.
    #[default]
    Disallow,
    /// Ignore indentation changes; remove extra indentation in hanging lines.
    Flatten,
    /// Allow the second line to start hanging (having more indentation);
    /// keep the hanging lines as is.
    /// Never implemented: it has always acted like `Disallow`.
    Hang,
}

impl<'a> ParagraphsIter<'a> {
    pub fn new(
        text: &'a str,
        hanging_config: Hanging,
        paragraph_starts: &'a ParagraphStarts,
    ) -> Self {
        trace!(?hanging_config, ?paragraph_starts);
        Self {
            text,
            hanging_config,
            paragraph_starts,
        }
    }

    /// Consume blank lines.
    /// A run of them before more text is one empty paragraph;
    /// at the end of the text, each newline-terminated one is kept.
    fn next_blank(&mut self) -> Option<Paragraph<'a>> {
        let n_blank = self.text.len() - self.text.trim_ascii_start().len();
        let end = if n_blank < self.text.len() {
            self.text[..n_blank].rfind('\n')? + 1
        } else if let Some(newline) = self.text.find('\n') {
            newline + 1
        } else {
            self.text = "";
            return None;
        };
        self.text = &self.text[end..];
        Some(self.paragraph("", ParagraphConfig::default()))
    }

    fn paragraph(&self, words: &'a str, config: ParagraphConfig<'a>) -> Paragraph<'a> {
        Paragraph {
            config,
            words,
            paragraph_starts: self.paragraph_starts,
        }
    }

    /// Consume the lines of the paragraph starting at the non-blank first line.
    fn next_text(&mut self) -> Paragraph<'a> {
        let text = self.text;
        let starts = self.paragraph_starts;
        let mut lines = text.split_inclusive('\n');
        let first_line = lines.next().unwrap_or_default();
        let mut end = first_line.len();
        let indentation = indentation(first_line);
        let content = first_line.trim_ascii_start();
        let config = ParagraphConfig {
            ignore: starts.ignore_line_matches(content),
            single_line: starts.single_line_matches(content),
            indentation,
        };
        if !(config.ignore || config.single_line) {
            for line in lines {
                let content = line.trim_ascii_start();
                if content.is_empty()
                    || (self.hanging_config != Hanging::Flatten
                        && first_line_indentation(line) != indentation.len())
                    || starts.ignore_line_matches(content)
                    || starts.single_line_matches(content)
                    || starts.multi_line_matches(content)
                {
                    break;
                }
                end += line.len();
            }
        }
        self.text = &text[end..];
        self.paragraph(&text[..end], config)
    }
}

impl<'a> Iterator for ParagraphsIter<'a> {
    type Item = Paragraph<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.text.is_empty() {
            return None;
        }
        let first_line = self.text.split('\n').next().unwrap_or_default();
        let paragraph = if first_line.trim_ascii_start().is_empty() {
            self.next_blank()?
        } else {
            self.next_text()
        };
        Some(paragraph)
    }
}

/// Number of leading spaces and tabs; 0 for a blank line.
pub fn first_line_indentation(line: &str) -> usize {
    match line.find(|char| !matches!(char, ' ' | '\t')) {
        Some(index) if !line[index..].starts_with('\n') => index,
        _ => 0,
    }
}

fn indentation(line: &str) -> &str {
    &line[..first_line_indentation(line)]
}

#[derive(Clone, Debug)]
pub struct Paragraph<'a> {
    pub config: ParagraphConfig<'a>,
    pub words: &'a str,
    pub paragraph_starts: &'a ParagraphStarts,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ParagraphConfig<'a> {
    /// Keep verbatim.
    pub ignore: bool,
    /// Never wrap.
    pub single_line: bool,
    pub indentation: &'a str,
}

impl<'a> Paragraph<'a> {
    pub fn format(&self, line_width: usize) -> Vec<&'a str> {
        if self.config.ignore {
            return vec![self.words];
        } else if self.words.is_empty() {
            return vec!["\n"];
        }
        let line_width = match self.config.single_line {
            true => usize::MAX,
            false => line_width,
        };
        let words: Vec<_> = self.words.split_ascii_whitespace().collect();
        let chunks = self.unbreakable_chunks(&words);
        let mut chunks = chunks.as_slice();
        let indentation = self.config.indentation;
        // Indentation past the line width leaves nothing sensible to wrap to.
        let available = line_width
            .saturating_add(1)
            .checked_sub(indentation.len())
            .unwrap_or(usize::MAX);
        let mut result = Vec::with_capacity(words.len() * 2 + 8);
        while !chunks.is_empty() {
            let (line, rest) = chunks.split_at(first_line_len(chunks, available));
            chunks = rest;
            result.push(indentation);
            for &word in line.iter().copied().flatten() {
                result.push(word);
                result.push(" ");
            }
            debug!("Last word in line: {:?}.", line.last());
            *result.last_mut().expect("A line has words.") = "\n";
        }
        result
    }

    /// Group words that must share a line,
    /// so that no output line reads as a special paragraph start.
    fn unbreakable_chunks<'w>(&self, words: &'w [&'a str]) -> Vec<&'w [&'a str]> {
        let starts = self.paragraph_starts;
        let mut buffer = String::new();
        let mut chunks = Vec::with_capacity(words.len());
        let mut start = 0;
        for end in 1..=words.len() {
            let glued = end < words.len() && {
                let word = words[end];
                let previous = words[end - 1];
                starts.starts_line(word, " x", &mut buffer)
                    // A first word that reads as a marker when alone,
                    // or a leading list marker, stays with the next word.
                    || (starts.starts_line(previous, "", &mut buffer)
                        && !starts.starts_line(previous, " x", &mut buffer))
                    || (end == 1 && starts.starts_line(previous, " x", &mut buffer))
                    || (end + 1 == words.len() && starts.starts_line(word, "", &mut buffer))
            };
            if !glued {
                chunks.push(&words[start..end]);
                start = end;
            }
        }
        chunks
    }
}

/// How many of the `chunks` go on the first line, given `available` characters
/// including a trailing space: fill until overflow, then go back to the best
/// split point.
fn first_line_len(chunks: &[&[&str]], available: usize) -> usize {
    let mut split_points = SplitPoints::default();
    let (mut n_char, mut split_len) = (0, 0);
    let mut n_taken = 0;
    while n_taken < chunks.len() && (n_taken <= 1 || n_char < available) {
        if let Some(&word) = chunks[..n_taken].last().and_then(|chunk| chunk.last()) {
            split_points.register_split(word, split_len, n_taken);
        }
        let chunk = chunks[n_taken];
        split_len = chunk
            .iter()
            .map(|word| word.chars().count() + 1)
            .sum::<usize>();
        n_char += split_len;
        n_taken += 1;
    }
    trace!(n_char, split_len, n_taken, ?split_points);

    if n_taken <= 1 || n_char < available {
        return n_taken;
    }
    match split_points.next() {
        Some(SplitPoint { index, .. }) if split_len < available => index,
        // The last chunk is too long, or there is no valid split point.
        _ => n_taken - 1,
    }
}
