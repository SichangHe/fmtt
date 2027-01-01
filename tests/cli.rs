//! The `fmtt` program, on real files.

use std::{fs, path::PathBuf, process::Command};

const TEX: &str = "We measured it. % TODO check\nThe result was good.\n";
const JOINED: &str = "We measured it. % TODO check The result was good.\n";

/// Run `fmtt` on a file `name` holding `text`.
/// Return whether it succeeded, its StdOut, its StdErr, and the file afterwards.
fn run(test: &str, name: &str, text: &str, args: &[&str]) -> (bool, String, String, String) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fmtt"))
        .args(args)
        .arg(&path)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
        fs::read_to_string(&path).unwrap(),
    )
}

#[test]
fn the_wrong_mode_does_not_overwrite() {
    for (name, args) in [
        ("a.tex", &["-c"][..]),
        ("a.TEX", &["-c", "-m"]),
        ("a.md", &["-c"]),
        ("a.md", &["-c", "-m"]),
        ("a.markdown", &["-c", "-l"]),
    ] {
        let (success, _, stderr, after) = run("refuse", name, TEX, args);
        assert!(!success, "{name} {args:?}");
        assert!(stderr.contains("--force"), "{stderr}");
        assert_eq!(after, TEX);
    }
}

#[test]
fn force_overwrites_with_a_warning() {
    let (success, _, stderr, after) = run("force", "a.tex", TEX, &["-c", "--force"]);
    assert!(success, "{stderr}");
    assert!(stderr.contains("warning"), "{stderr}");
    assert_eq!(after, JOINED);
}

#[test]
fn printing_in_the_wrong_mode_only_warns() {
    let (success, stdout, stderr, after) = run("print", "a.tex", TEX, &[]);
    assert!(success, "{stderr}");
    assert!(stderr.contains("warning"), "{stderr}");
    assert_eq!(stdout, JOINED);
    assert_eq!(after, TEX);
}

#[test]
fn the_right_mode_overwrites_quietly() {
    let latex = ("a.tex", "{\na\n}\n", &["-c", "-l"][..]);
    let plain = ("a.txt", "a\nb\n", &["-c"][..]);
    for (name, text, args) in [latex, plain] {
        let (success, _, stderr, after) = run("right", name, text, args);
        assert!(success, "{stderr}");
        assert_eq!(stderr, "");
        assert_ne!(after, text);
    }
}
