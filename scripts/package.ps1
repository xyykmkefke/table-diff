<#
.SYNOPSIS
  打包 TableDiff 为单 exe（release）。
.DESCRIPTION
  cargo build --release 后，把 target\release\table-diff.exe 复制到 dist\。
  输出目录可用环境变量 TABLE_DIFF_DIST 覆盖；cargo 可用 CARGO_BIN 覆盖。
.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\package.ps1
#>
[CmdletBinding()]
param(
    [string]$OutDir = ""
)

$ErrorActionPreference = 'Continue'
try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch {}

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$Root = (Resolve-Path (Join-Path $ScriptDir '..')).Path
if (-not $OutDir) {
    $OutDir = if ($env:TABLE_DIFF_DIST) { $env:TABLE_DIFF_DIST } else { Join-Path $Root 'dist' }
}
$CargoBin = if ($env:CARGO_BIN) { $env:CARGO_BIN } else { 'cargo' }

Push-Location $Root
try {
    Write-Host 'cargo build --release ...'
    & $CargoBin build --release 2>&1 | Out-Host
    if ($LASTEXITCODE -ne 0) { throw 'cargo build --release 失败' }

    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    $exe = Join-Path $Root 'target\release\table-diff.exe'
    if (-not (Test-Path $exe)) { throw "未找到 $exe" }
    $dest = Join-Path $OutDir 'table-diff.exe'
    Copy-Item $exe $dest -Force
    $size = [math]::Round((Get-Item $dest).Length / 1MB, 1)
    Write-Host ("打包完成: {0} ({1} MB)" -f $dest, $size)
}
finally {
    Pop-Location
}