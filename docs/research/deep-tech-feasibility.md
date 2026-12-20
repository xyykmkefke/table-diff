# TableDiff · 第二轮独立尽调：技术可行性与 POC 验证方案

> 聚焦：Kill-Switch 可执行验证 · 数据引擎横评 · egui vs Tauri · 单二进制打包 · diff 算法与内存 · 许可证合规 · Go/No-Go
> 尽调日期：2026-12-20 ｜ 方法：本机命令实测（Python 生成样本跑基准、git difftool 全链路、pyarrow 引擎基准、crates.io API 许可证）＋ egui/Tauri 仅文档推断 ｜ **只读项目源码，未改任何 src**
> 环境：Windows 11 Home China ｜ Python 3.12.5 / pandas 2.3.3 / pyarrow 26.0.0 / git 2.46.2.windows.1 ｜ **无 rustc/cargo**（故 Rust 侧为【推断】）

---

## 0. 严谨性声明

| 标记 | 含义 |
|---|---|
| 【实测】 | 本机命令直接跑出的一手数据（时间/内存/退出码/输出/CLI 行为/API 返回） |
| 【推断】 | 基于实测或公开文档的合理演绎，未在本机 100% 复现（尤指 Rust/egui 侧，因无 rustc） |
| 【UNKNOWN】 | 无法确认，需下一轮 POC 实测 |

**关键方法学声明（严谨性核心）**：
- 本轮 daff 基准用的是 **pip `daff` 1.4.2 = paulfitz/daff 的 Python(Haxe 转译) 移植版**（`pip show` 已确认 author=Paul Fitzpatrick、home=github.com/paulfitz/daff、MIT）。**其绝对耗时为悲观值**——原生 `daff.exe`（C++/Haxe 编译产物）常数项更快（经验约 3–10×）。但 **算法复杂度/超线性趋势与内存量级结论成立**。POC 阶段须用原生 `daff.exe` 复测绝对值（见 KS1 复测命令）。
- 生成样本：10k/100k/1M 行 ×10 列，100k×50 列；b 版含 ~1% 单元格修改 + ~1% 散点删行 + 100 新增行（贴近真实 drift）。脚本 `gen_samples.py`（见附录 A），**不改项目源码**，仅写系统 Temp。

---

## 1. KS1｜daff 大文件性能基准（【实测】）

### 1.1 实测数据（daff 1.4.2 Python 移植版）

| 用例 | 行×列 | A 文件 | 墙钟耗时 | 峰值 RSS | 输出字节/行数 | 退出码 | 结论 |
|---|---|---|---|---|---|---|---|
| s10k | 10,000×10 | 751 KB | **2.94 s** | 51.7 MB | 68 KB / 892 行 | 0 | 10k 已近 3s，体感偏慢 |
| s100k | 100,000×10 | 8.5 MB | **32.87 s** | 374.3 MB | 647 KB / 8,060 行 | 0 | 明显卡顿 |
| w100kx50 | 100,000×50 | 47 MB | **111.8 s** | 1,345 MB | 3.4 MB / 8,060 行 | 0 | 宽度近线性放大 |
| s1m | 1,000,000×10 | 95 MB | **>300 s（未跑完，被 kill）** | **≥3,364 MB** | — | killed | **不适合大文件** |

**标度率【实测推算】**：
- 行扩展：100k 行 32.9s ≈ 10k 行 2.94s 的 11.2×（≈ 近线性偏低阶超线性），推到 1M 应 ≈ 330s+，与“>300s 未完成”吻合。
- 内存 ≈ **3.7 KB/行**（10 列，374MB/100k）；1M 应 ≈ 3.7GB，与实测 ≥3.36GB 吻合；50 列时 ≈ **13 KB/行**（1.35GB/100k）。**内存随行数线性膨胀，会 OOM 风险。**

### 1.2 输出可读性（【实测】）

- 默认格式已做**未变行剪枝**：`...` 折叠连续未变行；`->` 行内联单元格 diff（如 `v100_2->CHANGED_100`）；`---` 删除行、`+++` 新增行；`@@` 表头。**输出行数正比于“变更数”而非总行数**（这点比想象好）。
- 但 10k 行含 ~300 处变更即产出 **892 行**，需长距离滚动；**无并排、无 GUI 交互、无“仅看差异/按列过滤/跳转”**。→ “3 秒看懂”在大变更集下**不成立**，这正是 TableDiff 差异化空间。

### 1.3 POC 验证方案（可执行）

**样本生成（已跑通，附录 A）**：
```bash
python gen_samples.py          # 产出 s10k / s100k / s1m / w100kx50 各 a/b 对
```

**基准（已跑通，附录 B，含 psutil 轮询峰值 RSS）**：
```bash
python bench.py                # 逐用例打印 time / peakRSS / outBytes / outLines / rc
```

**原生 daff 复测（POC 必做，替换悲观绝对值）**：从 https://github.com/paulfitz/daff/releases 下载 `daff.exe`（Windows 原生），把 `bench.py` 的 `DAFF` 常量指向原生 exe 重跑，对比 `daff a.csv b.csv` 与 `daff --context 3 --all-rows` 的耗时。

### 1.4 “够快够读”量化阈值与判定方法（建议写入验收）

| 维度 | 阈值（Go 门槛） | 判定方法 |
|---|---|---|
| 首屏延迟（≤10k 行） | **≤ 1.5 s**（体感即时；daff 实测 2.94s → 未达） | 端到端墙钟 |
| 中表（100k 行×10 列） | **≤ 5 s**（daff 32.9s → 未达） | 端到端墙钟 |
| 大表（1M 行）首屏 | **≤ 15 s** 且**可先展示可视窗**（daff >300s → 完全未达） | 首帧时间 + 渐进渲染 |
| 峰值内存 | **≤ 1.5 GB @1M 行×10 列**（daff ≥3.36GB → 未达） | 进程 RSS 峰值轮询 |
| 可读性 | 变更定位 **≤ 1 屏 40 行即见“差异摘要”**，且可“只看差异/按列过滤” | 输出行数/变更数比 + 交互能力 |

**判定结论【实测支撑】**：daff 在 **10k 已临界、100k 明显卡、1M 不可用**。→ ① **纯 CLI diff 引擎不构成 TableDiff 的技术壁垒**（用 arrow/DuckDB 重写解析+按主键哈希对齐可让 1M 行 < 数秒，见 §2/§5 实测：arrow 解析 1M 行仅 0.06s）；② TableDiff 的胜负手必须押在 **Parquet 支持 + 交互式 GUI“3 秒看懂”**，而非重造 diff；③ 同时证明 **“能优雅处理 100 万行”本身是可验证的差异化卖点**（daff 做不到）。

---

## 2. KS2｜git difftool 在 Windows 落地（【实测】全链路跑通）

### 2.1 实测发现（Git for Windows 2.46.2）

在本机建了含**中文 + 空格文件名**（`数据 表.csv`、`sub dir/inner file.csv`）与**增/删/改**的临时 git 仓库，配置 difftool 捕获实参，结论：

1. **difftool 实际只传 2 个参数**（不是第一轮猜的“7 个”）：`$LOCAL`、`$REMOTE`（各为临时 blob 文件）。第一轮“7 参数($LOCAL/$REMOTE/$PATH…)”是 **mergetool 的约定**（mergetool 传 `$BASE/$LOCAL/$REMOTE/$MERGED` 4 文件 + 环境变量）——**difftool 无 $PATH/$BASE/$MERGED**（实测 env 全空，仅位置参数）。
2. **文件被抽取到临时目录并按 basename 扁平化**：如 `C:\...\Temp/git-blob-a34720/数据 表.csv`（`sub dir/` 前缀被丢弃；每对文件独立 `git-blob-<hash>` 目录避免同名冲突）。
3. **增/删文件的缺失侧传 `/dev/null`（字面量）**：新增 → `$LOCAL=/dev/null, $REMOTE=<新文件>`；删除 → `$LOCAL=<旧文件>, $REMOTE=/dev/null`。**Rust 必须识别 `/dev/null` 与 `NUL` 为“空侧”。**
4. **`--dir-diff` 传 2 个目录**（带尾斜杠 `.../left/`、`.../right/`），且**完整保留目录树**：`left/dirA/数据 表.csv`、`right/dirB/new added.csv`；旧版在 left、新版在 right，单侧存在即为增/删。**多文件仓库用 --dir-diff 更干净。**
5. **路径分隔符混用**：`C:\Users\...\Temp/git-blob.../数据 表.csv`（反斜杠 + 正斜杠混用）；Rust `std::path::Path` 在 Windows 上两种分隔符都能解析。
6. **中文 + 空格文件名全程正常**（UTF-8 保真），作为独立 argv 传入无截断。
7. **退出码**：脚本 exit 0 → `git difftool` exit 0；配合 `trustExitCode true` 生效。
8. daff 自带 **`daff git`** 子命令（内建 git difftool 驱动），可与本方案对照。

### 2.2 可跑通的配置样例（【实测】有效）

```bash
git config --global diff.tool tablediff
git config --global difftool.tablediff.cmd '"C:/Program Files/TableDiff/tablediff.exe" "$LOCAL" "$REMOTE"'
git config --global difftool.tablediff.trustExitCode true
git config --global difftool.prompt false          # 不逐个询问
# 用 .gitattributes 让 CSV/TSV/NDJSON 走本工具（可选，配合 git diff 的 diff driver）
```
> 注意 cmd 里 `"$LOCAL"`/`"$REMOTE"` 必须用**双引号**包裹（防空格/中文路径被拆词），且这俩是 **git config 在运行时替换的占位符**，不是环境变量。

### 2.3 验证步骤（可复现）

```bash
# 1) 造仓库：含中文+空格文件、增删改
git init repo && cd repo
printf 'id,v\n1,a\n' > "数据 表.csv"; git add -A; git commit -qm c1
printf 'id,v\n1,a\n2,b\n' > "数据 表.csv"; rm old.csv 2>/dev/null; git add -A; git commit -qm c2
# 2) 配好上面的 difftool，然后：
git difftool --no-prompt HEAD~1 HEAD        # 逐文件：2 参数，增/删侧为 /dev/null
git difftool --no-prompt --dir-diff HEAD~1 HEAD   # 2 目录：left/ 旧、right/ 新，保留目录树
# 3) 断言：工具对 /dev/null 侧显示“新增/删除”，对中文+空格路径能正常打开
```
**POC 通过阈值**：上述两种模式 exit 0；`/dev/null` 与 `NUL` 均正确识别为空侧；中文+空格路径零报错；`--dir-diff` 能遍历 left/right 相对路径对齐（单侧→增/删）。**已在本机以探针脚本验证传参契约成立**；真实 GUI 侧对 `/dev/null`、`--dir-diff` 树遍历的处理待 M0 实现后复验（【UNKNOWN】仅剩 GUI 内部）。

---

## 3. KS3｜GUI 大文件渲染：egui 虚拟表格边界（【推断】/待 M0 实测）

> 本机无 rustc，无法实测帧率；以下为基于 egui 机制 + 架构推断，并给出可直接落地的 POC 骨架与阈值。

### 3.1 机制与边界【推断】
- egui 是 **immediate-mode**：每帧重建可见 UI。但 `ScrollArea` + `TableBuilder::body.rows(...)`/`show_rows` 只**对“可视窗口内的行”回调**，因此**渲染成本正比于可见行数（~30–60 行），与总行数无关**。→ **2M 行也可 60fps，只要真正虚拟化**。
- 真正的瓶颈不是“行数”，而是：①**持表内存**（2M×10 列 arrow ≈ 250MB，字符串列更甚）；②**宽表/长单元格的 glyph 布局**（每帧对可见单元格做 text layout，需缓存 galley）；③滚轮高频触发重绘时的 CPU。
- **风险点【推断】**：若误用非虚拟化 `Grid`/逐行 `add`，10 万行即卡死；大字符串单元格未缓存 galley 会让单帧 >16ms。

### 3.2 应对策略（分页 / 虚拟滚动 / 流式）
1. **虚拟滚动（首选）**：`egui_extras::TableBuilder::body(|body| body.rows(row_h, n_rows, |mut row| { let r=row.index(); /* 从行缓存取第 r 行 */ }))`——只绘制可视行。
2. **分页兜底**：大表默认每页 5,000 行（或“窗口 + 上/下翻页”），规避极端滚动条精度与一次性布局。
3. **流式/按需加载**：Parquet 用 arrow 的 `ParquetRecordBatchReader` 按 batch（如 8192 行）读取，CSV 用 `csv` 流式 + 行偏移索引；维护一个 **LRU 窗口缓存**（仅缓存当前视口 ± N 屏）；超大文件用 `memmap2` 映射 Parquet。
4. **diff 叠加层**：只对“可见行”计算单元格高亮，diff 结果用 `row_id -> change_bitmap` 侧存，避免整体物化。

### 3.3 POC 最小代码骨架（M0 直接跑）
```rust
// Cargo.toml: eframe="0.38", egui_extras={version="0.38", features=["datepicker"]}, arrow, parquet
use egui_extras::{TableBuilder, Column};

fn ui_table(ui: &mut egui::Ui, store: &RowStore, total: usize) {
    TableBuilder::new(ui)
        .striped(true)
        .column(Column::exact(70.0))            // 行号
        .columns(Column::remainder(), 10)       // 数据列
        .body(|body| {
            body.rows(18.0, total, |mut row| {
                let r = row.index();
                row.col(|ui| { ui.monospace(format!("{}", r)); });
                for c in 0..10 {
                    row.col(|ui| {
                        // 关键：只取当前可视行 r；命中 diff 位图则高亮
                        let (val, changed) = store.cell(r, c);
                        let text = egui::RichText::new(val);
                        ui.label(if changed { text.background_color(egui::Color32::from_rgb(60,180,90)) } else { text });
                    });
                }
            });
        });
}

fn main() -> eframe::Result<()> {
    let native = eframe::NativeOptions::default();
    eframe::run_native("TableDiff", native, Box::new(|_cc| Ok(Box::new(App::default()))))
}
```
`RowStore::cell(r,c)` 内部走 LRU window cache / Parquet batch 按需读，**绝不整表物化到 Vec<Vec<String>>**。

### 3.4 POC 通过阈值
| 指标 | 阈值（Go） | 说明 |
|---|---|---|
| 帧率 | **≥ 50 fps @1M 行、≥ 50 fps @2M 行（虚拟化）** | 用 `ctx.input(|i| i.stable_dt)` 采样 |
| 输入延迟（滚动/点击） | **≤ 16 ms/帧** | egui 帧时间 |
| 峰值内存 @2M×10 列 | **≤ 800 MB**（arrow 列式 + 窗口缓存） | 进程 RSS |
| 首屏（打开文件到出表） | **≤ 3 s @100 万行** | 端到端 |

> 注：`3 秒看懂` 建议定义为“**首屏 ≤3s @≤100 万行 + 差异摘要一屏可见 + 一键只看差异**”，不是“整表秒开”。KS3 是本项目**最大技术风险**，必须在 M0 先用上述骨架跑通 1M/2M 行压测再定。

---

## 4. 数据引擎横评（读 CSV/Parquet/JSONL/SQLite｜体积｜编译｜许可证）

| 引擎 | CSV | Parquet | JSONL | SQLite | 磁盘/二进制代价 | 编译复杂度 | 许可证【实测】 | 备注 |
|---|---|---|---|---|---|---|---|---|
| **duckdb-rs (bundled)** | ✅ 强（`read_csv_auto`） | ✅ 强 | ✅ `read_json_auto` | ✅ 可挂 SQLite/读 | **高**：静态链入 DuckDB(C++)，exe +~25–40MB，首次编译数分钟 | 高（需 C++ 工具链/预编译库） | **MIT** | 一个引擎覆盖全格式 + SQL 查询，但体积重 |
| **polars** | ✅ | ✅ | ✅(ndjson) | ✗（需桥接） | 中高：+~10–20MB，编译重（大量泛型） | 高 | **MIT** | DataFrame 体验好，内存列式 |
| **arrow (+parquet)** | ✅(arrow-csv) | ✅ 原生 | 间接 | ✗ | 中：+~5–10MB | 中 | **Apache-2.0** | 列式计算底座，快、可控，无 SQL |
| **rusqlite (bundled)** | 间接 | ✗ | ✗ | ✅ 原生 | **低**：SQLite amalgamation +~1–2MB | 低 | **MIT** | SQLite 读取最优解，别当 CSV/Parquet 引擎 |
| **csv crate** | ✅ 极轻 | ✗ | ✗ | ✗ | **极低**：<0.1MB | 极低 | **Unlicense/MIT** | 只做 CSV 流式解析 |

**引擎侧实测代理（pyarrow 26，arrow 生态同源）【实测】**：
- 1M×10 CSV：`pyarrow.csv` 解析 **0.06s**、arrow 内存 **118MB**（pandas object 则 2.3s/505MB）。
- 1M×10 → Parquet：zstd 写 0.52s / **6.7MB**，读 0.83s；snappy 46.6MB。
- → 证明“解析不是瓶颈，daff 的 >300s 全在对齐算法”。arrow/Parquet 完全可支撑 1M+ 行。

### 推荐组合【推断，基于实测 + 体积权衡】
- **A 方案（推荐，体积优先）**：`csv`（CSV）+ `arrow`/`parquet`（Parquet，流式 batch）+ `serde_json`（JSONL）+ `rusqlite(bundled)`（SQLite）。exe 体积可控（~10–20MB），无 SQL 依赖负担，**首屏最快、内存最可控**。
- **B 方案（能力优先）**：`duckdb-rs(bundled)` 单引擎通吃四格式 + SQL 下推（大表聚合/过滤省事），代价 exe +~30MB、编译重、冷启动略高。
- **结论倾向 A**：本项目是“可视化 diff”而非“查询引擎”，不需要 SQL 全功能；A 更贴合单二进制轻量定位。若后续要“按 SQL 过滤再 diff”，再切 B。

---

## 5. egui vs Tauri 取舍（结论倾向：**egui**）

| 维度 | egui/eframe | Tauri |
|---|---|---|
| 依赖 | **纯 Rust 原生窗口，无 WebView** | 依赖系统 **WebView2**（Win11 自带；Win10 需 Evergreen Runtime，未装则需引导/内置安装器） |
| exe 体积 | 中（~5–15MB，含字体） | 小（~3–10MB，但安装包/内置 WebView2 离线包可达 ~100MB+） |
| 冷启动 | **快（原生，~100–300ms）** | 中（WebView2 初始化 + 前端框架，~300ms–1s+） |
| 大表格性能 | 虚拟滚动后 60fps 可控（见 §3）；immediate-mode 每帧重建可见行 | 可用虚拟列表（如 tanstack-virtual）也很强，但 JS↔Rust IPC 传大数据有序列化开销 |
| UI 表现力 | 够用（组件偏基础，需自绘） | **强**（Web 生态，样式丰富） |
| 许可 | MIT/Apache【实测】 | Apache-2.0/MIT【实测】 |
| 复杂/依赖 | 低 | 高（前端工具链 + IPC + 两端） |

**结论【推断】**：本项目核心是**本地大表 + 单二进制 + 秒级冷启动 + git difftool 被频繁唤起**——这些正是 egui 的强项（无 WebView2 依赖、启动快、单 exe）；Web UI 的视觉优势对“看差异”非决定性。**倾向 egui**。Tauri 保留为“若要复刻 Web 级 UI/复杂报表”的备选（见 ADR 0001 已列）。若目标用户群大量在 Win10 且不愿装 WebView2，egui 的优势进一步放大。

---

## 6. 单二进制打包（【推断】基于生态常识与体积量级）

| 项 | 预期 | 说明 |
|---|---|---|
| exe 体积（A 方案：csv+arrow+parquet+rusqlite+egui） | **~10–20 MB**（release, LTO, strip） | 主要来自 egui 字体(~1–2MB) + arrow | 
| exe 体积（B 方案：+duckdb-rs bundled） | **~35–55 MB** | **DuckDB 体积代价 +~25–35MB**（静态链入 C++ 合并文件）；换 SQL 能力 |
| 交叉编译 | 目标 `x86_64-pc-windows-msvc`（MSVC 工具链）。**DuckDB bundled 与 MSVC 有一定编译门槛**（CMake/预编译 libduckdb）；A 方案纯 Rust 更易交叉/可复现 | 【UNKNOWN】需 M0 实测 CI 构建时长 |
| 冷启动 | egui 原生 ~100–300ms；带 DuckDB 初始化略增（连库/加载扩展） | 目标 **< 500ms** |
| 体积优化手段 | `lto=true`, `codegen-units=1`, `strip=true`, `panic=abort`, opt-level="z"` | 可显著压体积 |

**风险【推断】**：DuckDB bundled 会**双杀体积与编译复杂度**——这也是推荐 A 方案的另一理由。若产品定位“轻量 diff”，不应为 SQL 全功能付出 ~30MB 体积。

---

## 7. diff 算法与内存策略

### 7.1 三层 diff
1. **schema diff**：列名 / 类型 / 顺序 / 可空 / 主键 声明逐项比较 → 生成“列级 added/removed/renamed/retyped”。
2. **行级对齐**（决定“哪行是改、哪行是增/删”）：
   - **有主键（推荐默认）**：按主键**哈希 join** 对齐，O(n+m)，内存 = 主键→行索引表。**大表首选**。
   - **无主键**：退化用 `similar`（Myers/Patience/LCS）做行级 diff；但 **LCS/Myers 是 O(n·d)/O(n²) 量级，百万行不可直接跑**（这正是 daff 卡死的原因）。无主键大表须先做“启发式分块 + 键化哈希”（如整行哈希求交 + 局部相似）或强制要求/推断主键。
3. **单元格级**：主键对齐后，逐字段比较（值 + 类型）；高亮用 `row_id -> bitmap` 侧存，可见行按需查。

### 7.2 内存策略（限内存/流式）
- **列式存储**：arrow 列式（1M×10 ≈118MB，实测）远优于 `Vec<Vec<String>>`。
- **按需加载**：Parquet `RecordBatchReader` 按 8192 行 batch；CSV 流式 + 稀疏行偏移索引；超大文件 `memmap2`。
- **窗口化 diff**：仅对可视窗 ± N 屏做单元格比较与高亮计算，diff 中间结果 LRU 淘汰。
- **两遍法**：第一遍流式建“主键哈希表 + 变更指纹”；第二遍按视口拉取并物化高亮。
- **硬阈值**：@2M 行×10 列目标 ≤800MB（§3.4）。

### 7.3 可选 crate
`similar`（Apache-2.0【实测】，`TextDiff`/`capture_diff_slices`，支持 Myers/Patience）做无主键行级；`rayon`（MIT/Apache）并行单元格比较；`hashbrown`（MIT/Apache）主键索引。

---

## 8. 许可证合规（【实测】crates.io API，均允许闭源/开源分发，无 GPL 传染）

| crate | 版本 | 许可证 | 类 | 闭源分发 | 备注 |
|---|---|---|---|---|---|
| duckdb (duckdb-rs) | 1.20001.0 | **MIT** | 宽松 | ✅ | 底层 DuckDB C++ 亦 MIT |
| polars | 0.55.2 | **MIT** | 宽松 | ✅ | |
| arrow (arrow-rs) | 60.2.0 | **Apache-2.0** | 宽松 | ✅ | 需保留 NOTICE/许可声明 |
| rusqlite | 0.44.0 | **MIT** | 宽松 | ✅ | 捆绑 SQLite 为 Public Domain |
| csv | 1.4.0 | **Unlicense/MIT** | 宽松 | ✅ | |
| eframe / egui | 0.38.1 | **MIT OR Apache-2.0** | 宽松 | ✅ | 双许可任选 |
| tauri | 2.13.1 | **Apache-2.0 OR MIT** | 宽松 | ✅ | 备选方案，亦宽松 |
| similar | 3.3.0 | **Apache-2.0** | 宽松 | ✅ | |

**合规结论【实测支撑】**：所选 crate **全部为 MIT / Apache-2.0 / Unlicense**（少数双许可），**无 GPL/AGPL/SSPL 等 copyleft**，**闭源或开源分发皆可**，只需按 Apache-2.0 保留 NOTICE/许可文本。**唯一 GPL 风险来自“抄第三方 GPL 源码”**——竞品 `mukunku/ParquetViewer`、`deg4uss3r/parquet_diff` 为 **GPL-3.0**，**严禁拷贝其任何代码**（仅可参考思路）。建议 CI 加 `cargo-deny`/`cargo-about` 做依赖许可证门禁。

---

## 9. 结论

### 9.1 技术 Go / No-Go
**Go（技术可行，条件性）**：核心路径（arrow/parquet 解析、按主键哈希对齐、egui 虚拟化渲染、git difftool 落地、单二进制打包）**均已找到成熟可落地组合**；本机已实测证明解析不是瓶颈、difftool 传参契约可跑通、许可证全部合规。**无颠覆性技术障碍。**

### 9.2 最大技术风险（按严重度）
1. **egui 大文件渲染（KS3）**：本机无 rustc 未实测，虚拟化若实现不当 10 万行即卡——**最大风险，M0 必须压测**。
2. **无主键大表行对齐**：LCS/Myers 不可用于百万行（daff 即栽在这）；必须主键哈希优先 + 无主键降级策略。
3. **DuckDB bundled 的体积/编译/冷启动代价**：倾向绕开（A 方案）。
4. **原生 daff 绝对值未测**：本轮用 Python 移植版，绝对值悲观；POC 须原生复测（趋势结论不受影响）。
5. **git difftool 的 `/dev/null`、`--dir-diff` 树遍历、GUI 内部处理**待 M0 复验（传参契约已确认）。

### 9.3 第一个 POC 应验证什么（按优先级）
1. **egui 1M/2M 行虚拟表格压测**（§3.3 骨架）：测帧率/内存/首屏——**决定 KS3 生死**。
2. **原生 daff vs 自研引擎对比**：用原生 `daff.exe` 复测 KS1 三档，与 arrow 方案（1M 解析 0.06s 级）对照，量化“快 N 倍”。
3. **git difftool 真机端到端**：GUI 打开 `/dev/null` 侧、`--dir-diff` 遍历左右树、中文+空格路径。
4. **单二进制体积实测**：A 方案 release 构建 exe 体积/冷启动（目标 ≤20MB / ≤500ms）。

### 9.4 F 评分：**8.0 / 10**（维持第一轮结论，本轮以实测加固）

**依据（升维明细）**：
- **加分【实测】**：解析层 1M 行 arrow 0.06s/118MB、Parquet 6.7MB——数据引擎无瓶颈；git difftool 传参契约、`/dev/null`、`--dir-diff`、中文/空格路径全链路跑通；全部 crate 许可证宽松合规无 GPL；daff 1M 行 >300s 反而**强化了差异化空间**（大表优雅处理是可验证卖点）。
- **扣分【推断/UNKNOWN】**：egui 大文件帧率/内存本机未实测（最大不确定项）；无主键大表对齐算法工程量大；DuckDB bundled 体积/编译代价；Rust 交叉编译与 CI 构建时长未验证。
- **为何仍给 8.0**：技术路径全部成熟 crate 组合、无 GPL 传染、关键传参契约已实测跑通；真正的风险集中在“可优化的性能工程”而非“能不能做”。若 M0 的 egui 压测通过（≥50fps@2M），可上修至 8.5。

---

## 附录 A：样本生成脚本 `gen_samples.py`（【实测】跑通）
```python
import csv, os
OUT = os.path.dirname(os.path.abspath(__file__))
def gen(name, rows, cols, mod_ratio=0.01, add_rows=100, del_rows=50):
    fields = ["id"] + [f"c{i}" for i in range(1, cols)]
    mod_every = max(1, int(1/mod_ratio))
    with open(os.path.join(OUT,f"{name}_a.csv"),"w",newline="",encoding="utf-8") as fa, \
         open(os.path.join(OUT,f"{name}_b.csv"),"w",newline="",encoding="utf-8") as fb:
        wa,wb=csv.writer(fa),csv.writer(fb); wa.writerow(fields); wb.writerow(fields)
        for r in range(rows):
            row=[r]+[f"v{r}_{c}" for c in range(1,cols)]; wa.writerow(row)
            if r%97==0 and r<rows-del_rows: continue
            brow=list(row)
            if r%mod_every==0: brow[1+(r%(cols-1))]=f"CHANGED_{r}"
            wb.writerow(brow)
        for k in range(add_rows):
            b=rows+k; wb.writerow([b]+[f"new{b}_{c}" for c in range(1,cols)])
gen("s10k",10_000,10); gen("s100k",100_000,10); gen("s1m",1_000_000,10); gen("w100kx50",100_000,50)
```

## 附录 B：基准脚本 `bench.py`（【实测】跑通，psutil 轮询峰值 RSS）
```python
import subprocess,time,os,threading,psutil
OUT=os.path.dirname(os.path.abspath(__file__)); DAFF=r"...\Scripts\daff.exe"
def run(a,b):
    t0=time.perf_counter(); p=subprocess.Popen([DAFF,a,b],stdout=subprocess.PIPE,stderr=subprocess.PIPE); peak=[0]
    def poll():
        pr=psutil.Process(p.pid)
        while p.poll() is None:
            try:
                r=pr.memory_info().rss
                if r>peak[0]: peak[0]=r
            except: pass
            time.sleep(0.01)
    th=threading.Thread(target=poll); th.start(); out,err=p.communicate(); th.join()
    return time.perf_counter()-t0, peak[0]/1048576, len(out), out.count(b"\n"), p.returncode
# 逐用例 (label, fa, fb) 调用 run 打印 time/peakRSS/outBytes/outLines/rc
```

## 附录 C：git difftool 探针（【实测】捕获的实参契约）
- 普通模式：`argc=2`，`ARG1/ARG2 = C:\...\Temp/git-blob-<hash>/<basename>`；增/删侧为 `/dev/null`。
- `--dir-diff`：`argc=2`，`ARG1/ARG2 = .../git-difftool.<hash>/left/`、`.../right/`（尾斜杠、保留 `dirA/`、`dirB/` 相对树）。
- 中文 `数据 表.csv`、带空格 `inner file.csv` 均原样保真传入。