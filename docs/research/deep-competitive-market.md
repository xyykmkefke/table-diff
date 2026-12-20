# TableDiff 第二轮竞品与需求全景尽调（更细致）

> 独立尽调 · 只读取证 · 数据截至 2026-12-20。标注体系：【实测】=本轮亲自抓取可回溯；【推断】=基于实测量与常识的逻辑外推；【UNKNOWN】=无法核实。
> 方法：`gh` 已登录（xyykmkefke），GitHub Search API 30 次/分限流（多次触发，已放慢并交叉验证）；HN 采用 Algolia 官方 API；网页用 webfetch。第一轮结论仅作复核对象，不直接采信。

---

## 0. 结论速览（先给判据）

| 维度 | 评分(0-10) | 一句话依据 |
|---|---|---|
| D 需求 | **5.5 / 10** | 需求真实但**小众且集中已被服务**：跨库校验人群被 Datafold/DBeaver 吃掉；本地文件 diff 人群更痛但更少。【实测+推断】 |
| N 差异 | **7.5 / 10** | 「GUI × 多格式(含 Parquet) × git difftool」三轴交集**确实无人占位**；Parquet GUI diff 最高仅 3★。但护城河低，易被查看器加个 diff 按钮追平。【实测】 |
| C 竞争 | **7.5 / 10（越高越有利）** | 直接竞品近乎为零，格局对新人**友好**；风险来自 daff/DBeaver/duckling 等邻近大玩家「顺手加功能」。【实测+推断】 |

**对第一轮「市场小是最大风险」的裁决：确认（Confirm）并修正表述。**
- 确认：目标细分（本地多格式可视化 diff + git difftool）的**可触达需求规模确实小**，是首要约束。
- 修正：真正风险**不是"竞争激烈"**（直接竞争几乎为零，真空比第一轮描述的更大——Parquet GUI diff 近乎空白），而是**需求不足 + 护城河低**。Datafold 退出并非"赛道被证伪"，而是其面向的是另一拨（跨库、企业级）人群且改走商业云服务。
- 推翻：第一轮把 Datafold 退出当作"市场被放弃"的证据——本轮证据显示 Datafold 公司仍在（转商业产品），开源仓库归档属于公司战略收缩，**不能外推为整个"数据 diff"需求消失**。【实测：harlequin/duckdb 等生态热度见 §2】

---

## 1. 竞品全景（GitHub 之外 + 跨形态横评）

### 1.1 IDE / 商业数据工具（最直接的"功能被内含"威胁）

| 工具 | 是否覆盖"本地多格式可视化 diff" | git difftool | 形态/价格 | 结论 |
|---|---|---|---|---|
| **DBeaver（Pro）** | **部分覆盖**：Pro 版「Data compare」可比较**表/查询结果**，且其"文件驱动"原生支持 **CSV/JSON/Parquet/XLSX/SQLite**，可跨库对比，还能导出 **Daff** 格式。【实测：dbeaver.com/docs/dbeaver/Data-compare/】 | 否（有 Git 集成但非表格语义 difftool） | 桌面 GUI；Data Compare 仅 **Enterprise/Ultimate 付费版** | **最强"内含"威胁**：能力面几乎覆盖真空，但重、付费、无 git difftool 语义、非轻量 |
| **JetBrains DataGrip** | 部分：Excel-like 数据编辑器、"compare result sets"、支持 SQL/CSV/JSON 文件与 Git 集成。【实测：jetbrains.com/datagrip/features/】 | 否 | 桌面 IDE；**非商业用途免费**、商业付费 | 覆盖结果集对比，但非"两个文件 via git"的轻量流程 |
| **Redgate SQL Data Compare** | 仅限 SQL Server 数据库内容，无文件/Parquet。【实测：red-gate.com/products/sql-development/sql-data-compare/】 | 否 | Windows GUI；**$327/用户/年** | DBA 场景，与本地文件人群不重叠 |
| **dbForge Data Compare (Devart)** | 面向 SQL Server/MySQL 等数据库对比 | 否 | Windows GUI；付费 | 官网返回 403，细节【UNKNOWN】，形态与 Redgate 同类 |

> 【推断】DBeaver 是唯一"能力面已覆盖 CSV/Parquet/SQLite 对比"的工具——但它把 diff 藏在**付费 Pro**、无 `git difftool`、且是重型数据库客户端。这正是 TableDiff 的缝隙：**开发者想要"`git difftool` 一键弹出一个只看 diff 的小窗口"，而不是启动一个 DBA 工具。**

### 1.2 DuckDB 本地分析生态 UI（趋势受益者，非竞品）

- **Harlequin** 6569★ Python/MIT — 终端 SQL IDE（TUI），主打 DuckDB 等。【实测：gh repo view tconbeer/harlequin】→ **不做文件 diff**。
- **Evidence** 7206★ TypeScript — "BI as code" Web 报表框架。【实测】→ 无关 diff。
- **DuckDB 官方 Local UI**：HN「The DuckDB Local UI」**926 分/188 评论**（2025-03）【实测：HN Algolia】。→ 免费 GUI 可直接打开 CSV/Parquet 并用 SQL 查看，**理论上可用 SQL 自比两张表**，但不是 diff 工具。
  > 【推断】DuckDB 生态越火，越说明"本地 Parquet/CSV 分析"刚需在涨，但也意味着用户更可能直接用 DuckDB UI + SQL 解决，而不是装一个专用 diff 应用——**双刃剑**。

### 1.3 桌面文件查看器（相邻，可被"加功能"追平）

| 仓库 | 星 | 许可 | 形态 | 是否 diff |
|---|---|---|---|---|
| **mukunku/ParquetViewer** | 1263★ | **GPL-3.0** | Windows 桌面只读查询 | 否（仅浏览/查询）【实测】 |
| **l1xnan/duckling** | 585★ | MIT | 桌面 GUI，CSV/Parquet/DuckDB/SQLite 多格式查看 | 否（viewer）【实测】 |
| Eugene-Mark/bigdata-file-viewer | 305★ | GPL-2.0 | 跨平台桌面多格式查看 | 否【实测】 |
| XiangpengHao/parquet-viewer | 239★ | — | 在线 Rust viewer | 否【实测】 |
| dvirtz/vscode-parquet-viewer | 51★ | — | VS Code 扩展，Parquet 转 JSON 查看 | 否【实测】 |
| **thorstenfoltz/octa** | 40★ | MIT | 原生桌面，20+ 格式（Parquet 等）浏览 | 否（explorer）【实测】 |

> 【推断】这 6 个查看器证明了"多格式本地浏览"有市场（ParquetViewer 1263★ 为天花板），但**没有一个做行级语义 diff**——TableDiff 的差异化底座成立；风险是它们任意一家加 diff 即可覆盖，门槛不高。

### 1.4 在线 / 商业 CSV diff 站（低端替代）

- **ExtendsClass CSV compare**（extendsclass.com/csv-diff.html）：**免费、浏览器端、逐行逐字段**对比，可拖拽/URL 载入，开源自 cyrilbois/WebCSVDiff(17★)。**仅 CSV、无 Parquet、无 git、纯前端内存**（用户反馈 50MB 即内存溢出）。【实测】
  > 这是"轻量免费替代"的代表：说明**临时性 CSV 对比需求有天然免费出口**，TableDiff 必须靠"本地大文件 + 多格式 + git 集成"才能立住，不能只做 CSV。

### 1.5 GitHub 内的"正牌"数据 diff（开源）

| 仓库 | 星 | 许可 | 格式 | 形态 | git | 备注 |
|---|---|---|---|---|---|---|
| **datafold/data-diff** | 2980★ | MIT | 跨 SQL 数据库表 | CLI/库 | 否 | **已归档**（pushed 2024-05-17，`isArchived=True`）【实测】 |
| **paulfitz/daff** | 936★ | **MIT** | **CSV/TSV/SQLite/ndjson** | CLI/库 + HTML 渲染 | **✅ `daff git csv` 装为 git diff/merge handler** | **最接近目标**；但**无 Parquet、无原生 GUI**（仅 HTML/浏览器 demo）【实测：README】 |
| **simonw/csv-diff** | 343★ | (Apache-2.0) | CSV/JSON | CLI/库 | 否 | 字段级 diff，无 GUI【实测】 |
| oleg-agapov/tablediff | 95★ | — | SQL 表/库 | CLI | 否 | 跨库数据 diff【实测】 |
| cannadayr/git-sqlite | 223★ | — | SQLite | **git diff/merge 驱动** | ✅ | 仅 SQLite【实测】 |
| **parquet diff** 全网 | 最高 3★（subkanthi/parquetdiff） | — | Parquet | 脚本 | 否 | **近乎空白**【实测】 |
| tgys/csv-diff-gui | **2★** | — | CSV | **C++/Qt GUI** | 否 | 唯一的"CSV+GUI+diff"，玩具级【实测】 |

### 1.6 关键判断：真空是否真实存在？

【实测】把三轴拆开看：
- **GUI + diff**：GitHub 上仅 tgys/csv-diff-gui（2★ 玩具）→ 空白。
- **多格式（含 Parquet）+ diff**：零个正经项目；parquet diff 最高 3★ → 空白。
- **git difftool + 多格式**：仅 daff（CSV/SQLite/ndjson，**无 Parquet**）、git-sqlite（仅 SQLite）→ **Parquet 无 git difftool 方案**。

> **结论：第一轮的真空定义成立，且本轮验证"Parquet × GUI × git difftool"交集是更彻底的空白。** 但这恰恰也印证了"没人做 = 需求小"的可能，见 §2。

---

## 2. 需求规模量化

### 2.1 GitHub 相关仓库/Issue 量级【实测，逐词 GitHub Search API】

| 关键词（in:name,description，短语精确） | repo 数 | issue(in:title) | 说明 |
|---|---|---|---|
| "data diff" | **419** | ~4187* | 含跨库、算法、无关 |
| "table diff" | **124** | ~3974* | issue 数受泛词污染严重 |
| "csv diff" | **215** | 753 | 中等 |
| "dataframe diff" | 57 | — | |
| "sqlite diff" | 28 | — | 小 |
| **"parquet diff"** | **10** | **55** | **极小** |
| **"duckdb diff"** | **3** | — | **几乎为零** |
| "parquet viewer"（对照） | **296** | — | 查看器远多于 diff |
| "vscode csv diff" | 8 | — | |
| "vscode data diff" | 3 | — | |

\* issue 计数因 "data/table" 为高频词，标题检索误匹配多，**仅供量级参考，不可当精确需求数**。

**读数**：真正的"表格数据 diff"专属仓库总量级约 **400-800 个（含重复/玩具/跨库）**；**Parquet diff 仅 10 个、DuckDB diff 仅 3 个**——这是"小市场"最硬的量化证据。而 "parquet viewer" 296 个、最高 1263★，说明**"看"比"对比"需求大一个数量级**。

### 2.2 HN 热度（Algolia 官方 API）【实测】

| 帖子 | 分数/评论 | 时间 | 指向 |
|---|---|---|---|
| Launch HN: Datafold (YC S20) | **189 / 76** | 2020-08 | 跨库 diff 是企业级热点（第一轮"189"即此） |
| Show HN: Data Diff（datafold） | **127 / 21** | 2022-06 | 跨库校验，非本地文件 |
| Ask HN: Data diff tool for tabular data? | **68 / 32** | 2018-09 | **长期存在的"本地 TSV 快照 diff"痛点** |
| Data diffs: Algorithms… | 204 / 20 | 2023-07 | 概念热度 |
| Show HN: csvdiff | 21 / 2 | 2019-03 | 小 |
| Show HN: Parquet Diff | **2 / 0** | 2025-09 | **本地 Parquet diff 几乎无人问津** |
| Show HN: Unfucked（local-first 版本化任意文件） | **137 / 91** | 2026-02 | "本地数据版本化"真实痛点高热度 |
| Ask HN: Interactive CSV Diffing Tool? | 2 / 2 | 2021-08 | 有零星诉求 |

**读数**：HN 上"数据 diff"的高分几乎**全部是跨库/企业数据工程**（Datafold 两帖 189/127）；**本地 CSV/Parquet 文件 diff 的热度极低**（csvdiff 21、parquet diff 2）。唯一高热的相邻需求是"local-first 版本化"（Unfucked 137）。

### 2.3 趋势：数据进 Git / dbt / DuckDB 本地分析是否抬升需求？【实测热度 + 推断】

| 趋势词（HN nbHits / 代表帖） | 证据 | 对 TableDiff 含义 |
|---|---|---|
| **DuckDB**：2655 帖，"DuckDB Local UI" **926/188**、"v2.0" 720 | 本地内嵌分析爆炸式增长 | **顺风**：越来越多人本地持有 CSV/Parquet |
| **Parquet**：5010 帖，"HN 存档 as Parquet" 408、"Run SQL on CSV/Parquet" 294 | 本地二进制表格常态化 | 顺风，但用户倾向"用 SQL 查"而非"用 diff 比" |
| **git for data**：Dolt 752/358/334 高分 | "把数据当代码版本化"是强心智 | 顺风：为 `git difftool` 叙事提供土壤 |
| **Data Version Control**：461 帖，DVC 148、Oxen 177 | 数据版本管理成熟 | 顺风但被平台化产品（Oxen/DVC/Dolt/lakeFS）占据 |

> 【推断·关键】趋势确实在**抬升"本地多格式文件"的存量**（利好"，但同步在**把价值捕获权交给平台**：DuckDB UI、Dolt、Oxen、lakeFS 拿走"数据版本化"的心智与预算。**一个只做 diff 的小工具，赚到的是趋势的"边角料"需求，而非主战场。** 这强化了"市场小"的判断。

### 2.4 两拨人群：谁更痛、谁更可能用？

| 人群 | 痛点强度 | 现有解决 | 是否会用 TableDiff | 规模 |
|---|---|---|---|---|
| **数据工程师（跨库校验）** | **最痛**（迁移/复制正确性，1B 行） | Datafold/cloud、DBeaver Pro、自写 SQL、dbt test | **低**：他们要云端/编排/大规模校验，不是本地小窗 diff | 大但在别处被满足 |
| **开发者/分析师（本地文件 diff）** | 中（两版 CSV/Parquet 比一下） | `git diff`（文本乱）、daff（CLI，无 Parquet）、Excel 眼比、在线站（小文件） | **较高**：正是真空交集，但诉求"瞬时、免费、顺手" | 小但未被服务 |

> **裁决**：**痛点最强的数据工程师不是 TableDiff 的用户**（他们的需求已被更重的平台满足）；TableDiff 只能吃"本地文件 diff"这拨**更少、但更饥饿**的开发者/分析师。→ 这是"市场小"的本质来源。

---

## 3. 竞品 Feature Matrix（跨开源 + 商业横评）

| 工具 | 格式 | 形态 | git difftool | 大文件能力 | 语义行级 diff | 价格/许可 |
|---|---|---|---|---|---|---|
| **TableDiff（目标）** | CSV/Parquet/JSONL/SQLite | **Windows GUI** | **原生设计目标** | 待定（设计需流式/DuckDB） | 计划（key 对齐） | 拟开源 |
| daff | CSV/TSV/SQLite/ndjson | CLI/库(+HTML) | **✅ `daff git csv`** | 弱（内存对齐） | ✅ 行/列/patch/3way | MIT |
| data-diff (datafold) | 跨 SQL 库表 | CLI/库 | ✗ | **✅ checksum+二分十亿级** | ✅ | MIT（已归档） |
| csv-diff (simonw) | CSV/JSON | CLI/库 | ✗ | 内存 | ✅ 字段 | Apache-2.0 |
| git-sqlite | SQLite | git 驱动 | **✅** | 一般 | ✅ 行 | — |
| ParquetViewer | Parquet | Windows GUI | ✗ | 分页查询 | ✗ 仅浏览/query | **GPL-3.0** |
| duckling | CSV/Parquet/DuckDB/SQLite | 桌面 GUI | ✗ | DuckDB 引擎 | ✗ viewer | MIT |
| octa | 20+ 格式 | 原生桌面 | ✗ | Rust 快 | ✗ 浏览 | MIT |
| DBeaver Pro | CSV/JSON/Parquet/XLSX/SQLite+跨库 | 桌面 GUI | ✗ | 临时库/可配 | ✅ Data Compare | 免费 CE / **Pro 付费** |
| DataGrip | DB + CSV/JSON 文件 | IDE GUI | ✗ | JDBC | ✅ 结果集对比 | 非商业免费/商业付费 |
| Redgate SQL Data Compare | SQL Server only | Windows GUI | ✗ | ✅ | ✅ | **$327/用户/年** |
| ExtendsClass CSV compare | CSV only | 在线 Web | ✗ | 差（浏览器内存） | ✅ 逐行 | 免费(广告) |

> 读表要点：**唯一同时具备「GUI + 多格式含 Parquet + git difftool」的是 TableDiff 本身**；最接近的 daff 缺 Parquet+GUI，DBeaver 缺 git difftool 且付费重型，ParquetViewer/duckling 缺 diff。**无一行同时打满四列。**

---

## 4. 可发现性与叙事（一句话能否讲清？）

**目标叙事（建议）**：
> **"`git difftool` 一弹，就能像看代码 diff 一样看 CSV/Parquet/JSONL/SQLite 的逐行差异——daff 能比 CSV 但打不开 Parquet 也没有界面，ParquetViewer/duckling 能看 Parquet 但不会 diff，DBeaver 会比但要开一个付费 DBA 大工具。"**

【推断·可行性评估】这句话**能讲清**（三句话各自点掉一个替代品），但暴露两个软肋：
1. **"为什么不用 daff？"** — 对纯 CSV 用户，daff+git 已足够，"Parquet"是唯一硬差异——**必须主打死磕 Parquet/JSONL/二进制**，否则叙事不成立。
2. **"为什么不用 DuckDB 一行 SQL？"** — 懂 SQL 的人会说 `SELECT * EXCEPT ...` 就行；反驳点是 **"可视化并排高亮 + 零 SQL + git 自动触发"**，需在 demo 里 10 秒讲清价值。

**可发现性【推断】**：
- 正面：`git difftool` 是 **Git 原生的可发现入口**，装好即用，不依赖用户主动搜"csv diff"——这比纯工具更容易被"撞见"。
- 负面：搜索词"csv diff"被 215 个仓库 + ExtendsClass 等免费站抢占；"parquet diff"搜索量极小（10 仓库），SEO 冷启动难。

---

## 5. 对第一轮结论的确认 / 修正 / 推翻

| 第一轮命题 | 本轮裁决 | 证据 |
|---|---|---|
| 均衡 7.4 | **微调至 ~6.8**（D 拖低） | §0 三维加权 |
| 最大风险 = 市场小 | **确认**，但重定义为"需求不足+护城河低"，非"竞争激烈" | §2.1/2.4 |
| Datafold 已退出 → 赛道被证伪 | **推翻该外推**：仓库归档=公司战略收缩，公司仍在；且跨库人群≠本地文件人群 | §1.5/§2.2 |
| 真空 = Windows GUI × 多格式 × git difftool | **确认并加强**：Parquet×GUI×git difftool 交集更彻底空白（parquet diff 最高 3★、无 git difftool） | §1.6 |
| 竞品：daff 已内置 git difftool+CSV/SQLite/ndjson | **确认**（daff README）；**补充**：daff 无 Parquet、无 GUI | §1.5 |
| ParquetViewer 1263★ GPL | **确认**（GPL-3.0）；但它是 viewer 非 diff | §1.3 |

---

## 6. 三维评分明细

**D 需求 = 5.5/10**
- 加分：2018 年就存在的本地表格 diff 诉求（Ask HN 68 分/32 评论持续被顶）；csv diff 215 仓库说明有生态；DuckDB/Parquet 本地化趋势抬升文件存量。
- 减分：Parquet diff 仅 10 仓库、HN Parquet diff 仅 2 分；高分需求全在"跨库"（已服务）；最痛人群不用本地小窗。

**N 差异 = 7.5/10**
- 加分：三轴交集（GUI×多格式×git difftool）**无任何竞品同时占位**；Parquet GUI diff 全网空白；`git difftool` 是天然差异入口。
- 减分：能力可被"查看器+diff 库"快速复制，护城河低（非技术壁垒，是组合壁垒）。

**C 竞争 = 7.5/10（越高越有利）**
- 加分：直接竞品近零（唯一 GUI csv diff 是 2★ 玩具）；格局对新人友好。
- 减分：DBeaver Pro 能力面已覆盖大半、duckling/ParquetViewer 可低成本加功能；一旦验证需求，大玩家补刀风险真实存在。

---

## 7. 方法与局限（可回溯）

- GitHub 数据源：`gh search repos` / `gh api search/repositories|issues`；`gh repo view` 核实星标/归档/许可。限流已如实处理，计数可能因限流个别为空（已重试）。
- HN 数据源：`https://hn.algolia.com/api/v1/search?query=...&tags=story`（官方 API，可回溯 objectID）。
- 网页源链接：
  - DBeaver Data compare: https://dbeaver.com/docs/dbeaver/Data-compare/
  - DataGrip features: https://www.jetbrains.com/datagrip/features/
  - Redgate SQL Data Compare: https://www.red-gate.com/products/sql-development/sql-data-compare/
  - daff README: https://raw.githubusercontent.com/paulfitz/daff/master/README.md
  - ExtendsClass CSV compare: https://extendsclass.com/csv-diff.html
  - HN Datafold：item 31837307（127 分）、17924798（68 分）；DuckDB Local UI 926 分
- **局限/UNKNOWN**：dbForge(Devart) 官网 403、Harlequin 官网 429（已改用 GitHub 元数据替代）；VS Code Marketplace 搜索为前端渲染无法抓取安装量（相关扩展定性描述，安装量 UNKNOWN）；在线商业 CSV diff 站未穷举（DDG/Bing 被反爬拦截），仅核实 ExtendsClass 一家为代表。