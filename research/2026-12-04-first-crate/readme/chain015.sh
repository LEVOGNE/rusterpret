#!/bin/bash
T=<T>
tree="$T/crate"; out="$T/readme-out-015"; port=20010
mkdir -p "$out"
export PYTHONDONTWRITEBYTECODE=1
bash "$T/tools/readme/readme-cargo.sh" "$tree" "$out/cargo" "$port" > "$out/cargo.txt" 2>&1
bash "$T/tools/readme/readme-all.sh" "$tree" "$port" > "$out/all.txt" 2>&1
bash "$T/tools/readme/readme-form.sh" "$tree" "$port" > "$out/form.txt" 2>&1
bash "$T/tools/readme/readme-ablage.sh" "$tree" "$port" > "$out/ablage.txt" 2>&1
bash "$T/tools/readme/readme-interface.sh" "$tree" "$port" > "$out/interface.txt" 2>&1
python3 -I "$T/tools/readme/readme-hosts.py" "$tree/target/release/rusterpret" "$tree" "$port" "$tree/target/tmp/cache" > "$out/hosts.txt" 2>&1
bash "$T/tools/readme/readme-crates.sh" "$tree" "$out/crates" "$port" > "$out/crates.txt" 2>&1
RAN_CACHE="$tree/target/tmp/cache" bash "$T/tools/readme/ran.sh" "$tree/target/release/rusterpret" > "$out/playground.txt" 2>&1
(cd "$tree" && claude plugin validate ./claude-plugin; claude plugin validate .; claude --version) > "$out/plugin.txt" 2>&1
(cd "$tree" && <publisher>/publisher/bin/mcp-publisher --version; <publisher>/publisher/bin/mcp-publisher validate server.json) > "$out/registry.txt" 2>&1
(cd "$tree" && node tests/playground/page.mjs "$tree/target/release/rusterpret" "$tree/target/tmp/cache") > "$out/page.txt" 2>&1
echo done > "$out/finished"
