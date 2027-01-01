import json, os, signal, subprocess, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3]
L = Lock(root, work, [], binary); site = L.lay(work)
env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
env.update(CARGO_HOME=str(work / "home"), RUSTERPRET_CACHE=str(work / "cache"))
class Mcp:
    def __init__(self):
        self.p = subprocess.Popen([binary, "mcp", "."], cwd=site, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(work / "mcp-err.txt", "a"), env=env, text=True, start_new_session=True)
        self.n = 0
        self.call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "0"}})
        names = [t["name"] for t in self.call("tools/list", {}).get("result", {}).get("tools", [])]
        self.tool = next(n for n in names if "run" in n)
    def call(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n"); self.p.stdin.flush()
        return json.loads(self.p.stdout.readline())
    def run(self):
        return " ".join(json.dumps(self.call("tools/call", {"name": self.tool, "arguments": {"page": "/"}}).get("result", {}), ensure_ascii=False).split()).replace(str(work), "W")
    def workers(self):
        found = []
        for q in Path("/proc").iterdir():
            if q.name.isdigit():
                try:
                    if int((q / "stat").read_text().rsplit(")", 1)[1].split()[1]) == self.p.pid and b"--worker" in (q / "cmdline").read_bytes(): found.append(int(q.name))
                except OSError: pass
        return found
    def end(self):
        self.p.stdin.close(); self.p.wait(30)
def bump():
    with open(site / "Cargo.toml", "a") as f: f.write("\n")
def tree(p): return sorted((str(x.relative_to(p)), x.stat().st_size if x.is_file() else -1) for x in p.rglob("*"))
m = Mcp(); print("first:", m.run()[:230]); m.end()
place = L.calls(work).parent
outside = work / "outside"; outside.mkdir(); (outside / "f.txt").write_text("outside\n"); (outside / "d").mkdir()
for label, link, aim in [("shared/extra as a link", place / "shared" / "extra", outside / "f.txt"), ("shared/marks-seen as a link", place / "shared" / "marks-seen", outside / "f.txt"), ("a link named other directly in the project folder", place / "other", outside / "d"), ("calls as a link", place / "calls", outside / "d")]:
    moved = None
    if os.path.lexists(link):
        moved = work / "moved"; os.rename(link, moved)
    link.parent.mkdir(exist_ok=True); os.symlink(aim, link); before = tree(outside); bump()
    m = Mcp(); got = m.run(); same = tree(outside) == before
    link.unlink()
    if moved: os.rename(moved, link)
    again = m.run(); bump(); healed = m.run(); m.end()
    print(f"{label}: {got[:330]} | outside unchanged: {same} | link removed: {again[:60]} | and the manifest changed: {healed[:120]}", flush=True)
m = Mcp(); print("before the planted runs:", m.run()[:120])
calls = place / "calls"; man = place / "manifests"
for n in range(60):
    for folder in (calls, man):
        t = outside / f"{folder.name}-{n}"; t.mkdir(); (t / "keep.txt").write_text("k")
        if not os.path.lexists(folder / f"{m.p.pid}-{n}"): os.symlink(t, folder / f"{m.p.pid}-{n}")
before = tree(outside); bump(); got = m.run()
print(f"links <pid>-<n> of the living mcp process in calls and manifests: {got[:330]} | outside unchanged: {tree(outside) == before}", flush=True)
for folder in (calls, man):
    for q in folder.iterdir():
        if q.is_symlink(): q.unlink()
bump(); print("links removed, manifest changed:", m.run()[:120])
w = m.workers(); t = time.time(); os.kill(m.p.pid, signal.SIGKILL); m.p.wait()
while any(os.path.exists(f"/proc/{q}") for q in w) and time.time() - t < 30: time.sleep(0.02)
print(f"analysis processes of the mcp process {w}: gone {time.time()-t:.2f}s after its KILL, left {[q for q in w if os.path.exists(f'/proc/{q}')]}")
