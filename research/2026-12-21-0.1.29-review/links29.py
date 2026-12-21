import os
import re
import subprocess
import sys
import time
import urllib.request
import urllib.error
from pathlib import Path


class Links:
    INNER = "<toolchain>/lib/rustlib/src/rust/library/core/src/lib.rs"

    def __init__(self, work, binary, port):
        self.work, self.binary, self.port = Path(work), binary, port
        self.site = self.work / "site"

    def outside(self, name, state):
        target = self.work / f"out-{name}"
        if state == "missing":
            return target
        if state == "file":
            target.write_text("a file\n")
            return target
        target.mkdir()
        if state == "full":
            deep = target / self.INNER
            deep.parent.mkdir(parents=True)
            deep.write_text("fake\n")
        return target

    def lay(self):
        self.site.mkdir(parents=True)
        cases = []
        for state in ("missing", "file", "empty", "full"):
            target = self.outside(state, state)
            (self.site / f"d_{state}").symlink_to(target)
            (self.site / f"c2_{state}").symlink_to(target)
            (self.site / f"c_{state}").symlink_to(f"c2_{state}")
            cases += [(f"d_{state}", f"d_{state}/{self.INNER}"), (f"c_{state}", f"c_{state}/{self.INNER}"), (f"u_{state}", f"d_{state}/../{self.INNER}")]
        (self.site / "own" / self.INNER).parent.mkdir(parents=True)
        (self.site / "own" / self.INNER).write_text("own text\n")
        (self.site / "empty").mkdir()
        (self.site / "i_own").symlink_to("own")
        (self.site / "i_empty").symlink_to("empty")
        cases += [("i_own", f"i_own/{self.INNER}"), ("i_empty", f"i_empty/{self.INNER}"), ("plain", self.INNER)]
        for name, path in cases:
            (self.site / f"p_{name}.rs").write_text(f'pub fn run(x: i32) -> usize {{\n    include_str!("{path}").len() + x as usize\n}}\n')
            (self.site / f"m_{name}.rs").write_text(f'#[path = "{path}"]\nmod inner;\n\npub fn run(x: i32) -> i32 {{\n    x\n}}\n')
        return [name for name, _ in cases]

    def get(self, page):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/{page}?x=0", timeout=60) as reply:
                return reply.status, reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode()

    def run(self):
        names = self.lay()
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        environment.update(RUSTERPRET_CACHE=os.environ["PROBE_CACHE"], RUSTERPRET_TOKEN="t")
        log = self.work / "server.txt"
        with open(log, "w") as output:
            server = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.port), "--api"], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=environment, start_new_session=True)
        answers = {}
        try:
            while "\nhttp://" not in log.read_text() and "\napi http://" not in log.read_text():
                time.sleep(0.05)
            for name in names:
                for kind in ("p", "m"):
                    answers[f"{kind}_{name}"] = self.get(f"{kind}_{name}")
        finally:
            import signal
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(30)
        lines = log.read_text().splitlines()
        for kind in ("p", "m"):
            for group in ("d", "c", "u"):
                masked = {}
                for state in ("missing", "file", "empty", "full"):
                    page = f"{kind}_{group}_{state}"
                    status, body = answers[page]
                    text = body.replace(page, "PAGE").replace(f"{group}_{state}", "LINK").replace(f"c2_{state}", "LINK2")
                    logged = [re.sub(r" in \d+ ms|Steps=\d+", "", l).replace(page, "PAGE") for l in lines if page in l]
                    masked[state] = (status, text, tuple(logged))
                same = len(set(masked.values())) == 1
                print(f"{kind} {group}: {'the same in all four states' if same else 'DIFFERENT'}; {[(s, v[0], v[1][:90]) for s, v in masked.items()][:4] if not same else (masked['full'][0], masked['full'][1][:140])}")
        for name in ("i_own", "i_empty", "plain"):
            for kind in ("p", "m"):
                status, body = answers[f"{kind}_{name}"]
                print(f"{kind} {name}: {status} {body[:140]!r}")


Links(sys.argv[1], sys.argv[2], int(sys.argv[3])).run()
