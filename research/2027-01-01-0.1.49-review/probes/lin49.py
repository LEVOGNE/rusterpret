import os, sys, time, subprocess, signal
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from lock37 import Lock
root, work, binary, port = sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3], int(sys.argv[4])
L = Lock(root, work, [port], binary)
site = L.lay(work)
def kids(pid):
    found = []
    for p in Path("/proc").iterdir():
        if p.name.isdigit():
            try:
                stat = (p / "stat").read_text().rsplit(")", 1)[1].split()
                if int(stat[1]) == pid: found.append((int(p.name), (p / "cmdline").read_bytes().split(b"\0")[:-1]))
            except OSError: pass
    return found
s = L.start(work, site, port); out = []; L.get(port, out)
k = kids(s.pid); print("server", s.pid, out, [[a.decode()[-60:] for a in c] for _, c in k], flush=True)
cmd = [a.decode() for a in k[0][1]]
env = dict(os.environ); envp = Path(f"/proc/{k[0][0]}/environ").read_bytes().split(b"\0")
wenv = {e.split(b"=", 1)[0].decode(): e.split(b"=", 1)[1].decode() for e in envp if b"=" in e}
def by_hand(args, label, wait=6):
    p = subprocess.Popen([cmd[0], *args], env=wenv, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    t = time.time()
    try:
        p.wait(wait); state = f"exit {p.returncode} after {time.time()-t:.1f}s"
    except subprocess.TimeoutExpired:
        state = f"alive after {wait}s"; p.stdin.close()
        try: p.wait(10); state += f", exit {p.returncode} {time.time()-t:.1f}s after stdin closed"
        except subprocess.TimeoutExpired: os.killpg(p.pid, signal.SIGKILL); state += ", HANGS after stdin closed, killed"
    err = p.stderr.read().decode()[:200].replace("\n", " | ")
    print(f"  {label}: {state}; stderr: {err!r}", flush=True)
lib = cmd[2]
for third in ["abc", "0", "1", "-5", "99999999999999999999999", "4294967297", str(os.getpid()), str(s.pid), "", " 12", "+%d" % os.getpid()]:
    by_hand(["--worker", lib, third], f"third argument {third!r}")
by_hand(["--worker", lib], "no third argument")
by_hand(["--worker", lib, "a", "b"], "four")
# worker killed: does the next request get a living worker, and does it stay?
os.kill(k[0][0], signal.SIGKILL); time.sleep(0.5)
with open(site / "index.rs", "w") as f: f.write("pub fn run() -> i32 {\n    b::f() + 1\n}\n")
out = []; L.get(port, out); time.sleep(3); k2 = kids(s.pid)
print("after KILL of the analysis process:", out, "children:", [(p, c[3].decode() if len(c) > 3 else None) for p, c in k2], flush=True)
with open(site / "index.rs", "w") as f: f.write("pub fn run() -> i32 {\n    b::f() + 2\n}\n")
out = []; L.get(port, out); print("next change:", out, "same child:", [p for p, _ in kids(s.pid)] == [p for p, _ in k2])
# end of the server by KILL: how long do the analysis processes live
pids = [p for p, _ in kids(s.pid)]; t = time.time(); os.kill(s.pid, signal.SIGKILL); s.wait()
while any(os.path.exists(f"/proc/{p}") for p in pids) and time.time() - t < 30: time.sleep(0.02)
print(f"after KILL of the server the analysis processes {pids} were gone after {time.time()-t:.2f}s", [os.path.exists(f'/proc/{p}') for p in pids])
try: os.killpg(s.pid, signal.SIGKILL)
except ProcessLookupError: pass
