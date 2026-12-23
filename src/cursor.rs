//! Port of `Doctrine\SqlFormatter\Cursor`: a position in a list of tokens.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/Cursor.php

use crate::token::{Token, TokenType};

/// `final class Cursor`: before the first token when it is new.
#[derive(Debug, Clone)]
pub struct Cursor<'a> {
    tokens: &'a [Token],
    position: isize,
}

impl<'a> Cursor<'a> {
    /// `__construct($tokens)`.
    pub const fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            position: -1,
        }
    }

    /// `next($exceptTokenType)`.
    pub fn next(&mut self, except_token_type: Option<TokenType>) -> Option<&'a Token> {
        self.step(1, except_token_type)
    }

    /// `previous($exceptTokenType)`.
    pub fn previous(&mut self, except_token_type: Option<TokenType>) -> Option<&'a Token> {
        self.step(-1, except_token_type)
    }

    /// Moves by `step` to the next token of another type, or past the end.
    fn step(&mut self, step: isize, except: Option<TokenType>) -> Option<&'a Token> {
        loop {
            self.position += step;
            let token = self.tokens.get(usize::try_from(self.position).ok()?)?;
            if except != Some(token.r#type()) {
                return Some(token);
            }
        }
    }

    /// `subCursor()`: another cursor at the same position.
    #[must_use]
    pub fn sub_cursor(&self) -> Self {
        self.clone()
    }
}
