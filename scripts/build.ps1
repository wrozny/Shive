<#
Builds the release and packs it into dist\shive-<version>-x64.zip.
#>
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

cargo build --release --locked
if ($LASTEXITCODE -ne 0) { exit 1 }

$version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "(.+?)"').Groups[1].Value
New-Item -ItemType Directory -Force dist | Out-Null
$archive = "dist\shive-$version-x64.zip"
Compress-Archive -Force -DestinationPath $archive `
    -Path target\release\shive.exe, target\release\shive-mcp.exe, LICENSE, README.md
Write-Host "$archive ($([math]::Round((Get-Item $archive).Length / 1MB, 1)) MB)"
