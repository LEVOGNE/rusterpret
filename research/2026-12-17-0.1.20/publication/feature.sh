#!/bin/bash
W="$1"; bin="$W/inst-line/bin/rusterpret"; clone="$W/clone"; port=21114
F="$W/feature"; origin="$clone/research/2026-12-05-local-library/project"
get() { curl -sS -m 90 -o "$F/body" -w '%{http_code}' "http://127.0.0.1:$port/"; echo " $(head -c 260 "$F/body" | tr '\n' ' ' | sed "s#$W#<work>#g")"; }
lay() { site="$F/$1"; mkdir -p "$site/src" "$site/mylib/src"; for file in Cargo.toml Cargo.lock index.rs rust-toolchain.toml src/main.rs mylib/Cargo.toml mylib/src/lib.rs; do cp "$origin/$file" "$site/$file"; done; }
serve() { log="$F/$1.log"; shift; (cd "$site" && exec env RUSTERPRET_CACHE="$W/cache" "$@") > "$log" 2>&1 &
  pid=$!; for i in $(seq 1 3000); do grep -q '^http://' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; return 1; }; sleep 0.02; done; }
stop() { kill "$pid"; wait "$pid" 2>/dev/null; }
native() { (cd "$site" && env "$@" cargo run --offline -q --target-dir "$F/native-$case" > "$F/native-$case.out" 2>&1; echo "cargo run in the same project: exit $?, prints $(tail -1 "$F/native-$case.out" | cut -c1-160)"); }
mkdir -p "$F"; echo "== $("$bin" --version)"
case=flags; lay $case
printf 'pub fn run() -> i32 {\n    (if cfg!(fast) { 100 } else { 0 }) + mylib::value()\n}\n' > "$site/index.rs"
serve $case "$bin" serve --port $port; echo "no flag: $(get)"; stop; native RUSTERPRET_NONE=1
serve $case-set RUSTFLAGS="--cfg fast" "$bin" serve --port $port; echo "RUSTFLAGS=--cfg fast in the environment of the server: $(get)"; stop; native RUSTFLAGS="--cfg fast"
mkdir -p "$site/.cargo"; printf '[build]\nrustflags = ["--cfg", "fast"]\n' > "$site/.cargo/config.toml"
serve $case-config "$bin" serve --port $port; echo "build.rustflags in .cargo/config.toml: $(get)"
printf '[build]\nrustflags = ["-C", "target-cpu=native"]\n' > "$site/.cargo/config.toml"
echo "-C target-cpu=native there, the same server: $(get)"
rm "$site/.cargo/config.toml"; echo "the file removed, the same server: $(get)"; stop
serve $case-api RUSTFLAGS="--cfg fast" RUSTERPRET_TOKEN=check-token "$bin" serve --port $port --api; echo "RUSTFLAGS in the environment with --api: $(get)"; stop
case=lints; lay $case
printf 'pub fn run() -> i32 {\n    let unused = 1;\n    mylib::value()\n}\n' > "$site/index.rs"
serve $case "$bin" serve --port $port; echo "an unused variable, no [lints]: $(get)"
printf '\n[lints.rust]\nunused_variables = "deny"\n' >> "$site/Cargo.toml"
echo "[lints.rust] unused_variables = \"deny\" in Cargo.toml, the same server: $(get)"; stop; native RUSTERPRET_NONE=1
case=environment; lay $case
printf 'pub fn run() -> String {\n    format!("{} {} {:?} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"), option_env!("HOME").is_some(), mylib::value())\n}\n' > "$site/index.rs"
serve $case "$bin" serve --port $port; echo "env!(CARGO_PKG_NAME), env!(CARGO_PKG_VERSION), option_env!(HOME).is_some(): $(get)"; stop; native RUSTERPRET_NONE=1
serve $case-api RUSTERPRET_TOKEN=check-token "$bin" serve --port $port --api; echo "the same page with --api: $(get)"; stop
serve $case-setting RUSTERPRET_TOKEN=check-token CARGO_BUILD_JOBS=2 "$bin" serve --port $port --api; echo "CARGO_BUILD_JOBS=2 in the environment with --api: $(get)"; echo "the answer names the variable: $(grep -c CARGO_BUILD_JOBS "$F/body")"; stop
case=start; lay $case
for round in 1 2 3; do start=$(date +%s.%N); serve $case-$round "$bin" serve --port $port; echo "start $round until the address is printed: $(echo "$(date +%s.%N) - $start" | bc) s, $(grep -o 'in [0-9]* ms (ready[^)]*)' "$log" | head -1), answer $(get)"; stop; done
sleep 1; echo "cargo left below the folder of this check: $(ps -eo args | grep -c "[c]argo.*$F")"
ss -ltn | grep -q ":$port " && echo "STILL LISTENING"
echo "== done"
