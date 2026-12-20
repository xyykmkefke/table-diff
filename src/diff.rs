//! 差异层：行级 diff（保留顺序，类似 git diff 的 +/- 语义）。

use crate::loader::Table;
use serde::Serialize;
use similar::{ChangeTag, TextDiff};

/// 单行变化。
#[derive(Debug, Serialize)]
pub struct RowChange {
    /// "+" 新增 / "-" 删除
    pub sign: String,
    /// 该行在其所属文件内的行号（1-based）
    pub line_no: usize,
    pub row: Vec<String>,
}

/// 差异结果。
#[derive(Debug, Serialize)]
pub struct DiffResult {
    pub columns_a: Vec<String>,
    pub columns_b: Vec<String>,
    pub columns_changed: bool,
    pub added: Vec<RowChange>,
    pub removed: Vec<RowChange>,
    pub unchanged: usize,
}

fn join_rows(rows: &[Vec<String>]) -> String {
    rows.iter()
        .map(|r| r.join("\u{1f}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 对两张表做行级差异比较。行内容按单元格拼接为键，顺序敏感（LCS）。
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

    DiffResult {
        columns_a: a.columns.clone(),
        columns_b: b.columns.clone(),
        columns_changed: a.columns != b.columns,
        added,
        removed,
        unchanged,
    }
}