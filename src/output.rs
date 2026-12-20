//! 输出层：把 DiffResult 渲染成文本（git 风格 +/-）或 JSON。

use crate::diff::DiffResult;

pub fn render_text(r: &DiffResult) -> String {
    let mut out = String::new();
    if r.columns_changed {
        out.push_str("# 列结构变化\n");
        out.push_str(&format!("#   old: {}\n", r.columns_a.join(", ")));
        out.push_str(&format!("#   new: {}\n", r.columns_b.join(", ")));
    }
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