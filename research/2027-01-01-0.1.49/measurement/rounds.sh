T="$1"
A="v040=$T/pub040/inst-line/bin/rusterpret v048=$T/inst048/bin/rusterpret c048=$T/inst048/bin/rusterpret v049=$T/inst049/bin/rusterpret c049=$T/inst049/bin/rusterpret"
python3 "$T/meas049/ab049.py" "$T/m49a" "$T/meas049/rounds-work-1" 15 20270102 $A > "$T/meas049/rounds-1.txt" 2>&1
python3 "$T/meas049/ab049.py" "$T/m49a" "$T/meas049/rounds-work-2" 15 20270103 $A > "$T/meas049/rounds-2.txt" 2>&1
