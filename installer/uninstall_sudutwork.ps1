#Requires -Version 5.1
<#
.SYNOPSIS
    Cleanly uninstalls SudutWork, removes the logon Scheduled Task, Start Menu shortcut, and binaries.
#>
$ErrorActionPreference = 'Stop'

$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell.exe -Verb RunAs -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`""
    exit 0
}

$taskName = "SudutWorkAutoStart"
$installDir = Join-Path $env:ProgramFiles "SudutWork"
$startMenuDir = Join-Path $env:ProgramData "Microsoft\Windows\Start Menu\Programs\SudutWork"

Write-Host "[1/3] Stopping SudutWork..."
Stop-Process -Name sudutwork -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

Write-Host "[2/3] Removing Scheduled Task '$taskName'..."
Unregister-ScheduledTask -TaskName $taskName -Confirm:$false -ErrorAction SilentlyContinue

Write-Host "[3/3] Removing Program Files and Start Menu shortcut..."
Remove-Item -Path $startMenuDir -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path $installDir -Recurse -Force -ErrorAction SilentlyContinue

Write-Host "SudutWork berhasil dihapus dengan bersih." -ForegroundColor Green
Start-Sleep -Seconds 2
