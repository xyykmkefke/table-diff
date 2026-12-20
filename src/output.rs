//! 输出层：把 DiffResult / KeyDiffResult 渲染成文本（git 风格）或 JSON。

use crate::diff::{ColumnDiff, DiffResult, KeyDiffResult};

fn column_block(a: &[String], b: &[String], cd: &ColumnDiff) -> String {
    let mut s = String::new();
    if cd.added.is_empty() && cd.removed.is_empty() && !cd.order_changed {
        return s;
    }
    s.push_str("# 列结构变化\n");
    if !cd.added.is_empty() {
        s.push_str(&format!("#   + 新增列: {}\n", cd.added.join(", ")));
    }
    if !cd.removed.is_empty() {
        s.push_str(&format!("#   - 删除列: {}\n", cd.removed.join(", ")));
    }
    if cd.order_changed {
        s.push_str("#   ~ 列顺序变化\n");
    }
    s.push_str(&format!("#   old: [{}]\n", a.join(", ")));
    s.push_str(&format!("#   new: [{}]\n", b.join(", ")));
    s
}

pub fn render_text(r: &DiffResult) -> String {
    let mut out = column_block(&r.columns_a, &r.columns_b, &r.column_diff);
    for c in &r.removed {
        out.push_str(&format!("- [{}] {}\n", c.line_no, c.row.join(" | ")));
    }
    for c in &r.added {
        out.push_str(&format!("+ [{}] {}\n", c.line_no, c.row.join(" | ")));
    }
    out.push_str(&format!(
        "\n{} 行新增, {} 行删除, {} 行未变\n",
        r.added.len(),
        r.removed.len(),
        r.unchanged
    ));
    out
}

pub fn render_json(r: &DiffResult) -> String {
    serde_json::to_string_pretty(r).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
}

pub fn render_key_text(r: &KeyDiffResult) -> String {
    let mut out = column_block(&r.columns_a, &r.columns_b, &r.column_diff);
    out.push_str(&format!("# 主键: {}\n", r.key_column));
    for row in &r.removed_rows {
        out.push_str(&format!("- [删除] {}\n", row.join(" | ")));
    }
    for row in &r.added_rows {
        out.push_str(&format!("+ [新增] {}\n", row.join(" | ")));
    }
    for c in &r.changed_cells {
        out.push_str(&format!(
            "~ [改] key={} {}: {} -> {}\n",
            c.key, c.column, c.old, c.new
        ));
    }
    out.push_str(&format!(
        "\n{} 行新增, {} 行删除, {} 个单元格变更, {} 行未变\n",
        r.added_rows.len(),
        r.removed_rows.len(),
        r.changed_cells.len(),
        r.unchanged_rows
    ));
    out
}

pub fn render_key_json(r: &KeyDiffResult) -> String {
    serde_json::to_string_pretty(r).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
}
