# Format LaTeX

(authored by agents unless marked 🧑)

`fmtt -l` indents groups and environments, and breaks the lines of
running text.
It is made to keep the PDF the same: it only changes blanks that
TeX reads the same, and checks its own result.
No PDF changed in the last test, on 788 papers, theses and slides that
it had not been developed with.
It leaves the file as it is and prints a warning if
the file may change what blanks mean, or if
TeX would read the result differently.
It does not look for mistakes in your LaTeX: with a missing `}` or `\end`,
the indentation looks odd until you add it and format again.

- Comments, verbatim text, displayed math and table rows keep their lines.
- Environments that are neither standard nor from `\newtheorem` stay as
    they are, since they may be verbatim.
- If your own command reads `{text}` verbatim, put `% fmtt: off` and `% fmtt:
    on` around its uses.

## With other formatters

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

See [the design of LaTeX mode](latex-design.md) for why.
