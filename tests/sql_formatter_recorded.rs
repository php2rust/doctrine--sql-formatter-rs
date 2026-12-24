//! What PHP 8.4.27 does with 500 SQL strings at the edges of the
//! tokenizer (`tests/data/sql_formatter.json`,
//! `oracle/recorders/sql_formatter.php`).
//!
//! Upstream: none

use php2rs_compatibility_tools::value::json::decode_assoc;
use php2rs_compatibility_tools::value::{Key, PhpString, Thrown, Value, ops};
use php2rs_doctrine_sql_formatter::{
    CliHighlighter, HtmlHighlighter, NullHighlighter, SqlFormatter, Tokenizer,
};

fn get(value: &Value, key: impl Into<Key>) -> Option<&Value> {
    match value {
        Value::Array(array) => array.get(&key.into()),
        _ => None,
    }
}

fn values(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(array) => array.values().collect(),
        _ => panic!("not an array: {value:?}"),
    }
}

fn text(value: &Value) -> String {
    match value {
        Value::String(string) => string.to_string(),
        _ => panic!("not a string: {value:?}"),
    }
}

/// `hex2bin()`.
fn bytes(value: Option<&Value>) -> Vec<u8> {
    text(value.unwrap())
        .as_bytes()
        .chunks(2)
        .map(|digits| u8::from_str_radix(str::from_utf8(digits).unwrap(), 16).unwrap())
        .collect()
}

/// A recorded `format()`: its string, or the exception's class and message.
fn outcome(case: &Value, name: &str) -> Result<PhpString, (String, String)> {
    let recorded = get(case, name).unwrap();
    let Some(error) = get(recorded, "error") else {
        return Ok(bytes(get(recorded, "result")).into());
    };
    Err((text(get(error, 0).unwrap()), text(get(error, 1).unwrap())))
}

fn thrown(result: Result<PhpString, Thrown>) -> Result<PhpString, (String, String)> {
    result.map_err(|thrown| (thrown.class.clone(), thrown.message.to_string()))
}

#[test]
fn sql_formatter_gives_what_php_gives() {
    let cases = decode_assoc(include_bytes!("data/sql_formatter.json"), 512, false).unwrap();
    let null = SqlFormatter::new(NullHighlighter);
    let html = SqlFormatter::new(HtmlHighlighter::default());
    let cli = SqlFormatter::new(CliHighlighter::default());

    let cases = values(&cases);
    assert!(cases.len() > 500);
    for case in cases {
        let sql = bytes(get(case, "sql"));
        let shown = PhpString::from(sql.as_slice());

        let tokens: Vec<(i64, i64)> = Tokenizer::new()
            .tokenize(&sql)
            .iter()
            .map(|token| {
                let length = i64::try_from(token.value().len()).unwrap();
                (token.r#type() as i64, length)
            })
            .collect();
        let recorded: Vec<(i64, i64)> = values(get(case, "tokens").unwrap())
            .into_iter()
            .map(|token| {
                let int = |index: i64| ops::to_int(get(token, index).unwrap());
                (int(0), int(1))
            })
            .collect();
        assert_eq!(recorded, tokens, "tokens of {shown:?}");

        assert_eq!(
            outcome(case, "format"),
            thrown(null.format(&sql)),
            "{shown:?}"
        );
        assert_eq!(
            outcome(case, "indent"),
            thrown(null.format_with_indent(&sql, "    ")),
            "{shown:?}"
        );
        assert_eq!(
            outcome(case, "html"),
            thrown(html.format(&sql)),
            "{shown:?}"
        );
        assert_eq!(outcome(case, "cli"), thrown(cli.format(&sql)), "{shown:?}");
        assert_eq!(
            PhpString::from(bytes(get(case, "highlight"))),
            html.highlight(&sql),
            "{shown:?}"
        );
        assert_eq!(
            PhpString::from(bytes(get(case, "compress"))),
            null.compress(&sql),
            "{shown:?}"
        );
    }
}
