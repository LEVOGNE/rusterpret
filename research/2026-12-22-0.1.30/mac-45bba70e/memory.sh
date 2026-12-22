set -eu
source ./env.sh
cd "$R"; mkdir -p report/memory
export DYLD_INSERT_LIBRARIES="$R/ports.dylib"
for pair in AB BA AB; do
 i=$(($(ls -d "$R"/report/memory/run* 2>/dev/null | wc -l)+1))
 d="$R/report/memory/run$i"; mkdir -p "$d"
 { date -u; uptime; top -l 2 -s 1 -n 0 | rg 'CPU usage|Load Avg'; pmset -g batt; } > "$d/host-start.txt"
 for tag in $(echo "$pair" | sed 's/./& /g'); do
 work="$R/memory-$i-$tag"; mkdir -p "$work"/{cargo,build,tmp,cache}
 prog="$R/build/release/rusterpret"; if [ "$tag" = A ]; then prog="$R/ref/install/bin/rusterpret"; fi
 PROBE_RAW="$d/latency.txt" MEM_SAMPLES="$d/processes.jsonl" TMPDIR="$work/tmp" CARGO_HOME="$work/cargo" XDG_CACHE_HOME="$work/cache" CARGO_TARGET_DIR="$work/build" python3 "$R/memory-run.py" "$work" 21915 many 1000 250 "$tag=$prog" >> "$d/blocks.txt"
 done
 { date -u; uptime; top -l 2 -s 1 -n 0 | rg 'CPU usage|Load Avg'; pmset -g batt; } > "$d/host-end.txt"
done
