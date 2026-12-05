#!/bin/bash
T=/srv/az5-runner/.az5-runner/tmp/7c9f9b49c9984b3d9d36f499dc9da460
tree="$T/wt"; out="$T/readme-out-016"; port=24812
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
(cd "$tree" && /srv/az5-runner/.az5-runner/tmp/57fe98f89aa84f33b0f7ff5e38ad2523/publisher/bin/mcp-publisher --version; /srv/az5-runner/.az5-runner/tmp/57fe98f89aa84f33b0f7ff5e38ad2523/publisher/bin/mcp-publisher validate server.json) > "$out/registry.txt" 2>&1
(cd "$tree" && node tests/playground/page.mjs "$tree/target/release/rusterpret" "$tree/target/tmp/cache") > "$out/page.txt" 2>&1
echo done > "$out/finished"
