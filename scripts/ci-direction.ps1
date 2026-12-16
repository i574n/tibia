param([string] $Branch = '', [string] $Outcomes = '', [string] $Metrics = 'target/ci-metrics')
$ErrorActionPreference = 'Continue'
if (-not $Branch) { $Branch = "$(git rev-parse --abbrev-ref HEAD 2>$null)".Trim() }
if (-not $Branch) { $Branch = 'unknown' }
$order = @('init', 'short', 'long-gpu', 'sim-rate', 'run-report')
$state = @{}
foreach ($pair in ($Outcomes -split ',')) {
    $kv = $pair -split '=', 2
    if ($kv.Count -eq 2 -and $kv[0]) { $state[$kv[0].Trim()] = $kv[1].Trim() }
}
$reached = @($order | Where-Object { $state[$_] -eq 'success' })
$failed = @($order | Where-Object { $state[$_] -eq 'failure' })
$stage = if ($failed.Count) { "failed at $($failed[0])" } elseif ($reached.Count) { "through $($reached[-1])" } elseif ($state.Count) { 'nothing passed' } else { 'local run' }
function Read-Rows([string] $pattern) {
    @(Get-ChildItem -LiteralPath $Metrics -Filter $pattern -ErrorAction Ignore | ForEach-Object { Get-Content -LiteralPath $_.FullName | Select-Object -Skip 1 } | Where-Object { $_ } | ForEach-Object { , ($_ -split "`t") })
}
$files = Read-Rows 'files*.rows'
$tests = Read-Rows 'tests*.rows'
$greenFiles = @($files | Where-Object { $_[2] -eq '0' }).Count
$passWords = @('passed', 'pass', 'ok')
$passed = @($tests | Where-Object { $passWords -contains $_[3] }).Count
$others = @($tests | Where-Object { $passWords -notcontains $_[3] } | Group-Object { $_[3] } | Sort-Object Count -Descending | ForEach-Object { "$($_.Name)=$($_.Count)" }) -join ' '
$measure = "notebooks green $greenFiles of $($files.Count); test blocks passed $passed of $($tests.Count)"
if ($others) { $measure += " ($others)" }
$redFile = @($files | Where-Object { $_[2] -ne '0' } | Select-Object -First 1)
$redTest = @($tests | Where-Object { $passWords -notcontains $_[3] } | Select-Object -First 1)
$slow = @($files | Sort-Object { [double]$_[1] } -Descending | Select-Object -First 1)
$next = if ($failed.Count -and -not $files.Count) { "make step $($failed[0]) pass (no notebook ran)" }
elseif ($redTest.Count) { "fix test $($redTest[0][1]) in $($redTest[0][0]) ($($redTest[0][3]))" }
elseif ($redFile.Count) { "fix notebook $($redFile[0][0]) (exit $($redFile[0][2]))" }
elseif ($failed.Count) { "make step $($failed[0]) pass" }
elseif ($slow.Count) { "cut the slowest notebook $($slow[0][0]) ($($slow[0][1]) s)" }
else { 'run scripts/build.ps1 to produce metrics' }
"tibia: branch=$Branch; stage=$stage; $measure; next: $next"
