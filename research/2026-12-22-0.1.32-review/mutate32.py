import subprocess, sys
from pathlib import Path

ALL = {
    "lock-blocking": ("            match lock.try_lock() {\n                Ok(()) => break,", "            match lock.lock().map_err(fs::TryLockError::Error) {\n                Ok(()) => break,"),
    "attempt-per-request": ("            (Stocking::Running(attempt), _) => *attempt,\n", "            (Stocking::Running(attempt), _) if false => *attempt,\n"),
    "wait-without-limit": ("            let left = deadline.saturating_duration_since(Instant::now());\n            if left.is_zero() {\n                return Err((\n                    Trouble::Compiler,\n                    format!(\n                        \"rusterpret: the standard library is still", "            let left = Duration::from_secs(3600);\n            if deadline > Instant::now() + Duration::from_secs(7200) {\n                return Err((\n                    Trouble::Compiler,\n                    format!(\n                        \"rusterpret: the standard library is still"),
    "no-notify": ("        }\n        turned.notify_all();\n    }\n}\n\nstruct Larder", "        }\n        let _ = turned;\n    }\n}\n\nstruct Larder"),
    "stays-running": ("            Some(Err((trouble, report))) => {\n                held.stocking = Stocking::Idle;\n", "            Some(Err((trouble, report))) => {\n"),
    "drop-no-reset": ("            None => {\n                held.stocking = Stocking::Idle;\n                held.failed = Some((", "            None => {\n                held.failed = Some(("),
    "old-failure-taken": ("                (_, Some((last, trouble, report))) if *last >= attempt => {", "                (_, Some((last, trouble, report))) if *last + 1 >= attempt => {"),
}
tree, original, name = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
text = original.read_text()
if name != "restore":
    old, new = ALL[name]
    if text.count(old) != 1:
        raise SystemExit(f"{name}: found {text.count(old)} times")
    text = text.replace(old, new)
(tree / "src/main.rs").write_text(text)
if name != "restore":
    done = subprocess.run(["cargo", "test", "-j", "4", "--test", "acceptance", "--no-run"], cwd=tree, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(done.stderr[-1500:])
    print(tree / [l for l in done.stderr.splitlines() if "Executable tests/acceptance.rs" in l][0].split("(")[1].rstrip(")"))
