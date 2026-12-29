# Past problems

(authored by agents unless marked 🧑)

read the part you need before you start; each: what one saw, why, what to do.
Only what no test, check or setting prevents is here: when you add one,
see it fail on the old fault, then shorten the note

changing LaTeX mode, see also [its design](latex-design.md)
- all unit tests pass, but PDFs of real papers change
    - a package reads lines or blanks in a way nobody thought of
    - after each change of the reader, compare PDFs of many papers:
        `scripts/check_pdf.py`
- 0 changed PDFs, then 1 in 125 on papers never used before
    - the reader had been fixed until the known papers passed
    - for an honest rate: freeze the version, take new papers, count, and
        only then fix
- a correct change is refused by the check (`src/latex/check.rs`)
    - NEVER loosen the check to get it through: it is what keeps a
        wrong scanner from changing a PDF
        (a test only keeps the 2 from sharing code)
    - fix the scanner, or leave that text as it is
- a new command with a verbatim argument is refused or damaged
    - add it to `VERBATIM` in `names.rs` and to the list in `check.rs`
- CI job `random_texts` fails on a change that has nothing to do with it
    - each run tries 600,000 new texts, so it can find an old fault.
        The log shows the text: fix the scanner, do not just run it again

comparing PDFs with `scripts/check_pdf.py`
- `no-base-pdf`: the original does not compile either; it proves nothing
    - missing figures, styles or original file names:
        use the full arXiv source, not a corpus with only the text
    - plain TeX papers do not count: only LaTeX is compiled
- `timeout`: proves nothing either; raise `COMPILE_TIMEOUT_S`, run it again

comparing with other formatters
- `latexindent` seems to ignore its settings: it reads them only with `-l`
- turning off formulas in `latexindent` (`inlineMath: lookForThis: 0`)
    - fixes some lines, but changes more others; dropped
- `tex-fmt` shifts all lines after some place
    - it counts an unclosed bracket until the end of the file, and
        warns `Indent does not return to zero`
    - end that line with `% tex-fmt: skip`; fmtt cannot help
- numbers that look too good
    - settings chosen on some papers were measured on the same ones
    - measure on others, or say so

building and releasing, steps: "Release" in [the design](latex-design.md)
- a new file outside `src`, `docs`, `scripts`, `python` and `.github` is
    missing for others: `.gitignore` hides many endings; `git add -f`
- names and sentences from private papers or notes were in public tests
    - faults were found in real documents and copied into tests as they were
    - rewrite each example with invented names and text before you commit;
        old commits and published versions keep them
- `cargo install fmtt` takes newer dependencies than the tested
    `Cargo.lock`: after publishing, install from crates.io and
    compare the output

in an editor
- a test in Neovim without a terminal (`--headless`) formats nothing
    - LazyVim sets up formatting on save only with a screen
    - test in a real terminal, e.g. in `tmux`
