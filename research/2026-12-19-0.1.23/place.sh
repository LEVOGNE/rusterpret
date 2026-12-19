#!/bin/bash
# usage: place.sh <new work folder> <port> <crates folder> <name>=<program>...
# A crate in the cargo home panics inside its own code; what the body and the log of a server with --api name.
work="$1"; port="$2"; crates="$3"; shift 3
mkdir "$work" || exit 1
for pair in "$@"; do
  name="${pair%%=*}"; program="${pair#*=}"
  base="$work/$name"; mkdir -p "$base/site" "$base/home/vendor"
  cp -R "$crates/rusterpret-test-faulty-0.1.0" "$base/home/vendor/"
  printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' "$base/home/vendor" > "$base/home/config.toml"
  printf '[package]\nname = "place-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nrusterpret-test-faulty = "=0.1.0"\n' > "$base/site/Cargo.toml"
  printf 'pub fn run(x: i32) -> i32 {\n    rusterpret_test_faulty::third(&[1, x])\n}\n' > "$base/site/index.rs"
  (cd "$base/site" && CARGO_HOME="$base/home" cargo generate-lockfile --offline > "$base/lock.log" 2>&1)
  (cd "$base/site" && CARGO_HOME="$base/home" HOME="$base" RUSTERPRET_CACHE="$work/cache-$name" RUSTERPRET_TOKEN=place-token exec "$program" serve --port "$port" --api) > "$base/serve.log" 2>&1 &
  pid=$!
  for i in $(seq 1 240); do grep -q 'http://' "$base/serve.log" && break; kill -0 $pid 2>/dev/null || break; python3 -c "import time; time.sleep(0.25)"; done
  body="$(curl -s -D "$base/head.txt" "http://127.0.0.1:$port/?x=2")"
  log="$(curl -s -H 'Authorization: Bearer place-token' "http://127.0.0.1:$port/.rusterpret/api/log")"
  status="$(head -1 "$base/head.txt" | tr -d '\r')"
  case "$body" in *"$base/home"*) inbody="names the cargo home";; *) inbody="does not name it";; esac
  case "$log" in *"$base/home"*) inlog="names the cargo home";; *) inlog="does not name it";; esac
  echo "$name ($("$program" --version)): $status; the body $inbody; the log $inlog"
  echo "  body: $(echo "$body" | tr '\n' '|' | sed "s#$work#<work>#g")"
  kill $pid; wait $pid 2>/dev/null
done
