import sys, os, shutil, signal, time
from pathlib import Path
src = open(Path(__file__).parent / "h5.py").read()
exec(src[:src.index("# 1. sizes")])
base = work / "gone2"; site = lay(base, manifest=False)
copy = base / "bin/rusterpret"; copy.parent.mkdir(parents=True); shutil.copy(binary, copy); copy.chmod(0o755)
server, log = start(base, site, ["--analysis-memory", "8192"], exe=str(copy))
print("first:", get("/?x=1"))
for k in workers(server): os.kill(k[0], signal.SIGKILL)
time.sleep(0.5)
moved = copy.with_name("moved"); shutil.copy(copy, moved); copy.unlink()
for n in (2, 3):
    (site / "index.rs").write_text((site / "index.rs").read_text() + "\n")
    st = time.time(); a = get(f"/?x={n}"); print(f"program gone, request {n}: {a[:330]} after {time.time() - st:.1f} s; server alive {server.poll() is None}; children {workers(server)}", flush=True)
shutil.copy(moved, copy); copy.chmod(0o755)
(site / "index.rs").write_text((site / "index.rs").read_text() + "\n")
print("program back:", get("/?x=5")); stop(server)
print([l[:200] for l in log.read_text().splitlines() if "sh:" in l or "exec" in l][:4])
