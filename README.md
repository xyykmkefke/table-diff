# TableDiff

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

## 技术栈（拟）

Rust + egui（备选 Tauri）；数据引擎 duckdb-rs / rusqlite / polars / arrow；单二进制打包。决策见 `docs/decisions/0001-tech-stack.md`。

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

- **M0 可行性探针**：daff 性能实测 + git difftool 落地（不写产品代码，只验证 Go/No-Go）
- **M1**：读取 + CSV/SQLite 行级 diff + CLI
- **M2**：Parquet/JSONL 支持 + GUI 左右并排高亮
- **M3**：git difftool 集成 + 单 exe 打包 + 跨平台

## 用法（M3）

```bash
cargo build --release
# 支持 CSV / TSV / JSONL / NDJSON / Parquet / SQLite；GUI 用 --gui
./target/release/table-diff old.csv   new.csv                 # CSV（文本 diff，git 风格 +/-，有差异退出码 1）
./target/release/table-diff old.jsonl new.jsonl               # JSONL
./target/release/table-diff old.parquet new.parquet           # Parquet
./target/release/table-diff old.db new.db --table items       # SQLite（需 --table）
./target/release/table-diff old.csv new.csv --format json     # JSON 结构化
./target/release/table-diff old.csv new.csv --gui             # 打开 GUI：左 A / 右 B，差异红/绿高亮
```

退出码：0=无差异，1=有差异，2=错误（可直接用于 git difftool / CI）。

## git difftool 集成

```bash
# 一键把当前仓库的 difftool 指向 table-diff（加 -Gui 则弹 GUI；-Global 写入全局）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-git-difftool.ps1 -ExePath .\dist\table-diff.exe
git difftool --no-prompt -- path/to/data.csv
```

原理：table-diff 接收 `$LOCAL $REMOTE` 两路径参数，退出码 1=有差异（git 不视为错误）。

## 打包（单 exe）

```bash
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\package.ps1
# 产物：dist\table-diff.exe
```

## 状态

选题独立尽调完成 · M0 通过 · M1 完成 · M2 完成 · **M3 完成**：全格式 + CLI/GUI + git difftool 集成脚本 + 单 exe 打包脚本（`cargo test` 5 passed）。