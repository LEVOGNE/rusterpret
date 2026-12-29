#!/bin/bash
T="$1"; PORT=29726
press() { awk '/^some/{print $2" "$3}' /proc/pressure/io; }
for round in 1 2 3; do
  for v in 044 045; do
    H="$T/pub$v/home"; C="$H/cache-again-$round"; log="$H/work/again-$round.log"
    before="$(press)"; start=$(date +%s.%N)
    (cd "$H/work" && exec env -i HOME="$H" PATH="/usr/bin:/bin:$H/.cargo/bin" RUSTERPRET_CACHE="$C" "$H/.cargo/bin/rusterpret" serve hello.rs --port $PORT) > "$log" 2>&1 &
    pid=$!
    for i in $(seq 1 6000); do grep -q '^http://' "$log" && break; kill -0 $pid 2>/dev/null || break; sleep 0.02; done
    took=$(echo "$(date +%s.%N) - $start" | bc)
    answer=$(curl -sS -m 30 http://127.0.0.1:$PORT/)
    kill $pid; wait $pid 2>/dev/null; sleep 1
    echo "round $round, $(grep -m1 -o 'rusterpret 0.1.4[45]' "$log"): until the address is printed $took s, answer $answer, pressure of the disk before ($before) after ($(press)), load $(cut -d' ' -f1 /proc/loadavg)"
  done
done
ss -ltn | grep -c ":$PORT "
