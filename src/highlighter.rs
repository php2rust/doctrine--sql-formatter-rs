//! Port of `Doctrine\SqlFormatter\Highlighter`: how tokens are written.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/Highlighter.php

use crate::token::TokenType;

/// `Highlighter::HIGHLIGHT_*`, and the ones of the two highlighters that
/// have a style for each: what a style is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Highlight {
    /// `HIGHLIGHT_BOUNDARY`, `boundary`.
    Boundary,
    /// `HIGHLIGHT_WORD`, `word`.
    Word,
    /// `HIGHLIGHT_BACKTICK_QUOTE`, `backtickQuote`.
    BacktickQuote,
    /// `HIGHLIGHT_QUOTE`, `quote`.
    Quote,
    /// `HIGHLIGHT_RESERVED`, `reserved`.
    Reserved,
    /// `HIGHLIGHT_NUMBER`, `number`.
    Number,
    /// `HIGHLIGHT_VARIABLE`, `variable`.
    Variable,
    /// `HIGHLIGHT_COMMENT`, `comment`.
    Comment,
    /// `HIGHLIGHT_ERROR`, `error`.
    Error,
    /// `CliHighlighter::HIGHLIGHT_FUNCTIONS`, `functions`: no token has it.
    Functions,
    /// `HtmlHighlighter::HIGHLIGHT_PRE`, `pre`.
    Pre,
}

impl Highlight {
    /// `TOKEN_TYPE_TO_HIGHLIGHT[$type] ?? null`.
    pub const fn of(r#type: TokenType) -> Option<Self> {
        Some(match r#type {
            TokenType::Whitespace => return None,
            TokenType::Boundary => Self::Boundary,
            TokenType::Word => Self::Word,
            TokenType::BacktickQuote => Self::BacktickQuote,
            TokenType::Quote => Self::Quote,
            TokenType::Reserved | TokenType::ReservedToplevel | TokenType::ReservedNewline => {
                Self::Reserved
            }
            TokenType::Number => Self::Number,
            TokenType::Variable => Self::Variable,
            TokenType::Comment | TokenType::BlockComment => Self::Comment,
        })
    }
}

/// `interface Highlighter`. The strings are bytes, as the SQL is.
pub trait Highlighter {
    /// `highlightToken($type, $value)`: highlights a token depending on
    /// its type.
    fn highlight_token(&self, r#type: TokenType, value: &[u8]) -> Vec<u8>;

    /// `highlightError($value)`: highlights a token which causes an issue.
    fn highlight_error(&self, value: &[u8]) -> Vec<u8>;

    /// `highlightErrorMessage($value)`: highlights an error message.
    fn highlight_error_message(&self, value: &[u8]) -> Vec<u8>;

    /// `output($string)`: the whole string, from its parts.
    fn output(&self, string: Vec<u8>) -> Vec<u8>;
}
