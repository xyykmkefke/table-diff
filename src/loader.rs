//! 读取层：把 CSV / SQLite 统一读成内存表 `Table`。

use anyhow::{Context, Result};
use std::path::Path;

/// 统一的二维表：列名 + 行（所有单元格以字符串表示，M1 阶段统一为文本比较）。
#[derive(Debug, Clone)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// 按扩展名分派读取；SQLite 需要 `table` 指定表名。
pub fn load(path: &Path, table: Option<&str>) -> Result<Table> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "csv" | "tsv" => load_csv(path),
        "db" | "sqlite" | "sqlite3" => load_sqlite(path, table),
        other => anyhow::bail!("unsupported file extension: '{other}' (支持 csv/tsv/sqlite)"),
    }
}

fn load_csv(path: &Path) -> Result<Table> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(path)
        .with_context(|| format!("open csv {}", path.display()))?;
    let columns: Vec<String> = rdr
        .headers()
        .with_context(|| format!("read csv header {}", path.display()))?
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut rows = Vec::new();
    for rec in rdr.records() {
        let rec = rec.with_context(|| format!("read csv record in {}", path.display()))?;
        rows.push(rec.iter().map(|s| s.to_string()).collect());
    }
    Ok(Table { columns, rows })
}

fn load_sqlite(path: &Path, table: Option<&str>) -> Result<Table> {
    let table = table.context("SQLite 输入需要 --table <表名>")?;
    let conn = rusqlite::Connection::open(path)
        .with_context(|| format!("open sqlite {}", path.display()))?;
    let sql = format!("SELECT * FROM \"{}\"", table.replace('"', "\"\""));
    let mut stmt = conn
        .prepare(&sql)
        .with_context(|| format!("prepare query on table '{table}'"))?;
    let columns: Vec<String> = stmt
        .column_names()
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut rows = Vec::new();
    let mut q = stmt.query([])?;
    while let Some(row) = q.next()? {
        let mut vals = Vec::with_capacity(columns.len());
        for i in 0..columns.len() {
            let v = row.get_ref(i)?;
            let s = match v {
                rusqlite::types::ValueRef::Null => String::new(),
                rusqlite::types::ValueRef::Integer(n) => n.to_string(),
                rusqlite::types::ValueRef::Real(f) => f.to_string(),
                rusqlite::types::ValueRef::Text(t) => String::from_utf8_lossy(t).to_string(),
                rusqlite::types::ValueRef::Blob(b) => format!("<blob {} bytes>", b.len()),
            };
            vals.push(s);
        }
        rows.push(vals);
    }
    Ok(Table { columns, rows })
}