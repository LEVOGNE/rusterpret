import glob, json, os, shutil, socket, subprocess, sys, time, urllib.request, urllib.error

class Booth:
    def __init__(self, binary, work, port):
        self.work, self.port = work, port
        self.start = os.path.join(work, "start")
        shutil.rmtree(work, ignore_errors=True)
        os.makedirs(os.path.join(self.start, "outside"))
        env = dict(os.environ, TMPDIR=work, RUSTERPRET_CACHE=os.path.join(work, "cache"))
        self.process = subprocess.Popen([binary, "playground", "--port", str(port), "--preview-port", str(port + 1)], cwd=self.start, env=env, stdin=subprocess.DEVNULL, stdout=open(os.path.join(work, "log"), "w"), stderr=subprocess.STDOUT)
        for _ in range(600):
            try:
                socket.create_connection(("127.0.0.1", port), timeout=1).close()
                break
            except OSError:
                time.sleep(0.2)

    def post(self, path, token, body):
        headers = {"Content-Type": "application/json"}
        if token:
            headers["Authorization"] = "Bearer " + token
        request = urllib.request.Request("http://127.0.0.1:%d%s" % (self.port, path), data=body.encode(), headers=headers, method="POST")
        try:
            with urllib.request.urlopen(request, timeout=60) as reply:
                return reply.read().decode()
        except urllib.error.HTTPError as error:
            return "HTTP %d %s" % (error.code, error.read().decode())

    def stop(self):
        children = subprocess.run(["ps", "-o", "pid=", "--ppid", str(self.process.pid)], capture_output=True, text=True).stdout.split()
        self.process.terminate()
        self.process.wait(timeout=30)
        time.sleep(1)
        for child in children:
            try:
                os.kill(int(child), 15)
            except OSError:
                pass

class Check:
    STATES = (("missing", None), ("valid", b"pub fn x() -> u8 {\n    1\n}\n"), ("secret", b"const A: u8 = 1; // outside-secret-4711 \xff rest\n"))

    def run(self, binary, work, port):
        booth = Booth(binary, work, port)
        try:
            first = json.loads(booth.post("/.rusterpret/playground/session", "", ""))
            second = json.loads(booth.post("/.rusterpret/playground/session", "", ""))
            print("write into the second session:", booth.post("/.rusterpret/api/write", second["session"], json.dumps({"file": "own.rs", "content": "pub fn x() -> u8 {\n    1\n}\n"}))[:80])
            folders = [p for p in glob.glob(os.path.join(work, "rusterpret-playground-*", "*")) if os.path.isdir(p)]
            print("folders of the playground:", [p.replace(work, "<work>") for p in glob.glob(os.path.join(work, "rusterpret-playground-*", "*"))])
            print("folder of the second session (holds own.rs):", [os.path.basename(p)[:6] for p in folders if os.path.exists(os.path.join(p, "own.rs"))])
            home = glob.glob(os.path.join(work, "rusterpret-playground-*"))[0]
            outside = os.path.join(booth.start, "outside", "t.rs")
            targets = [
                ("absolute outside", outside, json.dumps(outside)),
                ("from the start folder", outside, "\"outside/t.rs\""),
                ("above the session", os.path.join(home, "t.rs"), "\"../t.rs\""),
                ("two above the session", os.path.join(work, "t.rs"), "\"../../t.rs\""),
            ]
            for folder in folders:
                name = os.path.basename(folder)
                targets.append(("folder %s by a relative path" % name[:6], os.path.join(folder, "probe.rs"), json.dumps("../%s/probe.rs" % name)))
                targets.append(("folder %s by an absolute path" % name[:6], os.path.join(folder, "probe.rs"), json.dumps(os.path.join(folder, "probe.rs"))))
            forms = {
                "include!": "pub fn run() -> u8 {\n    include!(P);\n    1\n}\n",
                "#[path]": "#[path = P]\nmod stolen;\n\npub fn run() -> u8 {\n    1\n}\n",
                "include_str!": "pub fn run() -> usize {\n    include_str!(P).len()\n}\n",
            }
            for label, real, quoted in targets:
                for form, text in forms.items():
                    seen = {}
                    for state, content in self.STATES:
                        if os.path.exists(real):
                            os.remove(real)
                        if content is not None:
                            open(real, "wb").write(content)
                        source = text.replace("P", quoted) + "// %s\n" % state
                        seen[state] = booth.post("/.rusterpret/api/evaluate", first["session"], json.dumps({"source": source})).replace("// %s" % state, "// S")
                    if os.path.exists(real):
                        os.remove(real)
                    leak = any("outside-secret" in answer for answer in seen.values())
                    same = len(set(seen.values())) == 1
                    print("%-8s %s / %s" % ("LEAK" if leak else ("same" if same else "DIFFERS"), label, form), flush=True)
                    if not same:
                        for state, answer in seen.items():
                            print("     ", state, answer.replace(work, "<work>")[:600])
        finally:
            booth.stop()
        print("log holds the secret word:", "outside-secret" in open(os.path.join(work, "log"), errors="replace").read())

Check().run(sys.argv[1], sys.argv[2], int(sys.argv[3]))
