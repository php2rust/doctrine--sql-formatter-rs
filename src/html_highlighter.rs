//! Port of `Doctrine\SqlFormatter\HtmlHighlighter`: `<span>` elements.
//!
//! doctrine/sql-formatter source copyright (c) Jeremy Dorn and the Doctrine
//! Project; distributed under MIT.
//!
//! Upstream: doctrine/sql-formatter src/HtmlHighlighter.php

use std::collections::BTreeMap;

use php2rs_compatibility_tools::value::string::trim;

use crate::bytes::htmlentities;
use crate::highlighter::{Highlight, Highlighter};
use crate::token::TokenType;

/// `final class HtmlHighlighter`.
#[derive(Debug, Clone)]
pub struct HtmlHighlighter {
    /// The attributes that differ from the default.
    html_attributes: BTreeMap<Highlight, String>,
    use_pre: bool,
}

impl HtmlHighlighter {
    /// `__construct($htmlAttributes, $usePre)`: the given attributes, and
    /// the default for the others. `use_pre` tells if queries are enclosed
    /// in `<pre>` tags.
    pub fn new(
        html_attributes: impl IntoIterator<Item = (Highlight, String)>,
        use_pre: bool,
    ) -> Self {
        Self {
            html_attributes: html_attributes.into_iter().collect(),
            use_pre,
        }
    }

    fn html_attribute(&self, highlight: Highlight) -> &str {
        self.html_attributes
            .get(&highlight)
            .map_or_else(|| default_attributes(highlight), String::as_str)
    }

    /// `attributes($type)`.
    pub fn attributes(&self, r#type: TokenType) -> Option<&str> {
        Highlight::of(r#type).map(|highlight| self.html_attribute(highlight))
    }
}

const fn default_attributes(highlight: Highlight) -> &'static str {
    match highlight {
        Highlight::Quote => r#"style="color: blue;""#,
        Highlight::BacktickQuote => r#"style="color: purple;""#,
        Highlight::Reserved => r#"style="font-weight:bold;""#,
        Highlight::Boundary | Highlight::Functions => "",
        Highlight::Number => r#"style="color: green;""#,
        Highlight::Word => r#"style="color: #333;""#,
        Highlight::Error => r#"style="background-color: red;""#,
        Highlight::Comment => r#"style="color: #aaa;""#,
        Highlight::Variable => r#"style="color: orange;""#,
        Highlight::Pre => r#"style="color: black; background-color: white;""#,
    }
}

impl Default for HtmlHighlighter {
    fn default() -> Self {
        Self::new([], true)
    }
}

impl Highlighter for HtmlHighlighter {
    fn highlight_token(&self, r#type: TokenType, value: &[u8]) -> Vec<u8> {
        let value = htmlentities(value);

        if r#type == TokenType::Boundary && matches!(value.as_slice(), b"(" | b")") {
            return value;
        }

        match self.attributes(r#type) {
            Some(attributes) => [
                b"<span ",
                attributes.as_bytes(),
                b">",
                value.as_slice(),
                b"</span>",
            ]
            .concat(),
            None => value,
        }
    }

    fn highlight_error(&self, value: &[u8]) -> Vec<u8> {
        let attributes = self.html_attribute(Highlight::Error);
        [b"\n<span ", attributes.as_bytes(), b">", value, b"</span>"].concat()
    }

    fn highlight_error_message(&self, value: &[u8]) -> Vec<u8> {
        self.highlight_error(value)
    }

    fn output(&self, string: Vec<u8>) -> Vec<u8> {
        let string = trim(&string);
        if !self.use_pre {
            return string.to_vec();
        }

        let attributes = self.html_attribute(Highlight::Pre);
        [b"<pre ", attributes.as_bytes(), b">", string, b"</pre>"].concat()
    }
}
