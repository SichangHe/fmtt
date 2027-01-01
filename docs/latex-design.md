# Design of LaTeX mode

(authored by agents unless marked 🧑)

Before you change, test or release it, read [past problems](past-problems.md).

- Goal
    - Work well together with popular LaTeX formatters, such as Overleaf's,
        and take over their good settings
    - Never change the PDF
    - Formatting twice changes nothing
    - Lines break as in plain mode: fill, then break at a sentence end, else
        at other punctuation, a bracket or a joining word, else at any word
- Only blanks change, and only where TeX reads them the same
    - TeX reads any run of blanks with at most one line end as one space
    - Space ↔ one line end; indentation; repeated empty lines;
        blanks at line ends; more spaces before `&` and `\\`
    - Never add a blank where there was none, nor remove the last one
    - Example of what goes wrong otherwise: `a\cite{b}` →
        `a` + line end + `\cite{b}` adds a space; joining the line after
        `% note` hides it
- Steps
    - Scan: cut the text into chunks without blanks, and
        say per gap what may happen to it
        - What a gap allows never depends on
            how the source spelled a gap that may change.
            That is why formatting twice changes nothing
        - Lines stay in comments, verbatim text, displayed math, tables,
            options, definitions, and next to Chinese or Japanese
    - Fill: indent, break lines, line up columns
    - Check: read the source and the result with separate code, and compare
        - Shares no code with the scanner.
            Its list of commands with a verbatim argument must be kept in
            step by hand
        - Cannot see verbatim text that it does not know, such as `|text|`
        - Reads a tab as a blank, so it cannot notice damage to
            data separated by tabs
        - Not the same → return the source and say so
- When unsure whether TeX reads text verbatim, copy it
    - Only environments with standard names or from `\newtheorem`
        are formatted.
        Others may be defined as verbatim in another file, which
        we cannot see since the editor sends one file
    - Same for `|text|` outside formulas, after any command or none
    - Commands that end in `inline`, such as the `\rinline` that `minted`
        defines, are taken as verbatim
    - Inline data tables of `pgfplots` keep their lines: each is a row
    - Same for the argument of a command that is neither well known nor
        defined in the same file, unless it is running text: 8 words or more,
        most with only letters. Commands and formulas do not count
        - Editing marks, such as `\reviewadd{text}`, count as well known
        - Costs little: under 1% of the lines of new papers and slides
    - Not covered: running text in such an argument that
        must keep its blanks, or a standard name redefined to read verbatim.
        Use `% fmtt: off`
- Known and accepted: the PDF stays the same, but the source looks odd
    - Formulas between an author's own shortcuts, such as `\ie` …
        `\fe`, are refilled like running text
    - Options over several lines that contain a half-open interval, such as
        `[0,1)`, are joined into one line
- Broken files, such as one with a missing `}` or `\end`, are formatted too,
    without a warning
    - They are common while writing, and only blanks change.
        Repaired and formatted again, two such files came out as if
        they had never been broken
- Packages that look for lines
    - `covington`: the lines after `\gll` stay
    - `comment`, `endfloat`: environments they look for are copied
    - `apxproof`: `[title]` stays on the line of `\begin{proof}`
- Leave the whole file alone if it has commands that
    may change what blanks mean, such as `\obeylines`
- Old encodings with one byte per character: bytes outside ASCII are kept
    - More than 3 of them in a row and no `inputenc` option that
        names such an encoding → leave the file alone.
        It may be Chinese or Japanese, where `\` and `{` can be halves of
        characters
- Fragile slides are formatted only if their `\end{frame}` stays alone on
    a line without indentation, because beamer looks for exactly that line
- Bibliography files:
    use [bibtex-tidy](https://github.com/FlamingTempura/bibtex-tidy)
- Compatible, defined so that it can be tested
    - 4 spaces per level: Overleaf's editor indents by 4, and the lists,
        figures, and tables it inserts come out unchanged (unit test)
    - With [these settings](latex.md), tex-fmt changes 6.2% and
        latexindent 1.3% of our lines in the median of 40 papers,
        nearly always the indentation.
        Slightly optimistic: some fixes came from these papers
    - Tried and dropped
        - List text one level below `\item`: tex-fmt 4.5%, but
            latexindent 2.5% without another setting, and every list changes
        - Tabs inside lines to 4 spaces: no change in the median, and
            columns lined up by hand with tabs become ragged
    - Reads the off/on comments of tex-fmt, badness, and Prettier
- Tradeoffs
    - Own reader instead of an existing formatter
        - latexindent and tex-fmt do not refill at punctuation
        - badness refills, but changes PDFs by design
        - Cost: about 2,400 lines, and packages with
            odd reading rules need to be known here, such as `linguex`
    - An author's own environments for running text stay as they are.
        Better than a changed PDF
    - Displayed math is only indented. Refilling it helps diffs little
- Check on real papers: `scripts/check_pdf.py CORPUS WORK NAME -- fmtt -l`
    compiles every paper before and after and compares the PDFs
    - Run it after every change of the reader.
        The unit tests did not see a mistake that changed 10 of 150 PDFs
- Release: by hand only
    - Set the version in `Cargo.toml` and the heading in `CHANGELOG.md`
    - `cargo package`, then install and test from that package
        - Files in a package have a fixed old date, so Cargo may keep an
            earlier build of the same version: `touch` them all first
    - Push, wait for CI, then `gh workflow run release-plz.yml --ref main`.
        It publishes on crates.io, which cannot be undone
    - `gh workflow run release-binaries.yml --ref vX.Y.Z` adds the ready-made
        programs, which the README links to
    - Install from crates.io and compare with the tested package
