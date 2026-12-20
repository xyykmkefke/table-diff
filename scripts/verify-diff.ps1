<#
.SYNOPSIS
  TableDiff M0 可行性验证脚本（三件套：daff 基准 / git difftool 真机 / egui 大表压测）。
.DESCRIPTION
  逐条验证 README 的 Kill-Switch，输出 PASS/FAIL/SKIP 汇总并生成报告。
  路径均可用环境变量覆盖，避免硬编码：
    TABLE_DIFF_SAMPLE_DIR  样本目录 (默认 ..\assets\sample-data)
    DAFF_BIN               daff 可执行 (默认 PATH 上的 daff)
    CARGO_BIN              cargo 可执行 (默认 PATH 上的 cargo)
    TABLE_DIFF_REPORT_DIR  报告目录 (默认 ..\docs\research)
.PARAMETER Mode
  all | check | gen | daff | difftool | egui
.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-diff.ps1 -Mode check
.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-diff.ps1 -Mode all
#>
[CmdletBinding()]
param(
    [ValidateSet('all', 'check', 'gen', 'daff', 'difftool', 'egui')]
    [string]$Mode = 'all',
    [int[]]$Rows = @(10000, 100000, 1000000)
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch {}

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if ($env:TABLE_DIFF_SAMPLE_DIR) { $SampleDir = $env:TABLE_DIFF_SAMPLE_DIR } else { $SampleDir = Join-Path $ScriptDir '..\assets\sample-data' }
if ($env:DAFF_BIN) { $DaffBin = $env:DAFF_BIN } else { $DaffBin = 'daff' }
if ($env:CARGO_BIN) { $CargoBin = $env:CARGO_BIN } else { $CargoBin = 'cargo' }
if ($env:TABLE_DIFF_REPORT_DIR) { $ReportDir = $env:TABLE_DIFF_REPORT_DIR } else { $ReportDir = Join-Path $ScriptDir '..\docs\research' }
$EguiProj = Join-Path $ScriptDir 'egui-render-poc'

$Thresholds = [ordered]@{
    DaffHugeRows    = 1000000
    DaffHugeSeconds = 300
    EguiRows        = 1000000
    EguiMinFps      = 50
    EguiMaxMemMB    = 800
}

$Results = New-Object System.Collections.Generic.List[object]
function Add-Result([string]$Item, [string]$Status, [string]$Detail) {
    $Results.Add([pscustomobject]@{ Item = $Item; Status = $Status; Detail = $Detail }) | Out-Null
    Write-Host ("[{0}] {1} - {2}" -f $Status, $Item, $Detail)
}
function Have([string]$c) { return [bool](Get-Command $c -ErrorAction SilentlyContinue) }

$pyOk = Have 'python'
$gitOk = Have 'git'
if ($DaffBin -eq 'daff') { $daffOk = Have 'daff' } else { $daffOk = Test-Path $DaffBin }
if ($CargoBin -eq 'cargo') { $cargoOk = Have 'cargo' } else { $cargoOk = Test-Path $CargoBin }

function Show-Check {
    Write-Host '=== TableDiff M0 环境检查 ==='
    Write-Host ("python  : {0}" -f $(if ($pyOk) { 'OK' } else { '缺失(用于生成样本)' }))
    Write-Host ("git     : {0}" -f $(if ($gitOk) { 'OK' } else { '缺失(用于 difftool 验证)' }))
    Write-Host ("daff    : {0}" -f $(if ($daffOk) { 'OK' } else { '缺失(pip install daff 或下载二进制)' }))
    Write-Host ("cargo   : {0}" -f $(if ($cargoOk) { 'OK' } else { '缺失(需 Rust 工具链，egui 压测用)' }))
    Write-Host ("样本目录: {0}" -f $SampleDir)
    Write-Host ("报告目录: {0}" -f $ReportDir)
    Write-Host ("阈值    : daff 大表={0}行/{1}s; egui={2}行 fps>={3} mem<={4}MB" -f `
            $Thresholds.DaffHugeRows, $Thresholds.DaffHugeSeconds, $Thresholds.EguiRows, $Thresholds.EguiMinFps, $Thresholds.EguiMaxMemMB)
}

function Invoke-GenSamples {
    if (-not $pyOk) { Add-Result 'gen-samples' 'SKIP' 'python 缺失，无法生成样本'; return }
    New-Item -ItemType Directory -Force -Path $SampleDir | Out-Null
    $py = @'
import csv, os, sys
out, n = sys.argv[1], int(sys.argv[2])
os.makedirs(out, exist_ok=True)
def make(name, rows, drift=False):
    p = os.path.join(out, name)
    with open(p, 'w', newline='', encoding='utf-8') as f:
        w = csv.writer(f)
        w.writerow(['id', 'name', 'amount', 'ts'])
        for i in range(rows):
            amt = i * 1.5 + (0.01 if (drift and i % 1000 == 0) else 0.0)
            w.writerow([i, 'user_%d' % i, '%.2f' % amt, '2026-01-01T00:00:%02d' % (i % 60)])
make('a_%d.csv' % n, n, False)
make('b_%d.csv' % n, n, True)
print('generated', n)
'@
    $tmp = Join-Path $SampleDir '_gen_sample.py'
    [System.IO.File]::WriteAllText($tmp, $py, [System.Text.Encoding]::ASCII)
    foreach ($n in $Rows) {
        & python $tmp $SampleDir $n | Out-Null
        if ($LASTEXITCODE -eq 0) { Add-Result ("gen-$n") 'PASS' ("已生成 a_$n.csv / b_$n.csv") }
        else { Add-Result ("gen-$n") 'FAIL' 'python 生成失败' }
    }
    Remove-Item $tmp -ErrorAction SilentlyContinue
}

function Invoke-DaffBench {
    if (-not $daffOk) { Add-Result 'daff-bench' 'SKIP' "$DaffBin 未安装（pip install daff），跳过"; return }
    foreach ($n in $Rows) {
        $a = Join-Path $SampleDir ("a_$n.csv"); $b = Join-Path $SampleDir ("b_$n.csv")
        if (-not (Test-Path $a) -or -not (Test-Path $b)) { Add-Result ("daff-$n") 'SKIP' '样本缺失（先跑 -Mode gen）'; continue }
        $outFile = Join-Path $env:TEMP ("daff_$n.out")
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $proc = Start-Process -FilePath $DaffBin -ArgumentList @($a, $b) -NoNewWindow -PassThru -RedirectStandardOutput $outFile -ErrorAction Stop
        $peak = 0
        $maxWait = [double]($Thresholds.DaffHugeSeconds + 60)
        while (-not $proc.HasExited -and $sw.Elapsed.TotalSeconds -lt $maxWait) {
            try { $proc.Refresh(); if ($proc.PeakWorkingSet64 -gt $peak) { $peak = $proc.PeakWorkingSet64 } } catch {}
            Start-Sleep -Milliseconds 200
        }
        $timedOut = $false
        if (-not $proc.HasExited) { $timedOut = $true; try { $proc.Kill() } catch {} }
        $sw.Stop()
        $sec = [math]::Round($sw.Elapsed.TotalSeconds, 1)
        $mem = [math]::Round($peak / 1MB, 0)
        $detail = "$n 行：${sec}s / ${mem}MB"
        if ($timedOut) { $detail += "（超时被终止）" }
        if ($n -ge $Thresholds.DaffHugeRows -and ($sec -ge $Thresholds.DaffHugeSeconds -or $mem -ge 3000 -or $timedOut)) {
            $detail += " → 大表吃力，CLI 无壁垒、TableDiff 有机会"
        }
        Add-Result ("daff-$n") 'INFO' $detail
        Remove-Item $outFile -ErrorAction SilentlyContinue
    }
}

function Invoke-DiffTool {
    $ErrorActionPreference = 'Continue'
    if (-not $gitOk) { Add-Result 'difftool' 'SKIP' 'git 缺失'; return }
    if (-not $pyOk) { Add-Result 'difftool' 'SKIP' 'python 缺失（记录参数用）'; return }
    $work = Join-Path $env:TEMP ("td_difftool_" + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force -Path $work | Out-Null
    $cap = Join-Path $work 'cap'; New-Item -ItemType Directory -Force -Path $cap | Out-Null
    $rec = Join-Path $work 'record.py'
    $py = @'
import sys, os
cap = os.environ.get('TD_CAP', '.')
with open(os.path.join(cap, 'args.txt'), 'w', encoding='utf-8') as f:
    f.write('\n'.join(sys.argv[1:]))
'@
    [System.IO.File]::WriteAllText($rec, $py, [System.Text.Encoding]::ASCII)
    $env:TD_CAP = $cap
    $recFwd = $rec -replace '\\', '/'
    $extcmd = 'python ' + $recFwd
    Push-Location $work
    try {
        git init -q 2>$null
        $fname = '数据 表.csv'
        [System.IO.File]::WriteAllText((Join-Path $work $fname), "id,amount`n1,10`n2,20`n", (New-Object System.Text.UTF8Encoding($false)))
        git add -- $fname 2>$null
        git -c user.email=a@b.c -c user.name=t commit -qm init 2>$null
        [System.IO.File]::WriteAllText((Join-Path $work $fname), "id,amount`n1,15`n2,20`n", (New-Object System.Text.UTF8Encoding($false)))
        $env:GIT_PAGER = 'cat'
        $argsFile = Join-Path $cap 'args.txt'
        Remove-Item $argsFile -ErrorAction SilentlyContinue
        git difftool --no-prompt --extcmd $extcmd -- $fname 2>$null | Out-Null
        $code = $LASTEXITCODE
        Start-Sleep -Milliseconds 200
        if (Test-Path $argsFile) {
            $arr = @(Get-Content $argsFile)
            $captured = ($arr -join ' | ')
            if ($code -eq 0 -and $arr.Count -ge 2) { Add-Result 'difftool-run' 'PASS' ("退出码=0；收到 {0} 个路径：{1}" -f $arr.Count, $captured) }
            else { Add-Result 'difftool-run' 'FAIL' ("退出码={0}；路径数={1}；{2}" -f $code, $arr.Count, $captured) }
        }
        else { Add-Result 'difftool-run' 'FAIL' '未捕获到参数（未调起 extcmd）' }
        Remove-Item $argsFile -ErrorAction SilentlyContinue
        git difftool --no-prompt --extcmd $extcmd --dir-diff 2>$null | Out-Null
        if (Test-Path $argsFile) {
            $dd = @(Get-Content $argsFile)
            Add-Result 'difftool-dir-diff' 'INFO' ("--dir-diff 退出码={0}；收到 {1} 个目录：{2}" -f $LASTEXITCODE, $dd.Count, ($dd -join ' | '))
        }
        else { Add-Result 'difftool-dir-diff' 'INFO' ("--dir-diff 退出码={0}" -f $LASTEXITCODE) }
    }
    catch { Add-Result 'difftool-run' 'FAIL' ('异常: ' + $_.Exception.Message) }
    finally { Pop-Location; Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue }
}

function Invoke-Egui {
    $ErrorActionPreference = 'Continue'
    if (-not $cargoOk) { Add-Result 'egui-bench' 'SKIP' 'cargo 缺失（需 Rust 工具链），装好后重跑 -Mode egui'; return }
    $cargoToml = Join-Path $EguiProj 'Cargo.toml'
    if (-not (Test-Path $cargoToml)) { Add-Result 'egui-bench' 'SKIP' '缺少 egui-render-poc 工程'; return }
    Push-Location $EguiProj
    try {
        Write-Host '正在编译 egui POC（首次需联网下载 crates，可能数分钟）...'
        & $CargoBin build --release 2>&1 | Out-Host
        if ($LASTEXITCODE -ne 0) { Add-Result 'egui-bench' 'FAIL' 'cargo build 失败（检查网络/crates）'; return }
        $exe = Join-Path $EguiProj 'target\release\egui-render-poc.exe'
        if (-not (Test-Path $exe)) { Add-Result 'egui-bench' 'FAIL' '未找到 POC 可执行文件'; return }
        $outFile = Join-Path $env:TEMP 'egui_out.txt'
        $proc = Start-Process -FilePath $exe -ArgumentList @('--rows', $Thresholds.EguiRows, '--frames', '300') -NoNewWindow -PassThru -RedirectStandardOutput $outFile -ErrorAction Stop
        $peak = 0
        while (-not $proc.HasExited) {
            try { $proc.Refresh(); if ($proc.PeakWorkingSet64 -gt $peak) { $peak = $proc.PeakWorkingSet64 } } catch {}
            Start-Sleep -Milliseconds 100
        }
        $json = Get-Content $outFile -Raw
        $fps = 0.0
        $m = [regex]::Match($json, '"fps":\s*([0-9.]+)')
        if ($m.Success) { $fps = [double]$m.Groups[1].Value }
        $mem = [math]::Round($peak / 1MB, 0)
        if ($fps -ge $Thresholds.EguiMinFps -and $mem -le $Thresholds.EguiMaxMemMB) {
            Add-Result 'egui-bench' 'PASS' ("100万行: fps={0} peakMem={1}MB" -f $fps, $mem)
        }
        else { Add-Result 'egui-bench' 'FAIL' ("100万行: fps={0} peakMem={1}MB（需 fps>={2}, mem<={3}）" -f $fps, $mem, $Thresholds.EguiMinFps, $Thresholds.EguiMaxMemMB) }
        Add-Result 'egui-note' 'INFO' 'headless UI 构建基准（非真实 GPU 帧率），用于判断大表是否卡顿'
    }
    catch { Add-Result 'egui-bench' 'FAIL' ('异常: ' + $_.Exception.Message) }
    finally { Pop-Location }
}

Show-Check
if ($Mode -eq 'check') { return }

switch ($Mode) {
    'gen' { Invoke-GenSamples }
    'daff' { Invoke-DaffBench }
    'difftool' { Invoke-DiffTool }
    'egui' { Invoke-Egui }
    'all' { Invoke-GenSamples; Invoke-DaffBench; Invoke-DiffTool; Invoke-Egui }
}

Write-Host ''
Write-Host '=== 汇总 ==='
$Results | Format-Table -AutoSize | Out-Host

New-Item -ItemType Directory -Force -Path $ReportDir | Out-Null
$rp = Join-Path $ReportDir 'm0-report.md'
$lines = @('# TableDiff M0 验证报告（自动生成）', '', ('生成时间：' + (Get-Date -Format s)), '',
    '| 检查项 | 结果 | 说明 |', '|---|---|---|')
foreach ($r in $Results) { $lines += ('| {0} | {1} | {2} |' -f $r.Item, $r.Status, ($r.Detail -replace '\|', '/')) }
$failCnt = ($Results | Where-Object { $_.Status -eq 'FAIL' }).Count
$lines += ''
if ($failCnt -eq 0) { $lines += '**结论：无 FAIL。** 结合阈值判定 Go / No-Go（详见 docs/M0-verification.md）。' }
else { $lines += ('**存在 ' + $failCnt + ' 项 FAIL，需排查后重跑。**') }
[System.IO.File]::WriteAllText($rp, ($lines -join "`r`n"), [System.Text.Encoding]::UTF8)
Write-Host ("报告已写入: {0}" -f $rp)