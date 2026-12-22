export RUSTUP_TOOLCHAIN=nightly-2026-11-14
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$TMPDIR/runner"
export RUST_TEST_THREADS=1 CARGO_NET_OFFLINE=true
export RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race,platform-proc,duration
export RUSTERPRET_CACHE_DIR="$TMPDIR/cache"
unset CARGO_BUILD_TARGET
