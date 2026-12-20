<#
.SYNOPSIS
  为 git 安装 table-diff 作为 difftool。
.DESCRIPTION
  table-diff 接收 `$LOCAL $REMOTE` 两个路径参数即可直接当 difftool 用（退出码 1=有差异，git 不视为错误）。
  路径可用环境变量 TABLE_DIFF_EXE 覆盖；未指定时自动在 dist / target(release|debug) 中查找。
.PARAMETER ExePath
  table-diff.exe 路径。
.PARAMETER Gui
  以 GUI 方式对比（加 --gui）。
.PARAMETER Global
  写入 --global（默认 --local，仅当前仓库）。
.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-git-difftool.ps1 -ExePath .\dist\table-diff.exe
#>
[CmdletBinding()]
param(
    [string]$ExePath = "",
    [switch]$Gui,
    [switch]$Global
)

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch {}

$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $ExePath) { $ExePath = $env:TABLE_DIFF_EXE }
if (-not $ExePath) {
    $candidates = @(
        (Join-Path $ScriptDir '..\dist\table-diff.exe'),
        (Join-Path $ScriptDir '..\target\release\table-diff.exe'),
        (Join-Path $ScriptDir '..\target\debug\table-diff.exe')
    )
    $ExePath = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $ExePath -or -not (Test-Path $ExePath)) {
    throw "找不到 table-diff.exe，请用 -ExePath 指定，或先运行 scripts\package.ps1"
}
$ExePath = (Resolve-Path $ExePath).Path

# exe 路径转正斜杠，避免 git(mintty/sh) 把反斜杠当转义符吞掉；路径不应含空格
$exeFwd = $ExePath -replace '\\', '/'
$extra = if ($Gui) { ' --gui' } else { '' }
$cmd = $exeFwd + ' $LOCAL $REMOTE' + $extra
$scope = if ($Global) { '--global' } else { '--local' }

git config $scope diff.tool tablediff
git config $scope difftool.tablediff.cmd $cmd
git config $scope difftool.prompt false

Write-Host ("已安装 git difftool -> {0}" -f $ExePath)
Write-Host ("作用域: {0}；用法: git difftool --no-prompt -- <file>" -f $scope)
Write-Host ("当前 cmd 配置: {0}" -f (git config --get difftool.tablediff.cmd))