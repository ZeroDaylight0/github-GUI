<#
  Measures memory and CPU of a desktop app at idle, including all of its child
  processes (WebView2 or Electron renderer, GPU and utility processes).

  Usage: ./measure.ps1 -Name Grafit -Exe path\to\app.exe [-Warmup 25] [-Seconds 30] [-Runs 3]

  For each run the app is started fresh, left alone for -Warmup seconds, then
  sampled once a second for -Seconds seconds. Reported per run:
    - working set (RAM in use) summed over the process tree, average of samples
    - private bytes (memory committed only to the app), summed, average
    - CPU, percent of one core, averaged over the sampling window
    - processes in the tree
    - start time: seconds until the app has created its main window
  The median of the runs is written as JSON to stdout.
#>
param(
  [Parameter(Mandatory)] [string] $Name,
  [Parameter(Mandatory)] [string] $Exe,
  [string[]] $AppArgs = @(),
  [int] $Warmup = 25,
  [int] $Seconds = 30,
  [int] $Runs = 3
)

$ErrorActionPreference = "Stop"

function Get-Tree([int] $RootId) {
  $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId
  $ids = [System.Collections.Generic.HashSet[int]]::new()
  [void] $ids.Add($RootId)
  do {
    $added = 0
    foreach ($p in $all) {
      if ($ids.Contains([int]$p.ParentProcessId) -and -not $ids.Contains([int]$p.ProcessId)) {
        [void] $ids.Add([int]$p.ProcessId); $added++
      }
    }
  } while ($added -gt 0)
  return $ids
}

function Get-Sample([int] $RootId) {
  $ws = 0L; $priv = 0L; $cpu = 0.0; $n = 0
  foreach ($id in (Get-Tree $RootId)) {
    $p = Get-Process -Id $id -ErrorAction SilentlyContinue
    if (-not $p) { continue }
    $ws += $p.WorkingSet64
    $priv += $p.PrivateMemorySize64
    try { $cpu += $p.TotalProcessorTime.TotalSeconds } catch { }
    $n++
  }
  [pscustomobject]@{ WorkingSet = $ws; Private = $priv; Cpu = $cpu; Count = $n; At = [DateTime]::UtcNow }
}

function Stop-Tree([int] $RootId) {
  foreach ($id in (Get-Tree $RootId)) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
}

function Median([double[]] $v) {
  $s = $v | Sort-Object
  if ($s.Count % 2) { return $s[[int][math]::Floor($s.Count / 2)] }
  return ($s[$s.Count / 2 - 1] + $s[$s.Count / 2]) / 2
}

$results = @()
for ($r = 1; $r -le $Runs; $r++) {
  $started = [DateTime]::UtcNow
  $proc = if ($AppArgs.Count) { Start-Process -FilePath $Exe -ArgumentList $AppArgs -PassThru } else { Start-Process -FilePath $Exe -PassThru }
  $window = $null
  while (([DateTime]::UtcNow - $started).TotalSeconds -lt $Warmup) {
    if (-not $window) {
      $proc.Refresh()
      if ($proc.MainWindowHandle -ne 0) { $window = ([DateTime]::UtcNow - $started).TotalSeconds }
    }
    Start-Sleep -Milliseconds 250
  }

  $first = Get-Sample $proc.Id
  $samples = @()
  for ($i = 0; $i -lt $Seconds; $i++) {
    Start-Sleep -Seconds 1
    $samples += Get-Sample $proc.Id
  }
  $last = $samples[-1]
  $elapsed = ($last.At - $first.At).TotalSeconds
  $cpuPct = if ($elapsed -gt 0) { 100 * ($last.Cpu - $first.Cpu) / $elapsed } else { 0 }

  $results += [pscustomobject]@{
    run = $r
    workingSetMB = [math]::Round((($samples | Measure-Object WorkingSet -Average).Average) / 1MB, 1)
    privateMB = [math]::Round((($samples | Measure-Object Private -Average).Average) / 1MB, 1)
    cpuPercent = [math]::Round([math]::Max(0, $cpuPct), 2)
    processes = $last.Count
    windowSeconds = if ($window) { [math]::Round($window, 2) } else { $null }
  }
  Stop-Tree $proc.Id
  Start-Sleep -Seconds 5
}

$win = @($results | Where-Object { $_.windowSeconds } | ForEach-Object { [double]$_.windowSeconds })
[pscustomobject]@{
  name = $Name
  runs = $results
  workingSetMB = Median ($results | ForEach-Object { [double]$_.workingSetMB })
  privateMB = Median ($results | ForEach-Object { [double]$_.privateMB })
  cpuPercent = Median ($results | ForEach-Object { [double]$_.cpuPercent })
  processes = Median ($results | ForEach-Object { [double]$_.processes })
  windowSeconds = if ($win.Count) { Median $win } else { $null }
} | ConvertTo-Json -Depth 4
