//! Port of `doctrine/sql-formatter`: formats, highlights and compresses
//! SQL queries for people to read.
//!
//! ```
//! use php2rust_doctrine_sql_formatter::{NullHighlighter, SqlFormatter};
//!
//! let formatter = SqlFormatter::new(NullHighlighter);
//! let sql = formatter.format("SELECT id FROM users WHERE id=1").unwrap();
//! assert_eq!("SELECT\n  id\nFROM\n  users\nWHERE\n  id = 1", sql.to_string());
//! ```
//!
//! See docs/port.md for the contract and the differences.
//!
//! Upstream: none

mod bytes;
pub mod cli_highlighter;
pub mod cursor;
pub mod highlighter;
pub mod html_highlighter;
pub mod null_highlighter;
pub mod sql_formatter;
pub mod token;
pub mod tokenizer;

pub use cli_highlighter::CliHighlighter;
pub use cursor::Cursor;
pub use highlighter::{Highlight, Highlighter};
pub use html_highlighter::HtmlHighlighter;
pub use null_highlighter::NullHighlighter;
pub use sql_formatter::SqlFormatter;
pub use token::{Token, TokenType};
pub use tokenizer::Tokenizer;
