#!/bin/bash
W="$1"; bin="$W/inst-line/bin/rusterpret"; clone="$W/clone"; port=21114
F="$W/feature"; mkdir -p "$F/home"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' "$clone/tests/crates" > "$F/home/config.toml"
get() { curl -sS -m 90 -o "$F/body" -w '%{http_code}' "http://127.0.0.1:$port/"; echo " $(grep -v '^$' "$F/body" | sed -n '1p;3p' | head -c 260 | tr '\n' ' ' | sed "s#$W#<work>#g")"; }
lay() { site="$F/$1"; mkdir -p "$site/src" "$site/a/src" "$site/c/src" "$site/w/src"
  printf '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n%s' "$2" > "$site/Cargo.toml"
  printf 'pub fn run() -> String {\n    format!("{}", a::value())\n}\n' > "$site/index.rs"
  printf 'fn main() {\n    println!("{}", page::run());\n}\n' > "$site/src/main.rs"
  printf '[toolchain]\nchannel = "nightly-2026-11-14"\n' > "$site/rust-toolchain.toml"
  for name in a c w; do printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n' "$name" > "$site/$name/Cargo.toml"; printf 'pub fn value() -> i32 {\n    1\n}\n' > "$site/$name/src/lib.rs"; done; }
serve() { log="$F/$1.log"; shift; (cd "$site" && exec env CARGO_HOME="$F/home" RUSTERPRET_CACHE="$W/cache" "$@") > "$log" 2>&1 &
  pid=$!; for i in $(seq 1 3000); do grep -q '^http://' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; return 1; }; sleep 0.02; done; }
stop() { kill "$pid"; wait "$pid" 2>/dev/null; }
native() { (cd "$site" && CARGO_HOME="$F/home" cargo run --offline -q --target-dir "$F/native-$case" > "$F/native-$case.out" 2>&1; echo "cargo run in a twin: exit $?, prints $(tail -1 "$F/native-$case.out" | cut -c1-120)"); }
echo "== $("$bin" --version)"
case=target; lay $case-site "$(printf '\n[dependencies]\na = { path = "a" }\n\n[target.%scfg(windows)%s.dependencies]\nw = { path = "w" }\n' "'" "'")"; cp -r "$site" "$F/$case-twin"
serve $case "$bin" serve --port $port; echo "a library named for Windows only, no lockfile: $(get)"; stop
site="$F/$case-twin"; native; site="$F/$case-site"
echo "the lockfile of the served folder equals the one cargo run wrote in the twin: $(cmp -s "$F/$case-site/Cargo.lock" "$F/$case-twin/Cargo.lock" && echo yes || echo no), and it names w: $(grep -c 'name = "w"' "$site/Cargo.lock")"
before=$(stat -c '%i %Y' "$site/Cargo.lock"); serve $case-again "$bin" serve --port $port; echo "a second start: $(get)"; stop
echo "the lockfile after it is the same file with the same time: $([ "$before" = "$(stat -c '%i %Y' "$site/Cargo.lock")" ] && echo yes || echo no)"
mv "$site/w" "$site/.w"; sed -i 's#path = "w"#path = ".w"#' "$site/Cargo.toml"
serve $case-dot "$bin" serve --port $port; echo "the library below .w, without the interface: $(get)"; stop
serve $case-dot-api RUSTERPRET_TOKEN=check-token "$bin" serve --port $port --api; echo "the library below .w, with --api: $(get)"; stop
case=edge; lay $case-site "$(printf '\n[dependencies]\na = { path = "a" }\n')"
printf '\n[dependencies]\nc = { path = "../c" }\n' >> "$site/a/Cargo.toml"; printf 'pub fn value() -> i32 {\n    c::value() + 10\n}\n' > "$site/a/src/lib.rs"; cp -r "$site" "$F/$case-twin"
serve $case "$bin" serve --port $port; echo "a uses c: $(get); the lockfile names c: $(grep -c 'name = "c"' "$site/Cargo.lock")"
for folder in "$site" "$F/$case-twin"; do printf '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n' > "$folder/a/Cargo.toml"; printf 'pub fn value() -> i32 {\n    1\n}\n' > "$folder/a/src/lib.rs"; done
echo "a no longer uses c, the same server: $(get); the lockfile names c: $(grep -c 'name = "c"' "$site/Cargo.lock")"; stop
(cd "$F/$case-twin" && CARGO_HOME="$F/home" cargo generate-lockfile --offline >/dev/null 2>&1); site="$F/$case-twin"; native; site="$F/$case-site"
echo "the lockfile equals the one of cargo: $(cmp -s "$F/$case-site/Cargo.lock" "$F/$case-twin/Cargo.lock" && echo yes || echo no)"
case=twofold; lay $case-site ""; printf '\n[dependencies]\na = { path = "a" }\nc = { path = "%s/c" }\n' "$site" >> "$site/Cargo.toml"; printf '\n[dependencies]\nc = { path = "../c" }\n' >> "$site/a/Cargo.toml"
serve $case "$bin" serve --port $port; echo "c by an absolute path in the page and by a relative one in a: $(get)"; stop; native
sleep 1; echo "cargo left below the folder of this check: $(ps -eo args | grep -c "[c]argo.*$F")"
ss -ltn | grep -q ":$port " && echo "STILL LISTENING"
echo "== done"
