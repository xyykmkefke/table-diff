//! egui GUI：左右两栏（A=旧、B=新）虚拟表格 + 差异行高亮。

use crate::diff::DiffResult;
use crate::loader::Table;
use eframe::egui;
use egui::{Color32, RichText};
use egui_extras::{Column, TableBuilder};
use std::collections::HashSet;

const REMOVED_BG: Color32 = Color32::from_rgb(90, 24, 24);
const ADDED_BG: Color32 = Color32::from_rgb(20, 70, 26);

pub struct DiffApp {
    a: Table,
    b: Table,
    removed: HashSet<usize>,
    added: HashSet<usize>,
    summary: String,
}

impl DiffApp {
    pub fn new(a: Table, b: Table, d: DiffResult) -> Self {
        let removed = d
            .removed
            .iter()
            .map(|c| c.line_no.saturating_sub(1))
            .collect();
        let added = d
            .added
            .iter()
            .map(|c| c.line_no.saturating_sub(1))
            .collect();
        let summary = format!(
            "{} 行新增 · {} 行删除 · {} 行未变 · 列{}",
            d.added.len(),
            d.removed.len(),
            d.unchanged,
            if d.columns_changed {
                "有变化"
            } else {
                "一致"
            }
        );
        Self {
            a,
            b,
            removed,
            added,
            summary,
        }
    }
}

fn paint(ui: &mut egui::Ui, text: &str, hl: bool, color: Color32) {
    let mut t = RichText::new(text);
    if hl {
        t = t.background_color(color);
    }
    ui.label(t);
}

/// 绘制单个表格（首列行号 + 数据列）；`changed` 命中的行用 `color` 背景高亮。
pub fn draw_table(ui: &mut egui::Ui, table: &Table, changed: &HashSet<usize>, color: Color32) {
    if table.columns.is_empty() && table.rows.is_empty() {
        ui.label("(空表)");
        return;
    }
    let ncols = table.columns.len();
    let total = ncols + 1;
    let mut tb = TableBuilder::new(ui)
        .striped(true)
        .auto_shrink([false, false]);
    for _ in 0..total {
        tb = tb.column(Column::auto().at_least(48.0));
    }
    tb.header(20.0, |mut header| {
        header.col(|ui| {
            ui.strong("#");
        });
        for c in &table.columns {
            header.col(|ui| {
                ui.strong(c);
            });
        }
    })
    .body(|body| {
        body.rows(18.0, table.rows.len(), |mut row| {
            let idx = row.index();
            let hl = changed.contains(&idx);
            row.col(|ui| paint(ui, &format!("{}", idx + 1), hl, color));
            for ci in 0..ncols {
                let v = table
                    .rows
                    .get(idx)
                    .and_then(|r| r.get(ci))
                    .cloned()
                    .unwrap_or_default();
                row.col(|ui| paint(ui, &v, hl, color));
            }
        });
    });
}

impl eframe::App for DiffApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("TableDiff");
                ui.separator();
                ui.label(&self.summary);
                ui.separator();
                ui.label(RichText::new("红=仅A有  绿=仅B有").small());
            });
        });
        egui::SidePanel::left("left_a")
            .resizable(true)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.label(RichText::new("A（旧）").strong());
                draw_table(ui, &self.a, &self.removed, REMOVED_BG);
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(RichText::new("B（新）").strong());
            draw_table(ui, &self.b, &self.added, ADDED_BG);
        });
    }
}

/// 启动 GUI 窗口。
pub fn run(a: Table, b: Table, d: DiffResult) -> eframe::Result<()> {
    let app = DiffApp::new(a, b, d);
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "TableDiff",
        native_options,
        Box::new(|_cc| Ok(Box::new(app) as Box<dyn eframe::App>)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_table_does_not_panic() {
        let table = Table {
            columns: vec!["id".to_string(), "name".to_string()],
            rows: vec![
                vec!["1".to_string(), "a".to_string()],
                vec!["2".to_string(), "b".to_string()],
            ],
        };
        let mut changed = HashSet::new();
        changed.insert(0usize);
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                draw_table(ui, &table, &changed, REMOVED_BG);
            });
        });
    }
}
