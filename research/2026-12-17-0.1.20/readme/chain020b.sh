#!/bin/bash
D="/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f/tools-readme019"
tree="/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f/measure-cf2e7b1"; out="/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f/run-readme020b/out"; port=21117
export PYTHONDONTWRITEBYTECODE=1
export RUSTERPRET_CACHE="/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f/run-readme020b/cache"
bash "$D/readme-cargo.sh" "$tree" "$out/cargo" "$port" > "$out/cargo.txt" 2>&1
bash "$D/readme-all.sh" "$tree" "$port" > "$out/all.txt" 2>&1
bash "$D/readme-form.sh" "$tree" "$port" > "$out/form.txt" 2>&1
bash "$D/readme-ablage.sh" "$tree" "$port" > "$out/ablage.txt" 2>&1
bash "$D/readme-interface.sh" "$tree" "$port" > "$out/interface.txt" 2>&1
python3 -I "$D/readme-hosts.py" "$tree/target/release/rusterpret" "$tree" "$port" "$RUSTERPRET_CACHE" > "$out/hosts.txt" 2>&1
bash "$D/readme-crates.sh" "$tree" "$out/crates" "$port" > "$out/crates.txt" 2>&1
bash "$D/readme-local.sh" "$tree" "$out/local" "$port" > "$out/local.txt" 2>&1
python3 -I "$D/readme-entry.py" "$tree/target/release/rusterpret" "$tree" "$RUSTERPRET_CACHE" > "$out/entry.txt" 2>&1
RAN_CACHE="$RUSTERPRET_CACHE" bash "$D/ran020b.sh" "$tree/target/release/rusterpret" > "$out/playground.txt" 2>&1
(cd "$tree" || exit 1; claude plugin validate ./claude-plugin; claude plugin validate .; claude --version) > "$out/plugin.txt" 2>&1
(cd "$tree" || exit 1; node tests/playground/page.mjs "$tree/target/release/rusterpret" "$RUSTERPRET_CACHE") > "$out/page.txt" 2>&1
echo done > "$out/finished"
