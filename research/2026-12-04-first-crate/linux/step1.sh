#!/bin/bash
T=<tmp>
TC=<toolchain>
LIB="$T/cache/0.1.13-2-nightly-2026-11-14-x86_64-unknown-linux-gnu/library"
HOST=x86_64-unknown-linux-gnu
W="$T/step1"
VENDOR="$T/crate/tests/crates"
CLOSED=http://127.0.0.1:20019
rm -rf "$W/project" "$W/home-empty" "$W/home-full" "$W/home-vendored" "$W/targets" "$W/out"
mkdir -p "$W/out" "$W/targets" "$W/home-empty" "$W/home-full" "$W/home-vendored"
cp -R <home>/projekte/rusterpret/research/2026-12-04-first-crate/project "$W/project"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' "$VENDOR" > "$W/home-vendored/config.toml"

run() {
  name="$1"; home="$2"; proxy="$3"; shift 3
  start=$(date +%s.%N)
  env -i PATH=/usr/bin:/bin HOME="$W/home" CARGO_HOME="$home" RUSTC="$TC/bin/rustc" \
    ${proxy:+CARGO_HTTP_PROXY=$proxy} "$@" > "$W/out/$name.stdout" 2> "$W/out/$name.stderr"
  code=$?
  echo "$name: exit $code in $(echo "$(date +%s.%N) - $start" | bc | cut -c1-6) s"
  echo "  $*" | sed "s#$T#<tmp>#g; s#$TC#<toolchain>#g"
  grep -vE '^\s*$' "$W/out/$name.stderr" | tail -4 | sed "s#$T#<tmp>#g; s#$TC#<toolchain>#g; s/^/    /"
}

metadata() { run "$1-metadata" "$2" "$3" "$TC/bin/cargo" metadata --format-version 1 --locked --manifest-path "$W/project/Cargo.toml" "${@:4}"; }
check() {
  run "$1-check" "$2" "$3" env RUSTFLAGS="-Zalways-encode-mir --sysroot $LIB" "$TC/bin/cargo" check --locked -p strsim \
    --target "$HOST" --target-dir "$W/targets/$1" --message-format=json --manifest-path "$W/project/Cargo.toml" "${@:4}"
}

echo "cargo: $($TC/bin/cargo -V)"
echo "rustc: $($TC/bin/rustc -V)"
echo "started $(date '+%Y-%m-%d %H:%M:%S'), $(uptime | sed 's/.*load/load/')"
echo
echo "== 1. empty cargo home, no network"
metadata empty-closed "$W/home-empty" "$CLOSED"
check empty-closed "$W/home-empty" "$CLOSED"
echo
echo "== 2. empty cargo home, network"
metadata empty-open "$W/home-full" ""
check empty-open "$W/home-full" ""
du -sh "$W/home-full" | sed "s#$T#<tmp>#g; s/^/  cargo home after the run: /"
echo
echo "== 3. full cargo home, no network"
metadata full-closed "$W/home-full" "$CLOSED"
check full-closed "$W/home-full" "$CLOSED"
check full-closed-offline "$W/home-full" "$CLOSED" --offline
echo
echo "== 4. full cargo home, network"
metadata full-open "$W/home-full" ""
check full-open "$W/home-full" ""
echo
echo "== 5. vendored source, no network"
metadata vendored "$W/home-vendored" "$CLOSED"
check vendored "$W/home-vendored" "$CLOSED"
run vendored-run-one "$W/home-vendored" "$CLOSED" "$TC/bin/cargo" run --locked --offline -q --manifest-path "$W/project/Cargo.toml" --target-dir "$W/targets/native"
cp "$W/project/index-two.rs" "$W/project/index.rs"
run vendored-run-two "$W/home-vendored" "$CLOSED" "$TC/bin/cargo" run --locked --offline -q --manifest-path "$W/project/Cargo.toml" --target-dir "$W/targets/native"
cp <home>/projekte/rusterpret/research/2026-12-04-first-crate/project/index.rs "$W/project/index.rs"
echo "  native values: $(cat "$W/out/vendored-run-one.stdout") then $(cat "$W/out/vendored-run-two.stdout")"
echo
echo "ended $(date '+%H:%M:%S')"
