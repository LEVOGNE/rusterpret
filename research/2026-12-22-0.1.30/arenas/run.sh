#!/bin/sh
cd <tmp>/m030
for i in 1 2; do for p in <tmp>/pub026/inst-line/bin/rusterpret <tmp>/pub029/inst-line/bin/rusterpret; do echo "== $i $($p --version)"; rm -rf "<tmp>/m030/w"; timeout 500 python3 -I arena30.py <tmp>/m030/w 29734 $p 360 2>/dev/null | grep -v "^Exception\|Fatal\|Python runtime\|Current thread\|no Python frame"; done; done
