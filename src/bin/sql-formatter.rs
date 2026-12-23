//! Upstream's `bin/sql-formatter`: formats the SQL of the first argument,
//! or of the standard input, with the colours of a terminal.
//!
//! Upstream: none (`bin/sql-formatter`)

use std::error::Error;
use std::io::{self, Read as _, Write as _};
use std::{env, process};

use php2rust_doctrine_sql_formatter::SqlFormatter;

fn run() -> Result<(), Box<dyn Error>> {
    let sql = if let Some(sql) = env::args_os().nth(1) {
        sql.into_encoded_bytes()
    } else {
        let mut sql = Vec::new();
        io::stdin().read_to_end(&mut sql)?;
        sql
    };

    let formatted = SqlFormatter::default()
        .format(sql)
        .map_err(|thrown| format!("{}: {}", thrown.class, thrown.message))?;
    io::stdout().write_all(formatted.as_bytes())?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        let _ = writeln!(io::stderr(), "{error}");
        // PHP's exit status for an uncaught exception
        process::exit(255);
    }
}
