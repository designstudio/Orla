# Check upstream without modifying the working tree or publishing anything.
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
if('upstream' -notin @(git remote)){git remote add upstream https://github.com/laroping/smooth-desktop.git}
if((git remote get-url upstream) -notmatch '^https://github\.com/laroping/smooth-desktop(\.git)?$'){throw 'Unexpected upstream URL'}
git fetch --no-tags upstream main
if($LASTEXITCODE){throw 'Unable to fetch upstream'}
$base=(Get-Content distribution/upstream.lock -Raw).Trim()
$tip=git rev-parse FETCH_HEAD
git merge-base --is-ancestor $base $tip
if($LASTEXITCODE){throw 'Upstream history changed. Inspect before advancing upstream.lock.'}
git log --oneline "$base..$tip"
git diff --stat "$base..$tip"
"Reviewed through $base. Latest upstream $tip"
