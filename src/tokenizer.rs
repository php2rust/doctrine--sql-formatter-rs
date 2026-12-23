//! Port of `Doctrine\SqlFormatter\Tokenizer`: breaks SQL into tokens.
//!
//! Upstream builds one regular expression, with an alternative for each
//! token type in the order of [`Tokenizer::tokenize`]'s list, and matches
//! it at each offset. Here each alternative is a function that gives the
//! length of its match at an offset, with the same result for every input:
//! the alternatives only look at a few bytes around the token, and their
//! groups do not backtrack. What looks odd in them is upstream's, such as
//! `$`, which also matches before a newline that ends the SQL.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/Tokenizer.php

#[doc(hidden)]
pub mod keywords;

use keywords::{FUNCTIONS, RESERVED, RESERVED_NEWLINE, RESERVED_TOPLEVEL};

use crate::bytes::is_space;
use crate::token::{Token, TokenType};

/// An alternative of the regular expression: the length of its match at an
/// offset of the uppercased SQL.
type Rule = fn(&[u8], usize) -> Option<usize>;

/// `makeTokenizeRegexes()`, in its order.
const RULES: [(TokenType, Rule); 12] = [
    (TokenType::Whitespace, whitespace),
    (TokenType::Comment, comment),
    (TokenType::BlockComment, block_comment),
    (TokenType::BacktickQuote, backtick_quote),
    (TokenType::Quote, quote),
    (TokenType::Variable, variable),
    (TokenType::Number, number),
    (TokenType::Boundary, |sql, at| boundary(&sql[at..])),
    (TokenType::ReservedToplevel, reserved_toplevel),
    (TokenType::ReservedNewline, reserved_newline),
    (TokenType::Reserved, reserved),
    (TokenType::Word, word),
];

/// The length of the start of `sql` whose bytes are all `accepted`.
fn span(sql: &[u8], accepted: impl Fn(u8) -> bool) -> usize {
    sql.iter()
        .position(|byte| !accepted(*byte))
        .unwrap_or(sql.len())
}

/// `\s+`.
fn whitespace(sql: &[u8], at: usize) -> Option<usize> {
    Some(span(&sql[at..], is_space)).filter(|length| *length > 0)
}

/// `(?:--|#(?!>))[^\n]*+`: `#>`, `#>>` and `<#>` are PostgreSQL operators.
fn comment(sql: &[u8], at: usize) -> Option<usize> {
    let sql = &sql[at..];
    let starts = sql.starts_with(b"--") || (sql.starts_with(b"#") && !sql.starts_with(b"#>"));
    starts.then(|| span(sql, |byte| byte != b'\n'))
}

/// `/\*(?:[^*]+|\*(?!/))*+(?:\*|$)(?:/|$)`: to the end when it is not
/// closed.
fn block_comment(sql: &[u8], at: usize) -> Option<usize> {
    let sql = &sql[at..];
    let comment = sql.strip_prefix(b"/*")?;
    let end = comment.windows(2).position(|bytes| bytes == b"*/");
    Some(end.map_or(sql.len(), |end| 2 + end + 2))
}

/// `$`: the end, or before a newline that is the last byte.
const fn is_end(sql: &[u8]) -> bool {
    matches!(sql, b"" | b"\n")
}

/// The length of a quoted string at the start of `sql`: `close` is escaped
/// by doubling it, and by a backslash if `backslash`. A string that is not
/// closed goes to the end; so does one whose `close` is before `$`, where
/// the expression takes it for an escaped one.
fn quoted(sql: &[u8], close: u8, backslash: bool) -> usize {
    let mut at = 1;
    while let Some(&byte) = sql.get(at) {
        at += 1;
        if byte == close {
            let rest = &sql[at..];
            if rest.first() == Some(&close) {
                at += 1;
            } else if !is_end(rest) {
                return at;
            }
        } else if byte == b'\\' && backslash {
            at += 1;
        }
    }
    sql.len()
}

/// A string in backticks, or in square brackets (SQL Server).
fn backtick_quote(sql: &[u8], at: usize) -> Option<usize> {
    let sql = &sql[at..];
    match sql.first()? {
        b'`' => Some(quoted(sql, b'`', false)),
        b'[' => Some(quoted(sql, b']', false)),
        _ => None,
    }
}

/// A string in single or double quotes.
fn quote(sql: &[u8], at: usize) -> Option<usize> {
    let sql = &sql[at..];
    match sql.first()? {
        close @ (b'\'' | b'"') => Some(quoted(sql, *close, true)),
        _ => None,
    }
}

/// `[@:](?:[\w.$]++|...)`: a user-defined variable, possibly with a quoted
/// name.
fn variable(sql: &[u8], at: usize) -> Option<usize> {
    if !matches!(sql[at], b'@' | b':') {
        return None;
    }
    let name = at + 1;
    let length = span(&sql[name..], |byte| {
        is_word(byte) || matches!(byte, b'.' | b'$')
    });
    if length > 0 {
        return Some(1 + length);
    }
    backtick_quote(sql, name)
        .or_else(|| quote(sql, name))
        .map(|length| 1 + length)
}

/// `\w` without `/u`.
const fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// The number's `(?:\d+(?:\.\d+)?|0x[\da-fA-F]+|0b[01]+)`, and what follows
/// it. The SQL is in upper case here, so `0x` and `0b` never match.
fn number(sql: &[u8], at: usize) -> Option<usize> {
    let sql = &sql[at..];
    let ends = |length: &usize| {
        let rest = &sql[*length..];
        ends_word(rest) || rest.starts_with(b"\"'`")
    };

    let integer = span(sql, |byte| byte.is_ascii_digit());
    if integer == 0 {
        return None;
    }
    let fraction = sql[integer..]
        .strip_prefix(b".")
        .map_or(0, |fraction| span(fraction, |byte| byte.is_ascii_digit()));
    (fraction > 0)
        .then_some(integer + 1 + fraction)
        .filter(ends)
        .or_else(|| Some(integer).filter(ends))
}

/// `$boundaries`: punctuation that can be used as a boundary between other
/// tokens.
fn boundary(sql: &[u8]) -> Option<usize> {
    match sql {
        // PostgreSQL's cast operator and its regular expression match
        [b':', b':', ..] | [b'~', b'*', ..] => Some(2),
        [byte, ..] if b",;:)(.=<>+-*/!^%|&#".contains(byte) => Some(1),
        _ => None,
    }
}

/// `(?=$|\s|<boundaries>)`.
fn ends_word(sql: &[u8]) -> bool {
    sql.first().is_none_or(|byte| is_space(*byte)) || boundary(sql).is_some()
}

/// `(?<!\.)`.
fn follows_dot(sql: &[u8], at: usize) -> bool {
    sql[..at].ends_with(b".")
}

/// The length of `keyword` at the start of `sql`, where a space is `\s+`.
fn keyword(sql: &[u8], keyword: &str) -> Option<usize> {
    let mut at = 0;
    for byte in keyword.bytes() {
        if byte == b' ' {
            at += whitespace(sql, at)?;
        } else if sql.get(at) == Some(&byte) {
            at += 1;
        } else {
            return None;
        }
    }
    Some(at)
}

/// The longest of `keywords` at the offset, if the word ends there.
fn longest_keyword(sql: &[u8], at: usize, keywords: &[&str]) -> Option<usize> {
    let sql = &sql[at..];
    keywords
        .iter()
        .filter_map(|word| keyword(sql, word))
        .max()
        .filter(|length| ends_word(&sql[*length..]))
}

/// `(?<!\.|\sCHARACTER\s(?=SET\s))` and the keywords.
fn reserved_toplevel(sql: &[u8], at: usize) -> Option<usize> {
    if follows_dot(sql, at) || is_character_set(&sql[..at], &sql[at..]) {
        return None;
    }
    longest_keyword(sql, at, RESERVED_TOPLEVEL)
}

/// Whether `SET` is the one of `CHARACTER SET`.
fn is_character_set(before: &[u8], sql: &[u8]) -> bool {
    let follows = |sql: &[u8]| {
        let (last, sql) = sql.split_last()?;
        let sql = sql.strip_suffix(b"CHARACTER")?;
        Some(is_space(*last) && is_space(*sql.last()?))
    };
    sql.strip_prefix(b"SET")
        .and_then(<[u8]>::first)
        .is_some_and(|byte| is_space(*byte))
        && follows(before) == Some(true)
}

/// `(?<!\.)` and the keywords.
fn reserved_newline(sql: &[u8], at: usize) -> Option<usize> {
    if follows_dot(sql, at) {
        return None;
    }
    longest_keyword(sql, at, RESERVED_NEWLINE)
}

/// A reserved word, which cannot be preceded by a `.`: in `mytable.from`,
/// `from` is not one. Or a function, which is succeeded by a `(`: `count(`
/// is one, but `count` alone is not.
///
/// The keywords are single words, so the only one that can end where the
/// word does is the word itself.
fn reserved(sql: &[u8], at: usize) -> Option<usize> {
    let word = &sql[at..][..span(&sql[at..], is_word)];
    let rest = &sql[at + word.len()..];
    let is_in = |words: &[&str]| words.binary_search_by(|w| w.as_bytes().cmp(word)).is_ok();

    let is_reserved = !follows_dot(sql, at) && ends_word(rest) && is_in(RESERVED);
    let is_function = || rest[span(rest, is_space)..].starts_with(b"(") && is_in(FUNCTIONS);
    (is_reserved || is_function()).then_some(word.len())
}

/// Up to the end, whitespace, a quote or a boundary. Another rule has matched where this
/// one would match nothing.
#[expect(clippy::unnecessary_wraps, reason = "a Rule")]
fn word(sql: &[u8], at: usize) -> Option<usize> {
    let sql = &sql[at..];
    let end = (1..sql.len())
        .find(|end| ends_word(&sql[*end..]) || matches!(sql[*end], b'"' | b'\'' | b'`'));
    Some(end.unwrap_or(sql.len()))
}

/// `final class Tokenizer`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Tokenizer;

impl Tokenizer {
    /// `__construct()`.
    pub const fn new() -> Self {
        Self
    }

    /// `tokenize($string)`: takes a SQL string and breaks it into tokens.
    /// Upstream returns a cursor of them ([`Cursor`](crate::Cursor)).
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn tokenize(self, string: &[u8]) -> Vec<Token> {
        let upper = string.to_ascii_uppercase();
        let mut tokens = Vec::new();
        let mut offset = 0;

        while offset < string.len() {
            let (r#type, length) = RULES
                .iter()
                .find_map(|(r#type, rule)| Some((*r#type, rule(&upper, offset)?)))
                .unwrap_or((TokenType::Word, string.len() - offset));
            tokens.push(Token::new(r#type, &string[offset..offset + length]));
            offset += length;
        }

        tokens
    }
}
