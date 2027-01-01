//! Cut LaTeX into chunks without blanks, and say what may happen to the blanks
//! between them. What a gap allows never depends on how the source spelled a
//! gap that may change, so formatting twice gives the same result.

use std::{collections::HashSet, sync::LazyLock};

use regex::Regex;

use super::names::{
    command_kind, has_columns, is_heading, is_inline_verbatim, is_known, is_math, is_primitive_def,
    is_standard, keeps_lines, CommandKind,
};

/// Commands that define environments with verbatim text.
static VERBATIM_ENVIRONMENTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\\(?:newminted(?:\[(\w+)\])?|(?:lstnewenvironment|(?:Define|Recustom)VerbatimEnvironment|newtcblisting|(?:Declare|New)TCBListing|(?:exclude|special)comment)\s*(?:\[[^\]]*\]\s*)?)\{([^{}]+)\}",
    )
    .expect("Valid regex.")
});

/// Commands that define environments with running text.
static THEOREM_ENVIRONMENTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\\(?:newtheorem|spnewtheorem|declaretheorem|newmdtheoremenv)\*?\s*(?:\[[^\]]*\]\s*)?\{([^{}]+)\}",
    )
    .expect("Valid regex.")
});

/// Commands that define commands.
static DEFINED_COMMANDS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\\(?:(?:re)?newcommand|providecommand|DeclareRobustCommand|(?:New|Renew|Provide|Declare)DocumentCommand|[gex]?def)\*?\s*\{?\s*\\([A-Za-z]+)",
    )
    .expect("Valid regex.")
});

/// A package that looks for the lines that end floats.
static ENDFLOAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\(?:usepackage|RequirePackage)\s*(?:\[[^\]]*\]\s*)?\{[^{}]*\bendfloat\b")
        .expect("Valid regex.")
});

/// Commands that define commands with a verbatim argument, `v`.
static VERBATIM_COMMANDS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\\\w+DocumentCommand\s*\{?\s*\\([a-zA-Z]+)\s*\}?\s*\{[^{}]*v[^{}]*\}|\\newmint(?:inline)?\[([a-zA-Z]+)\]|\\newmint\{([a-zA-Z]+)\}",
    )
    .expect("Valid regex.")
});

/// Commands that make a character start and end verbatim text.
static VERBATIM_CHARS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\\(?:MakeShortVerb\*?|DefineShortVerb|lstMakeShortInline)(?:\[[^\]]*\])?\s*\{?\\(.)",
    )
    .expect("Valid regex.")
});

#[derive(Debug)]
pub struct Chunk<'a> {
    pub gap: Gap<'a>,
    pub text: &'a str,
    /// Number of open groups and environments if this chunk starts a line.
    pub depth: usize,
    /// Which environment with `&` columns this is directly in.
    pub table: Option<usize>,
}

/// The blanks before a chunk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gap<'a> {
    /// The start of the text.
    Start,
    /// Empty lines: one, or two where TeX may read the second.
    Paragraph { is_double: bool },
    /// One line end that must stay, or that looks better.
    Line,
    /// These spaces, as in the source.
    Same(&'a str),
    /// One space or one line end.
    Free { in_math: bool },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Opener<'a> {
    Environment(&'a str),
    Brace,
    Bracket(usize),
    InlineMath,
    DisplayMath,
}

/// A group, environment or formula that is still open.
struct Frame<'a> {
    opener: Opener<'a>,
    keeps_lines: bool,
    depth: usize,
    last_non_bracket: Option<usize>,
    table: Option<usize>,
    outer_command: Option<Command<'a>>,
    outer_after_block: bool,
}

/// The command whose arguments may follow.
#[derive(Clone, Copy)]
struct Command<'a> {
    name: &'a str,
    kind: CommandKind,
    n_argument: usize,
}

/// What the start of a chunk is.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Head {
    Text,
    Comment,
    Structure,
    Block,
}

struct Scanner<'a, 'brackets> {
    text: &'a str,
    at: usize,
    frames: Vec<Frame<'a>>,
    /// In front of `\begin{document}`.
    in_preamble: bool,
    command: Option<Command<'a>>,
    /// A command that usually ends its line, and its arguments, just ended.
    after_block: bool,
    after_structure: bool,
    after_item: bool,
    after_comment: bool,
    /// In an example of the `linguex` package, which reads up to an empty line.
    in_example: bool,
    /// The chunk so far only closes groups, so it is indented like their start.
    is_closing: bool,
    depth: usize,
    verbatim_environments: HashSet<&'a str>,
    theorem_environments: HashSet<&'a str>,
    verbatim_commands: HashSet<&'a str>,
    verbatim_chars: Vec<char>,
    defined_commands: HashSet<&'a str>,
    /// Commands with arguments that occur within a sentence in this text.
    inline_commands: HashSet<&'a str>,
    /// The first scan records which brackets close in their own group.
    known_brackets: Option<&'brackets HashSet<usize>>,
    closed_brackets: HashSet<usize>,
}

/// The chunks of `text`, and whether an empty line follows them.
pub fn scan(text: &str) -> (Vec<Chunk<'_>>, bool) {
    let (chunks, _, closed_brackets) = Scanner::new(text, HashSet::new(), None).chunks();
    let (chunks, ends_with_empty_line, _) =
        Scanner::new(text, commands_in_sentences(&chunks), Some(&closed_brackets)).chunks();
    (chunks, ends_with_empty_line)
}

const END_FRAME: &str = "\\end{frame}";

/// Whether the `\end{frame}` at `at` is alone on its line, as the end of a
/// fragile frame must be. TeX drops spaces at the end of a line, but not tabs.
fn ends_fragile_frame(text: &str, at: usize) -> bool {
    let after = text[at + END_FRAME.len()..].trim_start_matches(' ');
    text[..at].ends_with('\n') && (after.is_empty() || after.starts_with('\n'))
}

impl<'a, 'brackets> Scanner<'a, 'brackets> {
    fn new(
        text: &'a str,
        inline_commands: HashSet<&'a str>,
        known_brackets: Option<&'brackets HashSet<usize>>,
    ) -> Self {
        Self {
            text,
            at: 0,
            frames: Vec::new(),
            in_preamble: is_document(text),
            command: None,
            after_block: false,
            after_structure: false,
            after_item: false,
            after_comment: false,
            in_example: false,
            is_closing: true,
            depth: 0,
            verbatim_environments: VERBATIM_ENVIRONMENTS
                .captures_iter(text)
                .filter_map(|names| names.get(1).or(names.get(2)))
                .map(|name| name.as_str())
                .chain(
                    ["figure", "figure*", "table", "table*"]
                        .into_iter()
                        .filter(|_| ENDFLOAT.is_match(text)),
                )
                .collect(),
            theorem_environments: THEOREM_ENVIRONMENTS
                .captures_iter(text)
                .filter_map(|names| names.get(1))
                .map(|name| name.as_str())
                .collect(),
            verbatim_commands: VERBATIM_COMMANDS
                .captures_iter(text)
                .filter_map(|names| names.iter().skip(1).flatten().next())
                .map(|name| name.as_str())
                .collect(),
            verbatim_chars: VERBATIM_CHARS
                .captures_iter(text)
                .filter_map(|names| names[1].chars().next())
                .collect(),
            defined_commands: DEFINED_COMMANDS
                .captures_iter(text)
                .filter_map(|names| names.get(1))
                .map(|name| name.as_str())
                .collect(),
            inline_commands,
            known_brackets,
            closed_brackets: HashSet::new(),
        }
    }

    fn chunks(mut self) -> (Vec<Chunk<'a>>, bool, HashSet<usize>) {
        let mut chunks: Vec<Chunk> = Vec::with_capacity(self.text.len() / 6);
        loop {
            let blanks = self.take_while(|char| matches!(char, ' ' | '\t' | '\n'));
            if self.rest().is_empty() {
                // TeX adds a line end if the last line has none.
                let n_line_end = n_line_end(blanks) + usize::from(!blanks.ends_with('\n'));
                let ends_with_empty_line = match chunks.is_empty() {
                    true => !blanks.is_empty(),
                    false => n_line_end > 1,
                };
                return (chunks, ends_with_empty_line, self.closed_brackets);
            }
            let last = chunks.last().map(|chunk| chunk.text);
            let gap = self.gap(last, blanks);
            if matches!(gap, Gap::Paragraph { .. }) {
                self.end_paragraph();
                self.in_example = false;
            }
            self.after_structure = false;
            self.after_item = false;
            self.after_comment = false;
            self.after_block = false;
            // A definition may go on after a blank, as in `\newcommand{\a} {b}`.
            self.command = self.command.filter(|command| {
                command.kind == CommandKind::Config
                    && (command.n_argument > 0 || n_line_end(blanks) == 0)
            });
            self.is_closing = true;
            self.depth = self.n_indented();
            let table = self.frames.last().and_then(|frame| frame.table);
            let start = self.at;
            self.read_chunk();
            chunks.push(Chunk {
                gap,
                text: &self.text[start..self.at],
                depth: self.depth,
                table,
            });
        }
    }

    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn take(&mut self, n_byte: usize) -> &'a str {
        let taken = &self.rest()[..n_byte];
        self.at += n_byte;
        taken
    }

    fn take_while(&mut self, is_taken: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest();
        self.take(rest.find(|char| !is_taken(char)).unwrap_or(rest.len()))
    }

    fn keeps_lines(&self) -> bool {
        self.frames
            .last()
            .map_or(self.in_preamble, |frame| frame.keeps_lines)
    }

    fn n_indented(&self) -> usize {
        self.frames.last().map_or(0, |frame| frame.depth)
    }

    /// End what does not go on after an empty line, such as a formula, or the
    /// `[` of an interval that looks like an argument.
    fn end_paragraph(&mut self) {
        while matches!(self.frames.last(), Some(frame) if matches!(frame.opener, Opener::InlineMath | Opener::Bracket(_)))
        {
            self.pop();
        }
    }

    /// Groups still open at a heading most likely miss their `}`.
    fn end_forgotten_groups(&mut self) {
        while matches!(self.frames.last(), Some(frame) if !matches!(frame.opener, Opener::Environment(_)))
        {
            self.pop();
        }
        self.command = None;
        self.depth = self.n_indented();
    }

    fn gap(&self, last: Option<&str>, blanks: &'a str) -> Gap<'a> {
        let n_line_end = n_line_end(blanks);
        let Some(last) = last else {
            return match n_line_end {
                0 => Gap::Start,
                _ => Gap::Paragraph { is_double: false },
            };
        };
        if n_line_end > 1 {
            return Gap::Paragraph {
                is_double: self.in_example && n_line_end > 2,
            };
        }
        let same = match n_line_end {
            0 => Gap::Same(blanks),
            _ => Gap::Line,
        };
        let head = self.head();
        if self.after_comment
            || head == Head::Comment
            || self.keeps_lines()
            || self.after_item
            || self.is_defining()
            || last.ends_with('{') && !last.ends_with("\\{")
            || self.rest().starts_with('}')
            || last.ends_with('\\')
            || last.ends_with("\\ ")
            || last.ends_with(is_cjk)
            || self.rest().starts_with(is_cjk)
        {
            return same;
        }
        if last.starts_with("\\begin") && self.rest().starts_with('[') {
            // Some environments look for a title only on the same line.
            return same;
        }
        if self.after_structure || head == Head::Structure {
            return Gap::Line;
        }
        if self.after_block || head == Head::Block {
            return match same {
                Gap::Same(_) => Gap::Same(" "),
                line => line,
            };
        }
        Gap::Free {
            in_math: matches!(self.frames.last(), Some(frame) if frame.opener == Opener::InlineMath),
        }
    }

    /// Unknown commands with arguments may be a line of their own, e.g.
    /// `\icmltitle{...}`, unless they are in a sentence somewhere.
    fn kind(&self, name: &str, after_name: &str) -> CommandKind {
        command_kind(
            name,
            has_argument(after_name) && !self.inline_commands.contains(name),
        )
    }

    /// What starts here.
    fn head(&self) -> Head {
        let rest = self.rest();
        if rest.starts_with('%') {
            return Head::Comment;
        }
        if rest.starts_with("$$") || rest.starts_with("\\[") || rest.starts_with("\\]") {
            return Head::Block;
        }
        let Some(after_backslash) = rest.strip_prefix('\\') else {
            return Head::Text;
        };
        let name = letters(after_backslash);
        if name.is_empty() {
            return Head::Text;
        }
        let after_name = &after_backslash[name.len()..];
        if is_example(name, after_name) {
            return Head::Block;
        }
        match self.kind(name, after_name) {
            CommandKind::Structure => Head::Structure,
            CommandKind::Block | CommandKind::Config => Head::Block,
            CommandKind::Inline => Head::Text,
        }
    }

    /// Read up to the next blank that is not in verbatim text.
    fn read_chunk(&mut self) {
        while let Some(char) = self.rest().chars().next() {
            match char {
                ' ' | '\t' | '\n' => return,
                '%' => {
                    self.read_comment();
                    return;
                }
                '\\' => self.read_command(),
                '{' => {
                    if let Some(n_byte) = self.unknown_argument_len() {
                        self.copy_argument(n_byte);
                    } else {
                        self.take(1);
                        self.open(Opener::Brace);
                    }
                }
                '[' => {
                    let can_open = self.command.is_some()
                        || matches!(self.frames.last(), Some(frame) if matches!(frame.opener, Opener::Bracket(_)));
                    self.read_bracket(can_open);
                }
                '}' | ']' => {
                    self.take(1);
                    self.close(char);
                }
                '$' => self.read_dollar(),
                '|' if self.bar_len().is_some() => {
                    let copied = self.take(self.bar_len().unwrap_or(1));
                    self.end_block();
                    if before_comment(copied) != copied {
                        // The rest of the line may be a comment.
                        self.take_while(|char| char != '\n');
                        self.after_comment = true;
                    }
                }
                _ if self.verbatim_chars.contains(&char) => {
                    self.take(char.len_utf8());
                    self.end_block();
                    self.read_until_same_line(char);
                }
                '<' => match self.overlay_len() {
                    Some(n_byte) => {
                        self.take(n_byte);
                    }
                    None => {
                        self.take(1);
                        self.end_block();
                    }
                },
                _ => {
                    self.take(char.len_utf8());
                    if char != '*' {
                        self.end_block();
                    }
                }
            }
        }
    }

    fn read_bracket(&mut self, can_open: bool) {
        let at = self.at;
        self.take(1);
        if can_open
            && self
                .known_brackets
                .is_none_or(|closed| closed.contains(&at))
        {
            self.open(Opener::Bracket(at));
        } else {
            self.end_block();
        }
    }

    /// Length of the argument that starts here, if the command is unknown and
    /// the argument does not look like running text: it may be code or data, and
    /// another file may define the command so that it reads line ends.
    fn unknown_argument_len(&self) -> Option<usize> {
        let command = self.command?;
        if self.is_in_math()
            || is_known(command.name)
            || self.defined_commands.contains(command.name)
        {
            return None;
        }
        let n_byte = balanced_len(before_comment(self.rest()))?;
        let argument = &self.rest()[..n_byte];
        let has_structure = ["\\begin", "\\end", "\\item", "\\section"]
            .iter()
            .any(|name| argument.contains(name));
        (!has_structure && !is_prose(argument)).then_some(n_byte)
    }

    fn copy_argument(&mut self, n_byte: usize) {
        self.take(n_byte);
        self.is_closing = false;
        if let Some(command) = &mut self.command {
            command.n_argument += 1;
        }
    }

    fn is_in_math(&self) -> bool {
        self.frames.iter().any(|frame| {
            matches!(frame.opener, Opener::InlineMath | Opener::DisplayMath)
                || matches!(frame.opener, Opener::Environment(name) if is_math(name))
        })
    }

    /// Length of `<2->` in slides, which goes with the arguments of a command.
    fn overlay_len(&self) -> Option<usize> {
        self.command?;
        let (steps, _) = self.rest().strip_prefix('<')?.split_once('>')?;
        let is_steps = !steps.is_empty()
            && steps
                .chars()
                .all(|char| char.is_ascii_alphanumeric() || "+-|:.,@()".contains(char));
        is_steps.then_some(steps.len() + 2)
    }

    /// Length of `|text|` outside formulas, which may be verbatim: papers
    /// define commands and short forms for this, maybe in another file.
    fn bar_len(&self) -> Option<usize> {
        let (inner, _) = self.rest().strip_prefix('|')?.split_once('|')?;
        let mut n_open = 0;
        let is_balanced = inner.chars().all(|char| {
            n_open += i32::from(char == '{') - i32::from(char == '}');
            n_open >= 0
        }) && n_open == 0;
        // A comment would go on up to the line end.
        let is_commented = inner
            .rsplit_once('\n')
            .is_some_and(|(before, _)| before_comment(before) != before);
        let mut later_lines = inner.split('\n').skip(1).collect::<Vec<_>>();
        later_lines.pop();
        let has_empty_line = later_lines.iter().any(|line| line.trim().is_empty());
        (!self.is_in_math()
            && is_balanced
            && !has_own_end(inner)
            && !has_empty_line
            && !is_commented)
            .then_some(inner.len() + 2)
    }

    /// The body of a definition is still to come, after its name and parameters.
    fn is_defining(&self) -> bool {
        matches!(
            self.command,
            Some(Command {
                kind: CommandKind::Config,
                n_argument: 0,
                ..
            })
        )
    }

    /// Text follows, so the arguments of the last command are over.
    fn end_block(&mut self) {
        self.is_closing = false;
        self.after_block = false;
        self.after_structure = false;
        self.after_item = false;
        if !self.is_defining() {
            self.command = None;
        }
    }

    fn read_comment(&mut self) {
        let comment = self.take_while(|char| char != '\n');
        self.after_comment = true;
        let words = comment.trim_start_matches(['%', '*', ' ']);
        let off_on = ["fmtt: ", "tex-fmt: ", "badness-format ", "prettier-ignore-"]
            .into_iter()
            .find_map(|tool| words.strip_prefix(tool).map(|word| (tool, word)));
        let on = match off_on {
            Some((tool, word)) if word.starts_with("off") => format!("{tool}on"),
            Some((tool, word)) if word.starts_with("start") => format!("{tool}end"),
            _ if words.starts_with("\\begin{noindent}") => "\\end{noindent}".into(),
            _ => return,
        };
        // Copy through the line that turns formatting on again.
        match self.rest().find(&on) {
            Some(at) => {
                self.take(at + on.len());
                self.take_while(|char| char != '\n');
            }
            None => {
                self.take(self.rest().trim_end_matches([' ', '\t', '\n']).len());
            }
        }
    }

    /// Without an `end`, the line must not get one from the next line.
    fn read_until_same_line(&mut self, end: char) {
        let line = self.rest().split('\n').next().unwrap_or_default();
        self.after_comment |= !line.contains(end);
        self.take(line.find(end).map_or(line.len(), |at| at + end.len_utf8()));
    }

    fn read_command(&mut self) {
        self.take(1);
        let name = self.take(letters(self.rest()).len());
        if name.is_empty() {
            self.read_symbol();
            return;
        }
        match name {
            "begin" => return self.read_begin(),
            "end" => return self.read_end(),
            "gll" | "glll" if !self.defined_commands.contains(name) => {
                return self.read_gloss(name.len() - 1)
            }
            "endinput" => {
                // TeX reads this line to its end, then no more.
                self.take_while(|char| char != '\n');
                self.after_comment = true;
                return;
            }
            _ => {}
        }
        self.is_closing = false;
        if is_heading(name) && !self.keeps_lines() {
            self.end_forgotten_groups();
        }
        if is_inline_verbatim(name) || self.verbatim_commands.contains(name) {
            self.end_block();
            return self.read_inline_verbatim(name);
        }
        self.in_example |= is_example(name, self.rest());
        let kind = self.kind(name, self.rest());
        // `\def\name` and `\newcommand\name` still wait for their body.
        if !self.is_defining() {
            self.command = Some(Command {
                name,
                kind,
                n_argument: 0,
            });
        }
        self.after_block = kind != CommandKind::Inline;
        self.after_structure = false;
        self.after_item = matches!(name, "item" | "bibitem");
    }

    /// Each of the next lines is one of the languages of an example.
    fn read_gloss(&mut self, n_line: usize) {
        let mut n_left = n_line;
        while n_left > 0 {
            let line = self.rest().split('\n').next().unwrap_or_default();
            let text = before_comment(line);
            let gloss = &text[..gloss_len(text)];
            if gloss.len() < text.len() && !has_own_end(gloss) {
                self.take(gloss.len());
                break;
            }
            self.take(line.len());
            n_left -= usize::from(!text.trim_matches([' ', '\t']).is_empty());
            let next_line = self.rest().split('\n').nth(1).unwrap_or_default();
            if n_left == 0 || next_line.trim_matches([' ', '\t']).is_empty() {
                self.after_comment = true;
                break;
            }
            self.take(1);
        }
        self.command = None;
    }

    /// Read the character after a backslash.
    fn read_symbol(&mut self) {
        let Some(symbol) = self.rest().chars().next() else {
            return;
        };
        match symbol {
            '\n' => return self.end_block(),
            '[' | '(' => {
                self.take(1);
                self.open(match symbol {
                    '[' => Opener::DisplayMath,
                    _ => Opener::InlineMath,
                });
                self.after_block = symbol == '[';
                return;
            }
            ']' => {
                self.take(1);
                self.close_through(Opener::DisplayMath);
                self.after_block = true;
                return;
            }
            ')' => {
                self.take(1);
                return self.close_through(Opener::InlineMath);
            }
            _ => {}
        }
        self.take(symbol.len_utf8());
        self.end_block();
        if symbol == '\\' {
            // Its arguments are `*` and `[length]`.
            self.after_block = true;
            self.take_while(|char| char == '*');
            if self.rest().starts_with('[') {
                self.read_bracket(true);
            }
        }
    }

    fn read_dollar(&mut self) {
        let is_display = self.rest().starts_with("$$");
        let opener = match is_display {
            true => Opener::DisplayMath,
            false => Opener::InlineMath,
        };
        let inner = self
            .frames
            .last()
            .and_then(|frame| frame.last_non_bracket)
            .map(|at| self.frames[at].opener);
        let is_open = inner == Some(opener);
        // `$$` in a formula in a line is its end and the start of the next.
        let is_in_line = inner == Some(Opener::InlineMath);
        if is_display && !is_in_line {
            self.take(2);
            match is_open {
                true => self.close_through(opener),
                false => self.open(opener),
            }
            self.after_block = true;
        } else {
            self.take(1);
            self.end_block();
            match is_in_line {
                true => self.close_through(Opener::InlineMath),
                false => self.open(Opener::InlineMath),
            }
        }
    }

    /// The name in braces after `\begin` or `\end`.
    fn read_name(&mut self) -> &'a str {
        let rest = self.rest();
        let n_blank = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        let Some(name) = rest[n_blank..]
            .strip_prefix('{')
            .and_then(|rest| rest.split_once('}'))
            .map(|(name, _)| name)
            .filter(|name| !name.contains([' ', '\t', '\n', '\\', '{', '%']))
        else {
            return "";
        };
        self.take(n_blank + name.len() + 2);
        name
    }

    fn read_begin(&mut self) {
        let name = self.read_name();
        self.is_closing = false;
        let is_fragile = name == "frame" && !self.is_frame_movable();
        if let Some(n_byte) = self.verbatim_len(name, is_fragile) {
            let copied = self.take(n_byte);
            let last_line = copied.rsplit('\n').next().unwrap_or_default();
            // A comment, or an argument such as `\url{\end{prompt} a}`.
            let may_go_on = last_line.contains('%')
                || last_line.split('\\').skip(1).any(|command| {
                    let name = letters(command);
                    name == "endinput" || is_inline_verbatim(name)
                });
            if is_fragile || may_go_on {
                self.take_while(|char| char != '\n');
                self.after_comment = true;
            }
            self.command = None;
        } else {
            if name == "document" {
                self.in_preamble = false;
                self.frames.clear();
            }
            self.open(Opener::Environment(name));
            self.command = Some(Command {
                name,
                kind: CommandKind::Structure,
                n_argument: 0,
            });
        }
        self.after_block = true;
        self.after_structure = true;
        self.after_item = false;
    }

    /// Whether the text of this frame can change. Fragile ones end at the first
    /// `\end{frame}` alone on a line, without blanks before it.
    fn is_frame_movable(&self) -> bool {
        let rest = self.rest();
        let first_line = rest.split('\n').next().unwrap_or_default();
        if !first_line.contains("fragile") {
            return true;
        }
        let is_first_end_alone = rest.find(END_FRAME).is_some_and(|at| {
            ends_fragile_frame(rest, at) && !rest[..at].contains("\\begin{document}")
        });
        self.n_indented() == 0 && is_first_end_alone
    }

    /// Length of the rest of this environment if its text may be verbatim.
    fn verbatim_len(&self, name: &str, is_fragile: bool) -> Option<usize> {
        let is_known = is_standard(name) || self.theorem_environments.contains(name);
        // As in `\newcommand{\a}{\begin{b}}`.
        let is_in_definition = self.rest().starts_with('}');
        if name.is_empty()
            || is_in_definition
            || is_known && !is_fragile && !self.verbatim_environments.contains(name)
        {
            return None;
        }
        if is_fragile {
            let rest = self.rest();
            return Some(
                rest.match_indices(END_FRAME)
                    .map(|(at, _)| at)
                    .find(|at| ends_fragile_frame(rest, *at))
                    .map_or(rest.trim_end_matches([' ', '\t', '\n']).len(), |at| {
                        at + END_FRAME.len()
                    }),
            );
        }
        let end = format!("\\end{{{name}}}");
        Some(self.rest().find(&end)? + end.len())
    }

    fn read_end(&mut self) {
        let name = self.read_name();
        let opener = Opener::Environment(name);
        if name == "frame" && self.frames.iter().any(|frame| frame.opener == opener) {
            // The end of a fragile frame must not be indented, so whatever is
            // still open in it ends here.
            while self
                .frames
                .last()
                .is_some_and(|frame| frame.opener != opener)
            {
                self.pop();
            }
        }
        self.close_through(opener);
        self.command = None;
        self.after_block = true;
        self.after_structure = true;
        self.after_item = false;
        if name == "document" {
            // TeX stops reading here.
            self.at = self.text.len();
        }
    }

    fn read_inline_verbatim(&mut self, name: &str) {
        let is_url = matches!(name, "url" | "path" | "nolinkurl" | "href");
        self.take_while(|char| char == '*');
        // TeX skips blanks after a command name.
        let blanks = self.rest().len() - self.rest().trim_start_matches([' ', '\t']).len();
        if !is_url || self.rest()[blanks..].starts_with('{') {
            self.take(blanks);
        }
        for (open, close) in [('[', ']'), ('{', '}')] {
            // `[options]`, and the language of `\mintinline`.
            let rest = self.rest();
            let is_language = open == '{' && name.contains("mint") && {
                let line = rest.split('\n').next().unwrap_or_default();
                let after = line.split_once('}').map_or("", |(_, after)| after);
                line.starts_with('{') && after.starts_with(['{', '|', '!', '+'])
            };
            if open == '[' && name != "verb" && rest.starts_with('[') || is_language {
                self.take(1);
                self.read_until_same_line(close);
            }
        }
        match self.rest().chars().next() {
            Some('\n') => self.after_comment = true,
            Some('{') => {
                let rest = self.rest();
                let line = rest.split('\n').next().unwrap_or_default();
                let paragraph = rest.split("\n\n").next().unwrap_or_default();
                match (balanced_len(line), balanced_len(paragraph)) {
                    (Some(n_byte), _) => {
                        self.take(n_byte);
                    }
                    // Bibliographies wrap links, where TeX may read the blanks.
                    (None, Some(n_byte))
                        if is_url
                            && !paragraph[..n_byte].contains('%')
                            && !paragraph[..n_byte].contains("\\endinput") =>
                    {
                        self.take(n_byte);
                    }
                    _ => {
                        self.take(line.len());
                        self.after_comment = true;
                    }
                }
            }
            Some(end)
                if (!is_url || end == '|')
                    && !end.is_alphanumeric()
                    && !matches!(end, ' ' | '\t' | '\n' | '%' | '}' | '\\') =>
            {
                self.take(end.len_utf8());
                self.read_until_same_line(end);
            }
            _ => {}
        }
    }

    /// Whether the brace just read starts the rows of `\addplot table[...] {`.
    fn is_plot_table(&self) -> bool {
        let before = self.text[..self.at].trim_end_matches(['{', ' ', '\t', '\n']);
        let before = match before
            .strip_suffix(']')
            .and_then(|rest| rest.rsplit_once('['))
        {
            Some((before, _)) => before.trim_end_matches([' ', '\t', '\n']),
            None => before,
        };
        before.ends_with("table")
            && before
                .rsplit('\n')
                .take(5)
                .any(|line| line.contains("\\addplot"))
    }

    fn open(&mut self, opener: Opener<'a>) {
        let kept = self.keeps_lines();
        let (keeps_lines, is_indented) = match opener {
            Opener::Environment(name) => (kept || keeps_lines(name), name != "document"),
            Opener::Brace | Opener::Bracket(_) => (
                kept || matches!(opener, Opener::Bracket(_))
                    || self.is_plot_table()
                    || self.command.is_some_and(|command| {
                        command.kind == CommandKind::Config || is_heading(command.name)
                    }),
                true,
            ),
            Opener::InlineMath => (kept, false),
            Opener::DisplayMath => (true, true),
        };
        let last_non_bracket = match opener {
            Opener::Bracket(_) => self.frames.last().and_then(|frame| frame.last_non_bracket),
            _ => Some(self.frames.len()),
        };
        self.is_closing = false;
        self.frames.push(Frame {
            opener,
            keeps_lines,
            depth: self.n_indented() + usize::from(is_indented),
            last_non_bracket,
            table: match opener {
                Opener::Environment(name) if has_columns(name) => Some(self.at),
                _ => None,
            },
            outer_command: self.command.take(),
            outer_after_block: self.after_block,
        });
        self.after_block = false;
        self.after_structure = false;
        self.after_item = false;
    }

    fn close(&mut self, char: char) {
        let opener = match char {
            '}' => Opener::Brace,
            _ => match self.frames.last().map(|frame| frame.opener) {
                Some(Opener::Bracket(at)) => {
                    if self.known_brackets.is_none() {
                        self.closed_brackets.insert(at);
                    }
                    Opener::Bracket(at)
                }
                _ => return self.end_block(),
            },
        };
        self.close_through(opener);
    }

    /// Close the innermost `opener` and all that is open in it.
    /// An environment that ends in another group than it started closes nothing
    /// in a definition, as in `\newenvironment`.
    fn close_through(&mut self, opener: Opener<'a>) {
        let search_end = match opener {
            Opener::Bracket(_) => self.frames.len(),
            _ => self
                .frames
                .last()
                .and_then(|frame| frame.last_non_bracket)
                .map_or(0, |at| at + 1),
        };
        let is_reachable = self.frames[..search_end]
            .iter()
            .rev()
            .take_while(|frame| {
                frame.opener == opener
                    || frame.opener != Opener::Brace
                    || match opener {
                        Opener::Brace | Opener::Bracket(_) => true,
                        Opener::Environment(_) => !frame.keeps_lines,
                        Opener::InlineMath | Opener::DisplayMath => false,
                    }
            })
            .any(|frame| frame.opener == opener);
        if !is_reachable {
            return self.end_block();
        }
        while self
            .frames
            .last()
            .is_some_and(|frame| frame.opener != opener)
        {
            self.pop();
        }
        self.pop();
        if self.is_closing {
            self.depth = self.n_indented();
        }
    }

    fn pop(&mut self) {
        let Some(frame) = self.frames.pop() else {
            return;
        };
        self.command = frame.outer_command;
        self.after_block = frame.outer_after_block;
        self.after_structure = false;
        self.after_item = false;
        if let Some(command) = &mut self.command {
            command.n_argument += 1;
            // Not after a heading, which is structure by its own name.
            self.after_structure = command.kind == CommandKind::Structure
                && command_kind(command.name, false) != CommandKind::Structure;
            self.after_item = matches!(command.name, "item" | "bibitem");
            if is_primitive_def(command.name) {
                self.command = None;
            }
        }
    }
}

fn n_line_end(blanks: &str) -> usize {
    blanks.bytes().filter(|&byte| byte == b'\n').count()
}

/// Commands of the `linguex` package: `\ex.`, `\a.`, `\b.`, ...
fn is_example(name: &str, after_name: &str) -> bool {
    after_name.starts_with('.')
        && matches!(
            name,
            "ex" | "exi"
                | "exg"
                | "a"
                | "ag"
                | "ai"
                | "b"
                | "bg"
                | "bi"
                | "c"
                | "d"
                | "e"
                | "f"
                | "g"
                | "z"
        )
}

/// Whether TeX starts reading `text` with a preamble.
fn is_document(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_start();
        line.starts_with("\\documentclass") || line.starts_with("\\documentstyle")
    })
}

/// Commands with arguments after a word that does not end a sentence. This must
/// not depend on which blank is between them, as that may change.
fn commands_in_sentences<'a>(chunks: &[Chunk<'a>]) -> HashSet<&'a str> {
    chunks
        .windows(2)
        .filter(|pair| {
            let word = pair[0].text.trim_start_matches(['(', '`']);
            !matches!(pair[1].gap, Gap::Paragraph { .. })
                && word.ends_with(|char: char| char.is_ascii_lowercase() || ",;".contains(char))
                && word
                    .trim_end_matches([',', ';'])
                    .chars()
                    .all(|char| char.is_ascii_alphanumeric() || char == '-')
        })
        .filter_map(|pair| pair[1].text.strip_prefix('\\'))
        .map(letters)
        .collect()
}

fn letters(text: &str) -> &str {
    let is_letter = |byte: u8| byte.is_ascii_alphabetic();
    &text[..text.bytes().take_while(|&byte| is_letter(byte)).count()]
}

fn has_argument(after_name: &str) -> bool {
    after_name.trim_start_matches('*').starts_with(['{', '['])
}

/// Length of the part of `line` before the example ends.
fn gloss_len(line: &str) -> usize {
    let mut n_open = 0;
    let end = line.char_indices().find(|&(_, char)| {
        n_open += i32::from(char == '{') - i32::from(char == '}');
        n_open < 0
    });
    let end = end.map_or(line.len(), |(at, _)| at);
    line[..end].find("\\end{").unwrap_or(end)
}

/// Whether `text` has a command that decides itself where its text ends.
fn has_own_end(text: &str) -> bool {
    text.split('\\').skip(1).any(|command| {
        let name = letters(command);
        is_inline_verbatim(name) || matches!(name, "begin" | "end" | "endinput")
    })
}

/// Many words, most with only letters. Does not depend on the blanks between
/// them, as they may change.
fn is_prose(text: &str) -> bool {
    let is_word = |word: &str| {
        let word = word.trim_matches(|char: char| "{}(),.;:!?`'".contains(char));
        word.chars()
            .all(|char| char.is_alphabetic() || "-'~".contains(char))
            && !word.is_empty()
    };
    // Commands and formulas are part of running text as well as of data.
    let words = || {
        text.split_whitespace()
            .filter(|word| !word.contains('$') && !word.starts_with('\\'))
    };
    let n_word = words().count();
    let n_plain = words().filter(|word| is_word(word)).count();
    n_word >= 8 && 5 * n_plain >= 3 * n_word
}

/// The part of `text` before its first `%` that no backslash precedes.
fn before_comment(text: &str) -> &str {
    let mut is_escaped = false;
    let comment = text.char_indices().find(|&(_, char)| {
        let is_comment = char == '%' && !is_escaped;
        is_escaped = char == '\\' && !is_escaped;
        is_comment
    });
    comment.map_or(text, |(at, _)| &text[..at])
}

/// Length of the group `text` starts with, if it ends.
fn balanced_len(text: &str) -> Option<usize> {
    let mut n_open = 0_usize;
    for (at, char) in text.char_indices() {
        match char {
            '{' => n_open += 1,
            '}' => n_open -= 1,
            _ => {}
        }
        if n_open == 0 {
            return Some(at + 1);
        }
    }
    None
}

/// Chinese and Japanese: some engines drop line ends next to them, but not spaces.
fn is_cjk(char: char) -> bool {
    matches!(char, '\u{2e80}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ffef}' | '\u{20000}'..='\u{3ffff}')
}
