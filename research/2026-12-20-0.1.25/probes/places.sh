#!/bin/bash
set -u
program=${1:?program}
tag=${2:?tag}
port=${3:?port}
mode=${4:?api or plain}
here=${PROBE:?the folder of the probes}/places
base=$here/base
library='pub fn word() -> usize { 1 }
pub fn boom(v: &[u8]) -> u8 { v[9] }
pub fn place() -> &'"'"'static str { file!() }'
mkdir -p "$base/site/mylib/src"
printf '[package]\nname = "p"\nversion = "0.1.0"\nedition = "2024"\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nmylib = { path = "mylib" }\n' > "$base/site/Cargo.toml"
printf '[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n' > "$base/site/mylib/Cargo.toml"
printf '%s\n' "$library" > "$base/site/mylib/src/lib.rs"
printf 'pub fn h() -> u8 { 7 }\npub fn f() -> &'"'"'static str { file!() }\npub fn c() -> String { std::panic::Location::caller().file().to_owned() }\n' > "$base/site/helper.rs"
printf 'mod helper;\npub fn run() -> String { format!("{} {} {} {} {}", mylib::word(), helper::f(), mylib::place(), file!(), helper::c()) }\n' > "$base/site/index.rs"
cache=$here/cache-$tag
out=$here/out.$tag
: > "$out"
options=()
[ "$mode" = api ] && options=(--api)
cd "$base" || exit 1
RUSTERPRET_CACHE=$cache RUSTERPRET_TOKEN=probe "$program" serve site --port "$port" "${options[@]}" > "$here/log.$tag" 2>&1 &
pid=$!
for _ in $(seq 1 200); do
    curl -s -o /dev/null "http://127.0.0.1:$port/" && break
    sleep 0.2
done
ask() {
    echo "# $1" >> "$out"
    curl -s -D - "http://127.0.0.1:$port/" | grep -v -i -e '^date' -e '^x-rusterpret-steps' >> "$out"
    echo >> "$out"
}
ask ok
printf 'mod helper;\npub fn run() -> String { let x: u8 = mylib::word(); format!("{x}") }\n' > site/index.rs
ask "type error to the library"
printf 'mod helper;\npub fn run() -> String { let x: u8 = helper::h(1); format!("{x}") }\n' > site/index.rs
ask "wrong call to the module"
printf 'pub fn run() -> String { format!("{}", mylib::boom(&[1])) }\n' > site/index.rs
ask "panic in the library"
printf 'pub fn word() -> usize { "a" }\n' > site/mylib/src/lib.rs
ask "library broken"
printf '%s\n' "$library" > site/mylib/src/lib.rs
printf 'mod missing;\npub fn run() -> u8 { 1 }\n' > site/index.rs
ask "module missing"
printf 'pub fn run() -> usize { include_str!("nothing.txt").len() }\n' > site/index.rs
ask "include_str missing"
kill "$pid"
wait "$pid" 2>/dev/null
ss -ltn | grep -c ":$port " >> "$out"
