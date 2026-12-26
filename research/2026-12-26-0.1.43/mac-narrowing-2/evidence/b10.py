import concurrent.futures
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import threading
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "repo"))
from measure import Measurement, Memory, Others, Pressure, Probe, Server

root = Path(__file__).resolve().parents[1]
site = root / "b10-site"
site.mkdir(exist_ok=True)
port = int(os.environ["AZ5_PORT_FIRST"]) + 2
monotonic = time.monotonic_ns
tick_rate = os.sysconf("SC_CLK_TCK")
units = 8500

def page(number):
    functions = [f"fn f{i}(x: u64) -> u64 {{ x.wrapping_mul(3).wrapping_add({i}) }}"
                 for i in range(units)]
    calls = [f"    x = f{i}(x);" for i in range(units)]
    return "\n".join(functions + ["pub fn run() -> u64 {", f"    let mut x = {number};"]
                     + calls + ["    x", "}", ""])

def expected(number):
    for i in range(units):
        number = (number * 3 + i) % (1 << 64)
    return str(number)

def observed(server):
    begin = monotonic()
    listing = subprocess.run(["/bin/ps", "-ax", "-o", "pid=,ppid=,pgid=,lstart=,time=,command="],
                             check=True, capture_output=True, text=True)
    end = monotonic()
    rows = {}
    for line in listing.stdout.splitlines():
        p = line.split(maxsplit=9)
        pid, parent, group = map(int, p[:3])
        if pid != server and parent != server:
            continue
        command = p[9].split()
        role = "server" if pid == server else "worker" if "--worker" in command else "other_child"
        rows[pid] = dict(pid=pid, ppid=parent, pgid=group, started=" ".join(p[3:8]),
                         cpu_time=p[8], role=role)
    return dict(start=begin, end=end, rows=rows)

def sample(server, others, request, phase, seq):
    before = observed(server.process.pid)
    baseline = others.seen.copy()
    seconds = others.seconds
    start = monotonic()
    others.step()
    end = monotonic()
    after = observed(server.process.pid)
    children_start = monotonic()
    children = server.analysers()
    children_end = monotonic()
    membership = {}
    for pid in before["rows"].keys() | after["rows"].keys() | set(children):
        key = str(pid)
        old, new = baseline.get(key), others.seen.get(key)
        group = (after["rows"].get(pid) or before["rows"].get(pid) or {}).get("pgid")
        bracketed = (pid in before["rows"] and pid in after["rows"]
                     and before["rows"][pid]["started"] == after["rows"][pid]["started"]
                     and before["rows"][pid]["pgid"] == after["rows"][pid]["pgid"])
        membership[pid] = dict(pgid=group, same_identity_in_both_ps=bracketed,
                               excluded_group=(others.own(group) if group is not None else None),
                               previous_ticks=old, listed_ticks=new,
                               contributed_ticks=(new - (old or 0) if new is not None and new >= (old or 0)
                                                  else None))
    rss = {}
    if seq == 0:
        for pid in [server.process.pid, *children]:
            mem = Memory(pid)
            rss[pid] = dict(rss_mib=mem.resident, anonymous_mib=None if math.isnan(mem.anonymous)
                            else mem.anonymous)
    return dict(request=request, phase=phase, seq=seq, before=before, after=after,
                others_start=start, others_end=end, total_foreign_delta_seconds=others.seconds - seconds,
                analysers_start=children_start, analysers_end=children_end, analysers=children,
                analysers_count=len(children), membership=membership, memory=rss,
                excluded_groups=sorted({others.session, *others.OWN}))

probe = Probe(port)

def call(path, started):
    start = monotonic()
    started.set()
    result = probe.ask(path)
    return dict(start=start, end=monotonic(), status=result.status, body=result.body,
                prepared=result.prepared, version_header=result.version)

pressure = Pressure()
outpath = root / "evidence/b10.jsonl"
with outpath.open("w", buffering=1) as out:
    def emit(**value):
        print(json.dumps(value), file=out)
    emit(event="context", platform=Measurement.described(), proc=Path("/proc").exists(),
         proc_cpu=Path("/proc/self/stat").exists(), proc_pressure=pressure.FILE.exists(),
         ticks_per_second=tick_rate, driver_pid=os.getpid(), driver_pgid=os.getpgrp(),
         driver_session=os.getsid(0), functions=units, monotonic_ns=monotonic(), utc_ns=time.time_ns())
    with Server(root / "install/bin/rusterpret", site, port, root / "probe-cache") as server:
        server_pid = server.process.pid
        emit(event="server", pid=server_pid, pgid=os.getpgid(server_pid), session=os.getsid(server_pid),
             port=port, version=server.version)
        others = Others(os.getsid(0))
        with concurrent.futures.ThreadPoolExecutor(max_workers=1) as pool:
            for number in range(1, 6):
                path = f"/p{number}"
                (site / f"p{number}.rs").write_text(page(number))
                emit(event="sample", **sample(server, others, number, "before", 0))
                started = threading.Event()
                request = pool.submit(call, path, started)
                started.wait()
                count = 0
                while not request.done():
                    emit(event="sample", **sample(server, others, number, "overlap_candidate", count))
                    count += 1
                result = request.result()
                emit(event="answer", request=number, path=path, expected=expected(number), **result)
                for seq in range(3):
                    emit(event="sample", **sample(server, others, number, "after", seq))
                    time.sleep(0.03)
                assert (result["status"], result["prepared"], result["body"]) == (200, "fresh", expected(number))
    post = subprocess.run(["/bin/ps", "-p", str(server_pid), "-o", "pid=,rss="],
                          capture_output=True, text=True)
    missing = Memory(server_pid)
    emit(event="after_close", pid=server_pid, ps_exit=post.returncode, ps_stdout=post.stdout,
         memory_rss_mib=missing.resident, memory_anonymous_unavailable=math.isnan(missing.anonymous),
         pressure=pressure.stalled())
