export RUSTUP_TOOLCHAIN=nightly-2026-11-14
export CARGO_HOME="$d/cargo" CARGO_TARGET_DIR="$d/target"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$d/runner"
export RUSTERPRET_BINARY="$d/launcher" P33_PORT_GUARD="$d/ports.dylib"
export P33_DEBUG_BINARY="$d/target/debug/rusterpret" P33_BIND_LOG="$d/raw/exact.binds"
export P33_SAMPLE_DIR="$d/raw" PATH="$d/shims:$PATH"
