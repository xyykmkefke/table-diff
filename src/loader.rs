//! 读取层：把 CSV/TSV/JSONL/Parquet/Excel/SQLite 统一读成内存表 `Table`。

use anyhow::{Context, Result};
use std::path::Path;

/// 统一的二维表：列名 + 行（所有单元格以字符串表示，统一按文本比较）。
#[derive(Debug, Clone)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// 按扩展名分派读取。SQLite 需 `table`，Excel 可用 `sheet`（默认第一个工作表）。
pub fn load(path: &Path, table: Option<&str>, sheet: Option<&str>) -> Result<Table> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "csv" | "tsv" => load_csv(path),
        "jsonl" | "ndjson" => load_ndjson(path),
        "parquet" | "pq" => load_parquet(path),
        "xlsx" | "xlsm" | "xlsb" | "xls" | "ods" => load_excel(path, sheet),
        "db" | "sqlite" | "sqlite3" => load_sqlite(path, table),
        other => anyhow::bail!(
            "unsupported file extension: '{other}' (支持 csv/tsv/jsonl/ndjson/parquet/xlsx/xls/sqlite)"
        ),
    }
}

/// 列出 Excel 工作簿的所有工作表名。
pub fn list_sheets(path: &Path) -> Result<Vec<String>> {
    use calamine::{open_workbook_auto, Reader};
    let wb = open_workbook_auto(path).with_context(|| format!("open excel {}", path.display()))?;
    Ok(wb.sheet_names().to_vec())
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

fn load_ndjson(path: &Path) -> Result<Table> {
    let content =
        std::fs::read_to_string(path).with_context(|| format!("read jsonl {}", path.display()))?;
    let mut columns: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut objects: Vec<serde_json::Map<String, serde_json::Value>> = Vec::new();
    for (ln, raw) in content.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(line)
            .with_context(|| format!("parse jsonl line {} in {}", ln + 1, path.display()))?;
        match v {
            serde_json::Value::Object(map) => {
                for k in map.keys() {
                    if seen.insert(k.clone()) {
                        columns.push(k.clone());
                    }
                }
                objects.push(map);
            }
            _ => anyhow::bail!("jsonl line {} is not a JSON object", ln + 1),
        }
    }
    let mut rows = Vec::with_capacity(objects.len());
    for map in &objects {
        let row = columns.iter().map(|c| cell_to_string(map.get(c))).collect();
        rows.push(row);
    }
    Ok(Table { columns, rows })
}

fn cell_to_string(v: Option<&serde_json::Value>) -> String {
    match v {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

fn load_parquet(path: &Path) -> Result<Table> {
    use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
    let file =
        std::fs::File::open(path).with_context(|| format!("open parquet {}", path.display()))?;
    let builder = ParquetRecordBatchReaderBuilder::try_new(file)
        .with_context(|| format!("read parquet {}", path.display()))?;
    let columns: Vec<String> = builder
        .schema()
        .fields()
        .iter()
        .map(|f| f.name().clone())
        .collect();
    let ncol = columns.len();
    let reader = builder.build().context("build parquet reader")?;
    let mut rows = Vec::new();
    for batch in reader {
        let batch = batch.context("read parquet batch")?;
        for r in 0..batch.num_rows() {
            let mut vals = Vec::with_capacity(ncol);
            for c in 0..batch.num_columns() {
                let col = batch.column(c);
                let s = arrow::util::display::array_value_to_string(col.as_ref(), r)
                    .unwrap_or_default();
                vals.push(s);
            }
            rows.push(vals);
        }
    }
    Ok(Table { columns, rows })
}

fn data_to_string(d: &calamine::Data) -> String {
    use calamine::Data;
    match d {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

fn load_excel(path: &Path, sheet: Option<&str>) -> Result<Table> {
    use calamine::{open_workbook_auto, Reader};
    let mut wb =
        open_workbook_auto(path).with_context(|| format!("open excel {}", path.display()))?;
    let names: Vec<String> = wb.sheet_names().to_vec();
    let sheet_name: String = match sheet {
        Some(s) => s.to_string(),
        None => {
            if names.len() > 1 {
                eprintln!(
                    "提示: 该 Excel 含多个工作表 {:?}，默认使用第一个 '{}'，可用 --sheet <名> 指定",
                    names,
                    names.first().cloned().unwrap_or_default()
                );
            }
            names.first().cloned().context("excel has no worksheet")?
        }
    };
    let range = wb
        .worksheet_range(&sheet_name)
        .with_context(|| format!("read excel sheet '{sheet_name}'"))?;
    let mut iter = range.rows();
    let columns: Vec<String> = match iter.next() {
        Some(h) => h.iter().map(data_to_string).collect(),
        None => {
            return Ok(Table {
                columns: Vec::new(),
                rows: Vec::new(),
            })
        }
    };
    let mut rows = Vec::new();
    for r in iter {
        rows.push(r.iter().map(data_to_string).collect());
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
    let columns: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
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
