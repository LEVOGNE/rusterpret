import json
import os
import statistics
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


class Growth:
    TOKEN = "memory-token"
    SMALL = "pub fn run(x: i32) -> i32 {\n    let base = VALUE;\n    let doubled = base * 2;\n    let shifted = doubled + x;\n    let kept = shifted - x;\n    kept / 2\n}\n"

    def __init__(self, work, port, kind, preparations, block, programs):
        self.work = Path(work).resolve()
        self.port = int(port)
        self.kind = kind
        self.preparations = int(preparations)
        self.block = int(block)
        self.programs = [pair.split("=", 1) for pair in programs]
        self.large = "".join(f"fn step{index}(x: i64) -> i64 {{\n    let grown = x * {index + 3} + {index};\n    grown % 1000003\n}}\n\n" for index in range(46)) + "pub fn run(x: i64) -> i64 {\n    let mut value = x + VALUE;\n" + "".join(f"    value = step{index}(value);\n" for index in range(46)) + "    value\n}\n"

        # Match the requested physical line counts with identical Rust tokens.
        self.SMALL = self.SMALL.replace("kept / 2", "kept /\n        2")
        self.large = self.large.replace("}\n\n", "}\n")
        self.large = self.large.replace(";\n    grown %", "; grown %", 44)
        assert [len(x.splitlines()) for x in (self.SMALL, self.large)] == [8, 190]

    def sample(self, tag, server, stage):
        rows = subprocess.check_output(["/bin/ps","-axo","pid=,ppid=,rss=,command="],text=True).splitlines()
        entries = [r.split(None,3) for r in rows if len(r.split(None,3))==4]
        family = {server.pid}
        for _ in range(10):
            family.update(int(pid) for pid,ppid,_,_ in entries if int(ppid) in family)
        members = [(int(pid),int(ppid),int(rss), "server" if int(pid)==server.pid else cmd.replace(str(Path(os.environ["R"])), "<lauf>")) for pid,ppid,rss,cmd in entries if int(pid) in family]
        procs=subprocess.check_output(["/bin/ps","-axo","pid=,%cpu=,ucomm="],text=True).splitlines()
        external=sorted([(float(a[1]),a[2].rsplit("/",1)[-1]) for row in procs if len(a:=row.split(None,2))==3 and int(a[0]) not in family],reverse=True)[:5]
        with open(os.environ["MEM_SAMPLES"],"a") as out:
            print(json.dumps(dict(program=tag,stage=stage,time=time.time(),processes=members,other_cpu=external,load=os.getloadavg())),file=out)
    def pages(self):
        if self.kind == "one":
            return [("small", self.SMALL)]
        if self.kind == "two":
            return [("small", self.SMALL), ("large", self.large)]
        return [(f"page{index}", self.large if index % 2 else self.SMALL) for index in range(24)]

    def plain_run(self, name, site):
        with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{name}?x=3", timeout=120) as reply:
            reply.read()
            return {"status": reply.status, "headers": {"X-Rusterpret-Prepared": reply.headers.get("X-Rusterpret-Prepared")}}

    def call(self, operation, given):
        request = urllib.request.Request(
            f"http://127.0.0.1:{self.port}/.rusterpret/api/{operation}",
            data=json.dumps(given).encode(),
            headers={"Authorization": f"Bearer {self.TOKEN}", "Content-Type": "application/json"},
        )
        with urllib.request.urlopen(request, timeout=120) as reply:
            return json.loads(reply.read())

    def served(self, tag, program):
        site = self.work / f"site-{tag}-{self.kind}"
        site.mkdir(parents=True, exist_ok=True)
        for name, source in self.pages():
            (site / f"{name}.rs").write_text(source.replace("VALUE", "1"))
        log = self.work / f"server-{tag}-{self.kind}-{time.time_ns()}.txt"
        environment = {name: value for name, value in os.environ.items() if not name.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(CARGO_HOME=os.environ["CARGO_HOME"], CARGO_TARGET_DIR=os.environ["CARGO_TARGET_DIR"], RUSTERPRET_CACHE=str(self.work / f"cache-{tag}"), RUSTERPRET_TOKEN=self.TOKEN)
        extra = os.environ.get("PROBE_ENV", "")
        environment.update(pair.split("=", 1) for pair in extra.split(",") if pair)
        self.site = site
        flags = [] if os.environ.get("PROBE_PLAIN") else ["--api"]
        with open(log, "w") as output:
            server = subprocess.Popen([program, "serve", ".", "--port", str(self.port), *flags], cwd=site, stdout=output, stderr=subprocess.STDOUT, env=environment)
        while "\nhttp://" not in log.read_text() and server.poll() is None:
            time.sleep(0.05)
        return server

    def run(self):
        print("program kind preparations pid server_RSS_MiB median_ms p95_ms max_ms load",flush=True)
        for tag, program in self.programs:
            server = self.served(tag, program)
            try:
                self.sample(tag, server, "ready")
                pages = self.pages()
                plain = bool(os.environ.get("PROBE_PLAIN"))
                for name, _ in pages:
                    if plain:
                        self.plain_run(name, self.site)
                    else:
                        ans=self.call("run", {"page": f"/{name}", "arguments": {"x": 3}})
                        expected=1
                        if _ == self.large:
                            expected+=3
                            for i in range(46): expected=(expected*(i+3)+i)%1000003
                        assert ans["status"]==200 and str(ans["body"]).strip()==str(expected)
                self.sample(tag,server,"warm")
                times = []
                for number in range(1, self.preparations + 1):
                    name, source = pages[number % len(pages)]
                    if plain:
                        (self.site / f"{name}.rs").write_text(source.replace("VALUE", str(number + 1)))
                        began = time.perf_counter()
                        answer = self.plain_run(name, self.site)
                    else:
                        self.call("write", {"file": f"{name}.rs", "content": source.replace("VALUE", str(number + 1))})
                        began = time.perf_counter()
                        answer = self.call("run", {"page": f"/{name}", "arguments": {"x": 3}})
                    times.append((time.perf_counter() - began) * 1000)
                    expected = number+1
                    if number % 2:
                        expected += 3
                        for i in range(46): expected = (expected*(i+3)+i)%1000003
                    assert str(answer["body"]).strip() == str(expected)
                    if answer["status"] != 200 or answer["headers"].get("X-Rusterpret-Prepared") != "fresh":
                        raise SystemExit(f"wrong answer: {answer}")
                    if number % self.block == 0:
                        self.sample(tag,server,number)
                        rss = int(subprocess.check_output(["/bin/ps","-o","rss=","-p",str(server.pid)])) / 1024
                        with open(os.environ["PROBE_RAW"], "a") as out:
                            print(tag, number, *times, file=out)
                        times.sort()
                        print(tag,self.kind,number,server.pid,rss,statistics.median(times),times[int(len(times)*.95)-1],times[-1],os.getloadavg()[0],flush=True)
                        times = []
            finally:
                server.terminate()
                server.wait()


Growth(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6:]).run()
