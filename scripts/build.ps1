param(
    [string[]] $Files = @(),
    [string[]] $Exclude = @(),
    [string] $Label = 'all',
    [switch] $Resume,
    [switch] $ChecksOnly,
    $ScriptDir = $PSScriptRoot
)
Set-Location $ScriptDir
$ErrorActionPreference = "Stop"
. ../deps/spiral/scripts/core.ps1

$Files = @($Files | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$Exclude = @($Exclude | ForEach-Object { $_ -split ',' } | Where-Object { $_ })

. ../deps/spiral/lib/spiral/lib.ps1
$spiral = Ensure-SpiralCompiler | Select-Object -Last 1
$packageDir = $env:SPIRAL_COMPILER_PACKAGE_DIR ? $env:SPIRAL_COMPILER_PACKAGE_DIR : (& { . (Join-Path $spiral.Bundle '../scripts/env.ps1'); Get-SpiralPackageDir })
if (!$packageDir -or !(Test-Path (Join-Path $packageDir 'core'))) { throw "build.ps1 / core package: '$packageDir' has no core; the formatter and checks would run without |core-, so the check stops (clone deps/The-Spiral-Language)" }
Write-Output "build.ps1 / core package / $packageDir"
$absolute = @(git -C .. ls-files results | Where-Object { (Get-Content (Join-Path .. $_) -Raw) -match '[A-Za-z]:(/|\\\\)|/home/|/Users/' })
if ($absolute) { $absolute | ForEach-Object { Write-Output "build.ps1 / paths / absolute or home path in tracked result: $_" }; throw "build.ps1 / paths: tracked results must name logs relative to the log root" }
Write-Output "build.ps1 / paths / tracked results hold no absolute paths"
$layout = @(& $spiral.Dotnet $spiral.Compiler format ../lib ../apps/arena ../apps/map ../apps/host ../apps/offscreen ../apps/canary ../apps/predict ../apps/suite ../apps/report --check 2>&1)
if ($LASTEXITCODE -ne 0) {
    $layout | Select-Object -Last 10 | ForEach-Object { Write-Output "build.ps1 / layout / $_" }
    foreach ($file in @($layout | Select-String '^would change: (.+)$' | ForEach-Object { $_.Matches[0].Groups[1].Value })) {
        $before = @((Get-Content -Raw $file) -replace "`r`n", "`n" -split "`n")
        $after = @(Get-Content -Raw $file | & $spiral.Dotnet $spiral.Compiler format --stdin --path $file)
        $line = @(0..($before.Count - 1) | Where-Object { $_ -ge $after.Count -or $before[$_] -cne $after[$_] } | Select-Object -First 1)[0]
        if ($null -ne $line) { Write-Output "build.ps1 / layout / ${file}:$($line + 1): $($before[$line].Substring(0, [math]::Min(100, $before[$line].Length)))" }
    }
    throw "build.ps1 / layout: run SpiralCompiler format on lib, apps/arena, apps/map, apps/host, apps/offscreen, apps/canary, apps/predict, apps/suite and apps/report"
}
Write-Output "build.ps1 / layout / formatter check clean"

$checked = @((Resolve-Path ../lib).Path, (Resolve-Path ../apps).Path)
$cellsRoot = (Resolve-Path ($env:SPIRAL_CELLS_ROOT ? $env:SPIRAL_CELLS_ROOT : ((Test-Path '../../rig/apps/cells') ? '../../rig/apps/cells' : '../deps/spiral/apps/cells'))).Path
Push-Location $cellsRoot
$cellBudgetBuilt = Join-Path $cellsRoot "budget/target/release/$($IsWindows ? 'cell-budget.exe' : 'cell-budget')"
$cellBudget = @($env:CELL_BUDGET_BIN, $cellBudgetBuilt) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
$cellBudgetCrate = Test-Path -LiteralPath (Join-Path $cellsRoot 'budget/Cargo.toml')
try {
    if (-not $cellBudget -and -not $cellBudgetCrate) {
        Write-Output "build.ps1 / cell budget / via $(Join-Path $cellsRoot 'cells.ps1') budget"
        $budget = @(& pwsh -NoProfile -File (Join-Path $cellsRoot 'cells.ps1') budget --check @checked 2>&1 | ForEach-Object { "$_" })
        $budgetExit = $LASTEXITCODE
    }
    elseif (-not $cellBudget) {
        Write-Output "build.ps1 / cell budget / building cell-budget (cargo build --release in $(Join-Path $cellsRoot 'budget'))"
        Push-Location (Join-Path $cellsRoot 'budget')
        try { cargo build --release 2>&1 | Select-Object -Last 3 | ForEach-Object { "build.ps1 / cell budget / $_" }; $cargoExit = $LASTEXITCODE }
        finally { Pop-Location }
        if ($cargoExit -ne 0 -or -not (Test-Path -LiteralPath $cellBudgetBuilt)) {
            throw "build.ps1 / cell budget / build cell-budget failed (cargo exit $cargoExit): run 'cargo build --release' in $(Join-Path $cellsRoot 'budget') or set CELL_BUDGET_BIN"
        }
        $cellBudget = $cellBudgetBuilt
    }
    if ($cellBudget) {
        Write-Output "build.ps1 / cell budget / via $cellBudget"
        $budget = @(& $cellBudget --check @checked 2>&1 | ForEach-Object { "$_" })
        $budgetExit = $LASTEXITCODE
    }
}
finally {
    Pop-Location
}
$over = @($budget | Where-Object { $_ -match ': over_budget:' } | Select-Object -Unique)
$over | ForEach-Object { Write-Output "build.ps1 / cell budget / $_" }
if ($budgetExit -ne 0) { $budget | Select-Object -Last 5 | ForEach-Object { Write-Output "build.ps1 / cell budget / $_" }; throw "build.ps1 / cell budget: cell-budget exited $budgetExit ($($over.Count) definitions over the cell budget; split them by hand)" }
Write-Output "build.ps1 / cell budget / $(@($budget | Where-Object { $_ -match '^cell-budget report:' } | Select-Object -Last 1))"
if ($ChecksOnly) { return }

& ../apps/arena/build.ps1

$runGrimoire = (Resolve-Path (@('', 'spi/' | ForEach-Object { Join-Path $cellsRoot "${_}run_grimoire.ps1" } | Where-Object { Test-Path $_ } | Select-Object -First 1 -OutVariable cellsRunner)[0])).Path
$wgslRun = @($env:SPIRAL_WGSL_RUN, "../target/wgsl-run/release/spiral-wgsl$(_exe)") |
    Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if ($wgslRun) { $env:SPIRAL_WGSL_RUN = (Resolve-Path $wgslRun).Path }
if ($IsWindows -and $env:SPIRAL_WGSL_RUN -and (Test-Path (Join-Path (Split-Path $env:SPIRAL_WGSL_RUN) 'dxcompiler.dll'))) { $env:WGPU_DX12_COMPILER = 'dxc' }
if ($IsWindows -and $env:CI -and (Test-Path ../target/wgsl-run/mesa/x64/lvp_icd.x86_64.json)) { $env:WGPU_BACKEND = 'vulkan'; $env:WGPU_ADAPTER_NAME = 'llvmpipe' }
Write-Output "build.ps1 / wgsl runner: $($env:SPIRAL_WGSL_RUN ?? 'none') / dx12 compiler: $($env:WGPU_DX12_COMPILER ?? 'default') / adapter: $($env:WGPU_ADAPTER_NAME ?? 'default')"

$metrics = (New-Item -ItemType Directory -Force "../target/ci-metrics").FullName
$machine = if ($IsWindows) {
    Add-Type -AssemblyName Microsoft.VisualBasic
    $cpuName = Get-ItemPropertyValue -Path 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0' -Name ProcessorNameString
    [pscustomobject]@{ Cpu = $cpuName.Trim(); Memory = [GC]::GetGCMemoryInfo().TotalAvailableMemoryBytes }
} else {
    [pscustomobject]@{ Cpu = ((Get-Content /proc/cpuinfo | Select-String '^model name\s*:\s*(.*)' | Select-Object -First 1).Matches[0].Groups[1].Value); Memory = [long]((Get-Content /proc/meminfo | Select-String '^MemTotal:\s*(\d+)').Matches[0].Groups[1].Value) * 1024 }
}
$platform = "$([Runtime.InteropServices.RuntimeInformation]::OSDescription)".Trim()
"machine_row v1`n$platform`t$($machine.Cpu)`t$([Environment]::ProcessorCount)`t$([math]::Round($machine.Memory / 1GB, 1))`t$($env:SPIRAL_WGSL_RUN ?? '')`t$($env:WGPU_DX12_COMPILER ?? '')`t$($env:WGPU_ADAPTER_NAME ?? '')" |
    Set-Content (Join-Path $metrics 'machine.rows')
Write-Output "build.ps1 / machine / $platform / $($machine.Cpu) / $([Environment]::ProcessorCount) logical cores / $([math]::Round($machine.Memory / 1GB, 1)) GiB"
function Get-Load {
    $free = if ($IsWindows) { [long][Microsoft.VisualBasic.Devices.ComputerInfo]::new().AvailablePhysicalMemory } else { [long]((Get-Content /proc/meminfo | Select-String '^MemAvailable:\s*(\d+)').Matches[0].Groups[1].Value) * 1KB }
    $top = Get-Process | Sort-Object WorkingSet64 -Descending | Select-Object -First 5 | ForEach-Object { "$($_.ProcessName) $([math]::Round($_.WorkingSet64 / 1MB)) MB" }
    "free $([math]::Round($free / 1GB, 1)) GiB / $($top -join ', ')"
}
$fileRows = [Collections.Generic.List[object]]::new()
$testRows = [Collections.Generic.List[object]]::new()
$wgslRows = [Collections.Generic.List[object]]::new()

$notebooks = (New-Item -ItemType Directory -Force "../notebooks").FullName
$sources = Get-ChildItem ../lib, ../apps/arena, ../apps/host, ../apps/offscreen, ../apps/map, ../apps/predict, ../apps/canary, ../apps/suite, ../apps/report, ../apps/curricula, ../results -File -Filter "*.spi" |
    Where-Object { !$Files -or $_.BaseName -in $Files } |
    Where-Object { Select-String -Path $_.FullName -Pattern '^(test|:#) ' -Quiet } |
    Where-Object { $_.BaseName -notin $Exclude } |
    Where-Object { !$Resume -or !(Select-String -LiteralPath (Join-Path $metrics "$($_.BaseName).out") -Pattern 'spiral-tests total' -Quiet -ErrorAction Ignore) } |
    Sort-Object Name
$labelSuffix = if ($Label -eq 'all') { '' } else { "-$Label" }

$problems = @()
$executed = 0
foreach ($source in $sources) {
    $name = $source.BaseName
    $notebook = Join-Path $notebooks "$name.spi.ipynb"
    $env:SPIRAL_WGSL_TIMING_LOG = Join-Path $metrics "wgsl-$name.log"
    Remove-Item $env:SPIRAL_WGSL_TIMING_LOG -ErrorAction Ignore
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $output = Join-Path $metrics "$name.out"
    $cellsMetrics = Join-Path $metrics "cells-$name"
    Remove-Item $cellsMetrics -Recurse -Force -ErrorAction Ignore
    $grimoireRun = Start-Process pwsh -ArgumentList (@('-NoProfile', '-NonInteractive', '-File', $runGrimoire, '--path', $source.FullName, '--output-path', $notebook, '--no-spi', '--metrics', $cellsMetrics) | ForEach-Object { "`"$_`"" }) `
        -NoNewWindow -PassThru -RedirectStandardOutput $output -RedirectStandardError "$output.err"
    $null = $grimoireRun.Handle
    while (!$grimoireRun.WaitForExit(60000)) { Write-Output "build.ps1 / $name / running $([int]$clock.Elapsed.TotalSeconds) s / $(Get-Load)" }
    $exitCode = $grimoireRun.ExitCode
    $lines = @(Get-Content $output, "$output.err" -ErrorAction Ignore)
    Write-Output "build.ps1 / $name / done in $([int]$clock.Elapsed.TotalSeconds) s / $(Get-Load)"
    $fileRows.Add([pscustomobject]@{ File = $name; Seconds = [math]::Round($clock.Elapsed.TotalSeconds, 1); ExitCode = $exitCode })
    $testTable = Join-Path $cellsMetrics 'tests.tsv'
    $testLines = @(if (Test-Path -LiteralPath $testTable) { Get-Content -LiteralPath $testTable })
    if ($testLines.Count -and $testLines[0] -eq 'test_row v1') { $testLines = @($testLines | Select-Object -Skip 1) }
    foreach ($row in @($testLines | ConvertFrom-Csv -Delimiter "`t")) {
        $testRows.Add([pscustomobject]@{ File = $name; Test = $row.Test; Target = $row.Target; Status = $row.Status; Ms = [int]$row.Ms; Memo = $row.Memo })
    }
    foreach ($line in @(Get-Content $env:SPIRAL_WGSL_TIMING_LOG -ErrorAction Ignore)) {
        $shader, $bytes, $compile, $run, $adapter = $line -split "`t", 5
        $wgslRows.Add([pscustomobject]@{ File = $name; Shader = Split-Path $shader -Leaf; Bytes = $bytes; CompileMs = $compile; RunMs = $run; Adapter = $adapter })
    }
    $total = $lines | Select-String 'spiral-tests total (\{.*\})' | Select-Object -Last 1
    if (!$total) {
        $lines | Select-Object -Last 20 | ForEach-Object { Write-Output "build.ps1 / $name / $_" }
        $problems += "${name}: no spiral-tests total line (exit code $exitCode)"
        continue
    }
    $s = $total.Matches[0].Groups[1].Value | ConvertFrom-Json
    Write-Output ("build.ps1 / {0} / discovered {1} executed {2} passed {3} failed {4} static {5} unsupported {6} skipped {7} not_run {8} memo_hits {9}" -f `
        $name, $s.discovered, $s.executed, $s.passed, $s.failed, $s.static, $s.unsupported, $s.skipped, $s.not_run, $s.memo_hits)
    $executed += $s.executed
    $missing = $s.discovered - $s.executed - $s.static
    $voidCause = if ($lines -match '`spiral-wgsl` failed \(exit -1073741819\)') { 'spiral-wgsl runner crash 0xC0000005' } elseif ($lines -match 'Spiral cell timed out after') { 'cell timeout' } else { '' }
    $tag = if ($voidCause) { "VOID ($voidCause) " } else { '' }
    if ($exitCode -and !$s.failed) {
        $problems += "${name}: ${tag}exit code $exitCode with no failed test counted (discovered $($s.discovered))"
        $lines | Where-Object { $_ -notmatch '^spiral-tests ' } | Select-Object -Last 12 | ForEach-Object { Write-Output "build.ps1 / $name / detail / $_" }
        continue
    }
    if ($s.failed -or $s.unsupported -or $s.skipped -or $s.not_run -or $missing -or $s.passed -ne $s.executed) {
        $failedTests = ($lines | Select-String 'spiral-tests file (\{.*\})' | ForEach-Object { ($_.Matches[0].Groups[1].Value | ConvertFrom-Json).failed_tests }) -join ', '
        $problems += "${name}: ${tag}failed $($s.failed), unsupported $($s.unsupported), skipped $($s.skipped), not run $($s.not_run), not executed $missing ($failedTests)"
        $lines | Select-String -Pattern 'wgsl error|error|failed|assert|panic|timeout|timed out|exit code' |
            Where-Object { $_.Line -notmatch '^spiral-tests ' } | Select-Object -First 40 |
            ForEach-Object { Write-Output "build.ps1 / $name / detail / $($_.Line)" }
    }
}

@('file_row v1') + @($fileRows | ForEach-Object { "$($_.File)`t$($_.Seconds)`t$($_.ExitCode)" }) | Set-Content (Join-Path $metrics "files$labelSuffix.rows")
@('test_row v1') + @($testRows | ForEach-Object { "$($_.File)`t$($_.Test)`t$($_.Target)`t$($_.Status)`t$($_.Ms)`t$($_.Memo)" }) | Set-Content (Join-Path $metrics "tests$labelSuffix.rows")
@('wgsl_row v1') + @($wgslRows | ForEach-Object { "$($_.File)`t$($_.Shader)`t$($_.Bytes)`t$($_.CompileMs)`t$($_.RunMs)`t$($_.Adapter)" }) | Set-Content (Join-Path $metrics "wgsl$labelSuffix.rows")
$budgetKinds = @([regex]::Matches("$($budget | Where-Object { $_ -match '^cell-budget report:' } | Select-Object -Last 1)", '(\w+) (\d+)(?=[,)])') | ForEach-Object { "tibia_cell_budget_findings{kind=`"$($_.Groups[1].Value)`"} $($_.Groups[2].Value)" })
$prom = @('# TYPE tibia_cell_budget_findings gauge') + $budgetKinds +
    '# TYPE tibia_file_seconds gauge' + @($fileRows | ForEach-Object { "tibia_file_seconds{file=`"$($_.File)`"} $($_.Seconds)" }) +
    '# TYPE tibia_file_exit_code gauge' + @($fileRows | ForEach-Object { "tibia_file_exit_code{file=`"$($_.File)`"} $($_.ExitCode)" }) +
    '# TYPE tibia_test_ms gauge' + @($testRows | ForEach-Object { "tibia_test_ms{file=`"$($_.File)`",test=`"$($_.Test)`",target=`"$($_.Target)`",status=`"$($_.Status)`",memo=`"$($_.Memo)`"} $($_.Ms)" })
$prom | Set-Content (Join-Path $metrics "tibia$labelSuffix.prom")
foreach ($row in $wgslRows) { Write-Output "build.ps1 / wgsl / $($row.File) / $($row.Shader) $($row.Bytes) bytes / compile $($row.CompileMs) ms / run $($row.RunMs) ms / $($row.Adapter)" }
if ($env:GITHUB_STEP_SUMMARY) {
    $summary = @("### $Label tests on $platform", "", "$($machine.Cpu), $([Environment]::ProcessorCount) logical cores, $([math]::Round($machine.Memory / 1GB, 1)) GiB, $(@($fileRows).Count) files in $([math]::Round(($fileRows | Measure-Object Seconds -Sum).Sum / 60, 1)) min", "", "| slowest file | s |", "|---|---|")
    $summary += $fileRows | Sort-Object Seconds -Descending | Select-Object -First 8 | ForEach-Object { "| $($_.File) | $($_.Seconds) |" }
    $summary += "", "| slowest test | target | status | s |", "|---|---|---|---|"
    $summary += $testRows | Sort-Object Ms -Descending | Select-Object -First 12 | ForEach-Object { "| $($_.File) / $($_.Test) | $($_.Target) | $($_.Status) | $([math]::Round($_.Ms / 1000, 1)) |" }
    if ($wgslRows) {
        $summary += "", "| wgsl shader | bytes | compile s | run s | adapter |", "|---|---|---|---|---|"
        $summary += $wgslRows | ForEach-Object { "| $($_.File) / $($_.Shader) | $($_.Bytes) | $([math]::Round([int]$_.CompileMs / 1000, 1)) | $([math]::Round([int]$_.RunMs / 1000, 1)) | $($_.Adapter) |" }
    }
    $summary | Add-Content $env:GITHUB_STEP_SUMMARY
}

if (!$sources -and $Resume) { Write-Output "build.ps1 / resume / every matched test file already has a total line in target/ci-metrics"; return }
if (!$sources) { throw "build.ps1 / no test files matched $($Files -join ', ')" }
if (!$problems -and !$executed) { throw "build.ps1 / VOID: 0 tests executed across $(@($sources).Count) test files" }
$voided = @($problems | Where-Object { $_ -match ': VOID \(' }).Count
if ($problems) { throw "build.ps1 / $($problems.Count) of $(@($sources).Count) test files are not fully green ($voided VOID, $($problems.Count - $voided) red):`n$($problems -join "`n")" }
Write-Output "build.ps1 / all $(@($sources).Count) test files green"
