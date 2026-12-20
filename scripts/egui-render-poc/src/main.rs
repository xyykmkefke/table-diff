//! TableDiff M0 · egui 大表渲染压测 POC
//! 用 egui_extras 虚拟滚动表格构建 N 行表，headless 循环跑 M 帧，
//! 测量每帧 UI 构建耗时换算 FPS（衡量"百万行会不会卡"）。
//! 用法: egui-render-poc --rows 1000000 --frames 300
//! 输出 JSON: {"rows":..,"frames":..,"elapsed_s":..,"fps":..,"peak_mem_mb":null}
//! 说明: 这是 CPU 侧 UI 构建基准（非真实 GPU 帧率），峰值内存由外部 ps 脚本采样。

use egui::Context;
use egui_extras::{Column, TableBuilder};
use std::env;
use std::time::Instant;

fn main() {
    let mut rows: usize = 1_000_000;
    let mut frames: usize = 300;

    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--rows" => {
                i += 1;
                if i < args.len() {
                    rows = args[i].parse().unwrap_or(rows);
                }
            }
            "--frames" => {
                i += 1;
                if i < args.len() {
                    frames = args[i].parse().unwrap_or(frames);
                }
            }
            _ => {}
        }
        i += 1;
    }

    let ctx = Context::default();
    let start = Instant::now();

    for _ in 0..frames {
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                TableBuilder::new(ui)
                    .striped(true)
                    .column(Column::auto())
                    .column(Column::remainder())
                    .column(Column::auto())
                    .header(20.0, |mut header| {
                        header.col(|ui| {
                            ui.strong("id");
                        });
                        header.col(|ui| {
                            ui.strong("name");
                        });
                        header.col(|ui| {
                            ui.strong("amount");
                        });
                    })
                    .body(|body| {
                        body.rows(18.0, rows, |mut row| {
                            let idx = row.index();
                            row.col(|ui| {
                                ui.label(idx.to_string());
                            });
                            row.col(|ui| {
                                ui.label(format!("user_{}", idx));
                            });
                            row.col(|ui| {
                                ui.label(format!("{:.2}", idx as f64 * 1.5));
                            });
                        });
                    });
            });
        });
    }

    let elapsed = start.elapsed().as_secs_f64();
    let fps = frames as f64 / elapsed;
    println!(
        "{{\"rows\":{},\"frames\":{},\"elapsed_s\":{:.3},\"fps\":{:.1},\"peak_mem_mb\":null}}",
        rows, frames, elapsed, fps
    );
}