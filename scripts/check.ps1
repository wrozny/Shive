<#
Everything CI checks. -Part runs one part: Lint, Mcp or Window.
#>
param([ValidateSet('All', 'Lint', 'Mcp', 'Window')][string]$Part = 'All')

Set-Location (Split-Path $PSScriptRoot)

function Invoke-Step([string]$Name, [scriptblock]$Command) {
    Write-Host "== $Name"
    $global:LASTEXITCODE = 0
    & $Command
    if ($LASTEXITCODE -ne 0) { Write-Host "FAILED: $Name"; exit 1 }
}

function Test-Text([string]$Rule, [string]$Pattern, $Files) {
    $hits = $Files | Select-String -Pattern $Pattern -CaseSensitive -Encoding utf8
    if ($hits) { $hits | ForEach-Object { Write-Host $_ }; Write-Host "FAILED: $Rule"; exit 1 }
}

if ($Part -in 'All', 'Lint') {
    $ui = Get-ChildItem crates\shive\ui\*.slint
    Test-Text 'colours belong in theme.slint' '#[0-9a-fA-F]{3,8}\b' ($ui | Where-Object Name -ne 'theme.slint')
    Test-Text 'use the controls from controls.slint' `
        'import .*\b(Button|CheckBox|ComboBox|LineEdit|TextEdit|SpinBox|Switch|TabWidget|Palette)\b.*std-widgets' `
        ($ui | Where-Object Name -ne 'theme.slint')
    # Character codes keep this script plain ASCII, which Windows PowerShell 5.1 reads reliably.
    $polish = '[' + (-join (261, 263, 281, 322, 324, 347, 378, 380 | ForEach-Object { [char]$_ })) + ']'
    $english = Get-ChildItem crates, scripts, openspec -Recurse -File -Include *.rs, *.slint, *.ps1, *.md
    Test-Text 'code and documentation are in English' $polish ($english | Where-Object Name -ne 'spec.md')
    $texts = $ui | Select-String -Pattern '@tr\((?:"[^"]+" => )?"([^"]+)"' -AllMatches -Encoding utf8 |
        ForEach-Object { $_.Matches } | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique
    foreach ($file in Get-ChildItem crates\shive\lang\*\LC_MESSAGES\shive.po) {
        $entries = Get-Content $file -Encoding utf8
        $missing = $texts | Where-Object { $entries -cnotcontains "msgid `"$_`"" }
        if ($missing) { Write-Host "FAILED: no translation in $file"; $missing | Write-Host; exit 1 }
    }
    Invoke-Step 'format' { cargo fmt --all --check }
    Invoke-Step 'clippy' { cargo clippy --release --all-targets --locked -- -D warnings }
}
if ($Part -in 'All', 'Mcp') {
    Invoke-Step 'build MCP server' { cargo build --release --locked -p shive-mcp }
    Invoke-Step 'MCP scenarios' { python tests\e2e\run.py mcp_ }
}
if ($Part -in 'All', 'Window') {
    # The test server of Slint is compiled in only here, never into a release.
    $env:SLINT_EMIT_DEBUG_INFO = '1'
    Invoke-Step 'build test window' { cargo build --locked -p shive -p shive-mcp --features shive/test-driver }
    $env:SHIVE_BIN = 'target\debug'
    Invoke-Step 'window scenarios' { python tests\e2e\run.py window_ }
}
Write-Host 'All checks passed.'
