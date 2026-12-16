param([string] $Tag = 'gpu-m5', [string] $Notebooks = 'tfs_m5_ranking,acceptance', [string] $Source = $env:REPORT_CHECK_SOURCE, [string] $Stage = $env:REPORT_CHECK_STAGE, [string] $CellsFrom = $env:REPORT_CHECK_CELLS)
if (-not $Stage -or -not $Source) { throw 'report check: set -Stage and -Source (or REPORT_CHECK_STAGE and REPORT_CHECK_SOURCE)' }
$ErrorActionPreference = 'Continue'
$S = $Stage; $A = "$S/$Source"; $W = "$S/$Tag/spiral"; $X = "$S/$Tag/tibia"; $O = "$S/$Tag/logs"
$verdict = "VERDICT ${Tag}: VOID, the check did not finish"
try {
    if ((Get-Item -LiteralPath $A).LastWriteTime -lt [datetime]'2026-12-04') { throw 'the source tree is older than 12-04' }
    Remove-Item -LiteralPath "$S/$Tag" -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $W, $X, $O | Out-Null
    foreach ($n in 'deps', 'lib', 'rust-toolchain.toml') { cp -a "$A/$n" "$W/" }
    New-Item -ItemType Directory -Force "$W/apps" | Out-Null
    if (Test-Path "$A/apps/compiler") { cp -a "$A/apps/compiler" "$W/apps/" }
    $cells = @($env:SPIRAL_CELLS_ROOT, "$A/../rig/apps/cells", "$A/apps/cells", $CellsFrom) | Where-Object { $_ -and ((Test-Path "$_/run_grimoire.ps1") -or (Test-Path "$_/spi/run_grimoire.ps1")) } | Select-Object -First 1
    if (-not $cells) { throw 'no Cells runner: set SPIRAL_CELLS_ROOT or -CellsFrom' }
    cp -a $cells "$W/apps/cells"
    tar -xzf "$S/$Tag-overlay.tgz" -C $X; if ($LASTEXITCODE) { throw 'overlay extract failed' }
    New-Item -ItemType Directory -Force "$X/deps" | Out-Null
    New-Item -ItemType SymbolicLink -Path "$X/deps/spiral" -Target $W | Out-Null
    "tree ready: report files $((Get-ChildItem "$X/apps/report" -Filter *.spi).Count), lib $(Test-Path "$X/deps/spiral/lib/spiral")"
    $env:SPIRAL_LIB = "$W/lib/spiral"; $env:SPIRAL_CELLS_WARM = '0'; $env:SPIRAL_CELLS_MEMO = '0'; $env:SPIRAL_CELLS_GATE_WINDOW = '0'; $env:SPIRAL_CELLS_TIMEOUT_SCALE = '2'
    $env:SPIRAL_CELLS_OPTIONAL_TARGETS = 'cuda,wgsl,lua,wasm,lean'; $env:DOTNET_NOLOGO = '1'
    $env:SPIRAL_COMPILER_PACKAGE_DIR = "$W/deps/The-Spiral-Language/VS Code Plugin"; $env:PATH = "/usr/local/bin:$HOME/.cargo/bin:$env:PATH"
    Set-Location "$W/apps/cells"
    $tools = (Test-Path 'run_grimoire.ps1') ? '.' : 'spi'
    pwsh -NoProfile -File "$tools/cells.ps1" build *> "$O/build.log"; $rc = $LASTEXITCODE
    "build rc=$rc"
    if ($rc) { Select-String "$O/build.log" -Pattern 'rror:|ETY-' | Select-Object -First 8 | ForEach-Object { $_.Line }; throw 'Cells did not build' }
    $res = @()
    foreach ($n in @($Notebooks -split ',' | Where-Object { $_ })) {
        pwsh -NoProfile -File "$tools/run_grimoire.ps1" --gate --metrics "$O/m-$n" --path "$X/apps/report/$n.spi" *> "$O/$n.log"; $r = $LASTEXITCODE
        $line = Select-String "$O/$n.log" -Pattern 'spiral-tests file' | Select-Object -Last 1
        $counts = if ($line) { ([regex]::Matches($line.Line, '"(discovered|executed|failed)":\d+') | ForEach-Object { $_.Value }) -join ' ' } else { 'no test line' }
        "$n rc=$r $counts"
        Select-String "$O/$n.log" -Pattern 'ETY-|ETA-|EJP|rror:' | Select-Object -First 6 | ForEach-Object { '  ' + $_.Line.Substring(0, [math]::Min(220, $_.Line.Length)) }
        $res += [pscustomobject]@{ n = $n; rc = $r; counts = $counts }
    }
    $m = $res | Select-Object -First 1
    $ok = $m.rc -eq 0 -and $m.counts -match '"executed":[1-9]' -and $m.counts -match '"failed":0'
    $verdict = "VERDICT ${Tag}: $(if ($ok) { 'PASS' } else { 'FAIL' }); " + (($res | ForEach-Object { "$($_.n) rc=$($_.rc) $($_.counts)" }) -join '; ')
} catch { $verdict = "VERDICT ${Tag}: VOID, $_" }
finally {
    Set-Location /
    Get-ChildItem $O -Recurse -File -Filter *.log -ErrorAction SilentlyContinue | Where-Object Length -gt 4MB | ForEach-Object { $x = Get-Content $_.FullName -Tail 4000; $x | Set-Content $_.FullName }
    Remove-Item -LiteralPath $W, "$S/$Tag-overlay.tgz" -Recurse -Force -ErrorAction SilentlyContinue
    $verdict
}
