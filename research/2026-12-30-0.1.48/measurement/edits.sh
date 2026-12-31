T="$1"
E="$T/wt48/research/2026-12-30-0.1.47/measurement/edits/edits047b.py"
P="$T/meas048/rounds-work-1/p"
A="v047=$P/v047/rusterpret c047=$P/c047/rusterpret v048=$P/v048/rusterpret c048=$P/c048/rusterpret"
rm -rf "$T/meas048/edits-work-1" "$T/meas048/edits-work-2"
python3 "$E" "$T/wt48" "$T/meas048/edits-work-1" 30 20261231 $A > "$T/meas048/edits-1.txt" 2>&1
python3 "$E" "$T/wt48" "$T/meas048/edits-work-2" 30 20270101 $A > "$T/meas048/edits-2.txt" 2>&1
