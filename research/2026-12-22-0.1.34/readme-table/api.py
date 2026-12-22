import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from rt import Http, Paths, Server, Table


class ApiRows:
    DESCRIBE = '{"page":"/double","kind":"program","file":"double.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"state":"ready","parameters":[{"name":"x","type":"i32","example":"7"}],"returns":"integer","content_type":"text/plain; charset=utf-8","library_functions":{"kept":973,"translated":1},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}'
    RUN = '{"status":200,"content_type":"text/plain; charset=utf-8","headers":{"X-Rusterpret-Steps":"443","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"reused"},"body":"42","encoding":"utf-8","bytes":2,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}'
    WRITE = '{"file":"triple.rs","bytes":40,"created":true}'
    LINK = (
        "use std::fs;\n\n"
        "pub fn run() -> String {\n"
        '    let made = std::os::unix::fs::symlink("about.html", "verweis.html");\n'
        '    let moved = fs::rename("verweis.html", "verschoben.html");\n'
        '    let text = fs::read_to_string("verschoben.html").unwrap_or_default();\n'
        '    format!("{made:?} {moved:?} {}", text.contains("<html"))\n'
        "}\n"
    )
    DOTS = 'pub fn run() -> String {\n    format!("{:?}", std::os::unix::fs::symlink("x/../about.html", "schief.html"))\n}\n'
    UNUSED = "pub fn run() -> i32 {\n    let x = 1;\n    42\n}\n"

    def site(self, name):
        folder = Paths.fresh(name, Paths.TREE / "examples/site")
        server = Server(name, ["serve", str(folder), "--port", "22560", "--api"], Paths.WORK, environment={"RUSTERPRET_TOKEN": "my-secret"}).start()
        return folder, server

    def interface(self):
        folder, server = self.site("api-site")
        describe = Http.api(server.port, "describe", method="GET", query="?page=/double")
        run = Http.api(server.port, "run", {"page": "/double", "arguments": {"x": 21}})
        write = Http.api(server.port, "write", {"file": "triple.rs", "content": "pub fn run(x: i32) -> i32 {\n    x * 3\n}\n"})
        triple = Http.call(server.port, "GET", "/triple?x=14")
        lines = [describe.body.strip(), run.body.strip(), write.body.strip()]
        same = [lines[0] == self.DESCRIBE, lines[1] == self.RUN, lines[2] == self.WRITE, triple.body.strip() == "42"]
        notes = []
        for got, expected, label in zip(lines, [self.DESCRIBE, self.RUN, self.WRITE], ["describe", "run", "write"]):
            if got != expected:
                notes.append(f"{label} README: {expected}")
        Table.record(32, "RUSTERPRET_TOKEN=my-secret serve <Kopie von site> --api, die vier curl-Zeilen aus 'The HTTP API'", f"describe {describe.status} {lines[0]} ; run {run.status} {lines[1]} ; write {write.status} {lines[2]} ; /triple?x=14: {triple.short()}", Table.verdict(all(same)), " | ".join(notes))
        bare = Http.api(server.port, "describe", method="GET", query="?page=/double", token=None)
        foreign = Http.api(server.port, "describe", method="GET", query="?page=/double", extra={"Origin": "http://example.com"})
        Table.record(33, "erste curl-Zeile ohne Token, und mit Token und Origin: http://example.com", f"{bare.short(120)} ; {foreign.short(120)}", Table.verdict(bare.status == 401 and foreign.status == 403))
        (folder / "link.rs").write_text(self.LINK)
        (folder / "dots.rs").write_text(self.DOTS)
        link = Http.call(server.port, "GET", "/link")
        moved = folder / "verschoben.html"
        Table.record(34, "--api, Seite: symlink(\"about.html\", \"verweis.html\"), fs::rename nach verschoben.html, read_to_string durch den Link", f"{link.short()} ; verschoben.html ist Link={moved.is_symlink()}", Table.verdict(link.status == 200 and link.body.strip() == "Ok(()) Ok(()) true" and moved.is_symlink()))
        dots = Http.call(server.port, "GET", "/dots")
        made = (folder / "schief.html").is_symlink() or (folder / "schief.html").exists()
        Table.record(35, "--api, Seite: symlink(\"x/../about.html\", \"schief.html\")", f"{dots.short(300)} ; Link angelegt={made}", Table.verdict(dots.status == 501 and ".." in dots.body and not made))
        (folder / "unused.rs").write_text(self.UNUSED)
        described = Http.api(server.port, "describe", method="GET", query="?page=/unused")
        ran = Http.api(server.port, "run", {"page": "/unused"})
        fetched = Http.call(server.port, "GET", "/unused")
        server.stop()
        found = []
        for answer in [described, ran]:
            data = json.loads(answer.body)
            items = data.get("diagnostics", {}).get("items", [])
            found.append([(item.get("code"), item.get("line"), item.get("column"), data["diagnostics"].get("version")) for item in items])
        body = json.loads(ran.body).get("body")
        expected = [("unused_variables", 2, 9, 1)]
        ok = found[0] == expected and found[1] == expected and body == "42" and fetched.body.strip() == "42"
        Table.record(36, "--api, describe und run über die HTTP-API und GET einer Seite mit unbenutzter Variable", f"describe diagnostics {found[0]} ; run diagnostics {found[1]}, body {body!r} ; GET {fetched.short()}", Table.verdict(ok))


if __name__ == "__main__":
    rows = ApiRows()
    for name in sys.argv[1:]:
        getattr(rows, name)()
