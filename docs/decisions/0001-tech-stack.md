# ADR 0001 · 技术栈选型

- 状态：已采纳并落地（Accepted；初稿 2026-12-20，落地记录见文末）
- 日期：2026-12-20

## 背景

TableDiff 需满足：单台 Windows 可运行、单二进制、可视化大表 diff、支持 Parquet/JSONL/SQLite/CSV、可作 git difftool。

## 决策

- 语言 / GUI 框架：**Rust + egui**（备选 Tauri：UI 更强但依赖 WebView2、体积更大）。
- 数据引擎：`duckdb-rs`（bundled）/ `rusqlite`（bundled）/ `polars` / `arrow`。
- diff 算法：`similar`（LCS/Myers）做行级；按主键做单元格级比较；schema diff 比较列名/类型/顺序/可空。
- 打包：单 exe（必要时 `--target x86_64-pc-windows-msvc`）。

## 待定 / 风险

- egui 与 Tauri 的最终取舍（M0 后定）。
- 带 DuckDB bundled 的 exe 体积（~20–40MB）与冷启动实测。
- git difftool 在 Windows 的传参 / 退出码细节需实测。
## 落地记录

- 2026-12-20 M1：CSV/SQLite 读取用 `csv` + `rusqlite(bundled)`，行级 diff 用 `similar`（LCS）；CLI text/json，退出码 0/1/2。
- 2026-12-20 M2：新增 `arrow` + `parquet`（Parquet/JSONL 读取）；**GUI 采用 eframe（glow 后端）+ egui_extras**（弃 Tauri，免 WebView2 依赖；M0 实测 egui 百万行 554fps）。未引入 DuckDB（用 rusqlite 已够，省体积）。- 2026-12-20 M4：Excel 读取用 `calamine`（**锁定 `zip = "=2.5.0"`**，规避 zip 2.6 的 `ZipFile` 泛型不兼容）；新增 `--key` 主键对齐的单元格级 diff；输出列结构差异（新增/删除/顺序）。- 2026-12-20 收尾：补 MIT `LICENSE`；GUI 支持 `--key`（变更单元格黄底高亮）；Excel 增 `--list-sheets` 与多工作表提示。