import os, re, signal, subprocess, sys, time, urllib.request
from pathlib import Path


class Trace:
    def __init__(self, root, work, port, binary):
        self.root, self.work, self.port, self.binary = Path(root), Path(work).resolve(), port, binary

    def lay(self):
        site = self.work / "up/site"
        texts = {"Cargo.toml": '[package]\nname = "tr"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nb = { path = "b" }\n',
                 "index.rs": 'pub fn run() -> String {\n    format!("{} {}", option_env!("A").unwrap_or("-"), option_env!("H").unwrap_or("-"))\n}\n',
                 "rust-toolchain.toml": (self.root / "rust-toolchain.toml").read_text(),
                 "b/Cargo.toml": '[package]\nname = "b"\nversion = "0.1.0"\nedition = "2024"\n', "b/src/lib.rs": "pub fn f() {}\n",
                 ".cargo/config.toml": '[env]\nA = "project"\n', "b/.cargo/config.toml": '[env]\nA = "member"\n'}
        for name, text in texts.items():
            (site / name).parent.mkdir(parents=True, exist_ok=True)
            (site / name).write_text(text)
        (self.work / "up/.cargo").mkdir(parents=True)
        (self.work / "up/.cargo/config.toml").write_text('[env]\nU = "above"\n')
        (self.work / "home").mkdir()
        (self.work / "home/config.toml").write_text('[env]\nH = "home"\n')
        return site

    def run(self):
        site = self.lay()
        env = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        env.update(CARGO_HOME=str(self.work / "home"), RUSTERPRET_CACHE=str(self.work / "cache"))
        log, trace = self.work / "server.txt", self.work / "trace.txt"
        with open(log, "w") as out:
            server = subprocess.Popen(["strace", "-f", "-qq", "-s", "400", "-o", str(trace), "-e", "trace=execve,openat,statx,newfstatat,chdir", self.binary, "serve", ".", "--port", str(self.port)], cwd=site, stdout=out, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        try:
            while "\nhttp://" not in log.read_text():
                time.sleep(0.1)
            with urllib.request.urlopen(f"http://127.0.0.1:{self.port}/", timeout=300) as reply:
                print("answer:", reply.read().decode())
        finally:
            os.killpg(server.pid, signal.SIGTERM)
            server.wait(60)
        cargo, kinds, touched = {}, {}, {}
        for line in trace.read_text().splitlines():
            pid = line.split()[0]
            if "execve(" in line and "/bin/cargo" in line and "= 0" in line[-6:] or ("execve(" in line and re.search(r'execve\("[^"]*/cargo"', line)):
                arguments = re.findall(r'"([^"]*)"', line.split("[", 1)[1].split("]", 1)[0]) if "[" in line else []
                kinds[pid] = "alive (--show-origin)" if "--show-origin" in arguments else ("snapshot" if any("snapshot.toml" in a for a in arguments) else "other: " + " ".join(arguments[1:6]))
            for path in re.findall(r'"([^"]*(?:/config\.toml|/config|snapshot\.toml))"', line):
                if "ENOENT" in line:
                    continue
                touched.setdefault(pid, set()).add(path.replace(str(self.work), "W"))
        for pid, kind in kinds.items():
            print(f"cargo {pid} [{kind}]: {sorted(touched.get(pid, []))}")


if __name__ == "__main__":
    Trace(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run()
