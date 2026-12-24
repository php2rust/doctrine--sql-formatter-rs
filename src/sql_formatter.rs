//! Port of `Doctrine\SqlFormatter\SqlFormatter`: formats, highlights and
//! compresses SQL.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/SqlFormatter.php

use std::fmt;

use php2rs_compatibility_tools::value::string::trim;
use php2rs_compatibility_tools::value::{PhpString, Thrown};

use crate::bytes::{collapse_whitespace, replace, rtrim, str_repeat, substr_from_end};
use crate::cli_highlighter::CliHighlighter;
use crate::cursor::Cursor;
use crate::highlighter::Highlighter;
use crate::token::{Token, TokenType};
use crate::tokenizer::Tokenizer;

/// Skips whitespace in a [`Cursor`].
const WHITESPACE: Option<TokenType> = Some(TokenType::Whitespace);

/// An actual tab is used while formatting and then switched out with the
/// indentation at the end.
const TAB: u8 = b'\t';

/// `INDENT_TYPE_*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IndentType {
    Block,
    Special,
}

/// `final class SqlFormatter`: a collection of utilities for debugging SQL
/// queries.
pub struct SqlFormatter {
    highlighter: Box<dyn Highlighter + Send + Sync>,
}

impl fmt::Debug for SqlFormatter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SqlFormatter").finish_non_exhaustive()
    }
}

/// `new SqlFormatter()` of the `cli` SAPI.
impl Default for SqlFormatter {
    fn default() -> Self {
        Self::new(CliHighlighter::default())
    }
}

impl SqlFormatter {
    /// `__construct($highlighter)`.
    pub fn new(highlighter: impl Highlighter + Send + Sync + 'static) -> Self {
        Self {
            highlighter: Box::new(highlighter),
        }
    }

    /// `format($string)`: the SQL with whitespace that makes it easier to
    /// read, indented by two spaces.
    ///
    /// # Errors
    ///
    /// See [`Self::format_with_indent`].
    pub fn format(&self, string: impl AsRef<[u8]>) -> Result<PhpString, Thrown> {
        self.format_with_indent(string, "  ")
    }

    /// `format($string, $indentString)`.
    ///
    /// # Errors
    ///
    /// `ValueError`, as in PHP, for SQL that ends more blocks than it
    /// starts (`x END`).
    pub fn format_with_indent(
        &self,
        string: impl AsRef<[u8]>,
        indent_string: &str,
    ) -> Result<PhpString, Thrown> {
        let tokens = Tokenizer::new().tokenize(string.as_ref());
        let mut cursor = Cursor::new(&tokens);
        let mut formatting = Formatting::new(&*self.highlighter);
        while let Some(token) = cursor.next(WHITESPACE) {
            formatting.token(token, &cursor)?;
        }

        let mut result = formatting.result;
        // If there are unmatched parentheses
        if formatting.indent_types.contains(&IndentType::Block) {
            rtrim(&mut result, b" ");
            result.extend(
                self.highlighter
                    .highlight_error_message(b"WARNING: unclosed parentheses or section"),
            );
        }

        // Replace tab characters with the configuration tab character
        let result = replace(&result, TAB, indent_string.as_bytes());
        Ok(self.highlighter.output(trim(&result).to_vec()).into())
    }

    /// `highlight($string)`: the SQL with syntax highlighting.
    pub fn highlight(&self, string: impl AsRef<[u8]>) -> PhpString {
        let result = Tokenizer::new()
            .tokenize(string.as_ref())
            .iter()
            .flat_map(|token| {
                self.highlighter
                    .highlight_token(token.r#type(), token.value())
            })
            .collect();
        self.highlighter.output(result).into()
    }

    /// `compress($string)`: the SQL without comments, and with white space
    /// collapsed.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn compress(&self, string: impl AsRef<[u8]>) -> PhpString {
        let mut result = Vec::new();
        let mut whitespace = true;

        for token in Tokenizer::new().tokenize(string.as_ref()) {
            match token.r#type() {
                // Skip comment tokens
                TokenType::Comment | TokenType::BlockComment => continue,
                // Convert all whitespace to a single space, and if the last
                // token was whitespace, don't add another one
                TokenType::Whitespace => {
                    if !whitespace {
                        result.push(b' ');
                    }
                    whitespace = true;
                    continue;
                }
                // Remove extra whitespace in reserved words (e.g
                // "OUTER     JOIN" becomes "OUTER JOIN")
                TokenType::Reserved | TokenType::ReservedNewline | TokenType::ReservedToplevel => {
                    result.extend(collapse_whitespace(token.value()));
                }
                _ => result.extend_from_slice(token.value()),
            }
            whitespace = false;
        }

        rtrim(&mut result, b" \n\r\t\x0B\0");
        result.into()
    }
}

/// The inline parentheses the formatter is in.
#[derive(Debug, Clone, Copy)]
struct InlineParentheses {
    /// `$inlineCount`.
    count: usize,
    /// `$inlineIndented`.
    indented: bool,
}

/// The variables of `format()`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's variables, which change independently"
)]
struct Formatting<'a> {
    highlighter: &'a dyn Highlighter,
    /// `$return`.
    result: Vec<u8>,
    /// Negative after more `END`s than blocks.
    indent_level: isize,
    newline: bool,
    inline_parentheses: Option<InlineParentheses>,
    increase_special_indent: bool,
    increase_block_indent: bool,
    indent_types: Vec<IndentType>,
    added_newline: bool,
    clause_limit: bool,
}

impl<'a> Formatting<'a> {
    fn new(highlighter: &'a dyn Highlighter) -> Self {
        Self {
            highlighter,
            result: Vec::new(),
            indent_level: 0,
            newline: false,
            inline_parentheses: None,
            increase_special_indent: false,
            increase_block_indent: false,
            indent_types: Vec::new(),
            added_newline: false,
            clause_limit: false,
        }
    }

    /// `str_repeat($tab, $indentLevel)`.
    fn indent(&self) -> Result<Vec<u8>, Thrown> {
        str_repeat(TAB, self.indent_level)
    }

    /// `rtrim($return, ' ')`.
    fn trim_spaces(&mut self) {
        rtrim(&mut self.result, b" ");
    }

    fn start_line(&mut self) -> Result<(), Thrown> {
        let indent = self.indent()?;
        self.result.push(b'\n');
        self.result.extend(indent);
        Ok(())
    }

    /// `$appendNewLineIfNotAddedFx`.
    fn append_new_line_if_not_added(&mut self) -> Result<(), Thrown> {
        if self.added_newline {
            return Ok(());
        }

        rtrim(&mut self.result, &[b' ', TAB]);
        self.start_line()
    }

    /// `$decreaseIndentationLevelFx`.
    fn decrease_indentation_level(&mut self) -> Result<(), Thrown> {
        self.indent_types.pop();
        self.indent_level -= 1;

        // Redo the indentation since it may be different now
        let start = substr_from_end(&self.result, self.indent_level + 2);
        let mut last_possibly_indent_line = self.result[start..].to_vec();
        rtrim(&mut last_possibly_indent_line, &[TAB]);
        if last_possibly_indent_line != b"\n" {
            return Ok(());
        }

        let mut rtrim_length = self.indent_level + 1;
        loop {
            let at = substr_from_end(&self.result, rtrim_length + 2);
            // PHP does not come out of this loop at the start of the string
            if at == 0 || self.result.get(at) != Some(&b'\n') {
                break;
            }
            rtrim_length += 1;
        }

        let indent = self.indent()?;
        // substr($return, 0, -$rtrimLength): nothing for -0
        let kept = match rtrim_length {
            0 => 0,
            length => substr_from_end(&self.result, length),
        };
        self.result.truncate(kept);
        self.result.extend(indent);
        Ok(())
    }

    /// `end($indentTypes) === self::INDENT_TYPE_SPECIAL`.
    fn is_special(&self) -> bool {
        self.indent_types.last() == Some(&IndentType::Special)
    }

    /// One round of the loop over the tokens; `cursor` is at `token`.
    fn token(&mut self, token: &Token, cursor: &Cursor<'_>) -> Result<(), Thrown> {
        let previous = cursor.sub_cursor().previous(WHITESPACE);
        let mut highlighted = self
            .highlighter
            .highlight_token(token.r#type(), token.value());

        self.increase_indentation_level();

        // If we need a new line before the token
        self.added_newline = self.newline;
        if self.newline {
            self.trim_spaces();
            if previous.is_some_and(|previous| previous.value() == b";") {
                self.result.push(b'\n');
            }
            self.start_line()?;
            self.newline = false;
        }

        // Display comments directly where they appear in the source
        if token.is_of_type(&[TokenType::Comment, TokenType::BlockComment]) {
            if token.r#type() == TokenType::BlockComment {
                rtrim(&mut self.result, &[b' ', TAB]);
                self.start_line()?;
                highlighted = replace(
                    &highlighted,
                    b'\n',
                    &[b"\n".to_vec(), self.indent()?].concat(),
                );
            }

            self.result.extend(highlighted);
            self.newline = true;
            return Ok(());
        }

        if let Some(inline) = &mut self.inline_parentheses {
            // End of inline parentheses
            if token.value() == b")" {
                let indented = inline.indented;
                self.trim_spaces();

                if indented {
                    self.decrease_indentation_level()?;
                    self.trim_spaces();
                    self.start_line()?;
                }

                self.inline_parentheses = None;
                self.append(highlighted);
                return Ok(());
            }

            if token.value() == b"," && inline.count >= 30 {
                inline.count = 0;
                self.newline = true;
            }

            inline.count += token.value().len();
        }

        if token.value() == b")" {
            self.closing_parenthesis()?;
            if self.indent_level < 0 {
                // This is an error
                self.indent_level = 0;
                self.result
                    .extend(self.highlighter.highlight_error(token.value()));
                return Ok(());
            }
            self.append_new_line_if_not_added()?;
        } else if self.whitespace_around(token, previous, cursor)? && token.has_extra_whitespace() {
            highlighted = collapse_whitespace(&highlighted);
        }

        // If the token shouldn't have a space before it
        if matches!(token.value(), b"." | b"," | b";") {
            self.trim_spaces();
        }

        self.append(highlighted);

        // If the token shouldn't have a space after it
        if matches!(token.value(), b"(" | b".") || is_sign(token, previous, cursor) {
            self.trim_spaces();
        }
        Ok(())
    }

    /// `$return .= $highlighted . ' '`.
    fn append(&mut self, highlighted: Vec<u8>) {
        self.result.extend(highlighted);
        self.result.push(b' ');
    }

    /// If we are increasing the special or the block indent level now.
    fn increase_indentation_level(&mut self) {
        if self.increase_special_indent {
            self.indent_level += 1;
            self.increase_special_indent = false;
            self.indent_types.push(IndentType::Special);
        }

        if self.increase_block_indent {
            self.indent_level += 1;
            self.increase_block_indent = false;
            self.indent_types.push(IndentType::Block);
        }
    }

    /// Closing parentheses decrease the block indent level.
    fn closing_parenthesis(&mut self) -> Result<(), Thrown> {
        // Remove whitespace before the closing parentheses
        self.trim_spaces();

        while self.is_special() {
            self.decrease_indentation_level()?;
        }

        self.decrease_indentation_level()
    }

    /// The indentation and the lines a token that is not `)` changes;
    /// whether the token is one whose whitespace is collapsed.
    fn whitespace_around(
        &mut self,
        token: &Token,
        previous: Option<&Token>,
        cursor: &Cursor<'_>,
    ) -> Result<bool, Thrown> {
        // `$tokenValueUpper`: not a keyword after a `.`
        let upper = previous
            .is_none_or(|previous| previous.value() != b".")
            .then(|| token.value().to_ascii_uppercase());
        let upper = upper.as_deref();
        let previous_is =
            |word: &[u8]| previous.map(|previous| previous.value().eq_ignore_ascii_case(word));

        if token.value() == b"(" {
            self.opening_parenthesis(cursor);
        } else if token.r#type() == TokenType::ReservedToplevel {
            // Top level reserved words start a new line and increase the
            // special indent level
            self.increase_special_indent = true;

            // If the last indent type was special, decrease the special
            // indent for this round
            if self.is_special() {
                self.decrease_indentation_level()?;
            }

            // Add a newline after the top level reserved word
            self.newline = true;
            self.append_new_line_if_not_added()?;

            // if SQL 'LIMIT' clause, start variable to reset newline
            if upper == Some(b"LIMIT") && self.inline_parentheses.is_none() {
                self.clause_limit = true;
            }
            return Ok(true);
        } else if token.value() == b";" {
            // If the last indent type was special, decrease the special
            // indent for this round
            if self.is_special() {
                self.decrease_indentation_level()?;
            }
            self.newline = true;
        } else if upper == Some(b"CASE") {
            self.increase_block_indent = true;
        } else if upper == Some(b"BEGIN") {
            self.newline = true;
            self.increase_block_indent = true;
        } else if upper == Some(b"LOOP") {
            // https://docs.oracle.com/en/database/oracle/oracle-database/19/lnpls/basic-LOOP-statement.html
            if previous_is(b"END") == Some(false) {
                self.newline = true;
                self.increase_block_indent = true;
            }
        } else if let Some(word @ (b"WHEN" | b"THEN" | b"ELSE" | b"END")) = upper {
            if word != b"THEN" {
                self.decrease_indentation_level()?;
                if previous_is(b"CASE") == Some(false) {
                    self.append_new_line_if_not_added()?;
                }
            }

            if matches!(word, b"THEN" | b"ELSE") {
                self.newline = true;
                self.increase_block_indent = true;
            }
        } else if self.clause_limit
            && token.value() != b","
            && !token.is_of_type(&[TokenType::Number, TokenType::Whitespace])
        {
            // Checks if we are out of the limit clause
            self.clause_limit = false;
        } else if token.value() == b"," && self.inline_parentheses.is_none() {
            // Commas start a new line (unless within inline parentheses or
            // SQL 'LIMIT' clause)
            self.newline = !self.clause_limit;
            self.clause_limit = false;
        } else if token.r#type() == TokenType::ReservedNewline {
            // Newline reserved words start a new line
            self.append_new_line_if_not_added()?;
            return Ok(true);
        } else if token.r#type() == TokenType::Boundary
            && previous.is_some_and(|previous| previous.r#type() == TokenType::Boundary)
        {
            // Multiple boundary characters in a row should not have spaces
            // between them (not including parentheses)
            self.trim_spaces_if_adjacent(cursor);
        }
        Ok(false)
    }

    /// Opening parentheses increase the block indent level and start a new
    /// line.
    fn opening_parenthesis(&mut self, cursor: &Cursor<'_>) {
        // First check if this should be an inline parentheses block
        // Examples are "NOW()", "COUNT(*)", "int(10)", key(`somecolumn`),
        // DECIMAL(7,2)
        if let Some(length) = inline_length(cursor) {
            let indented = length > 30;
            self.inline_parentheses = Some(InlineParentheses { count: 0, indented });
            if indented {
                self.increase_block_indent = true;
                self.newline = true;
            }
        }

        // Take out the preceding space unless there was whitespace there in
        // the original query
        self.trim_spaces_if_adjacent(cursor);

        if self.inline_parentheses.is_none() {
            self.increase_block_indent = true;
            // Add a newline after the parentheses
            self.newline = true;
        }
    }

    /// Takes out the preceding space if the original query has none.
    fn trim_spaces_if_adjacent(&mut self, cursor: &Cursor<'_>) {
        let previous = cursor.sub_cursor().previous(None);
        if previous.is_some_and(|previous| previous.r#type() != TokenType::Whitespace) {
            self.trim_spaces();
        }
    }
}

/// The length of what is in the parentheses the cursor is at, if they can
/// be inline.
fn inline_length(cursor: &Cursor<'_>) -> Option<usize> {
    let mut length = 0;
    let mut sub_cursor = cursor.sub_cursor();
    for _ in 1..=250 {
        // Reached end of string
        let next = sub_cursor.next(WHITESPACE)?;

        match next.value() {
            // Reached closing parentheses, able to inline it
            b")" => return Some(length),
            // Reached an invalid token for inline parentheses
            b";" | b"(" => return None,
            _ => {}
        }

        // Reached an invalid token type for inline parentheses
        if next.is_of_type(&[
            TokenType::ReservedToplevel,
            TokenType::ReservedNewline,
            TokenType::Comment,
            TokenType::BlockComment,
        ]) {
            return None;
        }

        length += next.value().len();
    }
    None
}

/// Whether the token is the `-` of a negative number.
fn is_sign(token: &Token, previous: Option<&Token>, cursor: &Cursor<'_>) -> bool {
    token.value() == b"-"
        && cursor
            .sub_cursor()
            .next(WHITESPACE)
            .is_some_and(|next| next.r#type() == TokenType::Number)
        && previous.is_some_and(|previous| {
            !previous.is_of_type(&[
                TokenType::Quote,
                TokenType::BacktickQuote,
                TokenType::Word,
                TokenType::Number,
            ])
        })
}
