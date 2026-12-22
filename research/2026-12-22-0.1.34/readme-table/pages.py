import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from rt import Cargo, Http, Load, Paths, Server, Table


class PageRows:
    HELLO = "pub fn run() -> i32 {\n    6 * 7\n}\n"
    WITH_X = "fn double(x: i32) -> i32 {\n    x * 2\n}\n\npub fn run(x: i32) -> i32 {\n    if x < 0 { 0 } else { double(x) }\n}\n"
    THREE = "pub fn run(name: &str, times: u8, loud: bool) -> String {\n    let text = name.repeat(usize::from(times));\n    if loud { text.to_uppercase() } else { text }\n}\n"

    def serve(self, name, arguments, folder, **options):
        server = Server(name, arguments, folder, **options).start()
        return server

    def hello(self):
        folder = Paths.fresh("hello")
        (folder / "hello.rs").write_text(self.HELLO)
        server = self.serve("hello", ["serve", "hello.rs", "--port", "22560"], folder)
        first = Http.call(server.port, "GET", "/")
        (folder / "hello.rs").write_text(self.HELLO.replace("6 * 7", "6 * 8"))
        second = Http.call(server.port, "GET", "/")
        server.stop()
        Table.record(9, "rusterpret serve hello.rs --port 22560, curl /, 6 * 7 -> 6 * 8, curl /", f"{first.short()} ; {second.short()}", Table.verdict(first.body.strip() == "42" and second.body.strip() == "48"))

    def calculator(self):
        folder = Paths.fresh("calculator", Paths.TREE / "examples/calculator.rs")
        page = folder / "calculator.rs"
        server = self.serve("calculator", ["serve", "./calculator.rs", "--port", "22560"], folder)
        first = Http.call(server.port, "GET", "/")
        page.write_text(page.read_text().replace("let x = 8;", "let x = 9;"))
        second = Http.call(server.port, "GET", "/")
        Table.record(10, "serve ./calculator.rs, curl /, let x = 8 -> 9, curl /", f"{first.short()} ; {second.short()}", Table.verdict(first.body.strip() == "16" and second.body.strip() == "18"))
        page.write_text(self.WITH_X)
        answers = [Http.call(server.port, "GET", path) for path in ["/?x=7", "/?x=-1", "/", "/?x=2000000000"]]
        ok = (
            answers[0].body.strip() == "14"
            and answers[1].body.strip() == "0"
            and answers[2].status == 400
            and "Parameter x is missing: `run` takes `x: i32`. Example: /?x=7" in answers[2].body
            and answers[3].status == 500
            and "overflow" in answers[3].body
        )
        Table.record(11, "run(x: i32): curl ?x=7, ?x=-1, ohne x, ?x=2000000000", " ; ".join(answer.short(200) for answer in answers), Table.verdict(ok))
        page.write_text(self.THREE)
        three = Http.call(server.port, "GET", "/?name=ho&times=3&loud=true")
        server.stop()
        Table.record(12, "Seite mit drei Parametern: curl '/?name=ho&times=3&loud=true'", three.short(), Table.verdict(three.status == 200 and three.body.strip() == "HOHOHO"))

    def site(self):
        folder = Paths.fresh("site", Paths.TREE / "examples/site")
        server = self.serve("site", ["serve", str(folder), "--port", "22560"], folder.parent)
        start = Http.call(server.port, "GET", "/")
        about = Http.call(server.port, "GET", "/about")
        double = Http.call(server.port, "GET", "/double?x=21")
        source = Http.call(server.port, "GET", "/index.rs")
        ok = (
            start.status == 200 and "21 doubled is 42." in start.body
            and about.status == 200 and "text/html" in about.header("content-type") and "<html" in about.body.lower()
            and double.body.strip() == "42"
            and source.status == 404
        )
        Table.record(13, "serve ./site, curl /, /about, /double?x=21, /index.rs", f"/: {start.status} enthält '21 doubled is 42.'={'21 doubled is 42.' in start.body} ; /about: {about.status} {about.header('content-type')} ; /double: {double.short()} ; /index.rs: {source.status}", Table.verdict(ok))
        index = folder / "index.rs"
        index.write_text(index.read_text().replace("let x = 21;", "let x = 50;"))
        changed = Http.call(server.port, "GET", "/")
        server.stop()
        Table.record(14, "let x = 21 -> 50 in index.rs, curl /", f"{changed.status} enthält '50 doubled is 100.'={'50 doubled is 100.' in changed.body}", Table.verdict("50 doubled is 100." in changed.body))

    def vorgaenge(self):
        folder = Paths.fresh("vorgaenge", Paths.TREE / "examples/vorgaenge")
        server = self.serve("vorgaenge", ["serve", str(folder), "--port", "22560"], folder.parent)
        first = Http.call(server.port, "GET", "/vorgaenge?status=offen")
        records = folder / "records.rs"
        text = records.read_text()
        marker = 'id: "A-103",\n            title: "Termin bestätigen",\n            status: Status::Open,'
        records.write_text(text.replace(marker, marker.replace("Status::Open", "Status::Done")))
        second = Http.call(server.port, "GET", "/vorgaenge?status=offen")
        server.stop()
        ok = "A-101" in first.body and "A-103" in first.body and "2 of 3" in first.body and "A-101" in second.body and "A-103" not in second.body
        Table.record(15, "serve ./vorgaenge, curl '/vorgaenge?status=offen', A-103 -> Done, curl", f"{first.short(220)} ; {second.short(220)}", Table.verdict(ok))

    def formular(self):
        folder = Paths.fresh("formular", Paths.TREE / "examples/formular")
        server = self.serve("formular", ["serve", str(folder), "--port", "22560"], folder.parent)
        form = Http.call(server.port, "GET", "/vorgang")
        Table.record(16, "serve ./formular, curl -i /vorgang", f"{form.status}, Knopf 'Erledigt'={'>Erledigt</button>' in form.body}", Table.verdict(form.status == 200 and ">Erledigt</button>" in form.body))
        before = server.text().count("POST")
        post = Http.call(server.port, "POST", "/vorgang", body="id=A-101")
        location = post.header("location")
        follow = [Http.call(server.port, "GET", location) for _ in range(2)]
        time.sleep(0.3)
        posts = server.text().count("POST") - before
        ok = post.status == 303 and post.status_line.endswith("See Other") and location == "/vorgang?erledigt=A-101" and all(answer.status == 200 and "Formular verarbeitet" in answer.body for answer in follow) and posts == 1
        Table.record(17, "curl -i -d id=A-101 /vorgang, dann zweimal GET Location", f"{post.status_line} Location: {location} ; Bestätigung: {[answer.status for answer in follow]} ; POST-Zeilen im Log: {posts}", Table.verdict(ok))
        wrong = Http.call(server.port, "POST", "/vorgang", body="id=B-7")
        empty = Http.call(server.port, "POST", "/vorgang")
        foreign = Http.call(server.port, "POST", "/vorgang", body="id=A-101", headers={"Origin": "http://example.com"})
        ok = wrong.status == 400 and "Ungültige Vorgangs-ID" in wrong.body and empty.status == 400 and "Form field id is missing" in empty.body and foreign.status == 403
        Table.record(18, "curl -i -d id=B-7, -X POST, -H 'Origin: http://example.com' -d id=A-101", f"{wrong.short(90)} ; {empty.short(120)} ; {foreign.short(120)}", Table.verdict(ok))
        page = folder / "vorgang.rs"
        page.write_text(page.read_text().replace("Status: offen", "Status: noch offen"))
        changed = Http.call(server.port, "GET", "/vorgang")
        server.stop()
        Table.record(19, "Text in vorgang.rs geändert ('Status: offen' -> 'Status: noch offen'), GET /vorgang", f"{changed.status}, neuer Text={'Status: noch offen' in changed.body}", Table.verdict("Status: noch offen" in changed.body))
        folder = Paths.fresh("formular-api", Paths.TREE / "examples/formular")
        server = self.serve("formular-api", ["serve", str(folder), "--port", "22560", "--api"], folder.parent, environment={"RUSTERPRET_TOKEN": "my-secret"})
        answer = Http.api(server.port, "run", {"page": "/vorgang", "form": {"id": "A-101"}})
        server.stop()
        expected = '{"status":303,"content_type":"text/html; charset=utf-8","headers":{"Location":"/vorgang?erledigt=A-101","X-Rusterpret-Steps":"960","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"fresh"},"body":"","encoding":"utf-8","bytes":0,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}'
        Table.record(20, "serve ./formular --api, RUSTERPRET_TOKEN=my-secret, curl .../api/run {page:/vorgang, form:{id:A-101}}", f"HTTP {answer.status} {answer.body.strip()}", Table.verdict(answer.status == 200 and answer.body.strip() == expected), "" if answer.body.strip() == expected else "README: " + expected)

    def ablage(self):
        folder = Paths.fresh("ablage", Paths.TREE / "examples/ablage")
        server = self.serve("ablage", ["serve", "--port", "22560"], folder)
        post = Http.call(server.port, "POST", "/vorgaenge", body="id=A-101")
        stored = (folder / ".daten/erledigt.txt").read_text() if (folder / ".daten/erledigt.txt").exists() else "<fehlt>"
        listing = Http.call(server.port, "GET", "/vorgaenge")
        done = self.done_ids(listing.body)
        ok = post.status == 303 and post.header("location") == "/vorgaenge?erledigt=A-101" and stored == "A-101\n" and done == ["A-101"]
        Table.record(21, "serve in Kopie von ablage, curl -i -d id=A-101 /vorgaenge, GET /vorgaenge", f"{post.status_line} Location: {post.header('location')} ; .daten/erledigt.txt={stored!r} ; erledigt in der Liste: {done}", Table.verdict(ok))
        code = server.stop()
        server = self.serve("ablage", ["serve", "--port", "22560"], folder)
        again = Http.call(server.port, "GET", "/vorgaenge")
        Table.record(22, "Server mit SIGINT (Ctrl+C) beendet, neu gestartet, GET /vorgaenge", f"Exitcode nach SIGINT {code} ; erledigt in der Liste: {self.done_ids(again.body)}", Table.verdict(self.done_ids(again.body) == ["A-101"]))
        (folder / ".daten").chmod(0o555)
        refused = Http.call(server.port, "POST", "/vorgaenge", body="id=A-102")
        after = Http.call(server.port, "GET", "/vorgaenge")
        (folder / ".daten").chmod(0o755)
        server.stop()
        ok = refused.status == 500 and "Nicht gespeichert" in refused.body and "Permission denied (os error 13)" in refused.body and not refused.header("x-rusterpret-error") and after.body == again.body
        Table.record(23, "chmod 555 .daten, curl -i -d id=A-102 /vorgaenge, GET /vorgaenge", f"{refused.short(220)} ; X-Rusterpret-Error={refused.header('x-rusterpret-error')!r} ; Liste danach unverändert={after.body == again.body}", Table.verdict(ok))

    @staticmethod
    def done_ids(body):
        found = []
        for line in body.splitlines():
            if ": erledigt" in line and "<strong>" in line:
                found.append(line.split("<strong>")[1].split("</strong>")[0])
        return found


if __name__ == "__main__":
    rows = PageRows()
    for name in sys.argv[1:]:
        getattr(rows, name)()
