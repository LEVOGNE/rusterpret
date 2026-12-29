#!/bin/bash
set -euo pipefail
d=$1
export HOME="$d/home" TMPDIR="$d/suite-temp"
. "$d/env.sh"
unset CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER RUSTERPRET_BINARY
cd "$d/src"
cargo install --locked --path . --root "$d/install" > "$d/raw/install.log" 2>&1
"$d/install/bin/rusterpret" --version | tee "$d/raw/version.log"
rg -qx 'rusterpret 0\.1\.45' "$d/raw/version.log"
shasum -a 256 "$d/install/bin/rusterpret" | tee "$d/raw/binary-sha256.log"
