//! 差异层：行级 diff（LCS）+ 主键对齐的单元格级 diff + 列结构差异。

use crate::loader::Table;
use serde::Serialize;
use similar::{ChangeTag, TextDiff};

#[derive(Debug, Serialize)]
pub struct RowChange {
    pub sign: String,
    pub line_no: usize,
    pub row: Vec<String>,
}

/// 列结构差异。
#[derive(Debug, Serialize)]
pub struct ColumnDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub order_changed: bool,
}

#[derive(Debug, Serialize)]
pub struct DiffResult {
    pub columns_a: Vec<String>,
    pub columns_b: Vec<String>,
    pub columns_changed: bool,
    pub column_diff: ColumnDiff,
    pub added: Vec<RowChange>,
    pub removed: Vec<RowChange>,
    pub unchanged: usize,
}

fn column_diff(a: &[String], b: &[String]) -> ColumnDiff {
    let set_a: std::collections::HashSet<&String> = a.iter().collect();
    let set_b: std::collections::HashSet<&String> = b.iter().collect();
    let added = b.iter().filter(|c| !set_a.contains(c)).cloned().collect();
    let removed = a.iter().filter(|c| !set_b.contains(c)).cloned().collect();
    let common_a: Vec<&String> = a.iter().filter(|c| set_b.contains(c)).collect();
    let common_b: Vec<&String> = b.iter().filter(|c| set_a.contains(c)).collect();
    ColumnDiff {
        added,
        removed,
        order_changed: common_a != common_b,
    }
}

fn join_rows(rows: &[Vec<String>]) -> String {
    rows.iter()
        .map(|r| r.join("\u{1f}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 行级差异（顺序敏感 LCS）。
pub fn diff(a: &Table, b: &Table) -> DiffResult {
    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut unchanged = 0usize;
    if !a.rows.is_empty() || !b.rows.is_empty() {
        let at = join_rows(&a.rows);
        let bt = join_rows(&b.rows);
        let d = TextDiff::from_lines(&at, &bt);
        for ch in d.iter_all_changes() {
            match ch.tag() {
                ChangeTag::Equal => unchanged += 1,
                ChangeTag::Insert => {
                    if let Some(i) = ch.new_index() {
                        if i < b.rows.len() {
                            added.push(RowChange {
                                sign: "+".to_string(),
                                line_no: i + 1,
                                row: b.rows[i].clone(),
                            });
                        }
                    }
                }
                ChangeTag::Delete => {
                    if let Some(i) = ch.old_index() {
                        if i < a.rows.len() {
                            removed.push(RowChange {
                                sign: "-".to_string(),
                                line_no: i + 1,
                                row: a.rows[i].clone(),
                            });
                        }
                    }
                }
            }
        }
    }
    let cd = column_diff(&a.columns, &b.columns);
    DiffResult {
        columns_a: a.columns.clone(),
        columns_b: b.columns.clone(),
        columns_changed: a.columns != b.columns,
        column_diff: cd,
        added,
        removed,
        unchanged,
    }
}

// ---------- 主键对齐的单元格级 diff ----------

#[derive(Debug, Serialize)]
pub struct CellChange {
    pub key: String,
    pub column: String,
    pub old: String,
    pub new: String,
}

#[derive(Debug, Serialize)]
pub struct KeyDiffResult {
    pub key_column: String,
    pub columns_a: Vec<String>,
    pub columns_b: Vec<String>,
    pub column_diff: ColumnDiff,
    pub added_rows: Vec<Vec<String>>,
    pub removed_rows: Vec<Vec<String>>,
    pub changed_cells: Vec<CellChange>,
    pub unchanged_rows: usize,
}

fn find_col(columns: &[String], name: &str) -> anyhow::Result<usize> {
    columns
        .iter()
        .position(|c| c == name)
        .ok_or_else(|| anyhow::anyhow!("主键列 '{name}' 不存在"))
}

/// 按主键对齐两张表：输出新增行、删除行、以及同主键行内的单元格变更。
pub fn diff_by_key(a: &Table, b: &Table, key: &str) -> anyhow::Result<KeyDiffResult> {
    use std::collections::HashMap;
    let ka = find_col(&a.columns, key)?;
    let kb = find_col(&b.columns, key)?;

    let mut map_a: HashMap<String, &Vec<String>> = HashMap::new();
    for r in &a.rows {
        if let Some(k) = r.get(ka) {
            map_a.entry(k.clone()).or_insert(r);
        }
    }
    let mut map_b: HashMap<String, &Vec<String>> = HashMap::new();
    for r in &b.rows {
        if let Some(k) = r.get(kb) {
            map_b.entry(k.clone()).or_insert(r);
        }
    }

    let mut col_idx_a: HashMap<&String, usize> = HashMap::new();
    for (i, c) in a.columns.iter().enumerate() {
        col_idx_a.insert(c, i);
    }
    let mut col_idx_b: HashMap<&String, usize> = HashMap::new();
    for (i, c) in b.columns.iter().enumerate() {
        col_idx_b.insert(c, i);
    }

    let mut added_rows = Vec::new();
    let mut removed_rows = Vec::new();
    let mut changed_cells = Vec::new();
    let mut unchanged_rows = 0usize;

    for (k, rb) in &map_b {
        if !map_a.contains_key(k) {
            added_rows.push((*rb).clone());
        }
    }
    for (k, ra) in &map_a {
        if !map_b.contains_key(k) {
            removed_rows.push((*ra).clone());
        }
    }
    for (k, ra) in &map_a {
        if let Some(rb) = map_b.get(k) {
            let mut any_change = false;
            for cname in &b.columns {
                if let (Some(&ia), Some(&ib)) = (col_idx_a.get(cname), col_idx_b.get(cname)) {
                    let va = ra.get(ia).cloned().unwrap_or_default();
                    let vb = rb.get(ib).cloned().unwrap_or_default();
                    if va != vb {
                        changed_cells.push(CellChange {
                            key: k.clone(),
                            column: cname.clone(),
                            old: va,
                            new: vb,
                        });
                        any_change = true;
                    }
                }
            }
            if !any_change {
                unchanged_rows += 1;
            }
        }
    }

    added_rows.sort();
    removed_rows.sort();
    changed_cells.sort_by_key(|x| (x.key.clone(), x.column.clone()));

    Ok(KeyDiffResult {
        key_column: key.to_string(),
        columns_a: a.columns.clone(),
        columns_b: b.columns.clone(),
        column_diff: column_diff(&a.columns, &b.columns),
        added_rows,
        removed_rows,
        changed_cells,
        unchanged_rows,
    })
}
