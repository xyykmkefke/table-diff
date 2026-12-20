# 选题尽调报告：TableDiff

> 单一 Rust 二进制 · 本地可视化 diff（CSV / Parquet / JSONL / SQLite）表数据与 schema · 支持 git difftool 替代文本 diff
> 尽调日期：2026-12-20 ｜ 方法：gh 实测（REST/GraphQL core API，已登录）+ HN Algolia + 官网 webfetch ｜ **只读，未改项目文件**

---

## 0. 严谨性声明

| 标记 | 含义 |
|---|---|
| 【实测】 | 本次通过 `gh repo view` / `gh api` / webfetch 直接获得的一手数据（star、license、release、pushed_at、归档、README 原文） |
| 【推断】 | 基于实测数据或公开文档的合理演绎，未 100% 确证 |
| 【UNKNOWN】 | 当前无法确认，需进一步实测（如性能、真实用户付费意愿） |

star / license / release / pushed / 归档字段均为【实测】快照（2026-12-19～20 抓取），随时间会变动。

---

## 1. 需求真实性 D —— 证据

### 1.1 一手证据（【实测】）

- **data-diff 是真实刚需且关注度高**：仓库 2980★ / 326 fork【实测】（`gh repo view datafold/data-diff`）。
  - HN「Show HN: Data Diff」**127 points / 21 comments**（2022-06-22）https://news.ycombinator.com/item?id=31837307
  - HN「Launch HN: Datafold (YC S20)」**189 points / 76 comments**（2020-08-06）https://news.ycombinator.com/item?id=24071955
- **官方已停更（2024-05-17），无开源继任者**：README 顶部原文——
  > "⚠️ As of May 17, 2024, Datafold is no longer actively supporting or developing open source data-diff."
  - 仓库 `isArchived=true`、`pushed_at=2024-05-17`、最新 release v0.11.1（2024-02-20）【实测】
  - 停更博文（官网原链接已重定向至迁移业务落地页）：https://www.datafold.com/blog/sunsetting-open-source-data-diff
  - 社区有个人 fork 承接：`zph/data-diff`（2025-12 pushed）、`hadley/data-diff`（2026-12）【实测，仅说明有人接续，非活跃主线】
- **"纯文本 CLI 输出难理解"是被官方亲口承认的痛点**（直接支撑"可视化"价值主张），Launch HN 原文：
  > "most of these tools are CLI-based and produce results in a plain-text format which is hard to comprehend when you are dealing with complex data."
- **单机 Windows 表格 GUI 有真实且被认可的需求**：`mukunku/ParquetViewer`（Windows 桌面 Parquet 查看/查询）**1263★**、GPL-3.0、2026-12 仍活跃【实测】。说明"Windows 单机、打开即看表格"的用户盘存在——但它是**只读浏览，不做 diff**。
- **表格 diff 长尾需求持续**：`paulfitz/daff` 936★、47 open issues、2026-05 仍 pushed【实测】；`lana-k/sqliteviz` 2364★、最新 release 0.32.1（2026-10-17）【实测】——老的表格/数据工具仍在被使用与维护。

### 1.2 缺口/风险（【推断】）

- data-diff 的核心人群是**数据工程师做"跨数据库复制校验 / ETL 回归"**（源→目标、dev→prod，百万~十亿行，需连网、连库）；而 TableDiff 定位是**开发者/分析师本地文件 diff + git difftool**，人群有交集但**更窄、更偏"轻量本地工作流"**。需求真实，但需注意"数据工程师的痛"与"本地文件 diff 的痛"不完全是一批人。
- 数据开发者对比表格是刚需（HN 高分 + 高 star 佐证），但「愿意为本地 GUI diff 付费/装二进制」的强度【UNKNOWN】，需 Kill-Switch 小范围验证。

---

## 2. 竞品全景（N/C）—— 对账表

### 2.1 已知基线复核（全部【实测】）

| 仓库 | ★ | License | 最新 release | pushed | 归档 | 功能范围 |
|---|---|---|---|---|---|---|
| datafold/data-diff | **2980** | MIT | v0.11.1 (2024-02-20) | 2024-05-17 | **已归档** | 跨库/同库 SQL 表 diff；CLI/API；无本地文件 GUI；不读 Parquet/JSONL 本地文件 |
| lana-k/sqliteviz | **2364** | Apache-2.0 | 0.32.1 (2026-10-17) | 2026-10-17 | 否 | **浏览器内**离线 SQL 可视化（sql.js/WASM，dist.zip 前端产物）；**不做 diff**；非原生桌面单文件 |
| paulfitz/daff | **936** | MIT | v1.4.2 (2025-05-04) | 2026-05-27 | 否 | 表格 diff/patch/merge；**CSV/TSV/SQLite/ndjson**；**支持 `daff git csv` 作 git difftool**；HTML/终端输出；**无 Parquet**；GUI 仅静态 HTML |

> 复核结论：三个基线数字**完全属实**。修正两点认知：① **sqliteviz 不是"单文件桌面程序"，而是浏览器内离线 Web 应用**（release 资产为 dist.zip）；② **daff 不是"纯老古董"——它已内置 git difftool 集成（CSV/SQLite/ndjson），是 git difftool 场景最强的现有替代**。

### 2.2 2025–2026 新检索竞品（【实测】）

| 仓库 | ★ | License | 语言 | release/pushed | 是否 diff | Parquet | SQLite | JSONL | GUI |
|---|---|---|---|---|---|---|---|---|---|
| **oleg-agapov/tablediff**（同名！） | 95 | Apache-2.0 | **Python** | v0.4.0 (2026-02) / 2026-03 | ✅ diff | ✗（files 仅 CSV） | 间接(DB) | ✗ | ✗ CLI |
| deg4uss3r/parquet_diff | 0 | **GPL-3.0** | **Rust** | v0.0.1 (2026-10) / 2026-10 | ✅ diff | ✅ | ✗ | ✗ | ✗ CLI |
| simonw/csv-diff | 343 | Apache-2.0 | Python | 1.2 (2024-09) | ✅ diff | ✗ | ✗ | ✅(JSON) | ✗ CLI |
| TFMV/parity | 9 | MIT | (Rust) | 无 / 2025-03 | ✅ diff | (Arrow) | ✗ | ✗ | ✗ |
| rupurt/tif | 3 | MIT | (Rust) | 无 / 2023-09 | ✅ diff | ? | ✗ | ✗ | ✗ |
| romibuzi/ParquetDiff | 0 | MIT | (Ruby?) | 1.4.0 (2026-07) | schema diff | ✅ | ✗ | ✗ | ✗ |
| tobilg/duckdb-differential | 52 | MIT | (TS) | 无 / 2026-12 | 版本化 diff | (DuckDB) | (DuckDB) | ✗ | ✗ |
| mukunku/ParquetViewer | **1263** | GPL-3.0 | C# | 活跃 / 2026-12 | **✗ 仅浏览** | ✅ | ✗ | ✗ | ✅ Windows GUI |
| jaungiers/Fast-Parquet-Viewer | 9 | MIT | Rust | 活跃 / 2026-09 | ✗ 仅浏览 | ✅ | ✗ | ✗ | ✅ Windows GUI |
| mediazona/mztad | 11 | 无 | (TS?) | 活跃 / 2026-12 | ✗ 仅浏览 | ✅ | ? | ✅ | ✅ GUI |
| jstritch/git-tabular-diff | — | — | — | 2026-12 | ✅(Atom 插件) | ✗ | ✗ | ✗ | 仅 Atom 内 |

> 检索关键词（`gh search repos`，均【实测】）：`csv diff`、`parquet diff`、`table diff`、`duckdb diff`、`data diff`、`tabular diff`、`table diff rust`、`parquet viewer`。

### 2.3 真空档判定

- **CLI diff 已饱和**：data-diff、oleg-agapov/tablediff、simonw/csv-diff、deg4uss3r/parquet_diff、daff…… 均有。
- **Windows GUI 浏览已存在且有人用**：ParquetViewer(1263★)、Fast-Parquet-Viewer、mztad——但**全部只读浏览，不做 diff**。
- **两者交集 = 真空**：**「现代 Windows 单机 GUI」×「多格式 CSV/Parquet/JSONL/SQLite diff」×「git difftool 集成」三环交集，当前无任何项目占位**。
- **最强既有替代压力来自 daff**：它已覆盖 git difftool + CSV/SQLite/ndjson，唯一硬缺口是 **Parquet** 和 **交互式 GUI**。TableDiff 必须在这两点上做到"明显更好 + 3 秒看懂"，否则用户会用 daff 兜底。

---

## 3. 单机 Windows 可行性 F —— 技术评估

| 维度 | 结论 | 依据/风险 |
|---|---|---|
| 单二进制打包 | ✅ 可行 | duckdb-rs（`bundled` feature）、rusqlite（`bundled` 自带 SQLite）、polars、arrow 均可静态编译进单一 exe【推断，业界通行】 |
| GUI 框架 | ⚠️ 权衡 | egui/eframe＝纯 Rust、单 exe、启动快（更贴合"3 秒看懂"）；Tauri＝更强 Web UI 但依赖系统 WebView2（Win11 自带，Win10 需装）且体积/复杂度上升。**倾向 egui** |
| 表格大文件渲染 | ⚠️ 主要风险 | 需虚拟滚动（只渲染可视行）；egui 表格在数十万行需谨慎；内存上 CSV/Parquet 可走 polars lazy / DuckDB 流式，但"单元格级 diff + 侧栏对齐"会放大内存 |
| Parquet 读取 | ✅ 成熟 | polars/arrow/parquet crate 原生，支持 schema 读取 + columnar 比较 |
| JSONL 读取 | ✅ 简单 | 行式 JSON 解析（serde_json）+ 转表，注意异构 schema 与深层对象扁平化 |
| SQLite 读取 | ✅ 成熟 | rusqlite（bundled），可读多表；与 daff 的 sqlite 支持对齐 |
| CSV 读取 | ✅ 成熟 | csv crate，注意编码(GBK/UTF-8-BOM)、分隔符嗅探、超大字段 |
| git difftool 集成 | ✅ 可行但需实测 | 配置 `git config --global diff.tool tablediff` + `difftool.tablediff.cmd`；需正确解析 git 传入的 7 个参数（$LOCAL/$REMOTE/path…）、返回正确退出码、`--dir-diff` 模式。**Windows Git for Windows 与 VS Code 内建 diff 行为差异需实测** |
| diff 算法 | ✅ 成熟 | 行级：LCS/Myers（可复用 `similar` crate）；单元格级：按主键对齐 + 逐字段比较；schema diff：列名/类型/顺序/可空比较 |
| 打包体积 | ⚠️ 中等风险 | 带 DuckDB bundled 的 exe 约 20–40MB；若只为 SQLite/Parquet 用 polars+rusqlite 可更小。体积需在 Kill-Switch 实测 |

> 总体：技术路径全为成熟 crate 组合，**无颠覆性技术障碍**；真正需攻坚的是 **GUI 大文件渲染性能**、**git difftool 在 Windows 的传参/退出码细节**、**exe 体积与冷启动**。

---

## 4. Kill-Switch —— 动手前必验（2–4 项硬门槛）

1. **daff 性能与"够用性"实测**（最关键）：用 1 万行、10 万行 CSV 跑 `daff a.csv b.csv`，测耗时/内存/输出可读性。
   - 若 daff 在 1 万行已"足够快 + 可读"→ 说明**纯 diff 引擎不构成壁垒**，TableDiff 价值必须落在 **Parquet + GUI 交互 + 3 秒看懂** 上；若 daff 在 10 万行明显卡顿/内存爆炸 → 正好是 Rust + 流式的差异化空间。
   - 现状【UNKNOWN】：README 无性能数据，需实测。
2. **确认无新 GUI diff 已占位**：已扫 GitHub（本报告）无占位；建议再扫 Product Hunt / 小众付费工具（如 DataGrip diff、DBeaver data compare 的本地文件能力）——本项部分【UNKNOWN】，需补一轮外部产品检索。
3. **大文件端到端实测**：500MB Parquet / 200 万行 CSV 在选定 GUI（egui 虚拟滚动）下的渲染帧率与峰值内存；验证"3 秒看懂"在真实大表下是否成立（3 秒更可能是"小表/首屏"，需定义指标）。
4. **git difftool 在 Windows 的踩坑验证**：在 Git for Windows + VS Code 下实测 `difftool` 调用链、退出码、`--dir-diff`、含空格/中文路径。此点直接决定"替代文本 diff"卖点能否落地。

---

## 5. 独立四维评分

| 维度 | 分数 | 依据 |
|---|---|---|
| **D 需求真实性** | **8.0** | data-diff 2980★ + HN 127/189 高分佐证刚需；官方停更且无继任；官方承认"CLI 纯文本难懂"；ParquetViewer 1263★ 证明单机 GUI 需求。扣分：核心人群（数据工程师跨库）与本地文件 diff 人群仅部分重合 |
| **N 差异化/必要性** | **7.0** | 「Windows GUI × 多格式 × git difftool」三环交集真空确认；但差异化壁垒不高——daff+ParquetViewer 组合拳可覆盖大半，需靠体验取胜 |
| **C 竞争格局** | **6.5** | 无直接 GUI-diff 对手（利好），但市场偏小、Datafold 主动退出该开源领域是商业化警示；CLI/viewer 双侧均拥挤，用户拼装成本低 |
| **F 可行性** | **8.0** | Rust 生态成熟（duckdb-rs/rusqlite/polars/arrow/egui 全可用），无颠覆障碍；风险集中在 GUI 大文件渲染、git difftool Windows 细节、exe 体积（均可控） |
| **均衡分** | **≈7.4** | (8.0+7.0+6.5+8.0)/4 = 7.375 |

---

## 6. 结论与最大风险

**结论：有条件推进（Conditional Go）。** 真空档真实存在——「现代 Windows 单机 GUI + CSV/Parquet/JSONL/SQLite diff + git difftool」目前无任何开源项目占位，技术路径成熟、单二进制可落地。但这是一个**"轻需求 × 小市场"**的精巧工具，而非大机会。

**最大风险：市场小 + 商业化难（Datafold 已主动退出该开源赛道即为信号），且既有「daff（git difftool+CSV/SQLite/ndjson）+ ParquetViewer（1263★ Windows GUI 浏览）」免费组合已覆盖大部分场景，用户"换用并付费"的意愿未验证【UNKNOWN】。** 建议以 Kill-Switch 第 1 项（daff 实测对比）与第 4 项（git difftool 落地）作为 Go/No-Go 闸门；产品胜负手须押在 **Parquet 支持 + 交互式 GUI 的"3 秒看懂"体验** 上，而非重造 diff 算法。

### 关键引用链接
- data-diff：https://github.com/datafold/data-diff ｜ sunset 博客：https://www.datafold.com/blog/sunsetting-open-source-data-diff
- HN：https://news.ycombinator.com/item?id=31837307 ｜ https://news.ycombinator.com/item?id=24071955
- daff：https://github.com/paulfitz/daff ｜ sqliteviz：https://github.com/lana-k/sqliteviz
- 同名竞品：https://github.com/oleg-agapov/tablediff ｜ Rust Parquet diff：https://github.com/deg4uss3r/parquet_diff
- simonw/csv-diff：https://github.com/simonw/csv-diff ｜ ParquetViewer：https://github.com/mukunku/ParquetViewer
- Fast-Parquet-Viewer：https://github.com/jaungiers/Fast-Parquet-Viewer ｜ mztad：https://github.com/mediazona/mztad