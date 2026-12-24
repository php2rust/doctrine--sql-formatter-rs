# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-sql-formatter` and
`doctrine/sql-formatter` 1.5.4. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner on 2026-12-25.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | The tokenizer is one large regular expression. | It is one function for each alternative of that expression, in the same order. The limits of PCRE, such as `pcre.backtrack_limit`, do not apply. | The regular expression crate has no subroutine calls, and the functions need no crate. | `sql_formatter_recorded.rs` |
| 2 | `format()` throws a `ValueError` for SQL that ends more blocks than it starts, such as `x END`. | `format()` returns the same `ValueError` as `Err`. | Rust has no exceptions. | `sql_formatter_recorded.rs` |
| 3 | `new SqlFormatter()` takes the highlighter for the PHP SAPI: `CliHighlighter` for `cli`, otherwise `HtmlHighlighter`. | `SqlFormatter::default()` always takes `CliHighlighter`. A web application passes `HtmlHighlighter` to `new()`. | A Rust program has no SAPI. | `program.rs::formats_the_first_argument` |
| 4 | The styles of a highlighter are an array with string keys. Unknown keys are ignored. | The keys are the enum `Highlight`. | The Rust compiler checks the keys. | Types |
| 5 | The type of a token is an `int` constant. | It is the enum `TokenType`, with the same numbers. | The Rust compiler checks the type. | `sql_formatter_recorded.rs` |
| 6 | `Tokenizer::tokenize()` returns a `Cursor`. | It returns the tokens. `Cursor::new()` makes a cursor of them. | A cursor in Rust borrows its tokens. | `tokenizer_test.rs` |
| 7 | A custom highlighter can throw. | The methods of `Highlighter` return bytes, not a `Result`. | None of the highlighters of the library throws. | Types |
| 8 | `format()` never ends for some SQL if a custom highlighter returns empty strings, for example `select ; select`. | `format()` ends. | An endless loop is of no use to a program. The highlighters of the library do not cause it. | `custom_highlighter.rs` |
| 9 | The program `bin/sql-formatter` prints an uncaught exception to the standard output, with the PHP file, line and stack trace. The exit status is 255. | It prints the class and the message to the standard error. The exit status is 255. | There is no PHP file, and no PHP setting `display_errors`. | `program.rs::an_exception_is_the_exit_status_255` |
