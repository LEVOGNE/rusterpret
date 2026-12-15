#!/bin/bash
B=<temp>
for step in line update bare clone; do echo "== $(date +%H:%M:%S) load $(cut -d' ' -f1 /proc/loadavg) $step"; bash $B/tools/publish-check.sh $step 0.1.17 0.1.16 $B/pub > $B/pub/$step.txt 2>&1; echo "== exit $?"; done; echo "== done $(date +%H:%M:%S)"
