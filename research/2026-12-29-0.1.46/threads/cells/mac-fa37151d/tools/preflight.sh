#!/bin/bash
set -eu
d=$1
export RUSTUP_TOOLCHAIN=nightly-2026-11-14
export P33_PORT_GUARD="$d/ports.dylib"
export P33_BIND_LOG="$d/log/preflight.binds"
export P33_DEBUG_BINARY="$d/socket-probe"
export PROBE_LAUNCHER="$d/launcher"
cd "$d"
rustc tools/probe.rs -o "$d/socket-probe"
"$d/tools/runner" "$d/socket-probe"
