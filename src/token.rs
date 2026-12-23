//! Port of `Doctrine\SqlFormatter\Token`: a piece of SQL and its type.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/Token.php

/// `Token::TOKEN_TYPE_*`, with upstream's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    /// `TOKEN_TYPE_WHITESPACE`.
    Whitespace = 0,
    /// `TOKEN_TYPE_WORD`.
    Word = 1,
    /// `TOKEN_TYPE_QUOTE`.
    Quote = 2,
    /// `TOKEN_TYPE_BACKTICK_QUOTE`.
    BacktickQuote = 3,
    /// `TOKEN_TYPE_RESERVED`.
    Reserved = 4,
    /// `TOKEN_TYPE_RESERVED_TOPLEVEL`.
    ReservedToplevel = 5,
    /// `TOKEN_TYPE_RESERVED_NEWLINE`.
    ReservedNewline = 6,
    /// `TOKEN_TYPE_BOUNDARY`.
    Boundary = 7,
    /// `TOKEN_TYPE_COMMENT`.
    Comment = 8,
    /// `TOKEN_TYPE_BLOCK_COMMENT`.
    BlockComment = 9,
    /// `TOKEN_TYPE_NUMBER`.
    Number = 10,
    /// `TOKEN_TYPE_VARIABLE`.
    Variable = 11,
}

/// `final class Token`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    r#type: TokenType,
    value: Vec<u8>,
}

impl Token {
    /// `__construct($type, $value)`: the value is not empty.
    pub fn new(r#type: TokenType, value: impl Into<Vec<u8>>) -> Self {
        let value = value.into();
        debug_assert!(!value.is_empty(), "assert($value !== '')");
        Self { r#type, value }
    }

    /// `value()`.
    pub fn value(&self) -> &[u8] {
        &self.value
    }

    /// `type()`.
    pub const fn r#type(&self) -> TokenType {
        self.r#type
    }

    /// `isOfType(...$types)`.
    pub fn is_of_type(&self, types: &[TokenType]) -> bool {
        types.contains(&self.r#type)
    }

    /// `hasExtraWhitespace()`.
    pub fn has_extra_whitespace(&self) -> bool {
        self.value.iter().any(|byte| b" \n\t".contains(byte))
    }

    /// `withValue($value)`.
    #[must_use]
    pub fn with_value(&self, value: impl Into<Vec<u8>>) -> Self {
        Self::new(self.r#type, value)
    }
}
