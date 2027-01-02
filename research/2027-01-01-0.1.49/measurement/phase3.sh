T="$1"; R="$2"; K="$3"; shift 3
P="$T/meas049/p3"
M="$T/m49$R/research/2026-12-30-0.1.47/measurement/measure047.py"
if [ "$K" = control ]; then N="$P/c048/rusterpret"; else N="$P/v049/rusterpret"; fi
python3 "$M" "$T/m49$R" "$T/meas049/run-$R/$K" "$P/v048/rusterpret" 29731 "$@" --newer "$N" --load 24
echo "exit $? $(date +%H:%M)"
