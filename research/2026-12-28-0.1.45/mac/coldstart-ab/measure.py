from contextlib import closing
import http.client
import json
import os
from pathlib import Path
import re
import selectors
import signal
import socket
import statistics
import subprocess as sp
import time

root = Path.cwd()
out = root / "evidence"
port = int(os.environ["AZ5_PORT_FIRST"])
last_port = int(os.environ["AZ5_PORT_LAST"])
channel = "nightly-2026-11-14"
shared = Path(sp.check_output(["rustc", "+" + channel, "--print", "sysroot"], text=True).strip())
private = root / "private-rustup" / "toolchains" / (channel + "-aarch64-apple-darwin")
address = f"http://127.0.0.1:{port}/"
heavy_prefixes = ("qemu-system", "python3.13", "aide", "rustc", "cargo", "chrome-headless")

def command(*args):
    return sp.check_output(args, text=True).strip()

def redact(text):
    return text.replace(str(root), "<PRUEFORDNER>").replace(str(shared), "<SHARED_TOOLCHAIN>").replace(str(Path.home()), "<SYSTEM_HOME>")

def get_ports():
    busy = []
    for number in range(port, last_port + 1):
        with socket.socket() as test:
            test.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            try:
                test.bind(("127.0.0.1", number))
            except OSError:
                busy.append(number)
    return busy

def processes():
    rows = []
    for line in command("ps", "-A", "-r", "-o", "pid=,%cpu=,ucomm=").splitlines():
        fields = line.split(maxsplit=2)
        if len(fields) == 3:
            pid, cpu, name = fields
            rows.append((int(pid), float(cpu), name))
    return rows

def snapshot():
    disks = command("iostat", "-d", "-w", "1", "-c", "2")
    vm = command("vm_stat")
    size = int(re.search(r"page size of (\d+)", vm)[1])
    pages = int(re.search(r"^Pages free:\s*(\d+)", vm, re.M)[1])
    top = command("top", "-l", "2", "-s", "1", "-n", "0").splitlines()
    idle = float([re.search(r"([\d.]+)% idle", line)[1] for line in top if line.startswith("CPU usage:")][-1])
    return dict(loadavg=os.getloadavg(), idle_pct=idle, free_bytes=size * pages,
                disk0_last=disks.splitlines()[-1].split(),
                power=command("pmset", "-g", "batt").splitlines()[0])

def once(series, v, pair, ordinal, sysroot, home, env):
    label = f"{series}-{ordinal:02d}-{v}"
    cache = root / "caches" / label
    cache.mkdir(parents=True)
    assert not list(cache.iterdir())
    before = snapshot()
    prior = processes()
    binary = root / ("install" + ("" if series == "haupt" else "-private") + str(v)) / "bin/rusterpret"
    start = time.monotonic_ns()
    lines = []
    with (out / (label + ".stderr")).open("wb") as error_log:
        proc = sp.Popen([str(binary), "serve", str(out / "page.rs"), "--port", str(port)],
                        env=dict(env, RUSTERPRET_CACHE=str(cache)), cwd=home, stdout=sp.PIPE,
                        stderr=error_log, stdin=sp.DEVNULL, start_new_session=True)
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(proc.stdout, selectors.EVENT_READ)
                pending = b""
                while True:
                    remaining = 120 - (time.monotonic_ns() - start) / 1e9
                    if remaining <= 0 or not selector.select(remaining):
                        raise TimeoutError("Adressausgabe")
                    chunk = os.read(proc.stdout.fileno(), 8192)
                    moment = time.monotonic_ns()
                    if not chunk:
                        raise RuntimeError("Server vor Adressausgabe beendet")
                    pending += chunk
                    complete = pending.split(b"\n")
                    pending = complete.pop()
                    lines.extend(complete)
                    if address.encode() in (line.strip() for line in complete):
                        address_ns = moment - start
                        break
            with closing(http.client.HTTPConnection("127.0.0.1", port, timeout=120)) as conn:
                # The request is sent only after the address line has been observed.
                conn.request("GET", "/")
                response = conn.getresponse()
                body = response.read()
                response_ns = time.monotonic_ns() - start
                assert (response.status, body) == (200, b"42"), (response.status, body)
        finally:
            os.killpg(proc.pid, signal.SIGTERM)
            try:
                proc.wait(timeout=5)
            except sp.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
                proc.wait()
            # Unread data on the stdout pipe is only diagnostic.
            os.set_blocking(proc.stdout.fileno(), False)
            tail = proc.stdout.read() or b""
            proc.stdout.close()
            (out / (label + ".stdout")).write_text(redact((b"\n".join(lines) + b"\n" + locals().get("pending", b"") + tail).decode(errors="replace")))
    error_path = out / (label + ".stderr")
    error_path.write_text(redact(error_path.read_text(errors="replace")))
    following = {pid: (cpu, name) for pid, cpu, name in processes() if pid != proc.pid}
    # Repeated CPU activity among the leading processes, with process identity
    # matched across both snapshots. No CPU percentage cutoff is applied.
    observed = [dict(name=name, cpu_before=cpu, cpu_after=following[pid][0])
                for pid, cpu, name in prior[:12] if pid in following
                and following[pid][1] == name and following[pid][0] > 0
                and name.startswith(heavy_prefixes)]
    row = dict(series=series, ordinal=ordinal, pair=pair, version=f"0.1.{v}",
               toolchain=channel, sysroot=redact(str(sysroot)), home=redact(str(home)),
               cache_initially_empty=True, **before, address_seconds=address_ns / 1e9,
               http_seconds=response_ns / 1e9, status=response.status, body=body.decode(),
               external_load=bool(observed), activity=observed,
               cpu_top_before=[(name, cpu) for _, cpu, name in prior[:8]],
               server_exit=proc.returncode)
    with (out / "runs.jsonl").open("a") as sink:
        sink.write(json.dumps(row) + "\n")
    print(label, f'{row["address_seconds"]:.3f}', f'{row["http_seconds"]:.3f}',
          "Fremdlast" if observed else "keine erkennbare Fremdlast", flush=True)
    assert port not in get_ports(), "Messport nicht frei"
    return row

def evaluate(rows):
    results = {}
    for key in ("address_seconds", "http_seconds"):
        a, b = ([row[key] for row in rows if row["pair"] and row["version"] == f"0.1.{v}"]
                for v in (44, 45))
        med_a, med_b = statistics.median(a), statistics.median(b)
        overlap = max(min(a), min(b)) <= min(max(a), max(b))
        foreign = any(row["external_load"] for row in rows if row["pair"])
        ratio = med_b / med_a
        if foreign:
            verdict = "nicht entschieden"
        elif ratio <= 1.05:
            verdict = "kein Rückgang"
        elif not overlap:
            verdict = "Rückgang"
        else:
            verdict = "nicht entschieden"
        results[key] = dict(pairs=len(a), median44=med_a, median45=med_b, percent=100 * (ratio - 1),
                            range44=[min(a), max(a)], range45=[min(b), max(b)], overlap=overlap,
                            external_load=foreign, verdict=verdict)
    return results

assert not (out / "runs.jsonl").exists()
busy_before = get_ports()
assert port not in busy_before
selected = os.environ.get("AB_SERIES", "beide")
progress = {}
for series, sysroot in (("haupt", shared), ("privat", private)):
    if selected not in ("beide", series):
        continue
    home = root / ("home-" + series)
    home.mkdir()
    rustup = shared.parent.parent if series == "haupt" else private.parent.parent
    env = dict(HOME=str(home), CARGO_HOME=str(home / ".cargo"), RUSTUP_HOME=str(rustup),
               RUSTUP_TOOLCHAIN=channel, PATH=str(sysroot / "bin") + ":/usr/bin:/bin:/usr/sbin:/sbin",
               TMPDIR=str(home / "tmp"), LANG="C", LC_ALL="C", CARGO_NET_OFFLINE="true")
    (home / "tmp").mkdir()
    assert sp.check_output(["rustc", "--print", "sysroot"], env=env, text=True).strip() == str(sysroot)
    rows = []
    for pair in range(11):
        for v in ((44, 45) if pair == 0 or pair % 2 else (45, 44)):
            rows.append(once(series, v, pair, len(rows) + 1, sysroot, home, env))
        if pair in (5, 10):
            results = evaluate(rows)
            progress[f"{series}-{pair}"] = results
            (out / "summary.json").write_text(json.dumps(progress, indent=2) + "\n")
            if all(item["verdict"] != "nicht entschieden" for item in results.values()):
                break
busy_after = get_ports()
(out / "ports.json").write_text(json.dumps(dict(range=[port, last_port], measured=port,
                                          busy_before=busy_before, busy_after=busy_after)) + "\n")
assert port not in busy_after
