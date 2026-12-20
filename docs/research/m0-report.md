# TableDiff M0 验证报告（自动生成）

生成时间：2026-12-20T13:49:42

| 检查项 | 结果 | 说明 |
|---|---|---|
| egui-bench | PASS | 100万行: fps=554 peakMem=14MB |
| egui-note | INFO | headless UI 构建基准（非真实 GPU 帧率），用于判断大表是否卡顿 |

**结论：无 FAIL。** 结合阈值判定 Go / No-Go（详见 docs/M0-verification.md）。