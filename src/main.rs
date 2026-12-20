use anyhow::Result;
use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Copy, Clone, ValueEnum)]
enum Format {
    Text,
    Json,
}

/// Diff two tabular files (CSV / JSONL / Parquet / Excel / SQLite) and report changes.
#[derive(Parser)]
#[command(
    name = "table-diff",
    version,
    about = "Diff two tabular files (CSV/JSONL/Parquet/Excel/SQLite)"
)]
struct Cli {
    /// Old file (csv/tsv/jsonl/ndjson/parquet/xlsx/xls/sqlite)
    old: PathBuf,
    /// New file
    new: PathBuf,
    /// Table name (required for SQLite input)
    #[arg(long)]
    table: Option<String>,
    /// Excel worksheet name (default: first sheet)
    #[arg(long)]
    sheet: Option<String>,
    /// List worksheet names of the old Excel file, then exit
    #[arg(long)]
    list_sheets: bool,
    /// Primary key column: enable key-aligned cell-level diff
    #[arg(long)]
    key: Option<String>,
    /// Output format (ignored when --gui)
    #[arg(long, value_enum, default_value = "text")]
    format: Format,
    /// Launch GUI (row-level; combine with --key for cell-level highlight)
    #[arg(long)]
    gui: bool,
}

fn main() -> ExitCode {
    match run() {
        // 退出码：0=无差异，1=有差异，2=错误
        Ok(has_diff) => {
            if has_diff {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool> {
    let cli = Cli::parse();

    if cli.list_sheets {
        for name in table_diff::loader::list_sheets(&cli.old)? {
            println!("{name}");
        }
        return Ok(false);
    }

    let a = table_diff::loader::load(&cli.old, cli.table.as_deref(), cli.sheet.as_deref())?;
    let b = table_diff::loader::load(&cli.new, cli.table.as_deref(), cli.sheet.as_deref())?;

    if cli.gui {
        if let Some(key) = &cli.key {
            let kd = table_diff::diff::diff_by_key(&a, &b, key)?;
            if let Err(e) = table_diff::gui::run_key(a, b, kd) {
                anyhow::bail!("gui error: {e}");
            }
        } else {
            let d = table_diff::diff::diff(&a, &b);
            if let Err(e) = table_diff::gui::run(a, b, d) {
                anyhow::bail!("gui error: {e}");
            }
        }
        return Ok(false);
    }

    if let Some(key) = &cli.key {
        let kd = table_diff::diff::diff_by_key(&a, &b, key)?;
        let has = !kd.added_rows.is_empty()
            || !kd.removed_rows.is_empty()
            || !kd.changed_cells.is_empty()
            || !kd.column_diff.added.is_empty()
            || !kd.column_diff.removed.is_empty();
        match cli.format {
            Format::Text => print!("{}", table_diff::output::render_key_text(&kd)),
            Format::Json => println!("{}", table_diff::output::render_key_json(&kd)),
        }
        return Ok(has);
    }

    let d = table_diff::diff::diff(&a, &b);
    let has_diff = !d.added.is_empty() || !d.removed.is_empty() || d.columns_changed;
    match cli.format {
        Format::Text => print!("{}", table_diff::output::render_text(&d)),
        Format::Json => println!("{}", table_diff::output::render_json(&d)),
    }
    Ok(has_diff)
}
