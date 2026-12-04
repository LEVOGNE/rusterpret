#!/bin/bash
bin="$1"; port="$2"; out="$3"; site="$4"
RUSTERPRET_CACHE="$TMPDIR/ab/work-doubled/cache" strace -f -qq -o "$out.strace" "$bin" serve "$site" --port "$port" > "$out.log" 2>&1 &
pid=$!
for i in $(seq 1 600); do grep -q '^http://' "$out.log" && break; sleep 0.1; done
for i in 1 2 3; do curl -s "http://127.0.0.1:$port/?x=7" > /dev/null; done
sleep 0.5; before=$(wc -l < "$out.strace")
for i in $(seq 1 100); do curl -s "http://127.0.0.1:$port/?x=7" > /dev/null; done
sleep 0.5; after=$(wc -l < "$out.strace")
kill -INT $pid; wait $pid 2>/dev/null
sed -n "$((before+1)),${after}p" "$out.strace" | grep -oE '^[0-9]+ +[a-z_0-9]+\(' | awk '{print $2}' | sort | uniq -c | sort -rn | awk '{printf "%s %.2f\n", $2, $1/100}'
echo "first line: $(sed -n "$((before+1))p" "$out.strace" | cut -c1-120)"
