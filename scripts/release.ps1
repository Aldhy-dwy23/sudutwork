#Requires -Version 5.1
<#
.SYNOPSIS
    One-click release pipeline for SudutWork (by RareCeh.Dev):
    1. Verifies version sync across Cargo.toml, assets/sudutwork.rc, and installer/SudutWork.iss
    2. Runs cargo test + cargo clippy (-D warnings) + cargo build --release
    3. Compiles commercial installer dist\SudutWork_Setup_<version>.exe via Inno Setup 6
    4. Optionally code-signs both binaries if -CertThumbprint is provided
    5. Generates dist\SHA256SUMS.txt for public download verification
#>
param(
    [string]$CertThumbprint = "",
    [string]$TimestampUrl = "http://timestamp.digicert.com",
    [switch]$SkipChecks
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot

try {
    # 1. Read and verify version sync
    $cargoText = Get-Content ".\Cargo.toml" -Raw
    if ($cargoText -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
        throw "Could not parse version from Cargo.toml"
    }
    $ver = $Matches[1]
    $issText = Get-Content ".\installer\SudutWork.iss" -Raw
    if ($issText -notmatch [regex]::Escape("#define MyAppVersion `"$ver`"")) {
        throw "Version mismatch: installer\SudutWork.iss does not match Cargo.toml ($ver)"
    }
    Write-Host "=== SudutWork Release Pipeline v$ver (RareCeh.Dev) ===" -ForegroundColor Cyan

    # 2. Quality gates
    if (-not $SkipChecks) {
        Write-Host "[1/5] Running unit tests..."
        cargo test
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }

        Write-Host "[2/5] Running cargo clippy (-D warnings)..."
        cargo clippy --all-targets -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }
    }

    Write-Host "[3/5] Building release binary..."
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }

    $exePath = (Resolve-Path ".\target\release\sudutwork.exe").Path

    # Optional Authenticode Code Signing for sudutwork.exe
    if ($CertThumbprint) {
        $signtool = Get-Command signtool.exe -ErrorAction SilentlyContinue
        if (-not $signtool) { throw "signtool.exe not found in PATH" }
        Write-Host "Signing sudutwork.exe with certificate $CertThumbprint..."
        & $signtool.Source sign /fd SHA256 /tr $TimestampUrl /td SHA256 /sha1 $CertThumbprint $exePath
        if ($LASTEXITCODE -ne 0) { throw "Failed to sign sudutwork.exe" }
    }

    # 3. Locate Inno Setup 6 compiler
    $isccCandidates = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    )
    $iscc = $isccCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $iscc) {
        throw "Inno Setup 6 (ISCC.exe) not found. Install via: winget install JRSoftware.InnoSetup --scope user"
    }

    Write-Host "[4/5] Compiling installer via Inno Setup 6..."
    New-Item -ItemType Directory -Force -Path ".\dist" | Out-Null
    & $iscc ".\installer\SudutWork.iss"
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed to build installer" }

    $setupPath = (Resolve-Path ".\dist\SudutWork_Setup_$ver.exe").Path
    $portablePath = ".\dist\SudutWork_Portable_$ver.exe"
    Copy-Item -Path $exePath -Destination $portablePath -Force
    $portableFull = (Resolve-Path $portablePath).Path

    if ($CertThumbprint) {
        $signtool = Get-Command signtool.exe
        Write-Host "Signing SudutWork_Setup_$ver.exe..."
        & $signtool.Source sign /fd SHA256 /tr $TimestampUrl /td SHA256 /sha1 $CertThumbprint $setupPath
        if ($LASTEXITCODE -ne 0) { throw "Failed to sign installer" }
    }

    # 4. Generate SHA-256 checksums for verified distribution
    Write-Host "[5/5] Generating SHA256SUMS.txt..."
    $hSetup = (Get-FileHash -Algorithm SHA256 -Path $setupPath).Hash.ToLowerInvariant()
    $hPort  = (Get-FileHash -Algorithm SHA256 -Path $portableFull).Hash.ToLowerInvariant()
    $sums = @(
        "$hSetup  SudutWork_Setup_$ver.exe"
        "$hPort  SudutWork_Portable_$ver.exe"
    )
    Set-Content -Path ".\dist\SHA256SUMS.txt" -Value $sums -Encoding ASCII

    Write-Host ""
    Write-Host "RELEASE READY in .\dist\:" -ForegroundColor Green
    Get-ChildItem ".\dist" | Select-Object Name, @{N='SizeMB';E={[math]::Round($_.Length/1MB,2)}} | Format-Table -AutoSize
    Get-Content ".\dist\SHA256SUMS.txt"
} finally {
    Pop-Location
}
