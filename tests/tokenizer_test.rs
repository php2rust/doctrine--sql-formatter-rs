//! `TokenizerTest`.
//!
//! Upstream: doctrine/sql-formatter tests/TokenizerTest.php

use std::collections::BTreeSet;

use php2rust_doctrine_sql_formatter::tokenizer::keywords::{
    FUNCTIONS, RESERVED, RESERVED_NEWLINE, RESERVED_TOPLEVEL,
};
use php2rust_doctrine_sql_formatter::{Token, TokenType, Tokenizer};

use crate::reserved_keywords::{
    KEYWORDS_RESERVED_MARIADB, KEYWORDS_RESERVED_MSSQL, KEYWORDS_RESERVED_MYSQL,
    KEYWORDS_RESERVED_ORACLE, KEYWORDS_RESERVED_POSTGRESQL, KEYWORDS_RESERVED_SQL2023,
    KEYWORDS_RESERVED_SQLITE,
};

#[test]
fn testInternalKeywordListsAreSortedForEasierMaintenance() {
    for list in [
        RESERVED,
        RESERVED_TOPLEVEL,
        RESERVED_NEWLINE,
        FUNCTIONS,
        KEYWORDS_RESERVED_MARIADB,
        KEYWORDS_RESERVED_MSSQL,
        KEYWORDS_RESERVED_MYSQL,
        KEYWORDS_RESERVED_ORACLE,
        KEYWORDS_RESERVED_POSTGRESQL,
        KEYWORDS_RESERVED_SQL2023,
        KEYWORDS_RESERVED_SQLITE,
    ] {
        let mut list_sorted = list.to_vec();
        list_sorted.sort_unstable();

        assert_eq!(list_sorted, list);
    }
}

#[test]
fn testKeywordsAreSingleUpperWord() {
    let kws_diff: Vec<_> = RESERVED
        .iter()
        .chain(FUNCTIONS)
        .filter(|v| {
            v.is_empty()
                || !v
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        })
        .collect();

    assert!(kws_diff.is_empty(), "{kws_diff:?}");
}

#[test]
fn testKeywordsAreDisjunctive() {
    let mut unique = BTreeSet::new();
    let repeated: Vec<_> = RESERVED
        .iter()
        .chain(FUNCTIONS)
        .filter(|keyword| !unique.insert(**keyword))
        .collect();

    assert!(repeated.is_empty(), "{repeated:?}");
}

#[test]
fn testKeywordsReservedContainAllIntersectedReservedKeywords() {
    let missing: Vec<_> = KEYWORDS_RESERVED_MARIADB
        .iter()
        .filter(|keyword| {
            [
                KEYWORDS_RESERVED_MSSQL,
                KEYWORDS_RESERVED_MYSQL,
                KEYWORDS_RESERVED_ORACLE,
                KEYWORDS_RESERVED_POSTGRESQL,
                KEYWORDS_RESERVED_SQL2023,
                KEYWORDS_RESERVED_SQLITE,
            ]
            .iter()
            .all(|list| list.contains(keyword))
        })
        .filter(|keyword| !RESERVED.contains(keyword))
        .collect();

    assert!(missing.is_empty(), "{missing:?}");
}

/// `testTokenize($expectedTokens, $sql)`.
fn test_tokenize(expected: &[(TokenType, &str)], sql: &str) {
    let expected: Vec<Token> = expected
        .iter()
        .map(|(r#type, value)| Token::new(*r#type, *value))
        .collect();
    let tokens = Tokenizer::new().tokenize(sql.as_bytes());
    // Not assert_eq!: testTokenizeLongConcat has many tokens
    let differs = expected.iter().zip(&tokens).find(|(a, b)| a != b);
    assert!(
        expected == tokens,
        "{sql:.200}: {} tokens, {} expected; {differs:?}",
        tokens.len(),
        expected.len()
    );
}

#[test]
fn testTokenize() {
    use TokenType::{
        BlockComment, Boundary, Number, Quote, Reserved, ReservedToplevel, Whitespace, Word,
    };

    // empty
    test_tokenize(&[], "");

    // basic
    test_tokenize(
        &[
            (ReservedToplevel, "select"),
            (Whitespace, " "),
            (Number, "1"),
        ],
        "select 1",
    );

    // there are no regressions
    test_tokenize(&[(Boundary, "*"), (Boundary, "/")], "*/");

    // unclosed quoted string
    test_tokenize(&[(Quote, "'foo...")], "'foo...");

    // unclosed block comment
    test_tokenize(&[(BlockComment, "/* foo...")], "/* foo...");

    // PostgreSQL operator
    test_tokenize(
        &[
            (ReservedToplevel, "select"),
            (Whitespace, " "),
            (Word, "json"),
            (Whitespace, " "),
            (Boundary, "#"),
            (Boundary, ">"),
            (Whitespace, " "),
            (Reserved, "null"),
        ],
        "select json #> null",
    );
}

#[test]
fn testTokenizeLongConcat() {
    use TokenType::{Boundary, Number, Quote, Reserved, ReservedToplevel, Whitespace, Word};

    let quotes: Vec<String> = (0..20_000).map(|i| format!("'foo{i}'")).collect();
    let sql_parts: Vec<String> = quotes
        .iter()
        .map(|quote| format!("cast({quote} as blob)"))
        .collect();

    let concat = format!("concat({})", sql_parts.join(", "));
    let sql = format!("select iif({concat} = {concat}, 10, 20) x");

    let mut expected = vec![
        (ReservedToplevel, "select"),
        (Whitespace, " "),
        (Word, "iif"),
        (Boundary, "("),
    ];

    for j in 0..2 {
        if j != 0 {
            expected.extend([(Whitespace, " "), (Boundary, "="), (Whitespace, " ")]);
        }

        expected.extend([(Reserved, "concat"), (Boundary, "(")]);

        for (i, quote) in quotes.iter().enumerate() {
            if i != 0 {
                expected.extend([(Boundary, ","), (Whitespace, " ")]);
            }

            expected.extend([
                (Reserved, "cast"),
                (Boundary, "("),
                (Quote, quote.as_str()),
                (Whitespace, " "),
                (Reserved, "as"),
                (Whitespace, " "),
                (Reserved, "blob"),
                (Boundary, ")"),
            ]);
        }

        expected.push((Boundary, ")"));
    }

    expected.extend([
        (Boundary, ","),
        (Whitespace, " "),
        (Number, "10"),
        (Boundary, ","),
        (Whitespace, " "),
        (Number, "20"),
        (Boundary, ")"),
        (Whitespace, " "),
        (Word, "x"),
    ]);

    test_tokenize(&expected, &sql);
}
