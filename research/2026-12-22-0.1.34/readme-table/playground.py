import json
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path
from urllib.parse import urlparse

sys.path.insert(0, str(Path(__file__).parent))

from rt import Http, Paths, Server, Table


class Playground:
    def __init__(self, name, extra):
        self.folder = Paths.fresh(name)
        self.server = Server(name, ["playground", "--port", "22563"] + extra, self.folder, environment={"TMPDIR": str(self.folder)}).start()
        deadline = time.time() + 60
        while "isolation" not in self.server.text() and time.time() < deadline:
            time.sleep(0.1)
        self.port = self.server.port
        self.banner = self.server.text()

    def session(self, headers=None, host=None):
        answer = Http.call(self.port, "POST", "/.rusterpret/playground/session", headers=headers, host=host)
        return answer, (json.loads(answer.body) if answer.body.startswith("{") else {})

    @staticmethod
    def preview(data, method="GET", body=None):
        address = urlparse(data["preview"])
        return Http.call(address.port, method, address.path, body=body)

    def stop(self):
        self.server.stop()


class PlaygroundRows:
    DESCRIBE = '{"page":"/","kind":"program","file":"index.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"form":{"parameters":[{"name":"id","type":"&str","example":"text"}],"returns":"response"},"state":"ready","parameters":[],"returns":"response","content_type":"text/html; charset=utf-8","library_functions":{"kept":973,"translated":250},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}'
    BROKEN = "pub fn run() -> i32 {\n    \"kein Integer\"\n}\n"

    @staticmethod
    def buttons(body, label):
        return body.count(f">{label}</button>")

    @staticmethod
    def done(body):
        return [line.split("<strong>")[1].split("</strong>")[0] for line in body.splitlines() if "<strong>" in line and ": erledigt" in line]

    def main(self):
        ground = Playground("playground", ["--preview-port", "22564"])
        banner = " ".join(ground.banner.split())
        made, first = ground.session()
        token = first["session"]
        described = Http.api(ground.port, "describe", method="GET", query="?page=/", token=token)
        posted = Playground.preview(first, "POST", "id=A-102")
        redirect = posted.header("location")
        shown = Playground.preview(first)
        line = next((text.strip() for text in shown.body.splitlines() if "A-102" in text), "")
        ok = (
            made.status == 200 and set(first) >= {"session", "preview", "file", "idle_seconds", "isolation"} and first["idle_seconds"] == 600 and first["isolation"] == "none"
            and described.body.strip() == self.DESCRIBE
            and posted.status == 303 and redirect == urlparse(first["preview"]).path
            and line == "<li><strong>A-102</strong> Rechnung senden: erledigt</li>"
        )
        Table.record(
            47,
            "rusterpret playground --port 22563 --preview-port 22564, dann die vier curl-Zeilen",
            f"Start: {banner[:260]} ; session {made.status} Felder {sorted(first)} idle {first.get('idle_seconds')} isolation {first.get('isolation')} ; describe {described.status} {described.body.strip()} ; POST id=A-102: {posted.status} Location {redirect} ; Zeile: {line}",
            Table.verdict(ok),
            "" if described.body.strip() == self.DESCRIBE else "describe README: " + self.DESCRIBE,
        )
        read = Http.api(ground.port, "read", method="GET", query="?file=index.rs", token=token)
        source = json.loads(read.body)["content"]
        changed = source.replace('"Erledigt"', '"Abhaken"')
        written = Http.api(ground.port, "write", {"file": "index.rs", "content": changed}, token=token)
        after = Playground.preview(first)
        ok = read.status == 200 and written.status == 200 and self.buttons(after.body, "Abhaken") == 2 and self.buttons(after.body, "Erledigt") == 0 and self.done(after.body) == ["A-102"]
        Table.record(48, "read und write von index.rs über die API der Sitzung, \"Erledigt\" -> \"Abhaken\", GET der Vorschau", f"read {read.status}, write {written.status} {written.body.strip()} ; Knöpfe Abhaken {self.buttons(after.body, 'Abhaken')}, Erledigt {self.buttons(after.body, 'Erledigt')}, erledigt {self.done(after.body)}", Table.verdict(ok))
        made_two, second = ground.session()
        other = Playground.preview(second)
        ok = made_two.status == 200 and self.buttons(other.body, "Erledigt") == 3 and self.done(other.body) == []
        Table.record(49, "zweiter POST /.rusterpret/playground/session, GET seiner Vorschau", f"{made_two.status} ; Knöpfe Erledigt {self.buttons(other.body, 'Erledigt')}, erledigt {self.done(other.body)}", Table.verdict(ok))
        reset = Http.call(ground.port, "POST", "/.rusterpret/playground/reset", headers={"Authorization": f"Bearer {token}"})
        fresh = json.loads(reset.body) if reset.body.startswith("{") else {}
        old_preview = Playground.preview(first)
        old_session = Http.api(ground.port, "describe", method="GET", query="?page=/", token=token)
        new_preview = Playground.preview(fresh) if fresh else None
        ok = reset.status == 200 and old_preview.status == 404 and old_session.status == 401 and new_preview and self.buttons(new_preview.body, "Erledigt") == 3 and self.done(new_preview.body) == []
        Table.record(50, "POST /.rusterpret/playground/reset mit der ersten Sitzung", f"reset {reset.status} ; alte Vorschau {old_preview.status} ; alte Sitzung {old_session.status} ; neue Vorschau Knöpfe Erledigt {self.buttons(new_preview.body, 'Erledigt') if new_preview else '?'}, erledigt {self.done(new_preview.body) if new_preview else '?'}", Table.verdict(ok))
        broken = Http.api(ground.port, "write", {"file": "index.rs", "content": self.BROKEN}, token=second["session"])
        failed = Playground.preview(second)
        ok = broken.status == 200 and failed.status == 500 and failed.header("x-rusterpret-error") == "diagnostic" and "error[E0308]: mismatched types" in failed.body
        Table.record(51, "Seite mit Typfehler in eine Sitzung geschrieben, GET der Vorschau", f"{failed.status} X-Rusterpret-Error: {failed.header('x-rusterpret-error')} ; E0308 im Körper={'error[E0308]: mismatched types' in failed.body}", Table.verdict(ok))
        preview_port = urlparse(second["preview"]).port
        root = Http.call(preview_port, "GET", "/")
        about = Http.call(preview_port, "GET", "/about")
        crossed = Http.call(ground.port, "GET", urlparse(second["preview"]).path)
        Table.record(52, "GET / und GET /about am Port der Vorschauen, Vorschau am Port des Editors", f"{root.status}, {about.status}, {crossed.status}", Table.verdict(root.status == 404 and about.status == 404 and crossed.status == 404))
        origin, _ = ground.session(headers={"Origin": "http://example.com"})
        foreign, _ = ground.session(host="example.com")
        Table.record(53, "POST /.rusterpret/playground/session mit Origin: http://example.com und mit Host: example.com", f"{origin.short(100)} ; {foreign.short(100)}", Table.verdict(origin.status == 403 and foreign.status == 403))
        ground.stop()

    def limits(self):
        ground = Playground("playground-one", ["--sessions", "1"])
        first, _ = ground.session()
        second, data = ground.session()
        ground.stop()
        kind = data.get("error", {}).get("kind") if isinstance(data.get("error"), dict) else data.get("kind")
        Table.record(54, "rusterpret playground --sessions 1, zwei Sitzungen", f"erste {first.status} ; zweite {second.short(160)}", Table.verdict(first.status == 200 and second.status == 503 and kind == "busy"))
        ground = Playground("playground-idle", ["--idle", "2"])
        made, data = ground.session()
        at_once = Playground.preview(data)
        time.sleep(3.5)
        later = Playground.preview(data)
        ground.stop()
        Table.record(55, "rusterpret playground --idle 2, eine Sitzung, Vorschau sofort und nach 3,5 s", f"{at_once.status}, dann {later.status}", Table.verdict(at_once.status == 200 and later.status == 404))
        ground = Playground("playground-one-address", ["--one-address"])
        made, data = ground.session()
        relative = data.get("preview", "")
        answer = Http.call(ground.port, "GET", "/" + relative)
        policy = answer.header("content-security-policy")
        ground.stop()
        ok = re.fullmatch(r"\.rusterpret/preview/[0-9a-f]{32}/", relative) is not None and policy == "sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'"
        Table.record(56, "rusterpret playground --one-address, eine Sitzung und ihre Vorschau", f"preview {relative[:24]}…/ ; {answer.status} Content-Security-Policy: {policy}", Table.verdict(ok))

    def page(self):
        folder = Paths.fresh("page-script")
        (folder / "tests/playground").mkdir(parents=True)
        (folder / "src/playground").mkdir(parents=True)
        shutil.copy(Paths.TREE / "tests/playground/page.mjs", folder / "tests/playground/page.mjs")
        shutil.copy(Paths.TREE / "src/playground/app.js", folder / "src/playground/app.js")
        done = subprocess.run(["node", "tests/playground/page.mjs", str(Paths.BINARY), str(Paths.CACHE)], cwd=folder, capture_output=True, text=True, timeout=900)
        last = (done.stdout.strip().splitlines() or [""])[-1]
        failures = [line for line in done.stderr.splitlines() if line.startswith("failed:")]
        Table.record(57, "node tests/playground/page.mjs <Programm> <Cache> (Kopie mit src/playground/app.js)", f"Exit {done.returncode}: {last}" + (f" ; {failures[:3]}" if failures else ""), Table.verdict(done.returncode == 0 and last.startswith("40 checks") and "0 failed" in last))


if __name__ == "__main__":
    rows = PlaygroundRows()
    for name in sys.argv[1:]:
        getattr(rows, name)()
