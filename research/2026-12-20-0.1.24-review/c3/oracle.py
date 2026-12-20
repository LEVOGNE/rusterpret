import json, sys, urllib.request, urllib.error
W, PORT, SYS, CACHE = sys.argv[1:5]
class Oracle:
    def post(self, op, args):
        r = urllib.request.Request(f"http://127.0.0.1:{PORT}/.rusterpret/api/{op}", data=json.dumps(args).encode(), headers={"Authorization": "Bearer review-token", "Content-Type": "application/json"})
        try: return urllib.request.urlopen(r, timeout=300).read().decode()
        except urllib.error.HTTPError as e: return e.read().decode()
    def run(self):
        guesses = {"home right": W + "/home", "home wrong": W + "/homf", "toolchain right": SYS, "toolchain wrong": SYS[:-1] + "x", "cache right": CACHE, "cache wrong": CACHE + "x", "home parent": W, "user home": "/srv/az5-runner", "rustup": "/srv/az5-runner/.rustup"}
        for label, guess in guesses.items():
            a = json.loads(self.post("evaluate", {"source": 'compile_error!("GUESS[%s/]");\npub fn run(x: i32) -> String { x.to_string() }' % guess, "arguments": {"x": 1}}))
            line = [l for l in a["body"].splitlines() if l.startswith("error: GUESS")]
            data = [i["message"] for i in a.get("diagnostics", {}).get("items", [])]
            print(f"{label}\ttext: {line}\tdata: {data}")
        a = json.loads(self.post("evaluate", {"source": 'pub fn run(x: i32) -> String { println!("P[%s/] T[%s/]"); x.to_string() }' % (W + "/home", SYS), "arguments": {"x": 1}}))
        print("printed in the answer:", a.get("printed"))
        print("printed in the log:", [l["text"] for l in json.loads(self.post("log", {}))["lines"] if "P[" in l["text"]])
Oracle().run()
