# Muse Tauri build script (Windows / laptop side)
# Runs npm install + npm run build, logging everything to build.log
# and the final exit code to build.exitcode, next to this script.
Set-Location $PSScriptRoot
$log = Join-Path $PSScriptRoot 'build.log'
"=== build start $(Get-Date -Format o) ===" | Out-File $log -Encoding utf8
npm install *>> $log
npm run build *>> $log
$code = $LASTEXITCODE
"=== build exit code: $code $(Get-Date -Format o) ===" | Out-File $log -Append -Encoding utf8
$code | Out-File (Join-Path $PSScriptRoot 'build.exitcode') -Encoding ascii
