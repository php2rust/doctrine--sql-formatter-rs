//! `SqlFormatterTest`, with upstream's data files in `tests/fixtures/`.
//!
//! Upstream: doctrine/sql-formatter tests/SqlFormatterTest.php

use php2rust_doctrine_sql_formatter::{
    CliHighlighter, HtmlHighlighter, NullHighlighter, SqlFormatter,
};

/// The file's sections (`fileSqlData()`).
fn sections(contents: &'static str) -> Vec<&'static str> {
    contents.trim_end_matches('\n').split("\n---\n").collect()
}

/// `fileDataProvider($file)`: each section with its SQL.
fn file_data_provider(contents: &'static str) -> Vec<(&'static str, &'static str)> {
    let sql = sections(include_str!("fixtures/sql.sql"));
    let data = sections(contents);
    assert_eq!(
        sql.len(),
        data.len(),
        "the file and sql.sql should have the same number of sections"
    );
    sql.into_iter().zip(data).collect()
}

/// `setUp()`: not in CLI mode.
fn formatter() -> SqlFormatter {
    SqlFormatter::new(HtmlHighlighter::default())
}

#[test]
fn testFormatHighlight() {
    for (sql, html) in file_data_provider(include_str!("fixtures/format-highlight.html")) {
        assert_eq!(formatter().format(sql).unwrap(), html);
    }
}

fn test_format(sql: &str, html: &str) {
    let formatter = SqlFormatter::new(NullHighlighter);
    let actual = formatter.format(sql).unwrap();
    // Not assert_eq!: testFormatLongConcat's strings are long
    assert!(actual == html, "{sql:.200}\n{actual:.2000}");
}

#[test]
fn testFormat() {
    for (sql, html) in file_data_provider(include_str!("fixtures/format.txt")) {
        test_format(sql, html);
    }
}

#[test]
fn testHighlight() {
    for (sql, html) in file_data_provider(include_str!("fixtures/highlight.html")) {
        assert_eq!(formatter().highlight(sql), html);
    }
}

#[test]
fn testHighlightBinary() {
    let binary = 0xed18_0e98_a47a_45b3_bdd3_04b7_98bc_5797_u128.to_be_bytes();
    let sql = [b"SELECT \"", &binary[..], b"\" AS BINARY"].concat();

    // this is what gets written as string
    let binary_data = "&quot;\x18\x0e\x7a\x45\x04\x57&quot;";

    let html = format!(
        "<pre style=\"color: black; background-color: white;\">\
         <span style=\"font-weight:bold;\">SELECT</span> <span style=\"color: blue;\">\
         {binary_data}\
         </span> <span style=\"font-weight:bold;\">AS</span> <span style=\"font-weight:bold;\">BINARY</span></pre>"
    );

    assert_eq!(formatter().highlight(sql), html.as_str());
}

#[test]
fn testCliHighlight() {
    let formatter = SqlFormatter::new(CliHighlighter::default());
    for (sql, html) in file_data_provider(include_str!("fixtures/clihighlight.txt")) {
        assert_eq!(
            formatter.format(sql).unwrap(),
            format!("{html}\n").as_str(),
            "{sql}"
        );
    }
}

#[test]
fn testCompress() {
    for (sql, html) in file_data_provider(include_str!("fixtures/compress.txt")) {
        assert_eq!(formatter().compress(sql), html);
    }
}

#[test]
fn testUsePre() {
    let formatter = SqlFormatter::new(HtmlHighlighter::new([], false));
    assert_eq!(
        formatter.highlight("test"),
        r#"<span style="color: #333;">test</span>"#
    );

    let formatter = SqlFormatter::new(HtmlHighlighter::new([], true));
    assert_eq!(
        formatter.highlight("test"),
        "<pre style=\"color: black; background-color: white;\">\
         <span style=\"color: #333;\">test</span></pre>"
    );
}

#[test]
fn testFormatLongConcat() {
    let sql_parts: Vec<String> = (0..20_000)
        .map(|i| format!("cast('foo{i}' as blob)"))
        .collect();

    let in_concat = format!("concat({})", sql_parts.join(", "));
    let out_concat = format!("concat(\n      {}\n    )", sql_parts.join(",\n      "));

    test_format(
        &format!("select iif({in_concat} = {in_concat}, 10, 20) x"),
        &format!("select\n  iif(\n    {out_concat} = {out_concat},\n    10,\n    20\n  ) x"),
    );
}
