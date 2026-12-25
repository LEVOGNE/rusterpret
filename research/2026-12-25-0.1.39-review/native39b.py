import sys, re, os
from pathlib import Path
sys.argv_keep = sys.argv[:]
src = open(Path(__file__).parent / "native39.py").read()
head = src[:src.index("# 1. trace")]
exec(head)
base = work / "trace"; site = base / "site"
with open(site / "Cargo.toml", "a") as f: f.write("\n")
S.trace = base / "trace2.txt"
server = s.start(base, site); got = s.ask(3); s.stop(server); S.trace = None
execs = {}
for line in (base / "trace2.txt").read_text().splitlines():
    m = re.search(r'execve\("([^"]+)", \[(.*?)\]', line)
    if m and " = 0" in line:
        args = m.group(2)
        kind = os.path.basename(m.group(1)) + (" --worker" if "--worker" in args else "") + (" (print or version)" if ("--print" in args or '"-vV"' in args) and "rustc" in m.group(1) else "") + (" build" if "/cargo" in m.group(1) and '"build"' in args else "")
        execs[kind] = execs.get(kind, 0) + 1
print("warm start, answers", got, "programs started:", execs)
for crate in ('["rlib", "cdylib"]', '["rlib", "dylib"]', '["lib", "staticlib"]'):
    for which in ("a", "b"):
        b = work / ("kinds-" + re.sub(r"\W", "", crate) + which); st = s.lay(b, libs, calls, f"\n[profile.dev.package.{which}]\noverflow-checks = false\n", edges)
        open(st / "m/Cargo.toml", "a").write(f"\n[lib]\ncrate-type = {crate}\n")
        native = s.native(b, st); server = s.start(b, st); served = s.ask(3); s.stop(server)
        print(f"m as {crate}, {which} off: cargo run {native[:3] if len(native) == 3 else native[0][-120:]}; served {[x[:140] for x in served[:1]]}; {'same' if native == served else ('refused' if served[0].startswith('501') else 'DIFFERENT')}", flush=True)
