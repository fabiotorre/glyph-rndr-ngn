# Publish local wiki checkout to GitHub (glyph-rndr-ngn wiki git).
# Prerequisite: create the first wiki page once in the browser so GitHub provisions
#   https://github.com/fabiotorre/glyph-rndr-ngn/wiki
#   (Wiki tab → "Create the first page" → Save).
#
# Usage (from repo root):
#   .\scripts\publish-wiki.ps1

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
    git push -u origin main
    if ($LASTEXITCODE -ne 0) {
        git push -u origin master
    }
    Write-Host "Wiki published: https://github.com/fabiotorre/glyph-rndr-ngn/wiki"
} finally {
    Pop-Location
}