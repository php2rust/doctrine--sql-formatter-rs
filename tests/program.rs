//! The program `sql-formatter` (upstream's `bin/sql-formatter`), as PHP
//! 8.4.27 runs it.
//!
//! Upstream: none

use std::io::Write as _;
use std::process::{Command, Output, Stdio};

/// Runs the program with `arguments`, and `input` as its standard input.
fn run(arguments: &[&str], input: &str) -> Output {
    let mut program = Command::new(env!("CARGO_BIN_EXE_sql-formatter"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The program does not read it if it has an argument
    let _ = program.stdin.take().unwrap().write_all(input.as_bytes());
    program.wait_with_output().unwrap()
}

#[test]
fn formats_the_first_argument() {
    let output = run(&["select a from b", "ignored"], "ignored");

    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "\x1b[37mselect\x1b[0m\n  a\x1b[0m\n\x1b[37mfrom\x1b[0m\n  b\x1b[0m\n"
    );
    assert!(output.status.success());
}

#[test]
fn formats_the_standard_input() {
    let output = run(&[], "select 1\n");

    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "\x1b[37mselect\x1b[0m\n  \x1b[32;1m1\x1b[0m\n"
    );
    assert!(output.status.success());
}

#[test]
fn an_empty_argument_is_empty_sql() {
    assert_eq!(run(&[""], "ignored").stdout, b"\n");
}

#[test]
fn an_exception_is_the_exit_status_255() {
    let output = run(&["x END"], "");

    assert_eq!(output.stdout, b"");
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "ValueError: str_repeat(): Argument #2 ($times) must be greater than or equal to 0\n"
    );
    assert_eq!(output.status.code(), Some(255));
}
