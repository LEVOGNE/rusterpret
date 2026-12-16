#!/bin/bash
set -u
root=$(pwd -P)
evidence="$root/evidence"
version="$1"
tag="v$version"
toolchain=nightly-2026-11-14
target=aarch64-apple-darwin
remote=https://github.com/LEVOGNE/rusterpret.git
unset CARGO_BUILD_TARGET RUSTERPRET_BINARY CARGO_TARGET_DIR
export CARGO_TERM_COLOR=never
[[ -s "$evidence/remote-refs.txt" ]] || exit 45

(
  export CARGO_HOME="$root/cargo-install" CARGO_TARGET_DIR="$root/install-target"
  export RUSTERPRET_CACHE="$root/cache-install"
  set -x
  cargo +"$toolchain" install --registry crates-io --version "=$version" --locked --root "$root/installed" rusterpret
  result=$?
  printf '%s\n' "$result" > "$evidence/install.exit"
  exit "$result"
) > "$evidence/install.log" 2>&1 &
install_pid=$!

(
  set -e
  set -x
  git init -q "$root/checkout"
  git -C "$root/checkout" remote add origin "$remote"
  git -C "$root/checkout" fetch --no-tags --depth=1 origin "refs/tags/$tag:refs/tags/$tag"
  git -C "$root/checkout" switch --detach "$tag"
  cd "$root/checkout"
  tag_object=$(git rev-parse "$tag")
  git rev-parse "$tag^{commit}" | tee "$evidence/tag-commit.txt"
  remote_object=$(awk -v ref="refs/tags/$tag" '$2 == ref { print $1 }' "$evidence/remote-refs.txt")
  test "$tag_object" = "$remote_object"
  test -z "$(git status --porcelain --untracked-files=all)"
) > "$evidence/checkout.log" 2>&1
checkout_rc=$?
printf '%s\n' "$checkout_rc" > "$evidence/checkout.exit"

{
  date '+%Y-%m-%d %H:%M:%S %Z'
  sysctl -n machdep.cpu.brand_string
  uname -m
  sw_vers
  xcrun --show-sdk-version
  xcrun --show-sdk-build-version
  rustc +"$toolchain" -vV
  cargo +"$toolchain" -vV
} > "$evidence/platform.log" 2>&1

wait "$install_pid"
if [[ $(cat "$evidence/install.exit") == 0 ]]; then
  (
    set -x
    export CARGO_HOME="$root/cargo-install" CARGO_TARGET_DIR="$root/probe-target"
    "$root/installed/bin/rusterpret" --version
    python3 "$evidence/reload.py"
    reload_rc=$?
    if [[ "$version" == 0.1.18 ]]; then
      python3 "$evidence/darwin.py" > "$evidence/darwin.log" 2>&1
      printf '%s\n' "$?" > "$evidence/darwin.exit"
    fi
    exit "$reload_rc"
  ) > "$evidence/reload.log" 2>&1 &
  probe_pid=$!
  (
    metadata=$(find "$root/cargo-install/registry/src" -path "*/rusterpret-$version/.cargo_vcs_info.json" -print -quit)
    cp "$metadata" "$evidence/package-vcs.json" || exit
    python3 - "$evidence" <<'PY'
import json
from pathlib import Path
import sys
evidence = Path(sys.argv[1])
revision = json.loads((evidence / "package-vcs.json").read_text())["git"]["sha1"]
tag = (evidence / "tag-commit.txt").read_text().strip()
print("crates.io VCS", revision, "Git tag commit", tag, sep="\n")
assert revision == tag
PY
  ) > "$evidence/provenance.log" 2>&1
  printf '%s\n' "$?" > "$evidence/provenance.exit"
  find "$root/cargo-install/registry/cache" -name "rusterpret-$version.crate" -exec shasum -a 256 {} \; > "$evidence/package-sha256.txt"
fi

if [[ $checkout_rc == 0 ]]; then
  cd "$root/checkout" || exit 1
  rg -n -e 'TcpListener::bind|UdpSocket::bind|UnixListener::bind|const PORT: u16|\.env_clear\(' src tests/acceptance.rs > "$evidence/listener-source.txt"
  (
    set -e
    set -x
    clang -Wall -Wextra -dynamiclib "$evidence/limit-ports.c" -o "$root/limit-ports.dylib"
    export CARGO_HOME="$root/cargo-test" CARGO_TARGET_DIR="$root/test-target"
    export RUSTERPRET_CACHE="$root/cache-test" RUSTERPRET_TARGET="$target" RUST_TEST_THREADS=1
    export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$evidence/test-runner.py"
    cargo test --locked
  ) > "$evidence/suite.log" 2>&1
  printf '%s\n' "$?" > "$evidence/suite.exit"
  git status --porcelain --untracked-files=all > "$evidence/status-after.txt"
fi

if [[ -n ${probe_pid:-} ]]; then
  wait "$probe_pid"
  printf '%s\n' "$?" > "$evidence/reload.exit"
fi
