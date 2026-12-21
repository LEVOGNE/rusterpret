#!/bin/sh
D=/srv/az5-runner/projekte/.messmarken
start=$(date +%s)
while [ -z "$(ls -A $D 2>/dev/null)" ]; do
  if [ $(( $(date +%s) - start )) -gt 3600 ]; then echo "no mark appeared within an hour $(date +%H:%M)"; exit 3; fi
  sleep 20
done
echo "mark appeared $(date +%H:%M): $(ls -A $D | tr '\n' ' ')"
while [ -n "$(ls -A $D 2>/dev/null)" ]; do sleep 30; done
echo "mark gone $(date +%H:%M)"
