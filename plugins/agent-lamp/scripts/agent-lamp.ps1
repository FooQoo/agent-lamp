# What agent-lamp, session-start, and lib.sh do, for Windows without a Unix shell.
# Usage: agent-lamp.ps1 session-start <agent>, or any command of the program.
# Runs in Windows PowerShell 5.1, which every Windows has.
#
# Hooks run often. What they always pass through uses .NET only: the first command
# of a PowerShell module takes seconds to load on some computers.
$ErrorActionPreference = 'Stop'
$start = $args.Count -gt 0 -and $args[0] -eq 'session-start'
[string[]]$command = if ($start) { 'hook', '--agent', $args[1] } else { $args }
$hook = $command.Count -gt 0 -and $command[0] -eq 'hook'

$release = @{}
foreach ($line in [IO.File]::ReadAllLines([IO.Path]::Combine($PSScriptRoot, '..', 'release.conf'))) {
  if ($line -match '^(\w+)=(.*)$') { $release[$Matches[1]] = $Matches[2] }
}
$version = $release['version']
$userHome = if ($env:HOME) { $env:HOME } else { $env:USERPROFILE }
$data = if ($env:AGENT_LAMP_HOME) { $env:AGENT_LAMP_HOME } else { [IO.Path]::Combine($userHome, '.config', 'agent-lamp') }
$log = [IO.Path]::Combine($data, 'fetch.log') # present only after a failure
$binary = if ($env:AGENT_LAMP_BIN) { $env:AGENT_LAMP_BIN } else { [IO.Path]::Combine($data, 'bin', $version, 'agent-lamp.exe') }
$env:AGENT_LAMP_LAUNCHER = $PSCommandPath # `skills` names it in its commands

function Get-Program {
  $ProgressPreference = 'SilentlyContinue'
  # PowerShell 7 passes on the folder of its own modules, which this older one cannot load.
  if ($PSVersionTable.PSVersion.Major -lt 6) { $env:PSModulePath = [IO.Path]::Combine($PSHOME, 'Modules') }
  New-Item -ItemType Directory -Force -Path (Join-Path $data 'bin') | Out-Null
  $work = Join-Path $data 'fetching'
  # One download at a time. A leftover from a crash is old.
  $old = Get-Item -LiteralPath $work -ErrorAction SilentlyContinue
  if ($old -and $old.LastWriteTime -lt (Get-Date).AddMinutes(-10)) { Remove-Item -Recurse -Force -LiteralPath $work }
  try { New-Item -ItemType Directory -Path $work | Out-Null } catch {
    for ($i = 0; $i -lt 150 -and (Test-Path -LiteralPath $work); $i++) { Start-Sleep -Seconds 1 }
    return
  }
  try {
    if (Test-Path -LiteralPath $binary) { return }
    $arm = "$env:PROCESSOR_ARCHITEW6432 $env:PROCESSOR_ARCHITECTURE" -match 'ARM64'
    $target = if ($arm) { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
    $sum = $release['sha256_' + $target.Replace('-', '_')]
    if (-not $sum) { throw "version $version has no build for $target" }
    # AGENT_LAMP_RELEASE_URL is for development; the checksum still has to match.
    $url = if ($env:AGENT_LAMP_RELEASE_URL) { $env:AGENT_LAMP_RELEASE_URL } else { $release['url'] }
    if (-not $url) { throw "version $version has not been released yet" }
    $name = "agent-lamp-$version-$target.tar.gz"
    $archive = Join-Path $work $name
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    try { Invoke-WebRequest -UseBasicParsing -TimeoutSec 120 -Uri "$url/$name" -OutFile $archive }
    catch { throw "download failed: $($_.Exception.Message)" }
    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash -ne $sum) {
      throw 'the download does not match its checksum and was not used'
    }
    $new = Join-Path $work 'new'
    New-Item -ItemType Directory -Path $new | Out-Null
    # Windows has its own tar. One of a Unix shell may come first in PATH.
    & "$env:SystemRoot\System32\tar.exe" -xzf $archive -C $new
    if ($LASTEXITCODE -ne 0) { throw 'the archive cannot be unpacked' }
    $place = Join-Path $data "bin\$version"
    if (Test-Path -LiteralPath $place) { Remove-Item -Recurse -Force -LiteralPath $place }
    Move-Item -LiteralPath $new -Destination $place
    Remove-Item -Force -LiteralPath $log -ErrorAction SilentlyContinue
    # Sessions that began before an update keep using their older version for a while.
    Get-ChildItem -Directory -LiteralPath (Join-Path $data 'bin') |
      Where-Object { $_.Name -ne $version -and $_.LastWriteTime -lt (Get-Date).AddDays(-14) } |
      Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
  } catch {
    Set-Content -LiteralPath $log -Value $_.Exception.Message
  } finally {
    Remove-Item -Recurse -Force -LiteralPath $work -ErrorAction SilentlyContinue
  }
}

# Hands the payload over byte by byte; a pipe of PowerShell would change its letters.
function Send-Hook {
  $info = [Diagnostics.ProcessStartInfo]::new($binary, ($command -join ' '))
  $info.UseShellExecute = $false
  $info.CreateNoWindow = $true
  $info.RedirectStandardInput = $true
  $process = [Diagnostics.Process]::Start($info)
  [Console]::OpenStandardInput().CopyTo($process.StandardInput.BaseStream)
  $process.StandardInput.BaseStream.Close()
  $process.WaitForExit()
}

if ($hook) {
  # Whatever happens, the agent must not notice.
  try {
    # After a failure, wait before trying again: sessions can start often.
    if ($start -and -not [IO.File]::Exists($binary) -and
      -not ([IO.File]::Exists($log) -and [IO.File]::GetLastWriteTime($log) -gt [DateTime]::Now.AddMinutes(-30))) { Get-Program }
    if ([IO.File]::Exists($binary)) { Send-Hook }
  } catch { }
  exit 0
}

if (-not [IO.File]::Exists($binary)) { Get-Program }
if (-not [IO.File]::Exists($binary)) {
  $why = if ([IO.File]::Exists($log)) { [IO.File]::ReadAllText($log).Trim() }
  [Console]::Error.WriteLine("agent-lamp could not be set up: $why")
  exit 1
}
& $binary @command
exit $LASTEXITCODE
