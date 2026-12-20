import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe import Server, Target

class Border:
    def run(self, binary, work, port):
        server = Server(binary, work, port, "above", True)
        server.lay()
        outside = os.path.join(server.start, "outside", "t.rs")
        part = os.path.join(server.site, "blog", "part.rs")
        open(part, "w").write("pub fn y() -> u8 {\n    linked::x()\n}\n")
        os.symlink(outside, os.path.join(server.site, "blog", "linked.rs"))
        source = "#[path = %s]\nmod part;\n\npub fn run() -> u8 {\n    part::y()\n}\n" % json.dumps(part)
        target = Target(outside)
        seen = {}
        try:
            server.launch()
            for state in Target.STATES:
                target.set(state)
                status, body = server.call("evaluate", {"source": source + "// %s\n" % state})
                target.release()
                seen.setdefault(body.replace("// %s" % state, "// S"), []).append(state)
            target.clear()
            log = server.told()
        finally:
            server.stop()
        for body, states in seen.items():
            print(states)
            print("   ", json.loads(body)["body"].replace(work, "<work>"))
            print("    files:", [item.get("file") for item in json.loads(body)["diagnostics"]["items"]], "| notes:", json.dumps([item.get("notes") for item in json.loads(body)["diagnostics"]["items"]]).replace(work, "<work>")[:500])
        print("secret word in an answer:", any("outside-secret" in body for body in seen), "| in the log:", "outside-secret" in log)

Border().run(sys.argv[1], sys.argv[2], int(sys.argv[3]))
