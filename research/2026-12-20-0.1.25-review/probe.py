import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request


class Server:
    TOKEN = "probe-token"

    def __init__(self, binary, work, port, mode, api):
        self.binary = binary
        self.work = work
        self.port = port
        self.mode = mode
        self.api = api
        self.start = os.path.join(work, "start")
        self.site = os.path.join(self.start, "site")
        self.cache = os.path.join(work, "cache")
        self.log = os.path.join(work, "log")
        self.process = None

    def lay(self):
        shutil.rmtree(self.start, ignore_errors=True)
        os.makedirs(os.path.join(self.site, "blog"))
        os.makedirs(os.path.join(self.start, "outside", "names"))
        os.makedirs(os.path.join(self.start, "other"))
        os.makedirs(self.cache, exist_ok=True)
        self.page("pub fn run() -> u8 {\n    1\n}\n")

    def page(self, source):
        with open(os.path.join(self.site, "index.rs"), "w") as file:
            file.write(source)

    def launch(self):
        cwd, served = {
            "above": (self.start, "site"),
            "dot": (self.site, "."),
            "absolute": (os.path.join(self.start, "other"), self.site),
            "link": (self.start, "sitelink"),
        }[self.mode]
        if self.mode == "link":
            link = os.path.join(self.start, "sitelink")
            if not os.path.islink(link):
                os.symlink("site", link)
        command = [self.binary, "serve", served, "--port", str(self.port)]
        if self.api:
            command.append("--api")
        environment = dict(os.environ)
        environment["RUSTERPRET_TOKEN"] = self.TOKEN
        environment["RUSTERPRET_CACHE"] = self.cache
        self.cwd = cwd
        self.process = subprocess.Popen(
            command,
            cwd=cwd,
            env=environment,
            stdin=subprocess.DEVNULL,
            stdout=open(self.log, "w"),
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        deadline = time.time() + 120
        while time.time() < deadline:
            if self.process.poll() is not None:
                raise RuntimeError("server ended: " + self.told())
            try:
                socket.create_connection(("127.0.0.1", self.port), timeout=1).close()
                return
            except OSError:
                time.sleep(0.2)
        raise RuntimeError("server did not listen")

    def stop(self):
        if self.process is None:
            return
        children = subprocess.run(
            ["ps", "-o", "pid=", "--ppid", str(self.process.pid)],
            capture_output=True,
            text=True,
        ).stdout.split()
        self.process.terminate()
        try:
            self.process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        time.sleep(0.5)
        for child in children:
            try:
                os.kill(int(child), 0)
                os.kill(int(child), 15)
            except OSError:
                pass
        self.process = None

    def told(self):
        with open(self.log, errors="replace") as file:
            return file.read()

    def send(self, path, body, headers, limit=20):
        request = urllib.request.Request(
            "http://127.0.0.1:%d%s" % (self.port, path), data=body, headers=headers
        )
        try:
            with urllib.request.urlopen(request, timeout=limit) as reply:
                return reply.status, reply.read().decode("utf-8", "replace")
        except urllib.error.HTTPError as error:
            return error.code, error.read().decode("utf-8", "replace")
        except Exception as error:
            return 0, "NO ANSWER: %s" % type(error).__name__

    def call(self, operation, arguments):
        return self.send(
            "/.rusterpret/api/" + operation,
            json.dumps(arguments).encode(),
            {
                "Authorization": "Bearer " + self.TOKEN,
                "Content-Type": "application/json",
            },
        )

    def tool(self, name, arguments):
        message = {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments},
        }
        return self.send(
            "/.rusterpret/mcp",
            json.dumps(message).encode(),
            {
                "Authorization": "Bearer " + self.TOKEN,
                "Content-Type": "application/json",
                "Accept": "application/json, text/event-stream",
            },
        )

    def get(self, path):
        return self.send(path, None, {})


class Target:
    SECRET = b"const A: u8 = 1; // outside-secret-4711 \xff rest\n"
    WORD = "outside-secret"
    VALID = b"pub fn x() -> u8 {\n    1\n}\n"
    STATES = [
        "missing",
        "valid",
        "secret",
        "folder",
        "link",
        "pipe",
        "unreadable",
        "binary",
        "empty",
    ]

    def __init__(self, path):
        self.path = path
        self.real = path + ".real"

    def clear(self):
        for path in (self.path, self.real):
            if os.path.islink(path) or os.path.isfile(path):
                os.chmod(path, 0o600) if not os.path.islink(path) else None
                os.remove(path)
            elif os.path.isdir(path):
                os.rmdir(path)
            elif os.path.lexists(path):
                os.remove(path)

    def set(self, state):
        self.clear()
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        if state == "valid":
            self.write(self.path, self.VALID)
        elif state == "secret":
            self.write(self.path, self.SECRET)
        elif state == "folder":
            os.mkdir(self.path)
        elif state == "link":
            self.write(self.real, self.SECRET)
            os.symlink(self.real, self.path)
        elif state == "pipe":
            os.mkfifo(self.path)
        elif state == "unreadable":
            self.write(self.path, self.SECRET)
            os.chmod(self.path, 0)
        elif state == "binary":
            self.write(self.path, bytes(range(256)) + b"outside-secret-4711")
        elif state == "empty":
            self.write(self.path, b"")

    def release(self):
        if os.path.exists(self.path) and not os.path.isdir(self.path):
            try:
                import stat

                if stat.S_ISFIFO(os.stat(self.path).st_mode):
                    handle = os.open(self.path, os.O_RDWR | os.O_NONBLOCK)
                    os.close(handle)
            except OSError:
                pass

    @staticmethod
    def write(path, content):
        with open(path, "wb") as file:
            file.write(content)


class Case:
    RUN = "pub fn run() -> u8 {\n    1\n}\n"
    FORMS = {
        "include-expression": "pub fn run() -> u8 {\n    include!(P);\n    1\n}\n",
        "include-item": "include!(P);\n\n" + RUN,
        "include-type": "pub fn run() -> u8 {\n    let x: include!(P) = 1;\n    x\n}\n",
        "include-pattern": "pub fn run() -> u8 {\n    let include!(P) = 1u8;\n    1\n}\n",
        "include-std-path": "pub fn run() -> u8 {\n    std::include!(P);\n    1\n}\n",
        "include_str": "pub fn run() -> usize {\n    include_str!(P).len()\n}\n",
        "include_bytes": "pub fn run() -> usize {\n    include_bytes!(P).len()\n}\n",
        "include_str-returned": "pub fn run() -> String {\n    String::from(include_str!(P))\n}\n",
        "include_bytes-returned": "pub fn run() -> String {\n    String::from_utf8_lossy(include_bytes!(P)).into_owned()\n}\n",
        "include_str-const": "const TEXT: &str = include_str!(P);\n\npub fn run() -> usize {\n    TEXT.len()\n}\n",
        "doc-include_str": "#[doc = include_str!(P)]\n" + RUN,
        "inner-doc-include_str": "#![doc = include_str!(P)]\n" + RUN,
        "path-module": "#[path = P]\nmod stolen;\n\n" + RUN,
        "path-nested": "mod a {\n    #[path = P]\n    pub mod b;\n}\n\n" + RUN,
        "path-cfg_attr": "#[cfg_attr(all(), path = P)]\nmod stolen;\n\n" + RUN,
        "macro-makes-include": "macro_rules! m {\n    () => {\n        include!(P)\n    };\n}\n\npub fn run() -> u8 {\n    m!();\n    1\n}\n",
        "macro-passes-path": "macro_rules! m {\n    ($p:literal) => {\n        include_str!($p)\n    };\n}\n\npub fn run() -> usize {\n    m!(P).len()\n}\n",
        "visualizer-natvis": "#![debugger_visualizer(natvis_file = P)]\n" + RUN,
        "visualizer-gdb": "#![debugger_visualizer(gdb_script_file = P)]\n" + RUN,
        "visualizer-module": "#[debugger_visualizer(gdb_script_file = P)]\nmod a {}\n\n" + RUN,
        "global_asm-include_str": "core::arch::global_asm!(include_str!(P));\n\n" + RUN,
        "compile_error-include_str": "compile_error!(include_str!(P));\n\n" + RUN,
        "concat-include_str": "const T: &str = concat!(\"a\", include_str!(P));\n\n" + RUN,
        "assert-include_bytes": "const _: () = assert!(include_bytes!(P).len() == 0);\n\n" + RUN,
        "assert-first-byte": "const _: () = assert!(include_bytes!(P)[0] == 99);\n\n" + RUN,
    }

    def __init__(self, form, spelling, path):
        self.form = form
        self.spelling = spelling
        self.path = path

    def name(self):
        return "%s / %s" % (self.form, self.spelling)

    def source(self, state):
        quoted = json.dumps(self.path)
        return self.FORMS[self.form].replace("P", quoted) + "// %s\n" % state


class Round:
    def __init__(self, server, target, record):
        self.server = server
        self.target = target
        self.record = record

    def answers(self, case, state, ways):
        source = case.source(state)
        seen = {}
        if "evaluate" in ways:
            seen["evaluate"] = self.server.call("evaluate", {"source": source})
        if "page" in ways:
            self.server.page(source)
            seen["get"] = self.server.get("/")
            seen["describe"] = self.server.call("describe", {"page": "/"})
        if "mcp" in ways:
            seen["mcp"] = self.server.tool("evaluate", {"source": source})
        if "plain" in ways:
            self.server.page(source)
            seen["get"] = self.server.get("/")
        return seen

    def run(self, case, states, ways):
        by_state = {}
        for state in states:
            self.target.set(state)
            seen = self.answers(case, state, ways)
            self.target.release()
            by_state[state] = seen
        self.target.clear()
        return self.judge(case, by_state)

    def judge(self, case, by_state):
        states = list(by_state)
        first = by_state[states[0]]
        differing = {}
        leaks = []
        for state in states:
            for way, (status, body) in by_state[state].items():
                plain = self.neutral(body, state)
                if Target.WORD in body:
                    leaks.append("%s/%s" % (state, way))
                if plain != self.neutral(first[way][1], states[0]) or status != first[way][0]:
                    differing.setdefault(way, []).append(state)
        entry = {
            "case": case.name(),
            "path": case.path,
            "leaks": leaks,
            "differing": differing,
            "answers": {
                state: {way: [status, body] for way, (status, body) in seen.items()}
                for state, seen in by_state.items()
            },
        }
        self.record.append(entry)
        verdict = "LEAK" if leaks else ("DIFFERS" if differing else "same")
        print("%-8s %-48s %s %s" % (verdict, case.name(), leaks or "", differing or ""), flush=True)
        return entry

    @staticmethod
    def neutral(body, state):
        plain = body.replace("// %s\\n" % state, "// S\\n").replace("// %s\n" % state, "// S\n")
        return re.sub(r'"version":\d+', '"version":0', plain)


class Matrix:
    def __init__(self, arguments):
        self.binary = arguments[0]
        self.work = arguments[1]
        self.port = int(arguments[2])
        self.mode = arguments[3]
        self.api = arguments[4] == "api"
        self.out = arguments[5]
        self.forms = arguments[6].split(",") if len(arguments) > 6 and arguments[6] else list(Case.FORMS)
        self.states = arguments[7].split(",") if len(arguments) > 7 and arguments[7] else Target.STATES

    def spellings(self, server):
        outside = os.path.join(server.start, "outside", "t.rs")
        spellings = {
            "absolute": (outside, outside),
            "from-start-folder": ("outside/t.rs", outside),
            "above-served": ("../outside/t.rs", outside),
            "dotted-absolute": (os.path.join(server.site, "..", "outside", "t.rs"), outside),
            "link-inside": ("l.rs", outside),
            "folder-link-inside": ("dl/t.rs", outside),
            "inside": ("in.rs", os.path.join(server.site, "in.rs")),
            "start-folder-file": ("s.rs", os.path.join(server.cwd, "s.rs")),
        }
        return spellings

    def run(self):
        server = Server(self.binary, self.work, self.port, self.mode, self.api)
        server.lay()
        record = []
        try:
            server.launch()
            os.symlink(os.path.join(server.start, "outside", "t.rs"), os.path.join(server.site, "l.rs"))
            os.symlink(os.path.join(server.start, "outside"), os.path.join(server.site, "dl"))
            ways = ["evaluate", "page", "mcp"] if self.api else ["plain"]
            for spelling, (path, real) in self.spellings(server).items():
                target = Target(real)
                for form in self.forms:
                    Round(server, target, record).run(Case(form, spelling, path), self.states, ways)
            log = server.told()
        finally:
            server.stop()
        with open(self.out, "w") as file:
            json.dump(
                {
                    "binary": self.binary,
                    "mode": self.mode,
                    "api": self.api,
                    "log_holds_secret": Target.WORD in log,
                    "log": log.replace(self.work, "<work>"),
                    "cases": json.loads(json.dumps(record).replace(self.work, "<work>")),
                },
                file,
                indent=1,
            )
        print("log holds the secret word:", Target.WORD in log)


if __name__ == "__main__":
    Matrix(sys.argv[1:]).run()
