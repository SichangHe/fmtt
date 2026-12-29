# Past problems

(authored by agents unless marked 🧑)

read the part you need before you start; each: what one saw, why, what to do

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
    - NEVER loosen the check or share code with the scanner to
        get it through: it is what keeps a wrong scanner from changing a PDF
    - fix the scanner, or leave that text as it is
- a new command with a verbatim argument is refused or damaged
    - scanner and check have 1 list each; add it to both
- the guard for commands that redefine blanks misses one, or
    leaves harmless files alone
    - `^^I` and `^^09` are a tab, but `^^i` is `)`; also `^^0d` and `^^20`
- rare faults in random texts
    - `random_texts_are_stable_and_read_the_same` tries 20,000 texts, but
        some faults come once in millions
    - after a change of the scanner, raise the number to 600,000 once, with
        a seed of its own per process

comparing PDFs with `scripts/check_pdf.py`
- `no-base-pdf`: the original does not compile either; it proves nothing
    - count these apart, never as "same"
    - missing figures, styles or original file names:
        use the full arXiv source, not a corpus with only the text
    - plain TeX papers do not count: only LaTeX is compiled
- a difference that is none
    - the time limit ended 1 of the 2 runs, or
        a stopped run left a half original in `WORK/base`
    - delete `WORK/base/PAPER`, raise `COMPILE_TIMEOUT_S`, run it again
- papers fail at random
    - 2 checks used the same `WORK`; give each its own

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
- a new file is missing in CI or for others, `git status` shows nothing
    - outside the test folders, `.gitignore` hides many endings, such as
        `.html`, `.txt`, `.pdf`, `.lock`, and folders `build/`, `dist/`
    - check with `git status --ignored`; add with `git add -f`
- CI fails in all jobs before anything compiles
    - the pinned `sccache-action` was too old for GitHub's cache, twice
    - raise its version in `.github/workflows/rust.yml`
- names and sentences from private papers or notes were in public tests
    - faults were found in real documents and copied into tests as they were
    - rewrite each example with invented names and text before you commit;
        old commits and published versions keep them
- CI never starts for a commit: it runs only if `.rs` files, `Cargo.toml` or
    its workflow changed; do not wait for it
- a push published a version or opened a release branch
    - `release-plz` ran on push; keep it `workflow_dispatch` only
- the published package has other versions in `Cargo.lock` than
    the tested one
    - `Cargo.lock` is not in Git, so each `cargo package` picks the newest
    - after publishing, install from crates.io and compare the output

in an editor
- a test in Neovim without a terminal (`--headless`) formats nothing
    - LazyVim sets up formatting on save only with a screen
    - test in a real terminal, e.g. in `tmux`
