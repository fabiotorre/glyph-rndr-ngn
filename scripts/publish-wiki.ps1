# Publish local wiki checkout to GitHub (glyph-rndr-ngn wiki git).
# Prerequisite: create the first wiki page once in the browser so GitHub provisions
#   https://github.com/fabiotorre/glyph-rndr-ngn/wiki
#   (Wiki tab → "Create the first page" → Save).
#
# Usage (from repo root; use .cmd if scripts are blocked by execution policy):
#   scripts\publish-wiki.cmd
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\publish-wiki.ps1

$ErrorActionPreference = "Stop"
$wikiDir = Join-Path (Split-Path $PSScriptRoot -Parent) "..\glyph-rndr-ngn-wiki"
$wikiDir = (Resolve-Path $wikiDir -ErrorAction SilentlyContinue)

if (-not $wikiDir) {
    Write-Error "Wiki worktree not found at sibling glyph-rndr-ngn-wiki. Clone after first wiki page:"
    Write-Host "  git clone https://github.com/fabiotorre/glyph-rndr-ngn.wiki.git"
    exit 1
}

Push-Location $wikiDir.Path
try {
    git remote set-url origin https://github.com/fabiotorre/glyph-rndr-ngn.wiki.git
    gh auth setup-git | Out-Null

  $pushed = $false
  foreach ($ref in @("main", "master", "main:master")) {
    # Git prints routine status (e.g. "Everything up-to-date") on stderr; do not merge
    # stderr into the PowerShell error stream or ErrorAction Stop aborts a successful push.
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    & git push -u origin $ref
    $exit = $LASTEXITCODE
    $ErrorActionPreference = $prevEap
    if ($exit -eq 0) {
      $pushed = $true
      break
    }
  }

  if (-not $pushed) {
    Write-Host ""
    Write-Host "GitHub has not created the wiki git repo yet."
    Write-Host "1. Open (signed in): https://github.com/fabiotorre/glyph-rndr-ngn/wiki/_new"
    Write-Host "2. Title: Home  |  Body: placeholder  |  Save"
    Write-Host "3. Re-run: scripts\publish-wiki.cmd"
    exit 1
  }

  Write-Host "Wiki published: https://github.com/fabiotorre/glyph-rndr-ngn/wiki"
  exit 0
} finally {
    Pop-Location
}