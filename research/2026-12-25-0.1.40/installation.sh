#!/bin/bash
W="$1"; OLD="$2"; NEW="$3"; mkdir -p "$W"
timed() {
  start=$(date +%s.%N); "$@" > "$W/last.log" 2>&1; code=$?
  echo "exit $code in $(echo "$(date +%s.%N) - $start" | bc) s, $(grep -o 'Finished.*' "$W/last.log" | tail -1)"
}
for round in 1 2 3; do
  for arm in old:"$OLD" new:"$NEW"; do
    name="${arm%%:*}"; path="${arm#*:}"
    echo "round $round, $name ($(git -C "$path" log --oneline -1 | cut -c1-8)): cargo install --locked --path, an empty target directory: $(cd "$path" && CARGO_TARGET_DIR="$W/target-$name-$round" timed cargo install --locked --path . --root "$W/root-$name-$round")"
    ls -l "$W/root-$name-$round/bin/rusterpret" | awk '{print "  " $5 " bytes"}'
  done
done
echo "== the package of the new program, installed outside the checkout"
(cd "$NEW" && timed cargo package --target-dir target/verify)
crate=$(ls "$NEW"/target/verify/package/*.crate | tail -1); mkdir -p "$W/packed" && tar -xzf "$crate" -C "$W/packed"
packed=$(ls -d "$W"/packed/*/)
echo "cargo +nightly-2026-11-14 install --path <packaged crate>: $(cd "$W" && CARGO_TARGET_DIR="$W/target-packed" timed cargo +nightly-2026-11-14 install --locked --path "$packed" --root "$W/root-packed")"
echo "the same with the stable toolchain: $(cd "$W" && CARGO_TARGET_DIR="$W/target-stable" timed cargo +stable install --locked --path "$packed" --root "$W/root-stable"); $(grep -m1 -o 'error[^\n]*' "$W/last.log" | cut -c1-160)"
cp /srv/az5-runner/projekte/rusterpret/examples/calculator.rs "$W/calculator.rs"
log="$W/serve.log"; start=$(date +%s.%N)
(cd "$W" && RUSTERPRET_CACHE="$W/cache" exec "$W/root-packed/bin/rusterpret" serve calculator.rs --port 29734) > "$log" 2>&1 &
pid=$!
for i in $(seq 1 3000); do grep -q '^http://' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; exit 1; }; sleep 0.02; done
echo "first start with an empty cache folder, until the address is printed: $(echo "$(date +%s.%N) - $start" | bc) s; $("$W/root-packed/bin/rusterpret" --version); answer: $(curl -sS -m 30 http://127.0.0.1:29734/)"
kill "$pid"; wait "$pid" 2>/dev/null; du -sh "$W/cache"/* | sed "s#$W/##"
