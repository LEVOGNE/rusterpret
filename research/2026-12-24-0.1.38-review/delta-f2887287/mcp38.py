import json, os, subprocess, sys, time
from pathlib import Path
binary, site, cache = sys.argv[1], sys.argv[2], sys.argv[3]
env = {k: v for k, v in os.environ.items() if not k.startswith("RUSTERPRET_")}
env["RUSTERPRET_CACHE"] = cache
p = subprocess.Popen([binary, "mcp", "."], cwd=site, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, env=env, text=True, start_new_session=True)
def call(n, method, params):
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}) + "\n"); p.stdin.flush()
    return json.loads(p.stdout.readline())
print(str(call(1, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "0"}}))[:160])
tools = call(2, "tools/list", {})
names = [t["name"] for t in tools.get("result", {}).get("tools", [])]
print(names)
run = next((n for n in names if "run" in n), None)
for round in range(2):
    answer = call(3 + round, "tools/call", {"name": run, "arguments": {"page": "/"}})
    print(str(answer)[:260])
    kids = subprocess.run(["pgrep", "-P", str(p.pid), "-a"], capture_output=True, text=True).stdout.strip().splitlines()
    print("children of the mcp process:", [k.split()[0] + (" worker" if "--worker" in k else "") for k in kids])
    Path(site, "index.rs").write_text("pub fn run() -> i32 {\n    6 * 9\n}\n")
p.stdin.close(); p.wait(20)
