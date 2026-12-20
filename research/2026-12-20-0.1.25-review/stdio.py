import json, os, shutil, subprocess, sys

class Pipe:
    def __init__(self, binary, work, served):
        self.work = work
        self.start = os.path.join(work, "start")
        shutil.rmtree(self.start, ignore_errors=True)
        os.makedirs(os.path.join(self.start, "site"))
        os.makedirs(os.path.join(self.start, "outside"))
        os.makedirs(os.path.join(work, "cache"), exist_ok=True)
        with open(os.path.join(self.start, "site", "index.rs"), "w") as file:
            file.write("pub fn run() -> u8 {\n    1\n}\n")
        env = dict(os.environ, RUSTERPRET_CACHE=os.path.join(work, "cache"))
        self.process = subprocess.Popen([binary, "mcp", served], cwd=self.start, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(os.path.join(work, "err"), "w"), text=True)
        self.id = 0
        self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "1"}})
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        self.process.stdin.flush()

    def ask(self, method, params):
        self.id += 1
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.id, "method": method, "params": params}) + "\n")
        self.process.stdin.flush()
        while True:
            line = self.process.stdout.readline()
            if not line:
                return "ENDED"
            if '"id":%d' % self.id in line.replace(" ", ""):
                return line

    def evaluate(self, source):
        return self.ask("tools/call", {"name": "evaluate", "arguments": {"source": source}})

    def close(self):
        self.process.stdin.close()
        self.process.wait(timeout=30)

class Check:
    def run(self, binary, work, served):
        pipe = Pipe(binary, work, served)
        target = os.path.join(pipe.start, "outside", "t.rs")
        link = os.path.join(pipe.start, "site", "l.rs")
        os.symlink(target, link)
        forms = {
            "include! from the start folder": "pub fn run() -> u8 {\n    include!(\"outside/t.rs\");\n    1\n}\n",
            "include! absolute": "pub fn run() -> u8 {\n    include!(%s);\n    1\n}\n" % json.dumps(target),
            "#[path] from the start folder": "#[path = \"outside/t.rs\"]\nmod stolen;\n\npub fn run() -> u8 {\n    1\n}\n",
            "include_str! above": "pub fn run() -> usize {\n    include_str!(\"../outside/t.rs\").len()\n}\n",
            "undeclared module in the start folder": "pub fn run() -> u8 {\n    outside::x()\n}\n",
            "include! of a link inside": "pub fn run() -> u8 {\n    include!(\"l.rs\");\n    1\n}\n",
        }
        for name, source in forms.items():
            seen = {}
            for state, content in (("missing", None), ("valid", b"pub fn x() -> u8 {\n    1\n}\n"), ("secret", b"const A: u8 = 1; // outside-secret-4711 \xff rest\n")):
                if os.path.exists(target):
                    os.remove(target)
                if content is not None:
                    open(target, "wb").write(content)
                answer = pipe.evaluate(source + "// %s\n" % state).replace("// %s" % state, "// S")
                answer = answer.replace('"id":%d' % pipe.id, '"id":0')
                seen[state] = answer
            if os.path.exists(target):
                os.remove(target)
            leak = any("outside-secret" in a for a in seen.values())
            same = len(set(seen.values())) == 1
            print("%-8s %s" % ("LEAK" if leak else ("same" if same else "DIFFERS"), name), flush=True)
            if not same:
                for state, answer in seen.items():
                    print("     ", state, answer.replace(work, "<work>")[:900])
        pipe.close()
        print("stderr holds the secret word:", "outside-secret" in open(os.path.join(work, "err"), errors="replace").read())

if __name__ == "__main__":
    Check().run(sys.argv[1], sys.argv[2], sys.argv[3])
