//! LaTeX: what stays, what moves, and seeded random texts.

use crate::latex::{format_latex, format_latex_bytes, Unformattable};

/// Format `text`, and check that formatting again changes nothing.
fn stable(text: &str, line_width: usize) -> String {
    let once = format_latex(text, line_width).unwrap_or_else(|why| panic!("{why}: {text:?}"));
    assert_eq!(
        format_latex(&once, line_width).as_ref(),
        Ok(&once),
        "Unstable for {text:?}."
    );
    once
}

#[track_caller]
fn assert_formats(text: &str, expected: &str) {
    assert_eq!(stable(text, 40), expected);
}

#[track_caller]
fn assert_stays(text: &str) {
    assert_formats(text, text);
}

#[test]
fn breaks_full_lines_at_the_best_punctuation() {
    assert_formats(
        "One.\nTwo ends here. Then a much longer one that\nneeds two lines (as you see).\n",
        "One. Two ends here.\nThen a much longer one that\nneeds two lines (as you see).\n",
    );
    // `e.g.` and `i.e.` end no sentence.
    assert_formats(
        "Many systems, e.g. these two or three, stay up.\n",
        "Many systems, e.g. these two or three,\nstay up.\n",
    );
}

#[test]
fn comments_stay_out_of_the_text() {
    assert_formats(
        "Some text % a note\n  and more%\ntext.\n   % alone\nEnd.\n",
        "Some text % a note\nand more%\ntext.\n% alone\nEnd.\n",
    );
    assert_stays("100\\% is \\url{http://a.b/c%20d} text.\n");
}

#[test]
fn verbatim_text_stays() {
    assert_stays("\\begin{verbatim}\n  a   b\n\n\n % c\n\\end{verbatim}\n");
    assert_stays("\\verb|a   %  b| or \\lstinline{x   y}.\n");
    assert_stays("\\lstnewenvironment{ml}{}{}\n\\begin{ml}\nlet  x\n  = 1\n\\end{ml}\n");
    assert_stays("% fmtt: off\na\n  b\n% fmtt: on\n");
    assert_stays("% tex-fmt: off\na\n  b\n% tex-fmt: on\n");
}

#[test]
fn indents_groups_and_environments_but_not_the_document() {
    assert_formats(
        "\\documentclass{article}\n\\newcommand{\\a}{\nb\nc}\n\\begin{document}\n\\begin{itemize}\n\\item One\nand two.\n\\item Three.\n\\end{itemize}\n\\end{document}\n",
        "\\documentclass{article}\n\\newcommand{\\a}{\n    b\n    c}\n\\begin{document}\n\\begin{itemize}\n    \\item One and two.\n    \\item Three.\n\\end{itemize}\n\\end{document}\n",
    );
}

#[test]
fn reads_environment_names_after_a_blank() {
    assert_stays("\\begin {itemize}\n    \\item a\n\\end {itemize}\nb\n");
}

#[test]
fn a_forgotten_brace_does_not_indent_the_rest() {
    assert_stays("Some ({\\em text.\n\n\\section{Next}\nMore.\n");
}

/// What Overleaf's editor inserts, from `environments.ts` in its source.
#[test]
fn overleaf_snippets_stay() {
    assert_stays("\\begin{itemize}\n    \\item One\n\\end{itemize}\n");
    assert_stays("\\begin{figure}\n    \\centering\n    \\includegraphics[width=0.5\\linewidth]{a.png}\n    \\caption{Caption}\n    \\label{fig:placeholder}\n\\end{figure}\n");
    assert_stays("\\begin{table}\n    \\centering\n    \\begin{tabular}{c|c}\n        1 & 2 \\\\\n        3 & 4\n    \\end{tabular}\n    \\caption{Caption}\n    \\label{tab:placeholder}\n\\end{table}\n");
}

#[test]
fn lines_up_columns_only_where_there_are_blanks() {
    assert_formats(
        "\\begin{tabular}{ll}\n\\hline\na & long & c \\\\\nlong & b & c\\\\\n& b & c\n\\end{tabular}\n",
        "\\begin{tabular}{ll}\n    \\hline\n    a    & long & c   \\\\\n    long & b    & c\\\\\n         & b    & c\n\\end{tabular}\n",
    );
    assert_formats(
        "\\begin{tabular}{ll}\na&b\\\\\nlong&b\\\\\n\\end{tabular}\n",
        "\\begin{tabular}{ll}\n    a&b\\\\\n    long&b\\\\\n\\end{tabular}\n",
    );
}

#[test]
fn indents_journal_tables_and_references() {
    for (gap, indented_gap) in [(" ", " "), ("\n", "\n        ")] {
        assert_formats(
            &format!("\\begin{{deluxetable*}}{{rl}}\n\\tablehead{{\\colhead{{A}} &{gap}\\colhead{{B}}}}\n\\startdata\n   1 & a \\\\\n  14 & b \\\\\n35$^e$ & c \\\\\n\\enddata\n\\tablenotetext{{e}}{{One line\nAnother line}}\n\\end{{deluxetable*}}\n"),
            &format!("\\begin{{deluxetable*}}{{rl}}\n    \\tablehead{{\\colhead{{A}} &{indented_gap}\\colhead{{B}}}}\n    \\startdata\n    1      & a \\\\\n    14     & b \\\\\n    35$^e$ & c \\\\\n    \\enddata\n    \\tablenotetext{{e}}{{One line\n        Another line}}\n\\end{{deluxetable*}}\n"),
        );
    }
    assert_formats(
        "\\begin{deluxetable}{ll}\na&b\\\\\nlong&b\\\\\n\\end{deluxetable}\n",
        "\\begin{deluxetable}{ll}\n    a&b\\\\\n    long&b\\\\\n\\end{deluxetable}\n",
    );
    let plain = "\\begin{tabular}{cc}\na & b \\\\\nlong & c \\\\\n\\end{tabular}\n";
    let indented = stable(plain, 40)
        .lines()
        .map(|line| format!("    {line}\n"))
        .collect::<String>();
    assert_formats(
        &format!("\\begin{{ruledtabular}}\n{plain}\\end{{ruledtabular}}\n"),
        &format!("\\begin{{ruledtabular}}\n{indented}\\end{{ruledtabular}}\n"),
    );
    assert_formats(
        "\\begin{references}\n\\bibitem{one} A. Author,\nA book.\n\\end{references}\n",
        "\\begin{references}\n    \\bibitem{one} A. Author, A book.\n\\end{references}\n",
    );
}

#[test]
fn an_interval_does_not_indent_the_next_paragraph() {
    assert_formats("In \\R[0,1) for\n\na\nb\n", "In \\R[0,1) for\n\na b\n");
}

#[test]
fn literal_brackets_do_not_indent_following_lines() {
    for formula in [
        "x \\in[0,1)",
        "x \\in\\R[0,1)",
        "x \\in ]0,\\infty[",
        "x = \\left[0,1\\right)",
    ] {
        assert_formats(
            &format!("$$\n{formula}\n$$\ntext after\n"),
            &format!("$$\n    {formula}\n$$\ntext after\n"),
        );
    }
    assert_formats(
        "\\begin{align}\nx &\\in[0,1) \\\\\ny &= 1\n\\end{align}\n",
        "\\begin{align}\n    x &\\in[0,1) \\\\\n    y &= 1\n\\end{align}\n",
    );
    assert_formats(
        "We use \\foo[0,1) here.\nText after.\n",
        "We use \\foo[0,1) here. Text after.\n",
    );
}

#[test]
fn closed_options_keep_their_indentation() {
    assert_stays("$$\n    \\sqrt[3]{x} \\\\[2pt]\n$$\n");
    assert_stays("$$\n    x \\\\*[2pt]\n$$\n");
    assert_stays("\\begin{itemize}\n    \\item[x] Text.\n\\end{itemize}\n");
    assert_stays("\\cmd[opt]{..}\n\\cmd[a={]}]{b}\n");
    assert_stays("\\cmd[\n    a={]}, % ]\n    b=\\],\n    c=[x]\n]{b}\n");
}

#[test]
fn line_break_option_ignores_verbatim_brackets() {
    assert_formats(
        "]0,\\infty[ \\\\[\n\\lstinline[a=b]{a  %}\n\\b.  ",
        "]0,\\infty[ \\\\[ \\lstinline[a=b]{a  %}\n\\b.\n",
    );
}

#[test]
fn keeps_old_encodings() {
    let latin1 = b"caf\xe9\nna\xefve \xa0 % \x85 \xa0\n";
    let expected = b"caf\xe9 na\xefve \xa0 % \x85 \xa0\n";
    assert_eq!(format_latex_bytes(latin1, 80).unwrap(), expected);
    assert!(format_latex_bytes(b"a\0\n\0b\0\n\0", 80).is_err());
    let comment = b"\xe9 % \x95\x5c\x8e\xa6\x82\xb7\x82\xe9\n";
    assert_eq!(format_latex_bytes(comment, 80).unwrap(), comment);
    // It may be GBK or Shift JIS.
    let unknown = b"\x95\x5c\x8e\xa6\x82\xb7\x82\xe9\na\n";
    assert_eq!(
        format_latex_bytes(unknown, 80),
        Err(Unformattable::UnknownEncoding)
    );
}

#[test]
fn wrapped_links_stay() {
    assert_formats(
        "\\url {http://x.org/a%20b} and\nthen\n",
        "\\url {http://x.org/a%20b} and then\n",
    );
    assert_stays("See \\href {\\base\n  10.1/x} {text}.\n");
}

/// Each line is a row.
#[test]
fn inline_data_tables_keep_lines() {
    assert_stays("\\pgfplotstableread{\n    x y\n    1 2\n}\\data\n");
    assert_stays("\\pgfplotstableread[col sep=comma]{\n    x,y\n    1,2\n}{\\data}\n");
    assert_stays("\\addplot+[red] table[x=a] {\n    a b\n    1 2\n};\n");
}

#[test]
fn nothing_joins_the_line_that_ends_the_input() {
    assert_stays("a\n\\endinput\nb\n");
}

/// The packages covington, comment, endfloat, tcolorbox, and apxproof read lines.
#[test]
fn text_that_packages_read_by_lines_stays() {
    assert_stays("\\gll Das ist gut\nThis is good\n\\glt Fine.\n");
    assert_stays("\\gll\nDas ist\nThis is\n\nMore.\n");
    assert_stays("\\gll\nDas ist\nThis is\nmore of the same.\n");
    assert_formats(
        "\\footnote{\\gll a b\nc d}\nMore   text\n",
        "\\footnote{\\gll a b\nc d} More text\n",
    );
    for (head, name) in [
        ("\\excludecomment{proof}\n", "proof"),
        ("\\usepackage[nolists]{endfloat,graphicx}\n", "figure"),
    ] {
        let text = format!("{head}\\begin{{center}}\n    \\begin{{{name}}}\na\n b\n\\end{{{name}}}\n\\end{{center}}\n");
        assert_stays(&text);
    }
    assert_eq!(
        stable("\\tcboxverb{aa bb  cc dd}\n", 5),
        "\\tcboxverb{aa bb  cc dd}\n"
    );
    assert!(stable("\\begin{proof} [Title]\nText\n\\end{proof}\n", 80).contains("{proof} [Title]"));
}

/// Another file may define them so that they read line ends.
#[test]
fn arguments_that_may_be_data_stay() {
    assert_stays("Text \\rows{1 2\n  3  4} more.\n");
    assert_stays("\\py{x = \"%\"  }   tail\n");
    assert_formats(
        "In \\new{a b c d e\nf g h i} here.\n",
        "In \\new{a b c d e f g h i} here.\n",
    );
    assert_stays("In \\mycode{git  status} here.\n");
    assert_formats(
        "\\foo{x=1; % {\n}\nSome   text\n\n\\textbf{a}}\n",
        "\\foo{x=1; % {\n}\nSome text\n\n\\textbf{a}}\n",
    );
    assert_formats(
        "In \\reviewadd{a\nb} here.\n",
        "In \\reviewadd{a b} here.\n",
    );
    let known = "\\newcommand{\\rows}[1]{#1}\n";
    assert_formats(
        &format!("{known}Text \\rows{{1 2\n3 4}} more.\n"),
        &format!("{known}Text \\rows{{1 2 3 4}} more.\n"),
    );
}

#[test]
fn deep_nesting_does_not_blow_up() {
    let text = "{ a\n\n".repeat(20_000);
    assert!(format_latex(&text, 80).unwrap().len() < 5_000_000);
}

#[test]
fn many_unclosed_brackets_do_not_indent_the_text() {
    let text = "\\foo[\n".repeat(20_000);
    assert_stays(&text);
}

#[test]
fn a_brace_on_a_line_of_its_own_stays_there() {
    assert_stays("\\hidden{\n    Some text.\n}\n");
}

#[test]
fn commands_on_their_own_line_stay_there() {
    assert_stays("\\icmltitle{A Title}\n\\icmlauthor{A. Uthor}\nSome text.\n");
    // But not if they are words of a sentence.
    assert_formats(
        "We saw\n\\num{3} of them and\n\\num{4} more.\n",
        "We saw \\num{3} of them and \\num{4} more.\n",
    );
}

/// `\ex.` reads up to an empty line, so TeX reads a second one.
#[test]
fn linguistic_examples_keep_two_empty_lines() {
    assert_formats(
        "\\ex. \\a. One\n\\b. Two\n\n\n\nText.\n\n\nMore.\n",
        "\\ex. \\a. One\n\\b. Two\n\n\nText.\n\nMore.\n",
    );
}

/// They may be defined as verbatim in another file.
#[test]
fn unknown_environments_and_bars_stay() {
    assert_stays("\\begin{prompt}\nStep 1\n  Step  2\n\\end{prompt}\n");
    assert_stays("\\begin{Sinput}\n> a % b\n   c\n\\end{Sinput}\n");
    for code in [
        "\\co|aaaa bbbb  cccc|",
        "\\verb |aaaa bbbb  cccc|",
        "see |aaaa bbbb  cccc|",
    ] {
        assert!(stable(&format!("{code}\n"), 5).contains("aaaa bbbb  cccc"));
    }
    for before in [
        "\\hypersetup{a=b}\n",
        "\\newcommand{\\b}{\\begin{prompt}}\n",
        "\\def\\x{\n",
    ] {
        for name in ["prompt", "lstlisting"] {
            let code = format!("\\begin{{{name}}}\na\n  b  c\n\\end{{{name}}}\n");
            let text = format!("{before}\\begin{{document}}\n{code}\\end{{document}}\n");
            assert!(stable(&text, 80).contains("}\na\n  b  c\n\\end"), "{text}");
        }
    }
    let code = "\\co|a $b { c% d|";
    assert!(stable(&format!("{}\n", code.replace('{', "")), 5).contains("|a $b  c% d|"));
    let text = "\\NewDocumentCommand{\\co}{v}{}\n\\co{aaaa bbbb  cccc}\n";
    assert_eq!(stable(text, 5), text);
    for text in [
        "\\rinline/aaaa bbbb  cccc/\n",
        "\\newmintinline[co]{r}{}\n\\co/aaaa bbbb  cccc/\n",
        "\\newmint{r}{}\n\\r!aaaa bbbb  cccc!\n",
    ] {
        assert_eq!(stable(text, 5), text);
    }
    // `\newtheorem` makes environments for running text.
    assert_formats(
        "\\newtheorem{mine}{Mine}\n\\begin{mine}\na\nb\n\\end{mine}\n",
        "\\newtheorem{mine}{Mine}\n\\begin{mine}\n    a b\n\\end{mine}\n",
    );
}

#[test]
fn formats_slides() {
    assert_formats(
        "\\begin{frame}<1>[fragile]\n\\begin{itemize}\n\\item<2-> a\nb\n\\end{itemize}\n\\begin{verbatim}\na  b\n\\end{verbatim}\n\\end{frame}\n",
        "\\begin{frame}<1>[fragile]\n    \\begin{itemize}\n        \\item<2-> a b\n    \\end{itemize}\n    \\begin{verbatim}\na  b\n\\end{verbatim}\n\\end{frame}\n",
    );
    assert_stays("\\begin{block}<2>{Name}\n    Text\n\\end{block}\n");
}

#[test]
fn a_fragile_frame_ends_on_a_line_of_its_own() {
    assert_stays("\\begin{frame}[fragile]\nx \\end{frame} y\n  z\n\\end{frame}\n");
    // TeX drops the space after the end, so the bracket closes.
    stable("\\t[ \\begin{frame}fragile\n\\end{frame} \n]\n", 40);
    stable("\\t[ \\begin{frame}fragile\n\\end{frame}\t\n]\n", 40);
}

#[test]
fn leaves_texts_that_change_what_blanks_mean() {
    assert_eq!(
        format_latex("{\\obeylines a\nb}\n", 80),
        Err(Unformattable::ChangesBlanks("\\obeylines".into()))
    );
    assert!(format_latex("\\begin{obeylines}\na\nb\n\\end{obeylines}\n", 80).is_err());
    assert!(format_latex("a\rb\n", 80).is_err());
    let bibliography =
        "\\providecommand \\@sanitize@url [0]{\\catcode `\\\\12\\catcode\n  `\\%12\\relax}%\n";
    assert!(format_latex(bibliography, 80).is_ok());
    assert!(format_latex("% \\obeylines\na\nb\n", 80).is_ok());
}

#[test]
fn recognizes_tab_and_hexadecimal_blank_codes() {
    for command in [
        r"\@makeother\^^I",
        "\\@makeother\\\t",
        r"\catcode`\^^09",
        r"\catcode`\^^0d",
        r"\catcode`\^^20",
    ] {
        assert_eq!(
            format_latex(&format!("{command}=12\na\tb\n"), 80),
            Err(Unformattable::ChangesBlanks(command.into()))
        );
    }
    for command in [r"\catcode`\^^i", r"\@makeother\_", r"\@makeother\#"] {
        assert!(format_latex(command, 80).is_ok(), "{command}");
    }
}

/// Found by random texts in CI.
#[test]
fn a_link_around_the_end_of_an_unknown_environment_stays() {
    let text = "\\begin{prompt}\\url{\\end{prompt} .}\n";
    assert_eq!(stable(text, 1), text);
}

/// Every character code, in every way to write one.
#[test]
fn recognizes_all_codes_of_blanks_and_nothing_else() {
    for code in 0..=255_u8 {
        let mut numbers = vec![
            format!("`\\^^{code:02x}"),
            format!("`^^{code:02x}"),
            format!("{code}"),
            format!("\"{code:X}"),
            format!("'{code:o}"),
        ];
        let is_line_end = matches!(code, b'\n' | b'\r');
        if code.is_ascii() && !is_line_end {
            numbers.push(format!("`\\{}", char::from(code)));
        }
        let shifted = code ^ 64;
        if code.is_ascii() && (shifted.is_ascii_graphic() || shifted == b' ') {
            numbers.push(format!("`\\^^{}", char::from(shifted)));
        }
        for number in numbers {
            assert_eq!(
                format_latex(&format!("\\catcode{number}=12\n"), 80).is_err(),
                matches!(code, b'\t' | b'\r' | b' ' | b'%'),
                "{number:?}"
            );
        }
    }
}

#[test]
fn keeps_windows_line_ends() {
    assert_formats("a\r\nb\r\n\r\n\r\nc\r\n", "a b\r\n\r\nc\r\n");
}

/// `format_latex` refuses a result that TeX would read differently, so this
/// also checks that no combination of these leads to one.
/// CI tries more, with a new `FMTT_RANDOM_SEED` each time.
#[test]
fn random_texts_are_stable_and_read_the_same() {
    const PARTS: &[&str] = &[
        "word",
        "word",
        "a",
        "and",
        "end.",
        "e.g.,",
        "so)",
        "(as",
        "字。",
        "\\emph{one two}",
        "\\cite{a, b}",
        "\\name",
        "\\todo{x}",
        "\\own{x y}",
        "\\label{l}",
        "$a + b$",
        "$",
        "$$",
        "\\[",
        "\\]",
        "\\(",
        "\\)",
        "{",
        "}",
        "[",
        "]",
        "\\in[0,1)",
        "]0,\\infty[",
        "\\left[",
        "\\sqrt[3]{x}",
        "\\cmd[opt]{..}",
        "\\cmd[a={]}]{b}",
        "\\cmd[\na,\nb\n]{b}",
        "\\begin{itemize}",
        "\\end{itemize}",
        "\\item",
        "\\item[x]",
        "\\begin{tabular}{ll}",
        "\\end{tabular}",
        "\\begin{deluxetable*}{ll}",
        "\\tablehead{\\colhead{A} & \\colhead{B}}",
        "\\end{deluxetable*}",
        "\\begin{ruledtabular}",
        "\\end{ruledtabular}",
        "\\begin{references}",
        "\\bibitem{one}",
        "\\end{references}",
        "&",
        "a&b",
        "\\\\",
        "\\\\[2pt]",
        "\\&",
        "\\%",
        "% note",
        "%",
        "%\\item",
        "\\section{A title}",
        "\\section{",
        "\\def\\x#1{",
        "\\ ",
        "\\",
        "\\verb|a  b|",
        "\\verb",
        "\\begin{verbatim}\n a  %b\n\\end{verbatim}",
        "\\newcommand{\\z}",
        "\\ex.",
        "\\b.",
        "\\begin",
        "\\end{",
        "~",
        "\\url{a%b}",
        "\\begin{document}",
        "\\caption{A",
        "\\multicolumn{2}{c}{x}",
        "\\hline",
        "\\let\\y\\z",
        "\\begin{align}",
        "|",
        "|a  b|",
        "\\begin{frame}[fragile]",
        "\\end{frame}",
        "\\item<2->",
        "\\href {a\n b}",
        "\\url {",
        "\\endinput",
        "\\gll",
        "\\far{x=1; y=2}",
        "\\far{x = 1;",
        "\\far{x %}",
        "\\mintinline{c}{a  %}",
        "\\lstinline[a=b]{a  %}",
        "\\far{x % {",
        "[x] y",
        "\\url {a%b}",
        "|a $b%",
        "\n\n",
        "\\co|a b%|",
        "\\verb |a  b|",
        "\\begin{prompt}",
        "\\end{prompt}",
        "\\begin{prompt}\n a  %b\n   c\n\\end{prompt}",
        "% fmtt: off",
        "% fmtt: on",
        "\\end{align}",
    ];
    const BLANKS: &[&str] = &[
        " ", " ", " ", "", "  ", "\t", "\n", "\n", " \n  ", "\n\n", "\n \n\n",
    ];
    let from_env = |name| std::env::var(name).map(|n| n.parse::<u64>().expect("A number."));
    let seed = from_env("FMTT_RANDOM_SEED").unwrap_or(1);
    let n_text = from_env("FMTT_N_RANDOM_TEXT").unwrap_or(20_000);
    // Odd, so never 0, where the generator would stay.
    let mut state = 0x1e37_79b9_7f4a_7c17_u64.wrapping_mul(2 * seed - 1);
    let mut below = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    for _ in 0..n_text {
        let text: String = (0..below(24))
            .flat_map(|_| [PARTS[below(PARTS.len())], BLANKS[below(BLANKS.len())]])
            .collect();
        stable(&text, [0, 1, 20, 40, 80][below(5)]);
    }
}
