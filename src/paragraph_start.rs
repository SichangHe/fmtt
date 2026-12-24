use super::*;

/// Regex's for determining special paragraph starts.
#[derive(Clone, Debug, Default)]
pub struct ParagraphStarts {
    pub single_line: Option<Regex>,
    pub multi_line: Option<Regex>,
    pub ignore_line: Option<Regex>,
}

/// Headings, and lines that are only a heading underline or a thematic break.
const MARKDOWN_SINGLE_LINE_STARTS: [&str; 2] = [
    r"#{1,6}(?:[ \t\r\n]|$)",
    r"(?:-+|=+|\*{3,}|_{3,})[ \t\r]*(?:\n|$)",
];
/// List items and quotes.
const MARKDOWN_MULTI_LINE_STARTS: [&str; 3] =
    [r"[-*+](?:[ \t\r\n]|$)", r"\d+[.)](?:[ \t\r\n]|$)", ">"];
const LATEX_MULTI_LINE_STARTS: [&str; 1] = [r"\\"];
const LATEX_IGNORE_LINE_STARTS: [&str; 1] = ["%"];

impl ParagraphStarts {
    pub fn single_line_matches(&self, text: &str) -> bool {
        self.single_line.as_ref().map(|re| re.is_match(text)) == Some(true) && {
            trace!("single_line match");
            true
        }
    }

    pub fn multi_line_matches(&self, text: &str) -> bool {
        self.multi_line.as_ref().map(|re| re.is_match(text)) == Some(true) && {
            trace!("multi_line match");
            true
        }
    }

    pub fn ignore_line_matches(&self, text: &str) -> bool {
        self.ignore_line.as_ref().map(|re| re.is_match(text)) == Some(true) && {
            trace!("ignore_line match");
            true
        }
    }

    /// Whether an output line of `word` then `rest` would be read as a heading,
    /// list item, etc.
    /// `\`-started words are left alone: breaking before LaTeX commands is
    /// normal. Ignore-line (`%`) starts are not checked either; both are LaTeX.
    pub(crate) fn starts_line(&self, word: &str, rest: &str, buffer: &mut String) -> bool {
        if word.starts_with('\\') || (self.single_line.is_none() && self.multi_line.is_none()) {
            return false;
        }
        buffer.clear();
        buffer.push_str(word);
        buffer.push_str(rest);
        self.single_line_matches(buffer) || self.multi_line_matches(buffer)
    }

    /// Generate using configuration presets.
    pub fn preset(markdown_friendly: bool, latex_friendly: bool) -> Result<Self, regex::Error> {
        let mut single_line = Vec::new();
        let mut multi_line = Vec::new();
        let mut ignore_line = Vec::new();

        if markdown_friendly {
            single_line.extend(MARKDOWN_SINGLE_LINE_STARTS);
            multi_line.extend(MARKDOWN_MULTI_LINE_STARTS);
        }
        if latex_friendly {
            multi_line.extend(LATEX_MULTI_LINE_STARTS);
            ignore_line.extend(LATEX_IGNORE_LINE_STARTS);
        }
        Self::try_from_str_slices(&single_line, &multi_line, &ignore_line)
    }

    pub fn try_from_str_slices(
        single_line: &[&str],
        multi_line: &[&str],
        ignore_line: &[&str],
    ) -> Result<Self, regex::Error> {
        let single_line = (!single_line.is_empty()).then_some(or_regex_from_strs(single_line)?);
        let multi_line = (!multi_line.is_empty()).then_some(or_regex_from_strs(multi_line)?);
        let ignore_line = (!ignore_line.is_empty()).then_some(or_regex_from_strs(ignore_line)?);
        Ok(Self {
            single_line,
            multi_line,
            ignore_line,
        })
    }
}

/// Leading spaces and tabs are allowed.
fn or_regex_from_strs(slice: &[&str]) -> Result<Regex, regex::Error> {
    Regex::new(&format!(r"^[ \t]*(?:{})", slice.join("|")))
}
