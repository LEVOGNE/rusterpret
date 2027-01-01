T="$1"
A="v040=$T/pub040/inst-line/bin/rusterpret v047=$T/pub047/inst-line/bin/rusterpret c047=$T/pub047/inst-line/bin/rusterpret v048=$T/r048/from-crate/bin/rusterpret c048=$T/r048/from-crate/bin/rusterpret"
python3 "$T/meas048/ab048.py" "$T/wt48" "$T/meas048/rounds-work-1" 15 20261231 $A > "$T/meas048/rounds-1.txt" 2>&1
python3 "$T/meas048/ab048.py" "$T/wt48" "$T/meas048/rounds-work-2" 15 20270101 $A > "$T/meas048/rounds-2.txt" 2>&1
