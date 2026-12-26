//! What the reader knows about LaTeX commands and environments by name.
//! A missing name costs looks, not correctness, except for commands with a
//! verbatim argument.

/// Start a new line whenever there is a blank before them.
const STRUCTURE: &[&str] = &[
    "begin",
    "end",
    "item",
    "bibitem",
    "part",
    "chapter",
    "section",
    "subsection",
    "subsubsection",
];

/// Usually stand on their own line; keep the author's choice around them.
const BLOCK: &[&str] = &[
    "paragraph",
    "subparagraph",
    "caption",
    "captionof",
    "label",
    "centering",
    "raggedright",
    "input",
    "include",
    "subfile",
    "maketitle",
    "tableofcontents",
    "appendix",
    "bibliography",
    "bibliographystyle",
    "newblock",
    "printbibliography",
    "clearpage",
    "endinput",
    "newpage",
    "pagebreak",
    "newline",
    "linebreak",
    "par",
    "noindent",
    "vspace",
    "smallskip",
    "medskip",
    "bigskip",
    "vfill",
    "title",
    "author",
    "date",
    "affiliation",
    "institution",
    "email",
    "thanks",
    "keywords",
    "hline",
    "toprule",
    "midrule",
    "bottomrule",
    "cmidrule",
    "cline",
    "footnotesize",
    "small",
    "scriptsize",
    "tiny",
    "normalsize",
    "large",
    "Large",
    "else",
    "fi",
    "or",
    "makeatletter",
    "makeatother",
    "protect",
    "footnotetext",
    "frametitle",
    "pause",
    "onslide",
    "framesubtitle",
    "column",
    "ex",
    "gll",
    "glt",
    "glll",
    "trans",
    "FloatBarrier",
    "allowdisplaybreaks",
];

/// Define or configure something: line breaks in their arguments are layout.
const CONFIG: &[&str] = &[
    "newcommand",
    "renewcommand",
    "providecommand",
    "newenvironment",
    "renewenvironment",
    "def",
    "gdef",
    "edef",
    "xdef",
    "let",
    "long",
    "newtheorem",
    "usepackage",
    "RequirePackage",
    "documentclass",
    "setlength",
    "addtolength",
    "setcounter",
    "hypersetup",
    "lstset",
    "lstdefinestyle",
    "lstdefinelanguage",
    "tikzset",
    "tikzstyle",
    "pgfplotsset",
    "pgfplotstableread",
    "pgfplotstabletypeset",
    "directlua",
    "tikz",
    "usetikzlibrary",
    "definecolor",
    "newtcolorbox",
    "tcbset",
    "titleformat",
    "titlespacing",
    "captionsetup",
    "geometry",
    "sisetup",
    "crefname",
    "Crefname",
    "newcolumntype",
    "xymatrix",
    "algnewcommand",
    "SetKwProg",
    "SetKwInput",
    "SetKwFunction",
    "newif",
    "newlength",
    "newcounter",
    "AtBeginDocument",
    "AtEndDocument",
    "ifthenelse",
    "resizebox",
    "scalebox",
    "hyphenation",
    "eqalign",
    "halign",
    "ytableau",
    "Tree",
    "includegraphics",
    "ccsdesc",
    "write18",
];

/// End their definition with their first group.
const PRIMITIVE_DEF: &[&str] = &["def", "gdef", "edef", "xdef"];

/// Commands with arguments that belong to the running text.
const INLINE: &[&str] = &[
    "emph",
    "textbf",
    "textit",
    "texttt",
    "textsc",
    "textsf",
    "textrm",
    "textsl",
    "textup",
    "textmd",
    "textnormal",
    "text",
    "textcolor",
    "textsuperscript",
    "textsubscript",
    "underline",
    "uline",
    "sout",
    "mbox",
    "hbox",
    "fbox",
    "footnote",
    "footnotemark",
    "ref",
    "eqref",
    "pageref",
    "autoref",
    "cref",
    "Cref",
    "nameref",
    "vref",
    "Vref",
    "subref",
    "hyperref",
    "href",
    "url",
    "path",
    "gls",
    "Gls",
    "glspl",
    "Glspl",
    "acs",
    "acl",
    "acp",
    "acf",
    "ac",
    "enquote",
    "ensuremath",
    "mathrm",
    "mathbf",
    "mathcal",
    "mathbb",
    "frac",
    "sqrt",
    "num",
    "qty",
    "SI",
    "si",
    "unit",
    "verb",
    "lstinline",
    "mintinline",
    "xspace",
    "hspace",
    "todo",
    "index",
    "nocite",
    "marginpar",
];

/// Other common commands with arguments that TeX reads as usual.
const COMMON: &[&str] = &[
    "added",
    "deleted",
    "replaced",
    "hl",
    "revise",
    "revised",
    "address",
    "affil",
    "alert",
    "AtBeginPart",
    "AtBeginSection",
    "AtBeginSubsection",
    "authorblockA",
    "authorblockN",
    "authorrunning",
    "bf",
    "boxed",
    "centerline",
    "color",
    "endnote",
    "framebox",
    "graphicspath",
    "IEEEauthorblockA",
    "IEEEauthorblockN",
    "IEEEcompsocitemizethanks",
    "IEEEmembership",
    "IEEEPARstart",
    "inst",
    "institute",
    "it",
    "lefteqn",
    "logo",
    "makebox",
    "multicolumn",
    "multirow",
    "only",
    "orcid",
    "parbox",
    "raisebox",
    "rm",
    "rotatebox",
    "shortstack",
    "structure",
    "tablecaption",
    "tablecomments",
    "tablehead",
    "tablenotetext",
    "subcaptionbox",
    "subfigure",
    "subfloat",
    "subtitle",
    "texorpdfstring",
    "textcite",
    "titlegraphic",
    "titlerunning",
    "tt",
    "uncover",
    "usebackgroundtemplate",
    "vbox",
    "visible",
    "vtop",
];

/// Line breaks in these environments are layout.
const KEEP_LINES: &[&str] = &[
    "tabular",
    "tabularx",
    "tabulary",
    "longtable",
    "deluxetable",
    "supertabular",
    "xltabular",
    "xtabular",
    "sidewaystabular",
    "tblr",
    "longtblr",
    "talltblr",
    "NiceTabular",
    "tabbing",
    "array",
    "equation",
    "align",
    "alignat",
    "xalignat",
    "flalign",
    "gather",
    "multline",
    "eqnarray",
    "math",
    "displaymath",
    "split",
    "aligned",
    "alignedat",
    "gathered",
    "multlined",
    "cases",
    "dcases",
    "rcases",
    "matrix",
    "pmatrix",
    "bmatrix",
    "Bmatrix",
    "vmatrix",
    "Vmatrix",
    "smallmatrix",
    "psmallmatrix",
    "bsmallmatrix",
    "substack",
    "subarray",
    "IEEEeqnarray",
    "dmath",
    "dgroup",
    "mathpar",
    "prooftree",
    "tikzpicture",
    "tikzcd",
    "axis",
    "scope",
    "pgfpicture",
    "picture",
    "forest",
    "circuitikz",
    "algorithm",
    "algorithmic",
    "algorithm2e",
    "algo",
    "procedure",
    "function",
    "exe",
    "xlist",
    "xy",
    "CD",
    "diagram",
    "pspicture",
    "overpic",
];

/// Other common environments with running text.
const PROSE: &[&str] = &[
    "overprint",
    "onlyenv",
    "overlayarea",
    "uncoverenv",
    "visibleenv",
    "invisibleenv",
    "actionenv",
    "alertenv",
    "structureenv",
    "beamercolorbox",
    "beamerboxesrounded",
    "document",
    "abstract",
    "altabstract",
    "translatedabstract",
    "center",
    "centering",
    "flushleft",
    "flushright",
    "quote",
    "quotation",
    "quoting",
    "verse",
    "itemize",
    "enumerate",
    "description",
    "list",
    "trivlist",
    "enumeratea",
    "enumeratei",
    "compactitem",
    "compactenum",
    "compactdesc",
    "inparaenum",
    "inparaitem",
    "asparaenum",
    "asparaitem",
    "tasks",
    "thebibliography",
    "references",
    "titlepage",
    "frontmatter",
    "appendix",
    "appendices",
    "keyword",
    "keywords",
    "IEEEkeywords",
    "acks",
    "ack",
    "acknowledgment",
    "acknowledgments",
    "acknowledgement",
    "acknowledgements",
    "IEEEbiography",
    "IEEEbiographynophoto",
    "figure",
    "table",
    "ruledtabular",
    "minipage",
    "subfigure",
    "subtable",
    "wrapfigure",
    "wraptable",
    "sidewaystable",
    "sidewaysfigure",
    "teaserfigure",
    "marginfigure",
    "margintable",
    "threeparttable",
    "tablenotes",
    "adjustbox",
    "adjustwidth",
    "multicols",
    "columns",
    "column",
    "frame",
    "block",
    "alertblock",
    "exampleblock",
    "small",
    "footnotesize",
    "scriptsize",
    "normalsize",
    "large",
    "em",
    "sloppypar",
    "widetext",
    "landscape",
    "spacing",
    "singlespace",
    "onehalfspace",
    "doublespace",
    "framed",
    "shaded",
    "mdframed",
    "tcolorbox",
    "varwidth",
    "linenumbers",
    "refsection",
    "subequations",
    "restatable",
    "subappendices",
    "theorem",
    "theo",
    "thm",
    "lemma",
    "lem",
    "lemm",
    "proposition",
    "prop",
    "corollary",
    "coro",
    "cor",
    "definition",
    "defn",
    "defi",
    "remark",
    "rem",
    "rmk",
    "remk",
    "remarks",
    "example",
    "exam",
    "conjecture",
    "conj",
    "claim",
    "fact",
    "assumption",
    "assump",
    "notation",
    "observation",
    "obs",
    "problem",
    "prob",
    "question",
    "exercise",
    "solution",
    "condition",
    "axiom",
    "hypothesis",
    "property",
    "construction",
    "case",
    "conclusion",
    "note",
    "proof",
    "IEEEproof",
    "proofof",
    "proofsketch",
    "pf",
    "sproof",
    "claimproof",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandKind {
    Structure,
    Block,
    Config,
    Inline,
}

/// `has_argument`: a `{` or `[` follows directly. Unknown commands without
/// arguments are mostly names such as `\sysname`.
pub fn command_kind(name: &str, has_argument: bool) -> CommandKind {
    if STRUCTURE.contains(&name) {
        CommandKind::Structure
    } else if CONFIG.contains(&name) {
        CommandKind::Config
    } else if BLOCK.contains(&name)
        || has_argument && !INLINE.contains(&name) && !name.to_ascii_lowercase().contains("cite")
    {
        CommandKind::Block
    } else {
        CommandKind::Inline
    }
}

/// Whether TeX reads the arguments of this command as usual.
pub fn is_known(command: &str) -> bool {
    [STRUCTURE, BLOCK, CONFIG, INLINE, COMMON]
        .iter()
        .any(|names| names.contains(&command))
        || command.to_ascii_lowercase().contains("cite")
        // Marks of coauthors, such as `\anneadd{text}`.
        || ["add", "del", "edit", "todo", "note"]
            .iter()
            .any(|suffix| command.ends_with(suffix))
}

pub fn is_primitive_def(name: &str) -> bool {
    PRIMITIVE_DEF.contains(&name)
}

pub fn keeps_lines(environment: &str) -> bool {
    KEEP_LINES.contains(&environment.trim_end_matches('*'))
}

/// Environments with columns between `&` and rows that end in `\\`.
pub fn has_columns(environment: &str) -> bool {
    let name = environment.trim_end_matches('*');
    name.contains("tab") && name != "tabbing" && keeps_lines(name)
        || name.contains("align")
        || name.ends_with("matrix")
        || name.ends_with("cases")
        || matches!(
            name,
            "array" | "split" | "eqnarray" | "tblr" | "longtblr" | "talltblr"
        )
}

pub fn is_math(environment: &str) -> bool {
    let name = environment.trim_end_matches('*');
    name.contains("align")
        || name.contains("matrix")
        || name.contains("cases")
        || name.contains("gather")
        || name.contains("multl")
        || matches!(
            name,
            "equation" | "eqnarray" | "displaymath" | "math" | "array" | "split"
        )
}

/// Search tools find titles only on one line.
pub fn is_heading(command: &str) -> bool {
    matches!(
        command,
        "part"
            | "chapter"
            | "section"
            | "subsection"
            | "subsubsection"
            | "paragraph"
            | "subparagraph"
    )
}

/// Whether nothing reads the text in this environment verbatim. Other papers'
/// own environments may, and their definition may be in another file.
pub fn is_standard(environment: &str) -> bool {
    let name = environment.trim_end_matches('*');
    KEEP_LINES.contains(&name) || PROSE.contains(&name)
}

/// Commands whose first argument TeX reads verbatim, in braces or
/// between two equal characters.
pub fn is_inline_verbatim(command: &str) -> bool {
    // `\newmintinline{r}` defines `\rinline`.
    command.ends_with("inline") && command != "inline"
        || matches!(
            command,
            "verb"
                | "Verb"
                | "tcboxverb"
                | "piton"
                | "mint"
                | "url"
                | "path"
                | "nolinkurl"
                | "href"
        )
}
