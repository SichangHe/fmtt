# ForMaT Text

A diff-friendly text formatter that breaks lines on sensible punctuations and
words to fit a line width.

This is more useful to use with Git than `fmt` because
the formatting is more consistent, resulting in smaller diffs.

- Respect line width limit.
- Prioritize splitting on
    1. sentence ends like `.`, then
    1. sub-sentence ends like `,`, sub-sentence starts like `(`, and
        sentence-connection words like `and`.
- Limited support for abbreviations using heuristics.
- Formatting twice changes nothing.
- LaTeX mode that keeps the PDF the same.

## Installation

With Rust 1.85 or newer:

```sh
cargo install fmtt
```

## Usage

```sh
$ fmtt --help
ForMaT Text diff-friendly,
breaking lines on sensible punctuations and words to fit a line width.

Like fmt, FMTT is a text formatter;
it formats its input to have lines shorter than the line width limit
(if possible).
It reads an input file or StdIn and prints the formatted text to StdOut.
Like LaTeX,
FMTT does not distinguish different whitespaces or their amount except for
double line breaks; it only preserves leading spaces and tabs.

FMTT takes very little CPU, memory, and disk I/O:
it is one process with one thread and holds its input in memory.
Most files take a few milliseconds;
with `--latex-friendly`, a very large one takes up to 3 s and
60 MB of memory per MB of text.

This help message is formatted using FMTT itself as an example.


Usage: fmtt [OPTIONS]

Options:
  -w, --line-width <LINE_WIDTH>
          Maximum line width limit.

          [default: 80]

  -f, --filename <FILENAME>
          Name of input file; if omitted, read from StdIn.

  -c, --change-in-place
          If input file is provided, write output to it.

  -p, --hanging-config <HANGING_CONFIG>
          Treatment for hanging paragraphs. Default: disallow.

          Possible values:
          - disallow: Disallow hanging. Any indentation change starts a new paragraph
          - flatten:  Ignore indentation changes; remove extra indentation in hanging lines
          - hang:     Allow the second line to start hanging (having more indentation); keep the hanging lines as is. Never implemented: it has always acted like `Disallow`

  -m, --markdown-friendly
          Keep `# `/…/`###### `-started lines and `---`/`===`-only lines unwrapped;
          treat `- `/`* `/`+ `/`>`/regex`\d+[.)] `-started lines as paragraph starts.
          Never start a wrapped line with any of these.
          Setting this flag also causes `--hanging-config` to default to `hang`.

  -l, --latex-friendly
          Format LaTeX: indent groups and environments and refill running text.
          Only change blanks that TeX reads the same, so the PDF stays the same.
          Leave lines between `% fmtt: off` and `% fmtt: on` alone.

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

## Examples

Plain text:

```sh
$ echo "
The department heads will convene at 3 P.M. to engage in a comprehensive discussion regarding the second-quarter budget, and it is imperative that you bring your identification card for seamless access; subsequently, the Information Technology team is scheduled to conduct a software demonstration at 4 P.M., with the esteemed presence of Mr. Chief Executive Officer's beautiful personal assistant.

In preparation for the impending meeting, a thorough review of the key performance indicators and return on investment is requested before the designated time of the meeting (which is set for 5 P.M.), and your prompt RSVP by 12 P.M. is kindly anticipated to ensure optimal (or at least as optimal as possible) coordination for the arrival of the very important persons at 2 P.M.! Furthermore, it is completely acceptable if you find yourself out of the office during this period.
    Simultaneously, the Quality Assurance team is seeking your valuable input in relation to the user interface and user experience; your collaboration is essential before the end of the day. A brief touch-base is suggested before the close of business hours to synchronize efforts and align objectives for maximum efficiency?

Meanwhile, the Research and Development team is deeply immersed in the execution of a project shrouded in secrecy, with the exact estimated time of arrival for the project launch yet to be determined! Additionally, the Human Resources department requires your date of birth for the forthcoming birthday celebration, an event exclusively reserved for individuals of paramount importance, and your immediate response for attendance is highly encouraged. Enjoy the festivities!
" | fmtt

The department heads will convene at 3 P.M. to engage in
a comprehensive discussion regarding the second-quarter budget, and
it is imperative that you bring your identification card for seamless access;
subsequently, the Information Technology team is scheduled to
conduct a software demonstration at 4 P.M., with the esteemed presence of
Mr. Chief Executive Officer's beautiful personal assistant.

In preparation for the impending meeting, a thorough review of
the key performance indicators and return on
investment is requested before the designated time of the meeting
(which is set for 5 P.M.), and your prompt RSVP by
12 P.M. is kindly anticipated to ensure optimal (or at least as optimal as
possible) coordination for the arrival of the very important persons at 2 P.M.!
Furthermore, it is completely acceptable if you find yourself out of
the office during this period.
    Simultaneously,
    the Quality Assurance team is seeking your valuable input in relation to
    the user interface and user experience;
    your collaboration is essential before the end of the day.
    A brief touch-base is suggested before the close of business hours to
    synchronize efforts and align objectives for maximum efficiency?

Meanwhile, the Research and Development team is deeply immersed in
the execution of a project shrouded in secrecy, with
the exact estimated time of arrival for the project launch yet to
be determined!
Additionally, the Human Resources department requires your date of birth for
the forthcoming birthday celebration, an event exclusively reserved for
individuals of paramount importance, and your immediate response for
attendance is highly encouraged. Enjoy the festivities!

```

Markdown-friendly mode:

```sh
$ echo "
# Header 1
body
---
more body
## Header 2
content
- Lists are respected.
- These two are not merged into one line.

1. Ordered lists are also preserved.
2. This line is separate from the previous one.
===
###### Header 6
####### This is just ordinary text,
    not a header.
" | fmtt -m

# Header 1
body
---
more body
## Header 2
content
- Lists are respected.
- These two are not merged into one line.

1. Ordered lists are also preserved.
2. This line is separate from the previous one.
===
###### Header 6
####### This is just ordinary text,
    not a header.

```

For a full Markdown formatter, see [FMTM](https://github.com/SichangHe/fmtm).
FMTM is used to format this document.

LaTeX mode:

```sh
$ cat example.tex
\begin{figure}
\centering
\includegraphics[width=0.9\linewidth]{figs/fig-name.pdf}
\caption{Lorem ipsum dolor sit amet, qui minim labore adipisicing minim sint cillum sint consectetur cupidatat. \textbf{Lorem ipsum dolor sit amet.}} % Too long?
\label{fig:lorem}
\end{figure}
\begin{itemize}
\item Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor.
\end{itemize}

$ fmtt -l -f example.tex
\begin{figure}
    \centering
    \includegraphics[width=0.9\linewidth]{figs/fig-name.pdf}
    \caption{Lorem ipsum dolor sit amet,
        qui minim labore adipisicing minim sint cillum sint consectetur
        cupidatat. \textbf{Lorem ipsum dolor sit amet.}} % Too long?
    \label{fig:lorem}
\end{figure}
\begin{itemize}
    \item Lorem ipsum dolor sit amet, consectetur adipiscing elit,
    sed do eiusmod tempor.
\end{itemize}
```

LaTeX mode only changes blanks that TeX reads the same, checks its own result,
and leaves the file as it is, with a warning, if in doubt.
Comments, verbatim text, displayed math, and table rows keep their lines.
Environments that are neither standard nor from `\newtheorem` stay as they are,
since they may be verbatim.
If your own command reads `{text}` verbatim, put `% fmtt: off` and `% fmtt: on`
around its uses.

Coauthors who use other formatters change few of these lines if
they have the settings below in the folder where they run the formatter.
`tex-fmt` finds its file by itself and
only indents some continued lines differently:

```toml
# tex-fmt.toml
tabsize = 4
wrap = false
```

`latexindent` ignores its file unless called with `-l`, as in
`latexindent -l example.tex`.
These settings also stop it from lining up table columns, since it does so
differently from `fmtt`:

```yaml
# latexindent.yaml
defaultIndent: "    "
indentAfterItems:
    itemize: 0
    enumerate: 0
    description: 0
    list: 0
noAdditionalIndentGlobal:
    namedGroupingBracesBrackets: 1
    ifElseFi: 1
verbatimEnvironments:
    comment: 1
lookForAlignDelims:
    tabular: 0
    tabularx: 0
    longtable: 0
    tabu: 0
    array: 0
    matrix: 0
    bmatrix: 0
    Bmatrix: 0
    pmatrix: 0
    vmatrix: 0
    Vmatrix: 0
    listabla: 0
    tblr: 0
    longtblr: 0
    talltblr: 0
    align: 0
    align*: 0
    alignat: 0
    alignat*: 0
    aligned: 0
    alignedat: 0
    flalign: 0
    flalign*: 0
    split: 0
    cases: 0
    cases*: 0
    dcases: 0
    dcases*: 0
    rcases: 0
    rcases*: 0
```

See [the design of LaTeX mode](docs/latex.md) for why.
