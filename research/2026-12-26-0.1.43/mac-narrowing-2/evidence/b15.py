import json
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "repo"))
from measure import Probe, Server

root = Path(__file__).resolve().parents[1]
site = root / "b15-site"
lengths = list(range(33, 41))
layout = {}
for size in lengths:
    folder = site / f"chain-{size}"
    folder.mkdir(exist_ok=True)
    (folder / "target.txt").write_text("private fixture\n")
    layout[size] = {}
    for link in range(size):
        name = f"link-{link:02}"
        target = f"link-{link + 1:02}" if link + 1 < size else "target.txt"
        path = folder / name
        if not path.is_symlink():
            path.symlink_to(target)
        layout[size][name] = os.readlink(path)
        assert layout[size][name] == target

def scrub(output):
    return output.replace(str(root), "<work>")

with (root / "evidence/b15-links.json").open("w") as out:
    json.dump(layout, out, indent=2)
port = int(os.environ["AZ5_PORT_FIRST"])
with (root / "evidence/b15-results.jsonl").open("w", buffering=1) as out:
    for size in lengths:
        result = subprocess.run([root / "b15-native", str(size)], cwd=site,
                                capture_output=True, text=True, check=True)
        print(json.dumps({"links": size, "native_stdout": scrub(result.stdout),
                          "native_stderr": scrub(result.stderr), "exit": result.returncode}), file=out)
    with Server(root / "install/bin/rusterpret", site, port, root / "probe-cache") as server:
        probe = Probe(port)
        for size in lengths:
            path = f"/lookup?n={size}"
            answer = probe.ask(path)
            print(json.dumps({"links": size, "request": path, "http_status": answer.status,
                              "body": scrub(answer.body), "prepared": answer.prepared,
                              "version_header": answer.version, "ms": answer.taken}), file=out)
