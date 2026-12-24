# TableDiff

> **已封存（2026-12-21）**：本仓库不再维护、不接受功能改动；内容保留供查阅与复用。封存原因与复用提示见 [STATUS.md](STATUS.md)；解封须先在工作区 `TODO.md` 封存登记表登记原因。

> 单二进制、本地可视化对比 CSV / Parquet / JSONL / SQLite 的表数据与 schema，可接入 `git difftool` 替代纯文本 diff。

## 是什么

两份表格数据到底改了哪几行、哪个单元格、schema 有无变化 —— 纯文本 diff 无法直观呈现。TableDiff 用左右并排 + 差异高亮做到「3 秒看懂」。

## 目标用户

数据工程师 / 后端 / 分析师：需要 diff 数据文件、或把数据文件纳入 git 审阅的开发者。

## 核心价值与护城河

- **真空交集**：现代 Windows 单机 GUI × 多格式（Parquet / JSONL / SQLite / CSV）× git difftool，目前无开源项目占位。
- 壁垒押在 **Parquet 支持 + 交互式 GUI 的「3 秒看懂」体验**，不重造 diff 算法。

## 生死线（动手前必验 Kill-Switch）

1. `daff` 对 1 万 / 10 万行 CSV 实测是否已「够快够读」——够快则纯 diff 无壁垒。
2. `git difftool` 在 Windows（Git for Windows / VS Code）下的传参、退出码、`--dir-diff` 能否跑通。
3. 大文件（500MB Parquet / 200 万行 CSV）在 GUI 虚拟滚动下的渲染帧率与峰值内存。
4. 确认无新出的 GUI diff 工具已占位。

## 技术栈（已落地）

Rust + eframe（egui，glow 后端）+ egui_extras；读取用 `csv` / `rusqlite`（bundled）/ `arrow` + `parquet` / `calamine`（Excel），行级 diff 用 `similar`；单二进制打包。决策与取舍见 `docs/decisions/0001-tech-stack.md`。

## 目录结构

```
docs/
  decisions/          架构决策记录 (ADR)
  research/           选题尽调报告（存档）
src/                  源码
tests/                测试
assets/sample-data/   示例数据（CSV / Parquet / JSONL / SQLite）
scripts/              构建 / 验证脚本（kebab-case .ps1）
```

## 里程碑

- **M0 可行性探针**：daff 性能实测 + git difftool 落地（不写产品代码，只验证 Go/No-Go）—— 三生死线 PASS，见 `docs/M0-verification.md`
- **M1**：读取 + CSV/SQLite 行级 diff + CLI
- **M2**：Parquet/JSONL 支持 + GUI 左右并排高亮
- **M3**：git difftool 集成 + 单 exe 打包 + 跨平台
- **M4**：Excel（`--sheet` / `--list-sheets`）+ `--key` 主键对齐单元格级 diff + 列结构差异 + GUI 变更单元格高亮 + CI/Release

## 用法（M4）

```bash
cargo build --release
# 支持 CSV/TSV/JSONL/NDJSON/Parquet/XLSX/XLS/SQLite
./target/release/table-diff old.csv   new.csv                 # CSV 行级 diff
./target/release/table-diff old.xlsx  new.xlsx                # Excel（--sheet 指定工作表，默认首个）
./target/release/table-diff old.jsonl new.jsonl               # JSONL
./target/release/table-diff old.parquet new.parquet           # Parquet
./target/release/table-diff old.db new.db --table items       # SQLite（需 --table）
./target/release/table-diff old.csv new.csv --key id          # 主键对齐：单元格级 diff
./target/release/table-diff old.csv new.csv --format json     # JSON 结构化
./target/release/table-diff old.csv new.csv --gui             # GUI：左 A / 右 B，差异高亮
```

退出码：0=无差异，1=有差异，2=错误（可直接用于 git difftool / CI）。

## 状态

选题独立尽调完成 · M0–M4 完成 · **v0.1.x 收尾**：全格式（含 Excel，`--list-sheets` 列工作表、多表提示）× 行级/`--key` 单元格级 diff × 列结构差异 × CLI/GUI（GUI 支持 `--key` 黄底高亮变更单元格）× git difftool × 单 exe × CI/Release。

**已收尾 · 已封存（2026-12-21）**：只做修正与修复，不再新增功能；状态与已知限制见 [STATUS.md](STATUS.md)。

## 许可证

MIT（见 [LICENSE](LICENSE)）。