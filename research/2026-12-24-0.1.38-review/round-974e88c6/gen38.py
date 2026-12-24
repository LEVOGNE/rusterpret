import os, subprocess, sys, time
from pathlib import Path
KNOWN = {
    "F17 (other opt-levels allowed, the page shares by its session)": [
        ('        if levels.windows(2).any(|pair| pair[0] != pair[1]) {', '        if levels.windows(2).any(|pair| pair[0] != pair[1]) && false {'),
        ('                .map_or_else(|| tcx.sess.opts.share_generics(), |(_, shares, _)| *shares),', '                .map_or_else(|| tcx.sess.opts.share_generics(), |(_, _, _)| tcx.sess.opts.share_generics()),')],
    "F18 (-C overflow-checks of the flags ignored)": [('        if valued("overflow-checks").is_some() {', '        if valued("overflow-checks").is_some() && false {')],
    "F19 (key of a kept function without the state of the profiles)": [('                " made by {} under {:016x}",\n                self.tcx.crate_name(maker),\n                self.makers.mark', '                " made by {} under {:016x}",\n                self.tcx.crate_name(maker),\n                0u64')],
    "F20 (no cast and no constant counts as a check)": [
        ('            if pointed || (dynamic && matches!(coercion, ty::adjustment::PointerCoercion::Unsize)) {', '            if false {'),
        ('                if hidden {\n                    self.found = true;', '                if hidden && false {\n                    self.found = true;')],
    "F21 (any word that holds the name counts as the flag)": [('        if valued("overflow-checks").is_some() {', '        if valued("overflow-checks").is_some() || words.iter().any(|word| word.contains("overflow-checks")) {')],
    "F22 (the flag without a value is not seen)": [('                if value == name {\n                    found = Some(true);\n                } else if', '                if false {\n                    found = Some(true);\n                } else if')],
    "seed 11 (debug-assertions of the flags ignored)": [('        let forced = valued("debug-assertions");', '        let forced: Option<bool> = valued("debug-assertions").and(None);')],
}
tree, original, acceptance, out = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], Path(sys.argv[4])
seeds, cases = [int(s) for s in sys.argv[5].split(",")], sys.argv[6]
marks = Path("/srv/az5-runner/projekte/.messmarken")
text = original.read_text()
try:
    for slot, (name, changes) in enumerate(KNOWN.items()):
        if name.startswith(tuple(sys.argv[7:])):
            continue
        changed = text
        for old, new in changes:
            if changed.count(old) != 1:
                print(f"{name}: text found {changed.count(old)} times", flush=True); changed = None; break
            changed = changed.replace(old, new)
        if changed is None:
            continue
        (tree / "src/main.rs").write_text(changed)
        done = subprocess.run(["cargo", "build", "-j", "3"], cwd=tree, capture_output=True, text=True)
        if done.returncode:
            print(f"{name}: build fails {done.stderr[-300:]}", flush=True); continue
        binary = out / f"known{slot}"
        binary.write_bytes((tree / "target/debug/rusterpret").read_bytes()); binary.chmod(0o755)
        for seed in seeds:
            if any(marks.iterdir()):
                print("a mark lies: stopped", flush=True); raise SystemExit(0)
            env = dict(os.environ, RUSTERPRET_BINARY=str(binary), RUSTERPRET_SEED=str(seed), RUSTERPRET_CASES=cases, RUSTERPRET_STOP_AT_THIRD="1")
            started = time.time()
            run = subprocess.run([acceptance, "--exact", "deep_random_overflow_checks_per_instance_answer_as_cargo_run_or_are_refused", "--ignored", "--nocapture"], cwd=tree, env=env, capture_output=True, text=True)
            (out / f"known{slot}-seed{seed}.log").write_text(run.stdout + run.stderr)
            line = [l for l in (run.stdout + run.stderr).splitlines() if l.startswith("deep38:")]
            print(f"{name}, seed {seed}: {'FOUND' if run.returncode else 'not found'} in {time.time() - started:.0f} s; {line[-1][:170] if line else ''}", flush=True)
finally:
    (tree / "src/main.rs").write_text(text)
