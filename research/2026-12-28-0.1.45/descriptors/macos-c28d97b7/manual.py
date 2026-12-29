import concurrent.futures
import http.client
import json
import os
import pathlib
import subprocess
import sys
import threading
import time

root = pathlib.Path(sys.argv[1])
folder = root / "manual"
folder.mkdir()
source = (root / "src/tests/acceptance.rs").read_text()
case = "fn a_page_opens_files_up_to_the_soft_limit_of_the_server_less_what_the_server_holds()"
literal = source.split(case, 1)[1].split('let page = ', 1)[1].split('";\n', 1)[0] + '"'
(folder / "live.rs").write_text(json.loads(literal))
(folder / "main.rs").write_text('mod live;\n\nfn main() {\n    print!("{}", live::run(0));\n}\n')
subprocess.run(["rustc", "--edition", "2024", "-o", "native", "main.rs"], cwd=folder, check=True)
for soft in (64, 256, 1024, 4096):
    before = time.monotonic()
    run = subprocess.run(
        ["/bin/sh", "-c", f'ulimit -S -n {soft} && exec "$0"', str(folder / "native")],
        cwd=folder, capture_output=True, text=True, check=True,
    )
    print(f"Native soft={soft} stdout={run.stdout!r} wall={time.monotonic() - before:.3f}s", flush=True)
    assert run.stdout == f"{soft - 3} Some(24)", run
env = dict(os.environ, RUSTERPRET_CACHE=str(root / "target/tmp/cache"))
before = time.monotonic()
with (root / "manual.server.stderr").open("w") as stderr, (root / "manual.server.stdout").open("w") as stdout:
    server = subprocess.Popen(
        ["/bin/sh", "-c", 'ulimit -S -n 256 && exec "$0" "$@"', env["RUSTERPRET_BINARY"],
         "serve", str(folder / "live.rs"), "--port", "22339"],
        cwd=folder, stdin=subprocess.PIPE, stdout=stdout, stderr=stderr, env=env,
    )
    try:
        until = before + 60
        while not any(line.startswith("http://127.0.0.1:22339") for line in (root / "manual.server.stdout").read_text().splitlines()):
            assert server.poll() is None, server.returncode
            assert time.monotonic() < until, "server startup timeout"
            time.sleep(.025)
        print(f"Server startup {time.monotonic() - before:.3f}s", flush=True)
        started = threading.Event()

        def request(x):
            start = time.monotonic()
            connection = http.client.HTTPConnection("127.0.0.1", 22339, timeout=60)
            try:
                connection.request("GET", f"/?x={x}", headers={"Connection": "close"})
                if x == 1:
                    started.set()
                reply = connection.getresponse()
                body = reply.read().decode()
                return reply.status, body, time.monotonic() - start
            finally:
                connection.close()

        def lsof(kind, args):
            if kind == "plain":
                sample = subprocess.run(
                    ["/bin/bash", "-o", "pipefail", "-c",
                     '/usr/sbin/lsof -p "$1" | /usr/bin/tee "$2" | /usr/bin/wc -l',
                     "lsof-count", args[1], str(root / "manual.plain.out")],
                    capture_output=True, text=True, timeout=15,
                )
                (root / "manual.plain.err").write_text(sample.stderr)
                return sample.returncode, int(sample.stdout), 0
            sample = subprocess.run(["/usr/sbin/lsof", *args], capture_output=True, text=True, timeout=15)
            (root / f"manual.{kind}.out").write_text(sample.stdout)
            (root / f"manual.{kind}.err").write_text(sample.stderr)
            return sample.returncode, len(sample.stdout.splitlines()), sum(line.startswith("f") for line in sample.stdout.splitlines())

        with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
            busy = pool.submit(request, 1)
            assert started.wait(5)
            time.sleep(.5)
            pid = str(server.pid)
            print(f"Request still in progress at start of lsof = {not busy.done()}", flush=True)
            plain = pool.submit(lsof, "plain", ["-p", pid])
            filtered = pool.submit(lsof, "filtered", ["-a", "-p", pid, "-d", "0-65535", "-F", "f"])
            print(f"lsof -p | wc -l = {plain.result()[1]}, lsof exit = {plain.result()[0]}", flush=True)
            print(f"lsof filtered f-lines = {filtered.result()[2]}, lsof exit = {filtered.result()[0]}", flush=True)
            print(f"Request still in progress at end of lsof = {not busy.done()}", flush=True)
            status1, body1, time1 = busy.result()
        status0, body0, time0 = request(0)
        print(f"HTTP x=1 status={status1} body={body1!r} wall={time1:.3f}s")
        print(f"HTTP x=0 status={status0} body={body0!r} wall={time0:.3f}s")
        print(f"manual total server phase {time.monotonic() - before:.3f}s")
        assert (status1, body1) == (200, "5000000")
        assert status0 == 200 and body0.endswith(" Some(24)")
        interpreted = int(body0.split()[0])
        held = filtered.result()[2]
        print(f"Manual fd bound: {interpreted} <= 253 <= {interpreted} + {held} = {interpreted + held}")
        assert interpreted <= 253 <= interpreted + held and filtered.result()[0] == 0
    finally:
        if server.poll() is None:
            server.terminate()
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait(timeout=5)
