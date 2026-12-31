T="$1"; R="$2"; K="$3"; shift 3
P="$T/meas048/p3"
M="$T/m48$R/research/2026-12-30-0.1.47/measurement/measure047.py"
if [ "$K" = control ]; then N="$P/c047/rusterpret"; else N="$P/v048/rusterpret"; fi
python3 "$M" "$T/m48$R" "$T/meas048/run-$R/$K" "$P/v047/rusterpret" 29731 "$@" --newer "$N" --load 24
echo "exit $? $(date +%H:%M)"
