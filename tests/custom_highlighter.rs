//! A highlighter of the application.
//!
//! Upstream: none

use php2rust_doctrine_sql_formatter::{Highlighter, SqlFormatter, TokenType};

/// Hides everything.
struct Nothing;

impl Highlighter for Nothing {
    fn highlight_token(&self, _: TokenType, _: &[u8]) -> Vec<u8> {
        Vec::new()
    }

    fn highlight_error(&self, _: &[u8]) -> Vec<u8> {
        Vec::new()
    }

    fn highlight_error_message(&self, _: &[u8]) -> Vec<u8> {
        Vec::new()
    }

    fn output(&self, string: Vec<u8>) -> Vec<u8> {
        string
    }
}

/// PHP gives the same for all but the last, for which `format()` does not
/// end.
#[test]
fn empty_strings() {
    let formatter = SqlFormatter::new(Nothing);
    for sql in [
        "select 1 from 2",
        "( select 1 )",
        "begin a end",
        "select ; select",
    ] {
        assert_eq!(formatter.format(sql).unwrap(), "", "{sql}");
    }
}
