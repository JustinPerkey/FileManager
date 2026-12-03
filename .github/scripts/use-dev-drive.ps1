# Runs right after samypr100/setup-dev-drive (which exports DEV_DRIVE, the drive's
# root such as "E:"). Copies the checkout (with .git: the side-by-side step runs
# git fetch and git archive there) to the Dev Drive and points later steps at it:
#   FM_WS      the workspace copy, <DEV_DRIVE>\ws
#   CARGO_HOME <DEV_DRIVE>\.cargo
#   TEMP, TMP  <DEV_DRIVE>\tmp  (tests still create and remove their own folders)
# RUSTUP_HOME stays where it is: the runner's preinstalled toolchains live there.
$ErrorActionPreference = 'Stop'

if (-not $env:DEV_DRIVE) { throw 'DEV_DRIVE is not set: the Dev Drive step did not run' }
$drive = $env:DEV_DRIVE
$ws = Join-Path $drive 'ws'
$tmp = Join-Path $drive 'tmp'

New-Item -ItemType Directory -Force $tmp | Out-Null
Copy-Item -Recurse -Force $env:GITHUB_WORKSPACE $ws
if (-not (Test-Path (Join-Path $ws '.git'))) { throw "the copy at $ws has no .git" }

@(
  "FM_WS=$ws"
  "CARGO_HOME=$(Join-Path $drive '.cargo')"
  "TEMP=$tmp"
  "TMP=$tmp"
) | Out-File -Append -Encoding utf8 $env:GITHUB_ENV

Write-Host "workspace copied to $ws"
Write-Host '--- Get-Volume (expect FileSystemType ReFS)'
Get-Volume -DriveLetter $drive.TrimEnd(':', '\')[0] | Format-List DriveLetter, FileSystem, FileSystemType, Size, SizeRemaining | Out-String | Write-Host
Write-Host '--- fsutil devdrv query'
fsutil devdrv query $drive
Write-Host '--- free space on C:'
$c = Get-Volume -DriveLetter C
Write-Host ("C: free {0:N1} GB of {1:N1} GB" -f ($c.SizeRemaining / 1GB), ($c.Size / 1GB))
# Diagnostics only: a non-zero exit from fsutil must not fail the step.
exit 0
