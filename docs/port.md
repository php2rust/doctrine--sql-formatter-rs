# Doctrine SqlFormatter

Private workspace crate: a port of `doctrine/sql-formatter` 1.5.4
(`9563949f`). MIT; source and tests copyright Jeremy Dorn and the Doctrine
Project. Unofficial, not affiliated with or endorsed by Doctrine.

```rust
use php2rust_doctrine_sql_formatter::{HtmlHighlighter, NullHighlighter, SqlFormatter};

let text = SqlFormatter::new(NullHighlighter).format("SELECT * FROM users")?;
let html = SqlFormatter::new(HtmlHighlighter::default()).highlight("SELECT 1");
```

| Contract | Source | Evidence |
|---|---|---|
| `SqlFormatter`: `format()`, `highlight()`, `compress()` | `src/SqlFormatter.php` | SqlFormatterTest 8 of 8 with upstream's data files; recordings |
| `Tokenizer`: the token types, in the order of upstream's regular expression, and its word lists | `src/Tokenizer.php` | TokenizerTest 6 of 6; recordings |
| `Token`, `Cursor` | `src/Token.php`, `src/Cursor.php` | through the two above |
| `Highlighter`, `CliHighlighter`, `HtmlHighlighter`, `NullHighlighter` | `src/*Highlighter.php` | SqlFormatterTest; recordings |
| the `sql-formatter` program: the first argument or the standard input | `bin/sql-formatter` | none |

The recordings (`tests/data/sql_formatter.json`,
`oracle/recorders/sql_formatter.php`) are what PHP 8.4.27 does with more than
500 SQL strings at the edges of the tokenizer: its tokens, the formatted
text with each highlighter, the highlighted and the compressed SQL.

Differences:

- The tokenizer is one function per alternative of upstream's regular
  expression, not the expression: `php2rust-regex` has no subroutine calls,
  and this needs no regular expression crate. PHP's
  `pcre.backtrack_limit` does not apply.
- `format()` returns a `Result`: PHP throws a `ValueError` from
  `str_repeat()` for SQL that ends more blocks than it starts (`x END`).
- SQL is bytes, as in PHP; results are `PhpString`.
- `new SqlFormatter()` without a highlighter takes the one of the `cli`
  SAPI (`SqlFormatter::default()`): a Rust program has no other. A web
  application passes a `HtmlHighlighter`.
- The styles of a highlighter have the enum `Highlight` as keys; PHP
  ignores the keys it does not know.
