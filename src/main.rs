// SPDX-FileCopyrightText: 2026 Ingo Ruhnke <grumbel@gmail.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use clap::Parser;
use colored::*;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, Result};
use std::path::PathBuf;
use std::process::ExitCode;
use unicode_width::UnicodeWidthStr;

#[derive(Parser, Debug)]
#[command(
    name = "sqlite-peek",
    author,
    version,
    about = "Quick SQLite overview CLI tool",
    long_about = None
)]
struct Args {
    /// Path to the .sqlite / .db file
    #[arg(required = true)]
    db_path: PathBuf,

    /// Optional target table or view to inspect in full
    #[arg()]
    table_name: Option<String>,

    /// Max sample rows per table/view in overview mode
    #[arg(short, long, default_value_t = 3)]
    rows: usize,

    /// Max column width for data cells before truncating with '…' in overview mode
    #[arg(short, long, default_value_t = 20)]
    max_col_width: usize,

    /// Disable colored output
    #[arg(long, default_value_t = false)]
    no_color: bool,
}

struct ColumnInfo {
    name: String,
    data_type: String,
    notnull: bool,
    pk: bool,
}

struct ForeignKeyInfo {
    from: String,
    to_table: String,
    to_col: String,
}

struct IndexInfo {
    name: String,
    unique: bool,
    columns: Vec<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{} {}", "Error:".red().bold(), err);
            ExitCode::FAILURE
        }
    }
}

fn run() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.no_color {
        colored::control::set_override(false);
    }

    let conn = Connection::open(&args.db_path)?;

    if let Some(target) = &args.table_name {
        render_single_relation(&conn, target)?;
    } else {
        render_database_overview(&conn, &args)?;
    }

    Ok(())
}

/// Quote an SQLite identifier (table/column name) safely for use in SQL.
fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// Pad `s` on the right to at least `width` visible columns (Unicode width).
/// Color/ANSI must be applied *after* padding so alignment stays correct.
fn pad_right(s: &str, width: usize) -> String {
    let w = unicode_width(s);
    if w >= width {
        s.to_string()
    } else {
        let mut out = String::with_capacity(s.len() + (width - w));
        out.push_str(s);
        out.push_str(&" ".repeat(width - w));
        out
    }
}

fn list_master_names(conn: &Connection, object_type: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master
         WHERE type = ?1 AND name NOT LIKE 'sqlite_%'
         ORDER BY name ASC;",
    )?;
    let names = stmt
        .query_map([object_type], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(names)
}

fn count_rows(conn: &Connection, name: &str) -> Result<usize> {
    let q = format!("SELECT COUNT(*) FROM {}", quote_ident(name));
    conn.query_row(&q, [], |r| r.get::<_, i64>(0))
        .map(|n| n as usize)
}

fn render_database_overview(conn: &Connection, args: &Args) -> Result<()> {
    println!(
        "\n{} {}\n",
        "Database:".bold(),
        args.db_path.display().to_string().cyan()
    );

    let tables = list_master_names(conn, "table")?;
    let views = list_master_names(conn, "view")?;

    if tables.is_empty() && views.is_empty() {
        println!(
            "{}",
            "No user tables or views found in database.".yellow()
        );
        return Ok(());
    }

    if !tables.is_empty() {
        println!("{}", "Tables".bold());
        println!("{}", "─".repeat(40).dimmed());
        print_name_counts(conn, &tables)?;
        println!();
    }

    if !views.is_empty() {
        println!("{}", "Views".bold());
        println!("{}", "─".repeat(40).dimmed());
        print_name_counts(conn, &views)?;
        println!();
    }

    for table in &tables {
        print_relation_section(conn, table, "table", args)?;
    }

    for view in &views {
        print_relation_section(conn, view, "view", args)?;
    }

    Ok(())
}

fn print_name_counts(conn: &Connection, names: &[String]) -> Result<()> {
    let mut counts: Vec<(&String, usize)> = Vec::with_capacity(names.len());
    let mut max_name_len = 0usize;

    for name in names {
        let count = count_rows(conn, name)?;
        counts.push((name, count));
        max_name_len = max_name_len.max(unicode_width(name));
    }

    for (name, count) in &counts {
        println!(
            "{}  {}",
            pad_right(name, max_name_len).bold().blue(),
            format_number(*count).yellow()
        );
    }
    Ok(())
}

fn print_relation_section(
    conn: &Connection,
    name: &str,
    kind: &str,
    args: &Args,
) -> Result<()> {
    let title = if kind == "view" {
        format!("{} {}", name, "(view)".dimmed())
    } else {
        name.to_string()
    };
    println!("{}", title.bold().underline());

    let columns = fetch_columns(conn, name)?;
    let fks = if kind == "table" {
        fetch_foreign_keys(conn, name)?
    } else {
        Vec::new()
    };
    let indexes = if kind == "table" {
        fetch_indexes(conn, name)?
    } else {
        Vec::new()
    };

    print_schema_details(&columns, &fks);
    if !indexes.is_empty() {
        print_indexes(&indexes);
    }
    println!();

    if args.rows > 0 && !columns.is_empty() {
        let sample_query = format!(
            "SELECT * FROM {} LIMIT {}",
            quote_ident(name),
            args.rows
        );
        render_data_table(conn, &columns, &sample_query, Some(args.max_col_width))?;

        let total_rows = count_rows(conn, name)?;
        if total_rows > args.rows {
            println!("  {}", "…".dimmed());
        }
    }
    println!();
    Ok(())
}

fn render_single_relation(
    conn: &Connection,
    name: &str,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let kind: Option<String> = conn
        .query_row(
            "SELECT type FROM sqlite_master WHERE name = ?1 AND type IN ('table', 'view');",
            [name],
            |r| r.get(0),
        )
        .optional()?;

    let Some(kind) = kind else {
        return Err(format!(
            "Table or view '{}' does not exist in database.",
            name
        )
        .into());
    };

    let total_rows = count_rows(conn, name)?;
    let kind_label = if kind == "view" { "View:" } else { "Table:" };

    println!(
        "\n{} {}  {}",
        kind_label.bold(),
        name.bold().blue().underline(),
        format_number(total_rows).yellow()
    );

    let columns = fetch_columns(conn, name)?;
    let fks = if kind == "table" {
        fetch_foreign_keys(conn, name)?
    } else {
        Vec::new()
    };
    let indexes = if kind == "table" {
        fetch_indexes(conn, name)?
    } else {
        Vec::new()
    };

    println!("\n{}", "Schema".bold());
    println!("{}", "─".repeat(40).dimmed());
    print_schema_details(&columns, &fks);
    if !indexes.is_empty() {
        println!();
        print_indexes(&indexes);
    }

    println!("\n{}", "Data".bold());
    println!("{}", "─".repeat(40).dimmed());

    let full_query = format!("SELECT * FROM {}", quote_ident(name));
    render_data_table(conn, &columns, &full_query, None)?;

    println!();
    Ok(())
}

fn print_schema_details(columns: &[ColumnInfo], fks: &[ForeignKeyInfo]) {
    if columns.is_empty() {
        println!("  {}", "(no columns)".italic().dimmed());
        return;
    }

    let max_col_name_len = columns
        .iter()
        .map(|c| unicode_width(&c.name))
        .max()
        .unwrap_or(10);

    let max_type_len = columns
        .iter()
        .map(|c| unicode_width(&c.data_type.to_uppercase()))
        .max()
        .unwrap_or(10);

    for col in columns {
        let mut meta = String::new();

        if col.pk {
            meta.push_str(&format!("  {}", "PK".bright_red().bold()));
        }

        if let Some(fk) = fks.iter().find(|k| k.from == col.name) {
            meta.push_str(&format!(
                "  {}",
                format!("→ {}.{}", fk.to_table, fk.to_col).bright_black()
            ));
        } else if col.notnull && !col.pk {
            meta.push_str(&format!("  {}", "NOT NULL".dimmed()));
        }

        let type_upper = col.data_type.to_uppercase();
        println!(
            "  {}  {}{}",
            pad_right(&col.name, max_col_name_len).green(),
            pad_right(&type_upper, max_type_len).cyan(),
            meta
        );
    }
}

fn print_indexes(indexes: &[IndexInfo]) {
    println!("  {}", "Indexes".bold().dimmed());
    for idx in indexes {
        let uniq = if idx.unique {
            " UNIQUE".yellow().to_string()
        } else {
            String::new()
        };
        let cols = idx.columns.join(", ");
        println!(
            "    {}{}  ({})",
            idx.name.bright_black(),
            uniq,
            cols.dimmed()
        );
    }
}

fn render_data_table(
    conn: &Connection,
    columns: &[ColumnInfo],
    query: &str,
    max_col_width: Option<usize>,
) -> Result<()> {
    let mut stmt = conn.prepare(query)?;

    let raw_rows: Vec<Vec<String>> = stmt
        .query_map([], |row| {
            let mut vec = Vec::with_capacity(columns.len());
            for i in 0..columns.len() {
                let val_ref = row.get_ref(i)?;
                vec.push(format_sqlite_val(val_ref));
            }
            Ok(vec)
        })?
        .collect::<Result<Vec<_>, _>>()?;

    if raw_rows.is_empty() {
        println!("  {}", "(No records found)".italic().dimmed());
        return Ok(());
    }

    let display_rows: Vec<Vec<String>> = raw_rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| match max_col_width {
                    Some(max_w) => truncate_str(cell, max_w),
                    None => cell.clone(),
                })
                .collect()
        })
        .collect();

    let mut widths: Vec<usize> = columns.iter().map(|c| unicode_width(&c.name)).collect();
    for row in &display_rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(unicode_width(cell));
        }
    }

    let mut header_str = String::from("  ");
    for (i, col) in columns.iter().enumerate() {
        header_str.push_str(&format!("{}  ", pad_right(&col.name, widths[i]).bold()));
    }
    println!("{}", header_str);

    let total_width: usize = widths.iter().sum::<usize>() + (widths.len() * 2);
    println!("  {}", "─".repeat(total_width).dimmed());

    for row in &display_rows {
        let mut row_str = String::from("  ");
        for (i, cell) in row.iter().enumerate() {
            row_str.push_str(&format!("{}  ", pad_cell(cell, widths[i])));
        }
        println!("{}", row_str);
    }

    Ok(())
}

/// Pad a cell that may already contain ANSI color codes (e.g. dimmed NULL).
fn pad_cell(cell: &str, width: usize) -> String {
    let visible = strip_ansi(cell);
    let w = unicode_width(&visible);
    if w >= width {
        cell.to_string()
    } else {
        format!("{}{}", cell, " ".repeat(width - w))
    }
}

/// Remove ANSI CSI sequences so width is measured on visible text only.
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for c2 in chars.by_ref() {
                    if c2.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn fetch_columns(conn: &Connection, table: &str) -> Result<Vec<ColumnInfo>> {
    let schema_query = format!("PRAGMA table_info({})", quote_ident(table));
    let mut schema_stmt = conn.prepare(&schema_query)?;
    let columns = schema_stmt
        .query_map([], |row| {
            Ok(ColumnInfo {
                name: row.get(1)?,
                data_type: row.get(2)?,
                notnull: row.get::<_, i64>(3)? != 0,
                pk: row.get::<_, i64>(5)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(columns)
}

fn fetch_foreign_keys(conn: &Connection, table: &str) -> Result<Vec<ForeignKeyInfo>> {
    let fk_query = format!("PRAGMA foreign_key_list({})", quote_ident(table));
    let mut fk_stmt = conn.prepare(&fk_query)?;
    let fks = fk_stmt
        .query_map([], |row| {
            Ok(ForeignKeyInfo {
                from: row.get(3)?,
                to_table: row.get(2)?,
                to_col: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(fks)
}

fn fetch_indexes(conn: &Connection, table: &str) -> Result<Vec<IndexInfo>> {
    let list_query = format!("PRAGMA index_list({})", quote_ident(table));
    let mut list_stmt = conn.prepare(&list_query)?;
    let raw: Vec<(String, bool)> = list_stmt
        .query_map([], |row| {
            // seq, name, unique, origin, partial
            Ok((row.get::<_, String>(1)?, row.get::<_, i64>(2)? != 0))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut indexes = Vec::with_capacity(raw.len());
    for (name, unique) in raw {
        // Skip auto-indexes from PRIMARY KEY / UNIQUE constraints if desired?
        // Keep them — they are useful schema info. SQLite names them sqlite_autoindex_*.
        let info_query = format!("PRAGMA index_info({})", quote_ident(&name));
        let mut info_stmt = conn.prepare(&info_query)?;
        let columns: Vec<String> = info_stmt
            .query_map([], |row| row.get::<_, String>(2))?
            .collect::<Result<Vec<_>, _>>()?;
        indexes.push(IndexInfo {
            name,
            unique,
            columns,
        });
    }
    Ok(indexes)
}

fn format_sqlite_val(val: ValueRef<'_>) -> String {
    match val {
        ValueRef::Null => "NULL".dimmed().to_string(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(r) => format!("{:.2}", r),
        ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
        ValueRef::Blob(b) => format!("<BLOB {}B>", b.len()),
    }
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if unicode_width(s) <= max_len {
        return s.to_string();
    }
    let mut current_width = 0;
    let mut result = String::new();
    for ch in s.chars() {
        let ch_w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1);
        if current_width + ch_w >= max_len {
            result.push('…');
            break;
        }
        result.push(ch);
        current_width += ch_w;
    }
    result
}

fn unicode_width(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

fn format_number(n: usize) -> String {
    let s = n.to_string();
    let mut result = String::new();
    let len = s.len();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            result.push(',');
        }
        result.push(ch);
    }
    format!("{} rows", result)
}

/// Optional query helper (rusqlite has OptionalExtension via trait in newer versions).
trait OptionalExt<T> {
    fn optional(self) -> Result<Option<T>>;
}

impl<T> OptionalExt<T> for Result<T> {
    fn optional(self) -> Result<Option<T>> {
        match self {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_ident_escapes_embedded_quotes() {
        assert_eq!(quote_ident("users"), "\"users\"");
        assert_eq!(quote_ident("weird\"name"), "\"weird\"\"name\"");
    }

    #[test]
    fn format_number_groups_thousands() {
        assert_eq!(format_number(0), "0 rows");
        assert_eq!(format_number(999), "999 rows");
        assert_eq!(format_number(1_000), "1,000 rows");
        assert_eq!(format_number(1_234_567), "1,234,567 rows");
    }

    #[test]
    fn truncate_str_respects_unicode_width() {
        assert_eq!(truncate_str("hello", 10), "hello");
        assert_eq!(truncate_str("hello world", 5), "hell…");
    }

    #[test]
    fn pad_right_uses_visible_width() {
        assert_eq!(pad_right("ab", 5), "ab   ");
        assert_eq!(pad_right("abcd", 3), "abcd");
    }

    #[test]
    fn strip_ansi_removes_csi() {
        let colored = "NULL".dimmed().to_string();
        assert_eq!(strip_ansi(&colored), "NULL");
        assert_eq!(unicode_width(&strip_ansi(&colored)), 4);
    }

    #[test]
    fn pad_cell_ignores_ansi_in_width() {
        let colored = "NULL".dimmed().to_string();
        let padded = pad_cell(&colored, 6);
        assert_eq!(strip_ansi(&padded), "NULL  ");
        assert!(padded.contains("NULL"));
    }
}
