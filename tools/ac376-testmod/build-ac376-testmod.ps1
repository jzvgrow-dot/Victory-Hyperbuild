# Builds the AC-376 test mod and copies it into a gate tree's mods folder.
# Usage: build-ac376-testmod.ps1 -ModsDir <path to gate tree mods folder>
param([Parameter(Mandatory = $true)][string]$ModsDir)
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $here
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed: $LASTEXITCODE" }
    $dll = Join-Path $here "target\release\ac376_testmod.dll"
    if (-not (Test-Path $dll)) { throw "dll missing: $dll" }
    if (-not (Test-Path $ModsDir)) { New-Item -ItemType Directory -Path $ModsDir | Out-Null }
    Copy-Item $dll (Join-Path $ModsDir "ac376_testmod.dll") -Force
    $item = Get-Item (Join-Path $ModsDir "ac376_testmod.dll")
    Write-Output ("ac376 testmod staged: {0} bytes at {1}" -f $item.Length, $item.FullName)
}
finally {
    Pop-Location
}
