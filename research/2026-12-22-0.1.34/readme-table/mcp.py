import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from rt import Http, Mcp, Paths, Server, Table


class McpRows:
    SDK = Path("<tmp-other>/reference/node_modules/@modelcontextprotocol/sdk")
    PUBLISHER = Path("<tmp-other>/registry-publish.puLLdR/tool/mcp-publisher")

    def site(self, name):
        return Paths.fresh(name, Paths.TREE / "examples/site")

    @staticmethod
    def about(session):
        result = session.tool("about")
        data = result.get("structuredContent") or {}
        return data, json.dumps(data, ensure_ascii=False)

    @staticmethod
    def address(text):
        found = re.search(r"http://127\.0\.0\.1:(\d+)/", text)
        return int(found.group(1)) if found else None

    def reference(self):
        folder = self.site("mcp-reference")
        done = subprocess.run(["node", str(Path(__file__).parent / "client.mjs"), str(self.SDK), str(Paths.BINARY), str(folder), str(Paths.CACHE)], capture_output=True, text=True, timeout=600)
        data = json.loads(done.stdout.strip().splitlines()[-1]) if done.returncode == 0 else {}
        version = json.loads((self.SDK / "package.json").read_text())["version"]
        expected_files = sorted(path.name for path in folder.iterdir())
        ok = len(data.get("tools", [])) == 11 and len(data.get("prompts", [])) == 3 and sorted(data.get("resources", [])) == expected_files and data.get("body") == "42"
        Table.record(37, f"rusterpret mcp <Kopie von site>, offizieller TypeScript-Client (SDK {version})", f"{len(data.get('tools', []))} Tools, {len(data.get('prompts', []))} Prompts {data.get('prompts')}, Ressourcen {data.get('resources')}, run /double x=21: {data.get('body')!r}" + ("" if done.returncode == 0 else f" Fehler: {done.stderr[-300:]}"), Table.verdict(ok))

    def fixed_port(self):
        folder = self.site("mcp-port")
        session = Mcp("mcp-port", ["mcp", str(folder), "--port", "22561"], Paths.WORK)
        session.begin()
        data, text = self.about(session)
        answer = Http.call(22561, "GET", "/double?x=21")
        session.stop()
        ok = answer.body.strip() == "42" and "http://127.0.0.1:22561/" in text
        Table.record(38, "rusterpret mcp <Kopie von site> --port 22561, curl /double?x=21 bei verbundenem Client", f"{answer.short()} ; about: {text[:300]}", Table.verdict(ok))

    def any_port(self):
        folder = self.site("mcp-any")
        session = Mcp("mcp-any", ["mcp", str(folder), "--port", "0"], Paths.WORK)
        session.begin()
        data, text = self.about(session)
        port = self.address(text)
        plain = Http.call(port, "GET", "/double?x=21")
        local = Http.call(port, "GET", "/double?x=21", host=f"localhost:{port}")
        rebound = Http.call(port, "GET", "/double?x=21", host="rebound.example")
        tools = session.ask("tools/list")["result"]["tools"]
        hints = {tool["name"]: tool.get("annotations", {}).get("readOnlyHint") for tool in tools}
        session.stop()
        ok = port and plain.body.strip() == "42" and local.body.strip() == "42" and rebound.status == 403 and hints.get("run") is False and hints.get("get") is False and hints.get("evaluate") is False
        Table.record(39, "rusterpret mcp <Kopie von site> --port 0 über stdin", f"about-Port {port} ; Host 127.0.0.1:{port}: {plain.short()} ; Host localhost:{port}: {local.short()} ; Host rebound.example: {rebound.short(100)} ; readOnlyHint {hints}", Table.verdict(ok))
        session = Mcp("mcp-host", ["mcp", str(folder), "--port", "22562", "--host", "rebound.example"], Paths.WORK)
        session.begin()
        self.about(session)
        named = Http.call(22562, "GET", "/double?x=21", host="rebound.example")
        other = Http.call(22562, "GET", "/double?x=21", host="other.example")
        session.stop()
        Table.record(40, "rusterpret mcp <Kopie von site> --port 22562 --host rebound.example", f"Host rebound.example: {named.short()} ; Host other.example: {other.short(100)}", Table.verdict(named.body.strip() == "42" and other.status == 403))

    def hosts(self):
        folder = self.site("api-host")
        server = Server("api-host", ["serve", str(folder), "--port", "22560", "--api"], Paths.WORK, environment={"RUSTERPRET_TOKEN": "my-secret"}).start()
        rebound = Http.call(server.port, "GET", "/about.html", host="rebound.example")
        right = Http.call(server.port, "GET", "/about.html")
        server.stop()
        server = Server("plain-host", ["serve", str(folder), "--port", "22560"], Paths.WORK).start()
        open_name = Http.call(server.port, "GET", "/about.html", host="irgendwas.example")
        server.stop()
        alone = Server("host-alone", ["serve", str(folder), "--port", "22560", "--host", "rebound.example"], Paths.WORK).start()
        code = alone.finish()
        usage = "usage:" in alone.text()
        ok = rebound.status == 403 and right.status == 200 and open_name.status == 200 and code == 2 and usage
        Table.record(41, "serve <Kopie von site> --api, GET /about.html mit Host rebound.example und mit eigener Adresse; ohne --api mit Host irgendwas.example; --host ohne --api", f"{rebound.short(100)} ; {right.status} ; ohne --api {open_name.status} ; --host ohne --api: Exitcode {code}, usage ausgegeben={usage}", Table.verdict(ok))

    def plugin(self):
        folder = Paths.fresh("plugin")
        shutil.copytree(Paths.TREE / ".claude-plugin", folder / ".claude-plugin")
        shutil.copytree(Paths.TREE / "claude-plugin", folder / "claude-plugin")
        version = subprocess.run(["claude", "--version"], capture_output=True, text=True).stdout.strip()
        outputs = []
        for target in ["./claude-plugin", "."]:
            done = subprocess.run(["claude", "plugin", "validate", target], cwd=folder, capture_output=True, text=True, timeout=120)
            outputs.append((done.returncode, " ".join((done.stdout + done.stderr).split())))
        ok = all(code == 0 and "Validation passed" in text for code, text in outputs) and "These checks found nothing to report" in outputs[0][1]
        Table.record(42, f"claude plugin validate ./claude-plugin und claude plugin validate . (Kopie), Claude Code {version}", " ; ".join(f"Exit {code}: {Paths.hide(text)[:400]}" for code, text in outputs), Table.verdict(ok))

    def publisher(self):
        folder = Paths.fresh("publisher")
        shutil.copy(Paths.TREE / "server.json", folder / "server.json")
        home = folder / "home"
        home.mkdir()
        variables = dict(os.environ, HOME=str(home))
        version = subprocess.run([str(self.PUBLISHER), "--version"], capture_output=True, text=True, env=variables)
        done = subprocess.run([str(self.PUBLISHER), "validate", "server.json"], cwd=folder, capture_output=True, text=True, env=variables, timeout=120)
        text = " ".join((done.stdout + done.stderr).split())[:240]
        stamp = " ".join((version.stdout + version.stderr).split())
        Table.record(43, f"mcp-publisher validate server.json (Kopie), {stamp[20:60]}", f"Exit {done.returncode}: {text}", Table.verdict(done.returncode == 0 and "server.json is valid" in text))

    def registry(self):
        folder = self.site("registry")
        results = []
        for label, arguments, place in [("mcp <Kopie> --port 0", ["mcp", str(folder), "--port", "0"], Paths.WORK), ("mcp . --port=0", ["mcp", ".", "--port=0"], folder)]:
            session = Mcp("registry", arguments, place)
            session.begin()
            data, text = self.about(session)
            port = self.address(text)
            answer = Http.call(port, "GET", "/double?x=21") if port else None
            session.stop()
            results.append((label, str(folder) in text, port, answer.body.strip() if answer else None))
        wrong = Server("registry-api-true", ["serve", str(folder), "--api=true", "--port", "22560"], Paths.WORK).start()
        code = wrong.finish()
        usage = "usage:" in wrong.text()
        ok = all(named and port and body == "42" for _, named, port, body in results) and code == 2 and usage
        Table.record(44, "rusterpret mcp <Kopie von site> --port 0 und rusterpret mcp . --port=0 im Ordner, über stdin; serve <Kopie> --api=true", " ; ".join(f"{label}: about nennt Ordner={named}, Port {port}, /double?x=21 -> {body}" for label, named, port, body in results) + f" ; --api=true: Exitcode {code}, usage={usage}", Table.verdict(ok))


if __name__ == "__main__":
    rows = McpRows()
    for name in sys.argv[1:]:
        getattr(rows, name)()
