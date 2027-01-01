<#
.SYNOPSIS
  Windows-first installer for antigravity-skillkit (no Admin/Dev Mode symlink required).
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile core
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile all -WithRust -WithHook
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Skills skill-auditor,sast-audit,ml-eval-lab
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile core -Target "$PWD\.agents\skills"
#>
param(
  [ValidateSet('core', 'ml', 'security', 'all')]
  [string]$Profile = 'core',
  [string[]]$Skills = @(),
  [string]$Target = "$env:USERPROFILE\.gemini\config\skills",
  [string]$HookTarget = '',
  [switch]$WithRust,
  [switch]$WithHook,
  [switch]$UseSymlink,
  [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'
$Root = $PSScriptRoot

$Profiles = @{
  core = @('skill-auditor', 'skill-router', 'systematic-debug', 'surgical-patch', 'tdd-ship', 'quality-gate')
  ml   = @('ml-eval-lab', 'rag-llm-architect', 'spec-plan-build', 'perf-profiler', 'quality-gate', 'skill-router')
  security = @('skill-auditor', 'sast-audit', 'artifact-safety-re', 'systematic-debug', 'surgical-patch', 'quality-gate')
  all  = @(
    'skill-auditor', 'skill-router', 'systematic-debug', 'surgical-patch',
    'tdd-ship', 'sast-audit', 'ml-eval-lab', 'rag-llm-architect',
    'spec-plan-build', 'quality-gate', 'perf-profiler', 'artifact-safety-re'
  )
}

$Selected = if ($Skills.Count -gt 0) {
  $Skills | ForEach-Object { $_.Split(',') } | ForEach-Object { $_.Trim() } | Where-Object { $_ } | Select-Object -Unique
} else {
  $Profiles[$Profile]
}

if ($Uninstall) {
  $removed = 0
  foreach ($s in $Profiles['all']) {
    $dest = Join-Path $Target $s
    if (Test-Path $dest) {
      Remove-Item -Path $dest -Recurse -Force
      Write-Host "  removed $dest" -ForegroundColor Yellow
      $removed++
    }
  }
  Write-Host "Uninstall complete ($removed skill folders removed from $Target)." -ForegroundColor Green
  exit 0
}

New-Item -ItemType Directory -Force -Path $Target | Out-Null
Write-Host "==> Installing antigravity-skillkit ($($Selected.Count) skills) -> $Target" -ForegroundColor Cyan

foreach ($name in $Selected) {
  $src = Join-Path $Root "skills\$name"
  if (-not (Test-Path $src)) {
    throw "Unknown skill '$name'. Available: $($Profiles['all'] -join ', ')"
  }
  $dest = Join-Path $Target $name
  if (Test-Path $dest) {
    Remove-Item -Path $dest -Recurse -Force
  }
  if ($UseSymlink) {
    New-Item -ItemType SymbolicLink -Path $dest -Target $src | Out-Null
    Write-Host "  [link] $name" -ForegroundColor Green
  } else {
    Copy-Item -Path $src -Destination $dest -Recurse -Force
    Write-Host "  [copy] $name" -ForegroundColor Green
  }
}

if ($WithHook) {
  $hRoot = if ($HookTarget) { $HookTarget } else { Split-Path -Parent $Target }
  New-Item -ItemType Directory -Force -Path (Join-Path $hRoot 'scripts') | Out-Null
  Copy-Item -Path (Join-Path $Root 'scripts\guard_hook.js') -Destination (Join-Path $hRoot 'scripts\guard_hook.js') -Force
  $hookFile = Join-Path $hRoot 'hooks.json'
  if (-not (Test-Path $hookFile)) {
    Copy-Item -Path (Join-Path $Root 'hooks.json') -Destination $hookFile -Force
    Write-Host "  [hook] installed $hookFile + scripts\guard_hook.js" -ForegroundColor Green
  } else {
    Write-Host "  [hook] copied scripts\guard_hook.js (existing $hookFile preserved; merge manually)" -ForegroundColor Yellow
  }
}

if ($WithRust) {
  if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "cargo not found. Install Rust from https://rustup.rs/ first."
  }
  Write-Host "==> Building agyskill release binary..." -ForegroundColor Cyan
  cargo build --release --locked --manifest-path (Join-Path $Root 'rust-cli\Cargo.toml')
  if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
  $binDir = Join-Path $env:USERPROFILE '.local\bin'
  New-Item -ItemType Directory -Force -Path $binDir | Out-Null
  $srcBin = Join-Path $Root 'rust-cli\target\release\agyskill.exe'
  $dstBin = Join-Path $binDir 'agyskill.exe'
  Copy-Item -Path $srcBin -Destination $dstBin -Force
  Write-Host "  [bin] installed $dstBin" -ForegroundColor Green
}

Write-Host ""
Write-Host "Done! Next steps:" -ForegroundColor Green
Write-Host "  1. Keep active skills lean (recommended <= 15 per workspace)."
Write-Host "  2. Audit any third-party skill before installing: agyskill audit <path>"
Write-Host "  3. Check token budget & collisions: agyskill budget `"$Target`" ; agyskill collide `"$Target`""
