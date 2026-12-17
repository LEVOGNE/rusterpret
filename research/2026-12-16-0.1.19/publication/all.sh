#!/bin/bash
B="$1"
export OLDER_ROOT=$B/v0118
for step in line update bare clone; do echo "== $(date +%H:%M:%S) load $(cut -d' ' -f1 /proc/loadavg) $step"; bash $B/tools019/publish-check.sh $step 0.1.19 0.1.18 $B/pub019 > $B/pub019/$step.txt 2>&1; echo "== exit $?"; done
echo "== $(date +%H:%M:%S) load $(cut -d' ' -f1 /proc/loadavg) feature"; bash $B/tools019/feature.sh $B/pub019 > $B/pub019/feature.txt 2>&1; echo "== exit $?"
echo "== done $(date +%H:%M:%S)"
