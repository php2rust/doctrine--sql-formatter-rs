//! The string functions of PHP the formatter uses, on bytes: SQL may hold
//! binary data.
//!
//! Upstream: none

use std::collections::HashMap;
use std::sync::OnceLock;

use php2rs_compatibility_tools::value::Thrown;

/// PCRE's `\s` without `/u`.
pub const fn is_space(byte: u8) -> bool {
    matches!(byte, b'\t'..=b'\r' | b' ')
}

/// `$string = rtrim($string, $characters)`.
pub fn rtrim(string: &mut Vec<u8>, characters: &[u8]) {
    let kept = string
        .iter()
        .rposition(|byte| !characters.contains(byte))
        .map_or(0, |last| last + 1);
    string.truncate(kept);
}

/// `str_repeat($string, $times)` of one byte.
pub fn str_repeat(byte: u8, times: isize) -> Result<Vec<u8>, Thrown> {
    usize::try_from(times)
        .map(|times| vec![byte; times])
        .map_err(|_| {
            Thrown::new(
                "ValueError",
                "str_repeat(): Argument #2 ($times) must be greater than or equal to 0",
                0,
            )
        })
}

/// The start of `substr($string, -$count)`.
pub fn substr_from_end(string: &[u8], count: isize) -> usize {
    match usize::try_from(count) {
        // -0 is the start of the string
        Ok(0) => 0,
        Ok(count) => string.len().saturating_sub(count),
        Err(_) => count.unsigned_abs().min(string.len()),
    }
}

/// `preg_replace('/\s+/', ' ', $string)`.
pub fn collapse_whitespace(string: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(string.len());
    for run in string.chunk_by(|a, b| is_space(*a) == is_space(*b)) {
        if is_space(run[0]) {
            result.push(b' ');
        } else {
            result.extend_from_slice(run);
        }
    }
    result
}

/// `str_replace($byte, $replace, $string)` of one byte.
pub fn replace(string: &[u8], byte: u8, replace: &[u8]) -> Vec<u8> {
    string
        .split(|b| *b == byte)
        .collect::<Vec<_>>()
        .join(replace)
}

/// PHP's `get_html_translation_table(HTML_ENTITIES)` for `ENT_COMPAT`.
fn entities() -> &'static HashMap<char, &'static str> {
    static TABLE: OnceLock<HashMap<char, &str>> = OnceLock::new();
    TABLE.get_or_init(|| {
        include_str!("html401_entities.tsv")
            .lines()
            .filter_map(|line| {
                let (code, entity) = line.split_once('\t')?;
                let code = u32::from_str_radix(code, 16).ok()?;
                Some((char::from_u32(code)?, entity))
            })
            .collect()
    })
}

/// `htmlentities($string, ENT_COMPAT | ENT_IGNORE, 'UTF-8')`: bytes that
/// are not UTF-8 are left out.
pub fn htmlentities(string: &[u8]) -> Vec<u8> {
    let table = entities();
    let mut result = String::with_capacity(string.len());
    for c in string.utf8_chunks().flat_map(|chunk| chunk.valid().chars()) {
        match table.get(&c) {
            Some(entity) => result.push_str(entity),
            None => result.push(c),
        }
    }
    result.into_bytes()
}
