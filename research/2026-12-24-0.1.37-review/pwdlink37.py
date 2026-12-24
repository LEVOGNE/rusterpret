import os, signal, subprocess, sys, time, urllib.request
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import snap37
snap37.NAMES[:] = ["PWD", "CARGO_MANIFEST_DIR"]
s = snap37.Snap(sys.argv[1], sys.argv[2], int(sys.argv[3]), [])
base = s.work / "link"; site, home = s.lay(base, {})
link = base / "lnk"; link.symlink_to(site)
extra = {"PWD": str(link)}
env = s.environment(home, extra, base / "native-cache"); env["CARGO_TARGET_DIR"] = str(base / "native")
done = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=link, env=env, capture_output=True, text=True)
print("cargo run in the link:", done.stdout.strip().replace(str(base), "B"), done.stderr[-200:] if done.returncode else "")
for tag, binary in [a.split("=", 1) for a in sys.argv[4:]]:
    print(tag, s.served(base, link, home, extra, binary, tag).replace(str(base), "B"))
