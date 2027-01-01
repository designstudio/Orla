$ErrorActionPreference="Stop"
Set-Location (Split-Path $PSScriptRoot)
$ver=(Get-Content VERSION -Raw).Trim()
if($ver -notmatch '^\d+\.\d+\.\d+$'){throw "Invalid version"}
$bin=Get-Item target/fast/smooth-desktop.exe
if($bin.VersionInfo.ProductName -ne 'Orla' -or $bin.VersionInfo.ProductVersion -ne $ver){throw 'Build Orla before packaging'}
$compiler=@("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe","${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") | Where-Object {Test-Path $_} | Select-Object -First 1
if(!$compiler){throw 'Install Inno Setup 6'}
$out=(New-Item -ItemType Directory -Force out).FullName
& $compiler /Qp "/DOrlaVersion=$ver" "/O$out" distribution/Orla.iss
if($LASTEXITCODE){throw 'Setup compilation failed'}
Copy-Item $bin.FullName out/Orla.exe -Force
