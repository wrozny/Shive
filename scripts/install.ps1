<#
Builds Shive and installs it for the current user. Run again to update.
#>
param(
    [string]$Target = "$env:LOCALAPPDATA\Programs\Shive",
    [switch]$NoShortcut
)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

cargo build --release --locked
if ($LASTEXITCODE -ne 0) { exit 1 }

New-Item -ItemType Directory -Force $Target | Out-Null
# Files left behind by earlier updates; those still in use stay until the next one.
Get-ChildItem $Target -Filter *.old | Remove-Item -Force -ErrorAction SilentlyContinue
foreach ($name in 'shive.exe', 'shive-mcp.exe') {
    $installed = Join-Path $Target $name
    # Windows does not overwrite a running program but lets it be renamed.
    if (Test-Path $installed) { Move-Item $installed "$installed.$(Get-Date -Format yyyyMMddHHmmss).old" }
    Copy-Item "target\release\$name" $installed
}
if (-not $NoShortcut) {
    $menu = [Environment]::GetFolderPath('Programs')
    $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut("$menu\Shive.lnk")
    $shortcut.TargetPath = Join-Path $Target 'shive.exe'
    $shortcut.Save()
}
Write-Host "Installed in $Target. Restart Shive and your agents to use this version."
