#!/bin/bash
BIN=${1:?program}; W=${2:?work folder}; PORT=${3:?port}; CRATES=${4:?folder tests/crates of the checkout}
mkdir -p "$W/site/src" "$W/home/vendor"
cp -r "$CRATES/rusterpret-test-places-0.1.0" "$CRATES/rusterpret-test-faulty-0.1.0" "$W/home/vendor/"
mkdir -p "$W/home/vendor/probe-home-0.1.0/src"
printf '[package]\nname = "probe-home"\nversion = "0.1.0"\nedition = "2021"\n' > "$W/home/vendor/probe-home-0.1.0/Cargo.toml"
printf 'pub fn home() -> bool {\n    option_env!("HOME").is_some()\n}\n' > "$W/home/vendor/probe-home-0.1.0/src/lib.rs"
printf '{"files":{}}' > "$W/home/vendor/probe-home-0.1.0/.cargo-checksum.json"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s/home/vendor"\n' "$W" > "$W/home/config.toml"
printf '[package]\nname = "placed-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nrusterpret-test-places = "=0.1.0"\nrusterpret-test-faulty = "=0.1.0"\nprobe-home = "=0.1.0"\n' > "$W/site/Cargo.toml"
printf 'pub fn run(x: i32) -> String {\n    match x {\n        1 => rusterpret_test_places::place().to_owned(),\n        2 => rusterpret_test_faulty::place().to_owned(),\n        3 => probe_home::home().to_string(),\n        _ => x.to_string(),\n    }\n}\n' > "$W/site/index.rs"
printf 'fn main() {}\n' > "$W/site/src/main.rs"
(cd "$W/site" && CARGO_HOME="$W/home" cargo generate-lockfile --offline 2>/dev/null)
cd "$W/site"
for mode in api api api api plain plain plain api; do
  OPT=""; [ "$mode" = api ] && OPT="--api"
  CARGO_HOME="$W/home" RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=tok "$BIN" serve . --port "$PORT" $OPT > "$W/server.txt" 2>&1 &
  PID=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$W/server.txt" && break; kill -0 $PID 2>/dev/null || break; sleep 0.1; done
  kill $PID; while kill -0 $PID 2>/dev/null; do sleep 0.1; done
  printf '%s\t%s\t' "$mode" "$(grep -o 'prepared the dependencies of .* in [0-9]* ms' "$W/server.txt" | grep -o '[0-9]* ms$')"
  find "$W/cache" \( -name 'librusterpret_test_*.rmeta' -o -name 'libprobe_home*.rmeta' \) -printf '%f %TT  ' | sed 's/-[0-9a-f]*\.rmeta//g'; echo
done
