function Get-ForeignActivity([string[]] $lines) {
    $serverPotions = @($lines | Where-Object { $_ -match 'Using one of \d+ health potions' }).Count
    $ownPotions = @($lines | Where-Object { $_ -match 'heal \(potion\) at health' }).Count
    $ownOther = @($lines | Where-Object { $_ -match 'heal dropped by the action throttle|\[tibia-(?:probe|gauge)\] (approach|strike) |\[tibia-(?:probe|gauge)\] hold at health' }).Count
    $walks = 0
    foreach ($line in $lines) { if ($line -match 'retreats (\d+) cornered \d+ throttled (\d+)') { $walks = [int]$Matches[1] + [int]$Matches[2] } }
    $throttled = $null
    foreach ($line in $lines) { if ($line -match 'actions allowed (\d+) dropped (\d+)') { $throttled = [int]$Matches[1] + [int]$Matches[2] } }
    [pscustomobject]@{
        ServerPotions = $serverPotions
        OwnPotions = $ownPotions
        ForeignPotions = $serverPotions - $ownPotions
        ThrottledActions = $throttled
        OwnActions = $ownPotions + $ownOther + $walks
        ForeignActions = if ($null -eq $throttled) { $null } else { $throttled - ($ownPotions + $ownOther + $walks) }
    }
}

function Get-FinishReason([string[]] $lines) {
    $reason = ''
    foreach ($line in $lines) { if ($line -match '\[tibia-(?:probe|gauge)\] finish: (.+)$') { $reason = $Matches[1].Trim() } }
    $reason
}

function Test-CrashedHunt([string[]] $lines) { (Get-FinishReason $lines) -in '', 'offline', 'game login error' }

if ($MyInvocation.InvocationName -ne '.') {
    . (Join-Path $PSScriptRoot 'paths.ps1')
    $logDir = $TibiaLogs
    Get-ChildItem $logDir -Filter '*-spiral-*.log' | Sort-Object Name | ForEach-Object {
        $activity = Get-ForeignActivity @(Get-Content $_.FullName)
        [pscustomobject]@{ Log = $_.Name; ServerPotions = $activity.ServerPotions; OwnPotions = $activity.OwnPotions; ForeignPotions = $activity.ForeignPotions; ThrottledActions = $activity.ThrottledActions; OwnActions = $activity.OwnActions; ForeignActions = $activity.ForeignActions }
    }
}
