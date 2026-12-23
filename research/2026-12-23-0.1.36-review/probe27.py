import http.client
import json
import os
import random
import re
import signal
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path


class Gate:
    def __init__(self, port, policy):
        self.policy = policy
        self.listener = socket.create_server(("127.0.0.1", port))
        self.address = f"127.0.0.1:{port}"
        self.held = []
        self.seen = []
        self.lock = threading.Lock()
        self.arrived = threading.Condition(self.lock)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                connection, _ = self.listener.accept()
            except OSError:
                return
            threading.Thread(target=self.handle, args=(connection,), daemon=True).start()

    def handle(self, connection):
        line = b""
        while not line.endswith(b"\n"):
            part = connection.recv(1)
            if not part:
                break
            line += part
        text = line.decode().strip()
        word = self.policy(text)
        with self.lock:
            self.seen.append(text)
            if word is None:
                self.held.append((text, connection))
                self.arrived.notify_all()
                return
        if isinstance(word, tuple):
            time.sleep(word[0])
            word = word[1]
        try:
            connection.sendall(f"{word}\n".encode())
        except OSError:
            pass
        connection.close()

    def wait_held(self, wanted, patience=120):
        deadline = time.time() + patience
        with self.lock:
            while True:
                for position, (text, connection) in enumerate(self.held):
                    if text == wanted:
                        return self.held.pop(position)
                left = deadline - time.time()
                if left <= 0:
                    raise TimeoutError(f"nothing held for {wanted}; seen {self.seen}")
                self.arrived.wait(left)

    def holder(self, connection):
        port = connection.getsockname()[1]
        peer = connection.getpeername()[1]
        listing = subprocess.run(["ss", "-tnpH", f"sport = :{peer}"], capture_output=True, text=True).stdout
        listing += subprocess.run(["ss", "-tnpH", f"dport = :{port}"], capture_output=True, text=True).stdout
        for line in listing.splitlines():
            if f":{peer} " in line and "pid=" in line:
                return int(re.search(r"pid=(\d+)", line).group(1))
        raise RuntimeError(f"no process holds port {peer}: {listing}")

    def close(self):
        try:
            self.listener.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        self.listener.close()


class Server:
    def __init__(self, work, binary, port, files, options=(), environment=None):
        self.work, self.port = Path(work), port
        self.site = self.work / "site"
        self.site.mkdir(parents=True, exist_ok=True)
        for name, text in files.items():
            self.put(name, text)
        self.log = self.work / "server.txt"
        clean = {k: v for k, v in os.environ.items() if not k.startswith(("RUSTERPRET_", "CARGO_", "RUSTC", "RUSTFLAGS"))}
        clean.update(RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="probe-token")
        clean.update(environment or {})
        with open(self.log, "w") as output:
            self.process = subprocess.Popen([binary, "serve", ".", "--port", str(port), *options], cwd=self.site, stdout=output, stderr=subprocess.STDOUT, env=clean, start_new_session=True)
        deadline = time.time() + 300
        while "\nhttp://" not in self.text() and "\napi http://" not in self.text():
            if self.process.poll() is not None or time.time() > deadline:
                raise RuntimeError(self.text())
            time.sleep(0.05)

    def put(self, name, text):
        path = self.site / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def text(self):
        return self.log.read_text(errors="replace")

    def get(self, target, timeout=600):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=timeout)
        begun = time.time()
        connection.request("GET", target)
        reply = connection.getresponse()
        body = reply.read().decode(errors="replace")
        headers = {k: v for k, v in reply.getheaders() if k.lower().startswith("x-rusterpret") and k.lower() not in ("x-rusterpret-time",)}
        connection.close()
        return {"status": reply.status, "headers": headers, "body": body, "seconds": round(time.time() - begun, 3)}

    def api(self, operation, given):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=600)
        connection.request("POST", f"/.rusterpret/api/{operation}", body=json.dumps(given), headers={"Authorization": "Bearer probe-token", "Content-Type": "application/json"})
        reply = connection.getresponse()
        body = reply.read().decode(errors="replace")
        connection.close()
        try:
            return reply.status, json.loads(body)
        except ValueError:
            return reply.status, body

    def workers(self):
        children = []
        pending = [self.process.pid]
        while pending:
            pid = pending.pop()
            try:
                for task in os.listdir(f"/proc/{pid}/task"):
                    found = Path(f"/proc/{pid}/task/{task}/children").read_text().split()
                    children.extend(int(item) for item in found)
                    pending.extend(int(item) for item in found)
            except FileNotFoundError:
                pass
        return children

    def stop(self):
        everyone = [self.process.pid, *self.workers()]
        try:
            os.killpg(self.process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            self.process.wait(20)
        except subprocess.TimeoutExpired:
            os.killpg(self.process.pid, signal.SIGKILL)
            self.process.wait()
        for pid in everyone:
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass


class Pages:
    PLAIN = "pub fn run(x: i32) -> i32 {\n    x * 2\n}\n"
    WARNED = "pub fn run(x: i32) -> i32 {\n    let unused = 4;\n    x * 2\n}\n"
    CODED = "unsafe fn inner() -> i32 {\n    1\n}\n\npub unsafe fn outer() -> i32 {\n    inner()\n}\n\npub fn run(x: i32) -> i32 {\n    let value = unsafe { outer() };\n    value + x\n}\n"
    EXPECTED = "#[expect(unused_variables)]\nfn quiet() -> i32 {\n    let a = 1;\n    a\n}\n\npub fn run(x: i32) -> i32 {\n    quiet() + x\n}\n"
    DENIED = "#![deny(unused_variables)]\npub fn run(x: i32) -> i32 {\n    let unused = 4;\n    x * 2\n}\n"
    ENVIRONMENT = "pub fn run(x: i32) -> i32 {\n    option_env!(\"HOME\").map_or(0, |home| home.len() as i32) * 0 + x\n}\n"
    WAITING = "mod later;\n\npub fn run(x: i32) -> i32 {\n    later::value() + x\n}\n"
    LATER = "pub fn value() -> i32 {\n    let spare = 0;\n    40\n}\n"
    PANICS = "pub fn run(x: i32) -> i32 {\n    let values = [1, 2, 3];\n    values[x as usize]\n}\n"
    WRONG = "pub fn run(x: i32) -> i32 {\n    let text: &str = x;\n    x\n}\n"
    SHARED_USER = "mod shared;\n\npub fn run(x: i32) -> i32 {\n    shared::step(x)\n}\n"
    SHARED = "pub fn step(x: i32) -> i32 {\n    let spare = 1;\n    x + 100\n}\n"
    MIXED = "#![allow(unused)]\n#[warn(unused_variables)]\nfn one() { let a = 1; }\n#[deny(dead_code)]\nmod inner { pub fn used() -> i32 { 5 } }\npub fn run(x: i32) -> i32 {\n    #[allow(unused_variables)] let b = 2;\n    inner::used() + x\n}\n"

    @staticmethod
    def many(count):
        lines = "".join(f"    let unused_{index} = {index};\n" for index in range(count))
        return f"pub fn run(x: i32) -> i32 {{\n{lines}    x\n}}\n"

    @classmethod
    def all(cls):
        return {
            "plain.rs": cls.PLAIN, "warned.rs": cls.WARNED, "coded.rs": cls.CODED, "expected.rs": cls.EXPECTED,
            "denied.rs": cls.DENIED, "environment.rs": cls.ENVIRONMENT, "waiting.rs": cls.WAITING,
            "panics.rs": cls.PANICS, "wrong.rs": cls.WRONG, "user.rs": cls.SHARED_USER, "other.rs": cls.SHARED_USER,
            "shared.rs": cls.SHARED, "many.rs": cls.many(3000), "mixed.rs": cls.MIXED,
        }


class Compare:
    THREAD = re.compile(r"thread '([^']*)' \(\d+\)")
    TIMES = re.compile(r"( in [0-9.]+ ?m?s| [0-9.]+ ms|X-Rusterpret-Time=\S+|X-Rusterpret-Steps=\d+)")
    PIDS = re.compile(r"(pid|process) \d+")

    def __init__(self, work, port, binaries, api):
        self.work, self.port, self.binaries, self.api = Path(work), port, binaries, api

    def clean(self, value):
        if isinstance(value, dict):
            return {k: self.clean(v) for k, v in value.items() if k.lower() not in ("seconds", "x-rusterpret-time", "elapsed", "took", "spent", "ms", "x-rusterpret-steps", "steps", "duration", "micros", "millis")}
        if isinstance(value, list):
            return [self.clean(item) for item in value]
        if isinstance(value, str):
            return self.THREAD.sub(r"thread '\1' (N)", value)
        return value

    def log(self, text):
        out = []
        for line in text.splitlines():
            if line.startswith(("http://", "api http://")) or "serving" in line:
                continue
            out.append(self.PIDS.sub(r"\1 N", self.TIMES.sub("", self.THREAD.sub(r"thread '\1' (N)", line))))
        return out

    def steps(self, server):
        found = []
        order = ["plain", "plain", "warned", "warned", "coded", "expected", "denied", "environment", "waiting", "panics", "wrong", "user", "other", "many", "mixed", "plain"]
        for page in order:
            found.append((f"GET /{page}", server.get(f"/{page}?x=3")))
            if self.api:
                found.append((f"api run {page}", server.api("run", {"page": f"/{page}", "arguments": {"x": 3}})))
                found.append((f"api describe {page}", server.api("describe", {"page": f"/{page}"})))
        server.put("later.rs", Pages.LATER)
        found.append(("GET /waiting after later.rs appears", server.get("/waiting?x=3")))
        server.put("shared.rs", Pages.SHARED.replace("x + 100", "x + 200"))
        found.append(("GET /user after shared.rs", server.get("/user?x=3")))
        found.append(("GET /other after shared.rs", server.get("/other?x=3")))
        server.put("denied.rs", Pages.DENIED.replace("let unused", "let _unused"))
        found.append(("GET /denied corrected", server.get("/denied?x=3")))
        server.put("warned.rs", Pages.WARNED.replace("x * 2", "x * 7"))
        found.append(("GET /warned changed", server.get("/warned?x=3")))
        found.append(("GET /warned again", server.get("/warned?x=3")))
        server.put("wrong.rs", Pages.WRONG.replace("let text", "let other"))
        found.append(("GET /wrong after save", server.get("/wrong?x=3")))
        if self.api:
            found.append(("api describe user", server.api("describe", {"page": "/user"})))
            found.append(("api describe waiting", server.api("describe", {"page": "/waiting"})))
        return found

    def run(self):
        results = {}
        for tag, binary in self.binaries:
            server = Server(self.work / f"{tag}-{'api' if self.api else 'plain'}", binary, self.port, Pages.all(), ["--api"] if self.api else [])
            try:
                results[tag] = (self.steps(server), server.text())
            finally:
                server.stop()
        (first_tag, (first, first_log)), (second_tag, (second, second_log)) = results.items()
        differing = 0
        for (name, left), (_, right) in zip(first, second):
            same = self.clean(left) == self.clean(right)
            differing += not same
            summary = json.dumps(self.clean(left))[:160]
            print(f"{name}: {'same' if same else 'DIFFERENT'}; {summary}")
            if not same:
                print(f"   {first_tag}: {json.dumps(self.clean(left))[:1500]}")
                print(f"   {second_tag}: {json.dumps(self.clean(right))[:1500]}")
        a, b = self.log(first_log), self.log(second_log)
        print(f"server output lines {len(a)} / {len(b)}, the same apart from times, steps and thread numbers: {a == b}")
        if a != b:
            import difflib
            print("\n".join(list(difflib.unified_diff(a, b, first_tag, second_tag, lineterm=""))[:200]))
        print(f"differing answers: {differing} of {len(first)}")
        return differing == 0 and a == b


class Crash:
    def __init__(self, work, port, gate_port, binary, api, how):
        self.work, self.port, self.gate_port, self.binary, self.api, self.how = Path(work), port, gate_port, binary, api, how

    def run(self):
        target = "answered a.rs" if not self.api else "answered a.rs"
        first = {"held": False}

        def policy(text):
            if text == target and not first["held"]:
                first["held"] = True
                return None
            return "go"

        gate = Gate(self.gate_port, policy)
        files = {"a.rs": Pages.PLAIN, "b.rs": Pages.PLAIN.replace("x * 2", "x * 3"), "wrong.rs": Pages.WRONG, "warned.rs": Pages.WARNED}
        options = ["--api"] if self.api else []
        server = Server(self.work / f"crash-{self.how}-{'api' if self.api else 'plain'}", self.binary, self.port, files, options, {"RUSTERPRET_GATE": gate.address, "RUSTERPRET_GATE_ANSWERS": "1"})
        verdicts = []
        try:
            box = {}
            thread = threading.Thread(target=lambda: box.update(reply=server.get("/a?x=3")))
            thread.start()
            text, connection = gate.wait_held(target)
            thread.join(120)
            verdicts.append(("first answer while the teardown is held", box.get("reply", {}).get("status"), box.get("reply", {}).get("body"), (200, "6")))
            pid = gate.holder(connection)
            if self.how in ("abort", "panic"):
                connection.sendall(f"{self.how}\n".encode())
                connection.close()
            elif self.how == "SIGSEGV2":
                os.kill(pid, signal.SIGSEGV)
                time.sleep(0.2)
                os.kill(pid, signal.SIGSEGV)
                connection.close()
            else:
                os.kill(pid, getattr(signal, self.how))
                connection.close()
            deadline = time.time() + 30
            while Path(f"/proc/{pid}").exists() and time.time() < deadline:
                status = Path(f"/proc/{pid}/stat").read_text().split()[2] if Path(f"/proc/{pid}/stat").exists() else "X"
                if status == "Z":
                    break
                time.sleep(0.05)
            reply = server.get("/wrong?x=3")
            verdicts.append(("wrong.rs right after the crash: its own diagnostic", reply["status"], reply["body"][:120], (500, "rusterpret: wrong.rs does not compile.")))
            reply = server.get("/b?x=3")
            verdicts.append(("b.rs", reply["status"], reply["body"], (200, "9")))
            server.put("a.rs", Pages.PLAIN.replace("x * 2", "x * 5"))
            reply = server.get("/a?x=3")
            verdicts.append(("a.rs after a save", reply["status"], reply["body"], (200, "15")))
            reply = server.get("/warned?x=3")
            verdicts.append(("warned.rs", reply["status"], reply["body"], (200, "6")))
            log = server.text()
        finally:
            server.stop()
            gate.close()
        good = True
        for name, status, body, (want_status, want_body) in verdicts:
            ok = status == want_status and (body or "").startswith(want_body)
            good &= ok
            print(f"  {self.how} {'api' if self.api else 'plain'}: {name}: {status} {str(body)[:100]!r} {'ok' if ok else 'WRONG, expected ' + str((want_status, want_body))}")
        notes = [line for line in log.splitlines() if line.startswith("rusterpret: the analysis process") or "panicked" in line or "while analysing" in line]
        print(f"  log: {notes}")
        ended = any("ended after its last answer" in line for line in notes)
        wrong_text = any("while analysing" in line or "crashed while" in line for line in notes)
        print(f"  {self.how}: replaced with the message: {ended}; crash text in an answer or log: {wrong_text}")
        return good and ended and not wrong_text


class Hang:
    def __init__(self, work, port, gate_port, binary, limit, api):
        self.work, self.port, self.gate_port, self.binary, self.limit, self.api = Path(work), port, gate_port, binary, limit, api

    def run(self):
        first = {"held": False}

        def policy(text):
            if text == "answered a.rs" and not first["held"]:
                first["held"] = True
                return None
            return "go"

        gate = Gate(self.gate_port, policy)
        files = {"a.rs": Pages.PLAIN, "b.rs": Pages.PLAIN.replace("x * 2", "x * 3"), "c.rs": Pages.PLAIN.replace("x * 2", "x * 4")}
        options = ["--analysis-limit", str(self.limit)] + (["--api"] if self.api else [])
        server = Server(self.work / f"hang-{self.limit}-{'api' if self.api else 'plain'}", self.binary, self.port, files, options, {"RUSTERPRET_GATE": gate.address, "RUSTERPRET_GATE_ANSWERS": "1"})
        try:
            box = {}
            thread = threading.Thread(target=lambda: box.update(reply=server.get("/a?x=3")))
            thread.start()
            text, connection = gate.wait_held("answered a.rs")
            thread.join(120)
            print(f"  hang {self.limit}s: a.rs answered while its teardown hangs: {box['reply']['status']} {box['reply']['body']!r} in {box['reply']['seconds']} s; workers {server.workers()}")
            replies = []
            begun = time.time()
            for page in ["b", "a", "c"]:
                reply = server.get(f"/{page}?x=3")
                replies.append(reply)
                print(f"  hang {self.limit}s: /{page} at +{round(time.time() - begun, 2)} s -> {reply['status']} in {reply['seconds']} s: {reply['body'][:300]!r} {reply['headers']}")
            connection.close()
            log = server.text()
            notes = [line for line in log.splitlines() if line.startswith("rusterpret:") or line.startswith("GET")]
            print("  log:", *notes[-10:], sep="\n    ")
            return replies
        finally:
            server.stop()
            gate.close()


class Storm:
    def __init__(self, work, port, gate_port, binary, api, word, rounds, threads, pause):
        self.work, self.port, self.gate_port, self.binary = Path(work), port, gate_port, binary
        self.api, self.word, self.rounds, self.threads, self.pause = api, word, rounds, threads, pause

    def run(self):
        random.seed(27)

        def policy(text):
            if text.startswith("answered"):
                return (random.uniform(0, self.pause), self.word) if self.pause else self.word
            return "go"

        gate = Gate(self.gate_port, policy)
        factors = {f"p{index}.rs": index + 2 for index in range(6)}
        files = {name: Pages.PLAIN.replace("x * 2", f"x * {factor}") for name, factor in factors.items()}
        files["bad.rs"] = Pages.WRONG
        options = ["--api"] if self.api else []
        server = Server(self.work / f"storm-{self.word}-{'api' if self.api else 'plain'}", self.binary, self.port, files, options, {"RUSTERPRET_GATE": gate.address, "RUSTERPRET_GATE_ANSWERS": "1"})
        wrong = []
        counts = {"requests": 0}
        lock = threading.Lock()
        try:
            for phase in range(3):
                def worker(seed):
                    chooser = random.Random(seed * 100 + phase)
                    for _ in range(self.rounds):
                        name = chooser.choice(list(files))
                        x = chooser.randint(-50, 50)
                        reply = server.get(f"/{name[:-3]}?x={x}")
                        with lock:
                            counts["requests"] += 1
                        if name == "bad.rs":
                            ok = reply["status"] == 500 and reply["body"].startswith("rusterpret: bad.rs does not compile.")
                        else:
                            ok = reply["status"] == 200 and reply["body"] == str(x * factors[name])
                        if not ok:
                            with lock:
                                wrong.append((phase, name, x, factors.get(name), reply["status"], reply["body"][:200]))
                threads = [threading.Thread(target=worker, args=(seed,)) for seed in range(self.threads)]
                for thread in threads:
                    thread.start()
                for thread in threads:
                    thread.join()
                for name in factors:
                    factors[name] += 10
                    server.put(name, Pages.PLAIN.replace("x * 2", f"x * {factors[name]}"))
            log = server.text()
            alive = server.workers()
        finally:
            server.stop()
            gate.close()
        ended = log.count("ended after its last answer")
        crashed = log.count("while analysing") + log.count("crashed while")
        unserved = log.count("no analysis process became free")
        print(f"  storm word={self.word} api={self.api} pause={self.pause}: {counts['requests']} requests, wrong {len(wrong)}, replaced after the answer {ended}, crash texts {crashed}, unserved {unserved}, workers at the end {len(alive)}")
        for item in wrong[:10]:
            print("   WRONG", item)
        return not wrong and crashed == 0 and unserved == 0


if __name__ == "__main__":
    kind, work = sys.argv[1], sys.argv[2]
    if kind == "compare":
        port, api, old, new = int(sys.argv[3]), sys.argv[4] == "api", sys.argv[5], sys.argv[6]
        sys.exit(0 if Compare(work, port, [("0.1.26", old), ("0.1.27", new)], api).run() else 1)
    if kind == "crash":
        port, gate, binary, api = int(sys.argv[3]), int(sys.argv[4]), sys.argv[5], sys.argv[6] == "api"
        results = [Crash(work, port, gate + index, binary, api, how).run() for index, how in enumerate(sys.argv[7:])]
        print("crash all good:", all(results))
        sys.exit(0 if all(results) else 1)
    if kind == "hang":
        port, gate, binary, limit, api = int(sys.argv[3]), int(sys.argv[4]), sys.argv[5], int(sys.argv[6]), sys.argv[7] == "api"
        Hang(work, port, gate, binary, limit, api).run()
    if kind == "storm":
        port, gate, binary, api, word, rounds, threads, pause = int(sys.argv[3]), int(sys.argv[4]), sys.argv[5], sys.argv[6] == "api", sys.argv[7], int(sys.argv[8]), int(sys.argv[9]), float(sys.argv[10])
        sys.exit(0 if Storm(work, port, gate, binary, api, word, rounds, threads, pause).run() else 1)
