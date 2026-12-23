//! Port of `Doctrine\SqlFormatter\NullHighlighter`: plain text.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/NullHighlighter.php

use crate::highlighter::Highlighter;
use crate::token::TokenType;

/// `final class NullHighlighter`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullHighlighter;

impl Highlighter for NullHighlighter {
    fn highlight_token(&self, _: TokenType, value: &[u8]) -> Vec<u8> {
        value.to_vec()
    }

    fn highlight_error(&self, value: &[u8]) -> Vec<u8> {
        value.to_vec()
    }

    fn highlight_error_message(&self, value: &[u8]) -> Vec<u8> {
        [b" ", value].concat()
    }

    fn output(&self, string: Vec<u8>) -> Vec<u8> {
        string
    }
}
