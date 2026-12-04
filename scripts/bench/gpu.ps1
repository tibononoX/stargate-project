# The graphics card's 3D load of one browser, as Windows reads it: the processes whose command line holds the bench
# profile's path, and their children (Firefox's content and GPU processes), summed; and the whole card's.
# One line a second: "epoch-ms<TAB>browser %<TAB>all %". Usage: gpu.ps1 <profile path> <seconds> <out file>
param([string]$ProfileDir, [int]$Seconds = 3600, [string]$Out)
$end = (Get-Date).AddSeconds($Seconds)
"" | Out-File -Encoding ascii $Out
while ((Get-Date) -lt $end) {
  $all = Get-CimInstance Win32_Process
  $mains = @($all | Where-Object { $_.CommandLine -and $_.CommandLine.Contains($ProfileDir) } | ForEach-Object { $_.ProcessId })
  if ($mains.Count -gt 0) {
    $ids = @($mains) + @($all | Where-Object { $mains -contains $_.ParentProcessId } | ForEach-Object { $_.ProcessId })
    $samples = (Get-Counter '\GPU Engine(*engtype_3D)\Utilization Percentage' -ErrorAction SilentlyContinue).CounterSamples
    $sum = 0
    foreach ($s in $samples) { foreach ($id in $ids) { if ($s.InstanceName -like "pid_$($id)_*") { $sum += $s.CookedValue } } }
    $card = ($samples | Measure-Object CookedValue -Sum).Sum
    "{0}`t{1:F1}`t{2:F1}" -f [DateTimeOffset]::Now.ToUnixTimeMilliseconds(), $sum, $card | Out-File -Append -Encoding ascii $Out
  }
  Start-Sleep -Milliseconds 700
}
