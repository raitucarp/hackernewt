# Build a release HackerNewt and package it for Windows:
#   target\dist\HackerNewt-<version>-setup.exe   per-user NSIS installer
#   target\dist\HackerNewt-<version>-portable.zip the bare executable
#
# Usage (from anywhere):
#   pwsh packaging/windows/build.ps1
#   pwsh packaging/windows/build.ps1 -Target x86_64-pc-windows-msvc
#   pwsh packaging/windows/build.ps1 -Target x86_64-pc-windows-msvc -NoBuild
# -NoBuild packages an executable that is already built (as CI does).
# Needs NSIS (winget install NSIS.NSIS, or choco install nsis).
param(
    [string]$Target = "",
    [switch]$NoBuild
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."
Push-Location $root
try {
    $version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages |
        Where-Object name -eq "hackernewt" | Select-Object -ExpandProperty version
    # Windows file versions are numeric: "0.2.0-beta.1" becomes 0.2.0.0.
    $numeric = ($version -split '[-+]')[0]

    $bin = if ($Target) { "target\$Target\release" } else { "target\release" }
    if (-not $NoBuild) {
        $cargoArgs = @("build", "--release", "--locked", "-p", "hackernewt")
        if ($Target) { $cargoArgs += @("--target", $Target) }
        cargo @cargoArgs
        if ($LASTEXITCODE) { throw "cargo build failed" }
    }
    $exe = Join-Path $root "$bin\hackernewt.exe"
    if (-not (Test-Path $exe)) { throw "No executable at $exe; build it first or drop -NoBuild." }

    $dist = Join-Path $root "target\dist"
    New-Item -ItemType Directory -Force $dist | Out-Null

    $nsis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
    if (-not $nsis) { $nsis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
    if (-not (Test-Path $nsis)) { throw "NSIS not found: winget install NSIS.NSIS (or choco install nsis)" }
    & $nsis /V2 "/DVERSION=$version" "/DNUMVERSION=$numeric" "/DBINDIR=$root\$bin" "packaging\windows\installer.nsi"
    if ($LASTEXITCODE) { throw "makensis failed" }
    Write-Host "Installer: target\dist\HackerNewt-$version-setup.exe"

    $zip = Join-Path $dist "HackerNewt-$version-portable.zip"
    Compress-Archive -Path $exe -DestinationPath $zip -Force
    Write-Host "Portable:  target\dist\HackerNewt-$version-portable.zip"
} finally {
    Pop-Location
}
