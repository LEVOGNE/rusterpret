#!/bin/bash
tree="$1"; port="$2"; bin="${3:-$tree/target/release/rusterpret}"
work="$(mktemp -d "$TMPDIR/readme-XXXXXX")"
cp -R "$tree/examples" "$work/"
mkdir -p "$work/limits"
printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$work/hello.rs"
printf 'fn double(x: i32) -> i32 {\n    x * 2\n}\n\npub fn run(x: i32) -> i32 {\n    if x < 0 { 0 } else { double(x) }\n}\n' > "$work/param.rs"
printf 'pub fn run(name: &str, times: u8, loud: bool) -> String {\n    let text = name.repeat(usize::from(times));\n    if loud { text.to_uppercase() } else { text }\n}\n' > "$work/three.rs"
printf 'pub fn run() -> String {\n    match std::os::unix::fs::chown(".", None, None) {\n        Ok(()) => String::from("changed"),\n        Err(error) => error.to_string(),\n    }\n}\n' > "$work/limits/file.rs"
mkdir -p "$work/files/daten"
printf 'eins\n' > "$work/files/daten/a.txt"
printf 'use std::fs;\n\npub fn run() -> String {\n    let copied = fs::copy("daten/a.txt", "daten/b.txt").unwrap_or(0);\n    let mut names: Vec<String> = fs::read_dir("daten").into_iter().flatten().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();\n    names.sort();\n    let here = std::env::current_dir().map(|path| path.ends_with("files")).unwrap_or(false);\n    format!("{copied} {names:?} {here}")\n}\n' > "$work/files/index.rs"
printf 'use std::fs::File;\nuse std::time::{Duration, UNIX_EPOCH};\n\npub fn run() -> String {\n    let moved = std::env::set_current_dir("daten").is_ok();\n    let text = std::fs::read_to_string("a.txt").unwrap_or_default();\n    let file = File::options().write(true).open("a.txt").unwrap();\n    file.set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000_000)).unwrap();\n    let time = std::fs::metadata("a.txt").unwrap().modified().unwrap();\n    format!("{moved} {} {:?}", text.trim(), time.duration_since(UNIX_EPOCH).unwrap().as_secs())\n}\n' > "$work/files/wechsel.rs"
printf 'pub fn run() -> String {\n    match std::fs::read_to_string("../outside.txt") {\n        Ok(text) => text,\n        Err(error) => error.to_string(),\n    }\n}\n' > "$work/limits/outside.rs"
printf 'pub fn run() -> String {\n    std::env::var("HOME").unwrap_or_default()\n}\n' > "$work/limits/environment.rs"
printf 'pub fn run() -> i32 {\n    std::thread::spawn(|| 1).join().unwrap_or(0)\n}\n' > "$work/limits/thread.rs"
export RUSTERPRET_CACHE="$tree/target/tmp/cache"
check() { echo "=== $1"; shift; bash "/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f/tools/readme017/serve-check.sh" "$bin" "$port" "$@" 2>&1 | sed '/^--- server log/,$d' | grep -vE '^\s*<(meta|link|!DOCTYPE|html|head|body|/)|^$' | cut -c1-170; }
open="$(printf 'title: "Termin bestätigen",\n            status: Status::Open,')"
done="$(printf 'title: "Termin bestätigen",\n            status: Status::Done,')"
check hello "$work/hello.rs" / "edit:$work/hello.rs|6 * 7|6 * 8" /
check calculator "$work/examples/calculator.rs" / "edit:$work/examples/calculator.rs|let x = 8;|let x = 9;" /
check parameter "$work/param.rs" '/?x=7' '/?x=-1' / '/?x=2000000000' '/run?x=7'
check three "$work/three.rs" '/?name=ho&times=3&loud=true'
check site "$work/examples/site" / /about '/double?x=21' /index.rs "edit:$work/examples/site/index.rs|let x = 21;|let x = 50;" /
check vorgaenge "$work/examples/vorgaenge" '/vorgaenge?status=offen' "edit:$work/examples/vorgaenge/records.rs|$open|$done" '/vorgaenge?status=offen'
check limits "$work/limits" /file /environment /thread /outside
check files "$work/files" / /wechsel
mkdir -p "$work/bare"
printf 'pub fn run() -> i32 {\n    7\n}\n' > "$work/bare/about.rs"
printf 'data\n' > "$work/bare/about"
echo "=== bare"
RUSTERPRET_CACHE="$RUSTERPRET_CACHE" "$bin" serve "$work/bare" --port "$port" > "$work/bare.log" 2>&1 &
pid=$!; for i in $(seq 1 3000); do grep -q '^http://' "$work/bare.log" && break; sleep 0.02; done
curl -sS -i -m 30 "http://127.0.0.1:$port/about" | grep -iE '^HTTP|^X-Rusterpret-Hidden|^7'; kill "$pid"; wait "$pid" 2>/dev/null
grep 'takes precedence' "$work/bare.log"
echo "work folder: $work"
