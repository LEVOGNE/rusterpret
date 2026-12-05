#!/bin/bash
tree="$1"; port="$2"; bin="$tree/target/release/rusterpret"
work="$(mktemp -d "$TMPDIR/readme-interface-XXXXXX")"
cp -R "$tree/examples/site" "$work/site"
export RUSTERPRET_CACHE="$tree/target/tmp/cache"
RUSTERPRET_TOKEN=my-secret "$bin" serve "$work/site" --port "$port" --api > "$work/serve.log" 2>&1 &
pid=$!
for i in $(seq 1 3000); do grep -q '^http://' "$work/serve.log" && break; sleep 0.02; done
sed "s#$work#<folder>#" "$work/serve.log" | head -3
base="http://127.0.0.1:$port"
echo "--- describe"; curl -sS -H 'Authorization: Bearer my-secret' "$base/.rusterpret/api/describe?page=/double"; echo
echo "--- run"; curl -sS -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"page":"/double","arguments":{"x":21}}' "$base/.rusterpret/api/run"; echo
echo "--- write"; curl -sS -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"file":"triple.rs","content":"pub fn run(x: i32) -> i32 {\n    x * 3\n}\n"}' "$base/.rusterpret/api/write"; echo
echo "--- triple"; curl -sS "$base/triple?x=14"; echo
echo "--- without the token: $(curl -sS -o /dev/null -w '%{http_code}' "$base/.rusterpret/api/describe?page=/double")"
echo "--- foreign origin: $(curl -sS -o /dev/null -w '%{http_code}' -H 'Authorization: Bearer my-secret' -H 'Origin: http://example.com' "$base/.rusterpret/api/describe?page=/double")"
printf 'use std::fs;\n\npub fn run() -> String {\n    let made = std::os::unix::fs::symlink("about.html", "verweis");\n    let moved = fs::rename("verweis", "verschoben");\n    let read = fs::read_to_string("verschoben").map(|text| text.len());\n    let _ = fs::remove_file("verschoben");\n    format!("{made:?} {moved:?} {read:?}")\n}\n' > "$work/site/verweis.rs"
echo "--- a page that makes a link and moves it, with --api: $(curl -sS "$base/verweis")"
echo "--- about.html has $(wc -c < "$work/site/about.html") bytes"
rm "$work/site/verweis.rs"
printf 'pub fn run() -> String {\n    let made = std::os::unix::fs::symlink("x/../about.html", "oben");\n    format!("{made:?}")\n}\n' > "$work/site/oben.rs"
echo "--- a page that makes a link with .. in its target, with --api: $(curl -sS -o /dev/null -w '%{http_code}' "$base/oben") $(curl -sS "$base/oben" | head -c 160)"
echo "--- the link oben exists afterwards: $(test -L "$work/site/oben" && echo yes || echo no)"
rm "$work/site/oben.rs"
printf 'pub fn run(x: i32) -> i32 {\n    let unused = 5;\n    x * 2\n}\n' > "$work/site/warn.rs"
echo "--- describe of a page with an unused variable"; curl -sS -H 'Authorization: Bearer my-secret' "$base/.rusterpret/api/describe?page=/warn"; echo
echo "--- run of it"; curl -sS -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"page":"/warn","arguments":{"x":21}}' "$base/.rusterpret/api/run"; echo
echo "--- GET of it: $(curl -sS "$base/warn?x=21")"
rm "$work/site/warn.rs"
kill "$pid"; wait "$pid" 2>/dev/null
rm "$work/site/triple.rs"
cd "/srv/az5-runner/.az5-runner/tmp/2e1a1df3cc964d2288f4946103a85bf3/client-check" || exit 1
echo "--- mcp"; node readme.mjs "$bin" "$RUSTERPRET_CACHE" "$work/site"
echo "--- mcp with a port"; node readme.mjs "$bin" "$RUSTERPRET_CACHE" "$work/site" "$port"
echo "work folder: $work"
