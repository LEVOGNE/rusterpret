set -eu
source ./env.sh
expected=$(wc -l <data/selection)
while [[ $(wc -l <data/neu/status.tsv) -lt $expected ]]; do sleep 3; done
export RUSTERPRET_ROUNDS=300
python3 -I data/run.py neu data/extra
python3 -I data/socket.py.check >data/socket-results 2>data/socket-stderr
python3 -I data/cleanup.py
python3 -I data/finalize.py >data/summary
