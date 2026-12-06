#!/bin/bash
tree="$1"; port="$2"; bin="${3:-$tree/target/release/rusterpret}"
work="$(mktemp -d "$TMPDIR/readme-form-XXXXXX")"
cp -R "$tree/examples/formular" "$work/formular"
cd "$work" || exit 1
RUSTERPRET_CACHE="$tree/target/tmp/cache" "$bin" serve ./formular --port "$port" > "$work/serve.log" 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null; wait $pid 2>/dev/null' EXIT
for i in $(seq 1 3000); do grep -q '^http://' "$work/serve.log" && break; sleep 0.02; done
base="http://127.0.0.1:$port"
echo "=== curl -i $base/vorgang"; curl -si "$base/vorgang" | tr -d '\r' | sed -n '1p;/^<form/,/^<\/form>/p'
echo "=== curl -i -d id=A-101"; curl -si -d id=A-101 "$base/vorgang" | tr -d '\r'
echo "=== follow"; curl -si "$base/vorgang?erledigt=A-101" | tr -d '\r' | sed -n '1p;/<h1>/,$p'
echo "=== again"; curl -si "$base/vorgang?erledigt=A-101" | tr -d '\r' | head -1
echo "=== curl -i -d id=B-7"; curl -si -d id=B-7 "$base/vorgang" | tr -d '\r' | sed -n '1p;/<h1>/,$p'
echo "=== curl -i -X POST (no id)"; curl -si -X POST "$base/vorgang" | tr -d '\r' | sed -n '1p;$p'; echo
echo "=== foreign origin"; curl -si -H 'Origin: http://example.com' -d id=A-101 "$base/vorgang" | tr -d '\r' | sed -n '1p;$p'; echo
echo "=== edit"; sed -i 's/Formular verarbeitet/Formular angekommen/' formular/vorgang.rs; curl -s "$base/vorgang?erledigt=A-101" | grep -o '<h1>[^<]*</h1>'
grep -E 'POST|GET' "$work/serve.log" | sed "s#$work#<folder>#" | tail -12
