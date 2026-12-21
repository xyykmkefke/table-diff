- 状态：已收尾 · 已封存（2026-12-21）
- 创建日期：2026-12-20
- 最后更新：2026-12-21
- 一句话说明：单二进制、本地可视化对比 CSV / Parquet / JSONL / Excel / SQLite 的表数据与 schema，可接入 git difftool 替代纯文本 diff。
- 归档原因：v0.1.x 收尾完成（M0–M4 + 全格式/单元格级 diff/GUI/git difftool/单 exe/CI/Release），暂时封存；需要时解档继续。

## 封存时状态（2026-12-21）

- 版本：v0.1.0（tag 已推送；GitHub Release 附 `table-diff.exe`）
- 里程碑：M0 探针 → M1 读取 + 行级 diff + CLI → M2 Parquet/JSONL + GUI → M3 git difftool + 单 exe → M4 Excel / `--key` 单元格级 / 列结构 / CI+Release → 收尾（MIT、GUI `--key` 高亮、`--list-sheets`）
- 验证：
  - M0 三生死线 PASS（`docs/M0-verification.md`：difftool PASS；100 万行 egui 压测 fps≈554 / 峰值内存≈14MB；daff 100 万行 75.4s）
  - CI（`.github/workflows/ci.yml`：`cargo fmt --check` / `cargo clippy --all-targets` / `cargo test --all`）最后一次运行 2026-12-20 success，对应 commit `dc5dedb`
  - Release 工作流（tag → 构建并上传 exe）2026-12-20 success
- 文档：README、ADR 0001、M0 验证记录、选题尽调存档均在 `docs/`

## 已知限制与后续方向

- 只在 Windows 上验证并只发布 Windows 单 exe；macOS / Linux 未实测（跨平台未验证）。
- 未引入 DuckDB：SQLite 走 `rusqlite`（bundled），Parquet 走 `arrow` + `parquet`；不提供跨库 SQL 查询。
- Excel 读取用 `calamine`，`zip` 锁定 `=2.5.0`（规避 zip 2.6 的 `ZipFile` 泛型不兼容）。
- 大表优势在 GUI 交互渲染（M0 压测），diff 计算本身不押「绝对速度」：daff 对 100 万行 75.4s 未崩溃。
- 本地开发需 Rust 工具链（`cargo`）；封存时开发机 PATH 中未安装，验证以 CI 记录为准。