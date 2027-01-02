T="$1"
E="$T/m49a/research/2026-12-30-0.1.47/measurement/edits/edits047b.py"
P="$T/meas049/rounds-work-1/p"
A="v048=$P/v048/rusterpret c048=$P/c048/rusterpret v049=$P/v049/rusterpret c049=$P/c049/rusterpret"
python3 "$E" "$T/m49a" "$T/meas049/edits-work-1" 30 20270102 $A > "$T/meas049/edits-1.txt" 2>&1
python3 "$E" "$T/m49a" "$T/meas049/edits-work-2" 30 20270103 $A > "$T/meas049/edits-2.txt" 2>&1
