set -eu
cd "${0:A:h:h}"
source settings
expected=$(wc -l < data/remaining)
expected=$((expected+8))
while [[ $(wc -l < data/L1/status.tsv) -lt $expected ]]; do
  sleep 5
done
python3 -I data/run.py L1 data/approved-extra
