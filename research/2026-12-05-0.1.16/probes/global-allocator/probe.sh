#!/bin/bash
here="$(cd "$(dirname "$0")" && pwd)"; program="$1"; port="$2"; work="$(mktemp -d)"
cp -R "$here/project" "$here/page-alone" "$work/"
mkdir -p "$work/home"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' "$here/vendor" > "$work/home/config.toml"
for case in project page-alone; do
    native="$(cd "$work/$case" && CARGO_HOME="$work/home" cargo run --quiet --offline --locked --target-dir "$work/native-$case")"
    CARGO_HOME="$work/home" "$program" serve "$work/$case" --port "$port" > "$work/serve-$case.log" 2>&1 &
    pid=$!
    for i in $(seq 1 3000); do grep -q '^http://' "$work/serve-$case.log" && break; sleep 0.02; done
    answer="$(curl -sS -w ' (%{http_code})' "http://127.0.0.1:$port/")"
    echo "$case: cargo run prints $native, $(grep -o '^rusterpret [0-9.]*' "$work/serve-$case.log") answers $answer"
    kill "$pid"; wait "$pid" 2>/dev/null
done
