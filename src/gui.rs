//! egui GUI：左右两栏（A=旧、B=新）虚拟表格。
//! 行级模式：红=仅A有、绿=仅B有；主键模式：额外用黄底高亮变更单元格。

use crate::diff::{DiffResult, KeyDiffResult};
use crate::loader::Table;
use eframe::egui;
use egui::{Color32, RichText};
use egui_extras::{Column, TableBuilder};
use std::collections::{HashMap, HashSet};

const REMOVED_BG: Color32 = Color32::from_rgb(90, 24, 24);
const ADDED_BG: Color32 = Color32::from_rgb(20, 70, 26);
const CELL_BG: Color32 = Color32::from_rgb(120, 100, 10);

pub struct DiffApp {
    a: Table,
    b: Table,
    a_row: HashMap<usize, Color32>,
    b_row: HashMap<usize, Color32>,
    a_cell: HashSet<(usize, usize)>,
    b_cell: HashSet<(usize, usize)>,
    summary: String,
}

impl DiffApp {
    pub fn from_row(a: Table, b: Table, d: DiffResult) -> Self {
        let mut a_row = HashMap::new();
        for c in &d.removed {
            a_row.insert(c.line_no.saturating_sub(1), REMOVED_BG);
        }
        let mut b_row = HashMap::new();
        for c in &d.added {
            b_row.insert(c.line_no.saturating_sub(1), ADDED_BG);
        }
        let summary = format!(
            "行级 diff：{} 新增 · {} 删除 · {} 未变{}",
            d.added.len(),
            d.removed.len(),
            d.unchanged,
            if d.columns_changed {
                " · 列有变化"
            } else {
                ""
            }
        );
        Self {
            a,
            b,
            a_row,
            b_row,
            a_cell: HashSet::new(),
            b_cell: HashSet::new(),
            summary,
        }
    }

    pub fn from_key(a: Table, b: Table, kd: KeyDiffResult) -> Self {
        let key = &kd.key_column;
        let ka = a.columns.iter().position(|c| c == key);
        let kb = b.columns.iter().position(|c| c == key);

        let mut map_a: HashMap<String, usize> = HashMap::new();
        if let Some(ka) = ka {
            for (i, r) in a.rows.iter().enumerate() {
                if let Some(k) = r.get(ka) {
                    map_a.entry(k.clone()).or_insert(i);
                }
            }
        }
        let mut map_b: HashMap<String, usize> = HashMap::new();
        if let Some(kb) = kb {
            for (i, r) in b.rows.iter().enumerate() {
                if let Some(k) = r.get(kb) {
                    map_b.entry(k.clone()).or_insert(i);
                }
            }
        }

        let mut a_row = HashMap::new();
        let mut b_row = HashMap::new();
        let mut a_cell = HashSet::new();
        let mut b_cell = HashSet::new();

        if let Some(kb) = kb {
            for row in &kd.added_rows {
                if let Some(k) = row.get(kb) {
                    if let Some(&i) = map_b.get(k) {
                        b_row.insert(i, ADDED_BG);
                    }
                }
            }
        }
        if let Some(ka) = ka {
            for row in &kd.removed_rows {
                if let Some(k) = row.get(ka) {
                    if let Some(&i) = map_a.get(k) {
                        a_row.insert(i, REMOVED_BG);
                    }
                }
            }
        }
        for cc in &kd.changed_cells {
            if let Some(&ai) = map_a.get(&cc.key) {
                if let Some(ci) = a.columns.iter().position(|c| c == &cc.column) {
                    a_cell.insert((ai, ci));
                }
            }
            if let Some(&bi) = map_b.get(&cc.key) {
                if let Some(ci) = b.columns.iter().position(|c| c == &cc.column) {
                    b_cell.insert((bi, ci));
                }
            }
        }

        let summary = format!(
            "单元格级 diff（主键 {}）：{} 新增行 · {} 删除行 · {} 单元格变更 · {} 行未变",
            key,
            kd.added_rows.len(),
            kd.removed_rows.len(),
            kd.changed_cells.len(),
            kd.unchanged_rows
        );
        Self {
            a,
            b,
            a_row,
            b_row,
            a_cell,
            b_cell,
            summary,
        }
    }
}

fn paint(ui: &mut egui::Ui, text: &str, bg: Option<Color32>) {
    let mut t = RichText::new(text);
    if let Some(c) = bg {
        t = t.background_color(c);
    }
    ui.label(t);
}

/// 绘制单个表格：首列行号 + 数据列。`row_bg` 整行底色，`cell_bg` 单元格底色（优先）。
pub fn draw_table(
    ui: &mut egui::Ui,
    table: &Table,
    row_bg: &HashMap<usize, Color32>,
    cell_bg: &HashSet<(usize, usize)>,
) {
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
            let rb = row_bg.get(&idx).copied();
            row.col(|ui| paint(ui, &format!("{}", idx + 1), rb));
            for ci in 0..ncols {
                let v = table
                    .rows
                    .get(idx)
                    .and_then(|r| r.get(ci))
                    .cloned()
                    .unwrap_or_default();
                let bg = if cell_bg.contains(&(idx, ci)) {
                    Some(CELL_BG)
                } else {
                    rb
                };
                row.col(|ui| paint(ui, &v, bg));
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
                ui.label(RichText::new("红=仅A  绿=仅B  黄=变更单元格").small());
            });
        });
        egui::SidePanel::left("left_a")
            .resizable(true)
            .default_width(540.0)
            .show(ctx, |ui| {
                ui.label(RichText::new("A（旧）").strong());
                draw_table(ui, &self.a, &self.a_row, &self.a_cell);
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(RichText::new("B（新）").strong());
            draw_table(ui, &self.b, &self.b_row, &self.b_cell);
        });
    }
}

fn launch(app: DiffApp) -> eframe::Result<()> {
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

/// 行级 diff GUI。
pub fn run(a: Table, b: Table, d: DiffResult) -> eframe::Result<()> {
    launch(DiffApp::from_row(a, b, d))
}

/// 主键单元格级 diff GUI。
pub fn run_key(a: Table, b: Table, kd: KeyDiffResult) -> eframe::Result<()> {
    launch(DiffApp::from_key(a, b, kd))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_row_mode_no_panic() {
        let t = Table {
            columns: vec!["id".to_string(), "name".to_string()],
            rows: vec![vec!["1".to_string(), "a".to_string()]],
        };
        let mut rb = HashMap::new();
        rb.insert(0usize, REMOVED_BG);
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                draw_table(ui, &t, &rb, &HashSet::new());
            });
        });
    }

    #[test]
    fn from_key_marks_changed_cells() {
        let a = Table {
            columns: vec!["id".to_string(), "amount".to_string()],
            rows: vec![vec!["1".to_string(), "10".to_string()]],
        };
        let b = Table {
            columns: vec!["id".to_string(), "amount".to_string()],
            rows: vec![vec!["1".to_string(), "20".to_string()]],
        };
        let kd = crate::diff::diff_by_key(&a, &b, "id").unwrap();
        let app = DiffApp::from_key(a, b, kd);
        assert!(app.a_cell.contains(&(0usize, 1usize)));
        assert!(app.b_cell.contains(&(0usize, 1usize)));
    }
}
