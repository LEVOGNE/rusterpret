#!/bin/bash
B=/srv/az5-runner/.az5-runner/tmp/b2aa38d08329476493a21fe83149f83f
D="$B/tools/readme017"
tree="$B/local"; out="$B/run/readme017/out"; port=21112
mkdir -p "$out"
export PYTHONDONTWRITEBYTECODE=1
bash "$D/readme-cargo.sh" "$tree" "$out/cargo" "$port" > "$out/cargo.txt" 2>&1
bash "$D/readme-all.sh" "$tree" "$port" > "$out/all.txt" 2>&1
bash "$D/readme-form.sh" "$tree" "$port" > "$out/form.txt" 2>&1
bash "$D/readme-ablage.sh" "$tree" "$port" > "$out/ablage.txt" 2>&1
bash "$D/readme-interface.sh" "$tree" "$port" > "$out/interface.txt" 2>&1
python3 -I "$D/readme-hosts.py" "$tree/target/release/rusterpret" "$tree" "$port" "$tree/target/tmp/cache" > "$out/hosts.txt" 2>&1
bash "$D/readme-crates.sh" "$tree" "$out/crates" "$port" > "$out/crates.txt" 2>&1
bash "$D/readme-local.sh" "$tree" "$out/local" "$port" > "$out/local.txt" 2>&1
python3 -I "$D/readme-entry.py" "$tree/target/release/rusterpret" "$tree" "$tree/target/tmp/cache" > "$out/entry.txt" 2>&1
RAN_CACHE="$tree/target/tmp/cache" bash "$D/ran.sh" "$tree/target/release/rusterpret" > "$out/playground.txt" 2>&1
(cd "$tree" || exit 1; claude plugin validate ./claude-plugin; claude plugin validate .; claude --version) > "$out/plugin.txt" 2>&1
P=/srv/az5-runner/.az5-runner/tmp/57fe98f89aa84f33b0f7ff5e38ad2523/publisher/bin/mcp-publisher
(cd "$tree" || exit 1; env -i HOME="$B/run/publisher-home" PATH=/usr/bin:/bin "$P" --version; env -i HOME="$B/run/publisher-home" PATH=/usr/bin:/bin "$P" validate server.json) > "$out/registry.txt" 2>&1
(cd "$tree" || exit 1; node tests/playground/page.mjs "$tree/target/release/rusterpret" "$tree/target/tmp/cache") > "$out/page.txt" 2>&1
echo done > "$out/finished"
