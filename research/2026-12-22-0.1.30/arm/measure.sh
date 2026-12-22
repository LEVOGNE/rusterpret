#!/bin/sh
cd <tmp>/m030
n=0
while [ "$(cut -d' ' -f1 /proc/loadavg | cut -d. -f1)" -ge 2 ] && [ $n -lt 90 ]; do sleep 10; n=$((n+1)); done
echo "start $(date +%H:%M:%S) load $(cut -d' ' -f1-3 /proc/loadavg)" > start.txt
for r in 1 2; do
  if [ $r = 1 ]; then order="r26=<tmp>/pub026/inst-line/bin/rusterpret r29=<tmp>/pub029/inst-line/bin/rusterpret arm=<tmp>/m030/arm-alone"; else order="arm=<tmp>/m030/arm-alone r29=<tmp>/pub029/inst-line/bin/rusterpret r26=<tmp>/pub026/inst-line/bin/rusterpret"; fi
  for pair in $order; do t=${pair%%=*}; b=${pair#*=}; rm -rf "<tmp>/m030/wq"; python3 -I quad30.py <tmp>/m030/wq 29735 "$r $t" $b 55000 4 >> four.txt 2>>err.txt; done
done
for r in 1 2; do
  if [ $r = 1 ]; then order="r29=<tmp>/pub029/inst-line/bin/rusterpret arm=<tmp>/m030/arm-alone"; else order="arm=<tmp>/m030/arm-alone r29=<tmp>/pub029/inst-line/bin/rusterpret"; fi
  for pair in $order; do t=${pair%%=*}; b=${pair#*=}; rm -rf "<tmp>/m030/wq"; python3 -I quad30.py <tmp>/m030/wq 29735 "$r $t" $b 10000 1 >> one.txt 2>>err.txt; done
done
PROBE_RAW=<tmp>/m030/raw-0.txt python3 -I <tmp>/wt/research/2026-12-21-0.1.27/early/turn27.py <tmp>/m030/w-turn0 29735 6 300 r29=<tmp>/pub029/inst-line/bin/rusterpret arm=<tmp>/m030/arm-alone > turn-0.txt 2>>err.txt
PROBE_PAUSE=0.2 PROBE_RAW=<tmp>/m030/raw-0.2.txt python3 -I <tmp>/wt/research/2026-12-21-0.1.27/early/turn27.py <tmp>/m030/w-turn2 29735 2 300 r29=<tmp>/pub029/inst-line/bin/rusterpret arm=<tmp>/m030/arm-alone > turn-0.2.txt 2>>err.txt
python3 -I <tmp>/wt/research/2026-12-21-0.1.27/seed/first27.py <tmp>/m030/w-first 29735 4 60 r29=<tmp>/pub029/inst-line/bin/rusterpret arm=<tmp>/m030/arm-alone > first.txt 2>>err.txt
for r in 1 2; do python3 -I <tmp>/wt/research/2026-12-21-0.1.27/memory/memory27.py <tmp>/m030/w-many-a$r 29735 many 1000 250 r29=<tmp>/pub029/inst-line/bin/rusterpret arm=<tmp>/m030/arm-alone >> many.txt 2>>err.txt; python3 -I <tmp>/wt/research/2026-12-21-0.1.27/memory/memory27.py <tmp>/m030/w-many-b$r 29735 many 1000 250 arm=<tmp>/m030/arm-alone r29=<tmp>/pub029/inst-line/bin/rusterpret >> many.txt 2>>err.txt; done
rm -rf "<tmp>/m030/wq"; python3 -I quad30.py <tmp>/m030/wq 29735 "lab" <tmp>/m030/lab-alone 55000 4 >> lab.txt 2>>err.txt
echo "end $(date +%H:%M:%S)" >> start.txt
