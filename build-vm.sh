#!/bin/bash
# Build the Windows (x86_64-pc-windows-gnu) exe on Muse's Linux VM.
set -o pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
LOG="$PWD/build-vm.log"
echo "=== VM build start $(date -Is) ===" > "$LOG"
npm install >> "$LOG" 2>&1
npx tauri build --target x86_64-pc-windows-gnu --no-bundle >> "$LOG" 2>&1
code=$?
echo "=== VM build exit code: $code $(date -Is) ===" >> "$LOG"
echo "$code" > "$PWD/build-vm.exitcode"
