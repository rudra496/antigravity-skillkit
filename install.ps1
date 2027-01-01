<#
.SYNOPSIS
  Windows-first installer for antigravity-skillkit v0.3.0 (no Admin/Dev Mode symlink required).
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile core
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile security -WithRust -WithHook
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Skills skill-auditor,sast-audit,ml-eval-lab
  powershell -ExecutionPolicy Bypass -File .\install.ps1 -Profile ship -Target "$PWD\.agents\skills"
#>
param(
  [ValidateSet('core', 'ml', 'security', 'ship', 'writer', 'all')]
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
  core     = @('skill-auditor', 'skill-router', 'systematic-debug', 'surgical-patch', 'tdd-ship', 'quality-gate')
  security = @('skill-auditor', 'sast-audit', 'artifact-safety-re', 'docker-ci-hardener', 'systematic-debug', 'quality-gate')
  ml       = @('ml-eval-lab', 'rag-llm-architect', 'research-cite-guard', 'skill-router', 'perf-profiler', 'quality-gate')
  ship     = @('spec-plan-build', 'tdd-ship', 'surgical-patch', 'pr-evidence-review', 'db-schema-guard', 'quality-gate')
  writer   = @('prose-de-slop', 'research-cite-guard', 'frontend-polish', 'pr-evidence-review', 'quality-gate')
  all      = @(
    'skill-auditor', 'skill-router', 'systematic-debug', 'surgical-patch',
    'tdd-ship', 'sast-audit', 'ml-eval-lab', 'rag-llm-architect',
    'spec-plan-build', 'quality-gate', 'perf-profiler', 'artifact-safety-re',
    'pr-evidence-review', 'frontend-polish', 'prose-de-slop',
    'docker-ci-hardener', 'db-schema-guard', 'research-cite-guard'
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
Write-Host "==> Installing antigravity-skillkit v0.3.0 ($($Selected.Count) skills) -> $Target" -ForegroundColor Cyan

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
Write-Host "  2. Audit external skills: agyskill audit <path>  |  Diff upgrades: agyskill diff <v1> <v2>"
Write-Host "  3. Package native plugin: agyskill bundle --profile $Profile --out dist\agy-$Profile-pack --with-hook"
