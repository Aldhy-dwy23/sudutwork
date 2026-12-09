#Requires -Version 5.1
<#
.SYNOPSIS
    Installs SudutWork to Program Files and registers the logon task so SudutWork runs
    with zero daily UAC prompts and full live per-app Download/Upload speed monitoring (ETW).
#>
param(
    [switch]$Silent
)

$ErrorActionPreference = 'Stop'

# Self-elevate once (standard one-time install prompt, just like any Windows installer)
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    $argList = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    if ($Silent) { $argList += " -Silent" }
    Start-Process powershell.exe -Verb RunAs -ArgumentList $argList
    exit 0
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$srcExe = Join-Path $repoRoot "target\release\sudutwork.exe"
if (-not (Test-Path $srcExe)) {
    throw "Release binary not found at $srcExe. Run 'cargo build --release' first."
}

$installDir = Join-Path $env:ProgramFiles "SudutWork"
$dstExe = Join-Path $installDir "sudutwork.exe"
$taskName = "SudutWorkAutoStart"

Write-Host "[1/4] Stopping running SudutWork instance..."
Stop-Process -Name sudutwork -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 350

Write-Host "[2/4] Copying sudutwork.exe to $installDir..."
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item -Path $srcExe -Destination $dstExe -Force

Write-Host "[3/4] Registering Interactive Logon Task '$taskName'..."
& "$env:SystemRoot\System32\schtasks.exe" /Create /F /TN $taskName /TR "`"$dstExe`" --background" /SC ONLOGON /RL HIGHEST | Out-Null

# Start Menu shortcut points directly to sudutwork.exe (opens/wakes floating window cleanly)
$startMenuDir = Join-Path $env:ProgramData "Microsoft\Windows\Start Menu\Programs\SudutWork"
New-Item -ItemType Directory -Force -Path $startMenuDir | Out-Null
$wsh = New-Object -ComObject WScript.Shell
$lnk = $wsh.CreateShortcut((Join-Path $startMenuDir "SudutWork.lnk"))
$lnk.TargetPath = $dstExe
$lnk.IconLocation = "$dstExe,0"
$lnk.Description = "SudutWork Network Monitor by RareCeh.Dev"
$lnk.Save()

Write-Host "[4/4] Launching SudutWork..."
Start-Process -FilePath $dstExe

if (-not $Silent) {
    Write-Host ""
    Write-Host "SudutWork berhasil diinstal di $installDir!" -ForegroundColor Green
    Start-Sleep -Seconds 2
}
