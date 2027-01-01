# Changelog
All notable changes to this project will be documented in this file.

The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and
this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
- LaTeX: a fragile frame in an open bracket, with a space after its
    `\end{frame}`, was indented only by the second run

## [0.10.0](https://github.com/SichangHe/fmtt/compare/v0.9.4...v0.10.0) - 2027-01-01

### Changed
- `fmtt -c` no longer overwrites `.tex` files without `-l`, or Markdown files.
    It exits with an error and leaves the file as it is, because
    formatting in the wrong mode can damage it. 0.9.4 only warned.
    To get the old behavior back, add `--force`.

### Fixed
- LaTeX: `\catcode"20`, `\catcode'40`, `\catcode032` and ``\catcode`\^^e``
    leave the file alone too: they may change how TeX reads blanks
- LaTeX: a link around the `\end` of an unknown environment no longer keeps
    the whole file from being formatted

## [0.9.4](https://github.com/SichangHe/fmtt/compare/v0.9.3...v0.9.4) - 2026-12-29

### Other
- clearer documents; new example sentences in the tests

## [0.9.3](https://github.com/SichangHe/fmtt/compare/v0.9.2...v0.9.3) - 2026-12-29

### Added
- a warning for `.tex` files without `-l`, and for Markdown files
- `fmtt FILE` works like `fmtt -f FILE`
- ready-made programs for Linux, macOS, and Windows on the release page

### Other
- README and `--help` say what `-l` and `-m` are for

## [0.9.2](https://github.com/SichangHe/fmtt/compare/v0.9.1...v0.9.2) - 2026-12-28

### Other
- the license is UPL 1.0 instead of MIT
- shorter README; details are in `docs/`

## [0.9.1](https://github.com/SichangHe/fmtt/compare/v0.9.0...v0.9.1) - 2026-12-28

### Added
- `--help` says how much CPU, memory, and disk I/O the program takes

### Fixed
- `-l`: a `[` that does not close, as in `\in[0,1)`,
    no longer indents the lines after it
- `-l`: format `deluxetable`, `ruledtabular`, and `references`
- `-l`: leave more files alone that change the meaning of tabs or line ends

## [0.9.0](https://github.com/SichangHe/fmtt/compare/v0.8.0...v0.9.0) - 2026-12-26

### Changed
- [**breaking**] `-l` formats LaTeX with its own reader, `format_latex`:
    it indents, keeps comments, and does not change the PDF.
    `ParagraphStarts::preset` lost its LaTeX option.
- [**breaking**] keep the words, paragraphs and meaning of text on odd input,
    and give the same result when run twice
- `-c` replaces the file atomically
- Python: accept plain `hanging_config` names; pyo3 for Python 3.14

### Other
- releases are started by hand only

## [0.8.0](https://github.com/SichangHe/fmtt/compare/v0.7.0...v0.8.0) - 2024-09-03

### Added
- [**breaking**] prefer long lines regardless of type of break

## [0.7.0](https://github.com/SichangHe/fmtt/compare/v0.6.2...v0.7.0) - 2024-09-02

### Fixed
- only split on ASCII whitespace

### Other
- bump pyo3 to 0.22
- quotes as sub-sentence starts&ends
- mention fmtm

## [0.6.2](https://github.com/SichangHe/fmtt/compare/v0.6.1...v0.6.2) - 2024-05-30

### Added
- more break words

### Other
- updated CI

## [0.6.1](https://github.com/SichangHe/fmtt/compare/v0.6.0...v0.6.1) - 2024-05-27

### Other
- make `paragraph_inner_format` side-effect-based for pausing

## [0.6.0](https://github.com/SichangHe/fmtt/compare/v0.5.2...v0.6.0) - 2024-05-27

### Other
- help message align w/ new hanging impl;fix latex config
- markdown-friendly style preserves hanging
- formatting consider hanging;macro for snapshot test
- detect paragraph hanging&3 handling options

## [0.5.2](https://github.com/SichangHe/fmtt/compare/v0.5.1...v0.5.2) - 2024-05-27

### Other
- expose internal paragraph formatting function
- finish recursion refactor
- recursion refactor 2nd stage;one less loop
- format to recursion 1st stage

## [0.5.1](https://github.com/SichangHe/fmtt/compare/v0.5.0...v0.5.1) - 2024-05-25

### Fixed
- fix multiple new line bug

### Other
- prioritize sub-sentence ends over sub-sentence starts
- split before words too long
- shut up warning from tailcall
- free tail call
- ignore python build files
- basic python binding
