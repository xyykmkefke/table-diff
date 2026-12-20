# TableDiff · M0 可行性验证方案

> 目标：在写产品代码前，用最小代价验证 3 条生死线（Kill-Switch），决定 Go / No-Go。
> 脚本：`scripts/verify-diff.ps1`（三件套）+ `scripts/egui-render-poc/`（压测 POC）。

## 一、三件套与通过阈值

| 检查项 | 验证什么 | 通过 / 判定阈值 | 说明 |
|---|---|---|---|
| **gen**（样本） | 生成测试数据 | 生成 `a/b_{1万,10万,100万}.csv` | 由 python 生成 |
| **daff**（基准） | 纯 CLI 对大表的极限 | 记录耗时/内存；`100 万行 ≥300s 或 ≥3GB 或 OOM` → **证明纯 CLI 无壁垒，TableDiff 有机会** | 对照 daff 现状 |
| **difftool** | git 集成能否落地 | 退出码 0 + wrapper 收到 2 个路径 + `--dir-diff` 正常 + 中文/空格路径 OK | 真 git 仓库验证 |
| **egui**（压测） | 百万行大表会不会卡 | `100 万行 fps ≥ 50 且峰值内存 ≤ 800MB` | headless UI 构建基准（非真实 GPU 帧率） |

## 二、依赖

- **python**（生成样本）
- **daff**：`pip install daff`（或下载官方二进制）
- **git**（difftool 验证）
- **Rust 工具链**（仅 egui 压测需要）：`rustup` + `cargo`；首次 `cargo build` 需联网下载 crates

缺失依赖会自动 `SKIP` 对应项，不影响其余项。

## 三、执行

```powershell
# 仅看环境与依赖是否就绪
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-diff.ps1 -Mode check

# 单独跑某一项（gen / daff / difftool / egui）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-diff.ps1 -Mode daff

# 全量跑（生成样本 + daff 基准 + difftool + egui），并写报告 docs/research/m0-report.md
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-diff.ps1 -Mode all
```

路径可用环境变量覆盖（避免硬编码）：`TABLE_DIFF_SAMPLE_DIR` / `DAFF_BIN` / `CARGO_BIN` / `TABLE_DIFF_REPORT_DIR`。

## 四、Go / No-Go 判定规则

- **difftool = FAIL** → 直接 No-Go（"替代文本 diff"卖点不成立）。
- **egui = FAIL**（fps<50 或 mem>800MB）→ 降级：先做虚拟滚动/分页优化或改 Tauri，未解决则砍掉"百万行"承诺，限定"首屏小表 3 秒看懂"。
- **daff = INFO（大表吃力）** → 属**利好**，确认 TableDiff 的"大表 + GUI"差异化成立；若 daff 在百万行仍飞快，则差异化需另找（Parquet/GUI 体验）。
- 全部无 FAIL 且 egui 过线 → **M0 通过，可上修 F 至 8.5，进入 M1**。

## 五、结果记录（跑完回填）

| 日期 | gen | daff 1M | difftool | egui fps/mem | 结论 |
|---|---|---|---|---|---|
| 2026-12-20 | PASS（1万/10万/100万） | 1万 0.9s / 10万 8.5s / **100万 75.4s @5MB** | PASS（退出码 0、收到 2 路径、中文/空格 OK） | **100万行 fps≈554 / peakMem≈14MB** | **M0 通过**：三 KS 全过；daff 100万仅 75.4s 未崩溃 → 差异化须押「GUI 交互秒级」而非「大表绝对优势」 |