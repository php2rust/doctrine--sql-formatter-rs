//! The integration tests, one binary (Cargo.toml).
//!
//! Upstream: none

#![allow(non_snake_case, reason = "upstream's test names")]

mod custom_highlighter;
mod program;
mod reserved_keywords;
mod sql_formatter_recorded;
mod sql_formatter_test;
mod tokenizer_test;
