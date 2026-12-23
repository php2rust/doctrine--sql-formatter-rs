//! Port of `Doctrine\SqlFormatter\CliHighlighter`: escape sequences of a
//! terminal.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/CliHighlighter.php

use std::collections::BTreeMap;

use crate::highlighter::{Highlight, Highlighter};
use crate::token::TokenType;

/// `final class CliHighlighter`.
#[derive(Debug, Clone)]
pub struct CliHighlighter {
    /// The escape sequences that differ from the default.
    escape_sequences: BTreeMap<Highlight, String>,
}

impl CliHighlighter {
    /// `__construct($escapeSequences)`: the given sequences, and the
    /// default for the others.
    pub fn new(escape_sequences: impl IntoIterator<Item = (Highlight, String)>) -> Self {
        Self {
            escape_sequences: escape_sequences.into_iter().collect(),
        }
    }

    fn escape_sequence(&self, highlight: Highlight) -> &str {
        self.escape_sequences
            .get(&highlight)
            .map_or_else(|| default_sequence(highlight), String::as_str)
    }

    /// `prefix($type)`.
    fn prefix(&self, r#type: TokenType) -> Option<&str> {
        Highlight::of(r#type).map(|highlight| self.escape_sequence(highlight))
    }
}

const fn default_sequence(highlight: Highlight) -> &'static str {
    match highlight {
        Highlight::Quote => "\x1b[34;1m",
        Highlight::BacktickQuote => "\x1b[35;1m",
        Highlight::Reserved | Highlight::Functions => "\x1b[37m",
        Highlight::Boundary | Highlight::Word | Highlight::Pre => "",
        Highlight::Number => "\x1b[32;1m",
        Highlight::Error => "\x1b[31;1;7m",
        Highlight::Comment => "\x1b[30;1m",
        Highlight::Variable => "\x1b[36;1m",
    }
}

impl Default for CliHighlighter {
    fn default() -> Self {
        Self::new([])
    }
}

impl Highlighter for CliHighlighter {
    fn highlight_token(&self, r#type: TokenType, value: &[u8]) -> Vec<u8> {
        if r#type == TokenType::Boundary && matches!(value, b"(" | b")") {
            return value.to_vec();
        }

        let Some(prefix) = self.prefix(r#type) else {
            return value.to_vec();
        };
        [prefix.as_bytes(), value, b"\x1b[0m"].concat()
    }

    fn highlight_error(&self, value: &[u8]) -> Vec<u8> {
        let sequence = self.escape_sequence(Highlight::Error);
        [b"\n", sequence.as_bytes(), value, b"\x1b[0m"].concat()
    }

    fn highlight_error_message(&self, value: &[u8]) -> Vec<u8> {
        self.highlight_error(value)
    }

    fn output(&self, mut string: Vec<u8>) -> Vec<u8> {
        string.push(b'\n');
        string
    }
}
