#!/bin/bash
# usage: cascade.sh <program> <work folder> <port> <folder tests/crates of the checkout>
# A crate that asks for HOME, and the source of strsim 0.11.1 laid as a crate that depends on it:
# the time of the preparation of the dependencies at eight starts with the interface and eight without.
BIN=${1:?program}; W=${2:?work folder}; PORT=${3:?port}; CRATES=${4:?folder tests/crates of the checkout}
mkdir -p "$W/site/src" "$W/home/vendor/probe-home-0.1.0/src" "$W/home/vendor/probe-top-0.1.0/src"
printf '[package]\nname = "probe-home"\nversion = "0.1.0"\nedition = "2021"\n' > "$W/home/vendor/probe-home-0.1.0/Cargo.toml"
printf 'pub fn home() -> bool {\n    option_env!("HOME").is_some()\n}\n' > "$W/home/vendor/probe-home-0.1.0/src/lib.rs"
printf '[package]\nname = "probe-top"\nversion = "0.1.0"\nedition = "2015"\n\n[dependencies]\nprobe-home = "=0.1.0"\n' > "$W/home/vendor/probe-top-0.1.0/Cargo.toml"
cp "$CRATES/strsim-0.11.1/src/lib.rs" "$W/home/vendor/probe-top-0.1.0/src/lib.rs"
printf '\npub fn home() -> bool {\n    probe_home::home()\n}\n' >> "$W/home/vendor/probe-top-0.1.0/src/lib.rs"
for crate in probe-home-0.1.0 probe-top-0.1.0; do printf '{"files":{}}' > "$W/home/vendor/$crate/.cargo-checksum.json"; done
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s/home/vendor"\n' "$W" > "$W/home/config.toml"
printf '[package]\nname = "cascade-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nprobe-top = "=0.1.0"\n' > "$W/site/Cargo.toml"
printf 'pub fn run() -> String {\n    format!("{} {:?}", probe_top::home(), probe_top::hamming("abc", "abd"))\n}\n' > "$W/site/index.rs"
printf 'fn main() {}\n' > "$W/site/src/main.rs"
(cd "$W/site" && CARGO_HOME="$W/home" cargo generate-lockfile --offline 2>/dev/null)
cd "$W/site"
for mode in api api api api api api api api plain plain plain plain plain plain plain plain; do
  OPT=""; [ "$mode" = api ] && OPT="--api"
  CARGO_HOME="$W/home" RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=tok "$BIN" serve . --port "$PORT" $OPT > "$W/server.txt" 2>&1 &
  PID=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$W/server.txt" && break; kill -0 $PID 2>/dev/null || break; sleep 0.1; done
  ANSWER=$(curl -s "http://127.0.0.1:$PORT/")
  kill $PID; while kill -0 $PID 2>/dev/null; do sleep 0.1; done
  printf '%s\t%s\t%s\t' "$mode" "$(grep -o 'prepared the dependencies of .* in [0-9]* ms' "$W/server.txt" | grep -o '[0-9]* ms$')" "$ANSWER"
  find "$W/cache" -name 'libprobe_*.rmeta' -newer "$W/server.txt" -printf '%f ' | sed 's/-[0-9a-f]*\.rmeta//g; s/libprobe_//g'; echo
done
