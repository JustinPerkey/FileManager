# Turns Windows Defender real-time scanning off for the rest of the job. A speed
# tweak, not a check: if the cmdlets are missing or refuse (tamper protection, no
# Defender service) it writes a ::warning:: and exits 0, and the job is only slower.
$ErrorActionPreference = 'Stop'

function Show-DefenderState {
  Get-MpComputerStatus | Select-Object AMRunningMode, RealTimeProtectionEnabled | Format-List | Out-String | Write-Host
  Get-MpPreference | Select-Object DisableRealtimeMonitoring, ExclusionPath | Format-List | Out-String | Write-Host
}

try {
  Write-Host '--- Defender before'
  Show-DefenderState
  Set-MpPreference -DisableRealtimeMonitoring $true
  Write-Host '--- Defender after'
  Show-DefenderState
} catch {
  Write-Host "::warning::could not turn Windows Defender real-time scanning off: $_"
}
exit 0
