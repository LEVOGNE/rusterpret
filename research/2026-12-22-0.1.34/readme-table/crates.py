import json
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from rt import Cargo, Http, Load, Paths, Server, Table


class CrateRows:
    FIRST = Paths.TREE / "research/2026-12-04-first-crate/project"
    LOCAL = Paths.TREE / "research/2026-12-05-local-library/project"

    def first(self):
        folder = Paths.fresh("first-crate", self.FIRST)
        server = Server("first-crate", ["serve", "--port", "22560"], folder).start()
        log = server.text()
        prepared = re.search(r"prepared the dependencies of .* in (\d+) ms \(ready: ([^)]*)\)", log)
        ordered = prepared is not None and log.find("prepared the dependencies") < log.find("http://127.0.0.1:")
        one = Http.call(server.port, "GET", "/")
        shutil.copy(folder / "index-two.rs", folder / "index.rs")
        three = Http.call(server.port, "GET", "/")
        server.stop()
        native = Paths.fresh("first-crate-cargo", self.FIRST)
        before = Cargo.run(native)
        shutil.copy(native / "index-two.rs", native / "index.rs")
        after = Cargo.run(native)
        milliseconds = prepared.group(1) if prepared else "?"
        ok = ordered and one.body.strip() == "1" and three.body.strip() == "3" and before == "1" and after == "3"
        Table.record(
            29,
            "serve in Kopie von first-crate (strsim im Cargo-Home), curl /, index-two.rs über index.rs, curl /; cargo run --offline in einer zweiten Kopie",
            f"Vorbereitung vor der Adresse={ordered}, {milliseconds} ms bei Last {server.load_at_start} (ready: {prepared.group(2) if prepared else '?'}) ; {one.short()} ; {three.short()} ; cargo run: {before} und {after}",
            Table.verdict(ok),
            f"README: 518 ms bei Last 3.1; gemessen {milliseconds} ms bei Last {server.load_at_start} (Last beim Start des Servers, 1-Minuten-Mittel)",
        )

    def guarded(self):
        folder = Paths.fresh("first-crate-api", self.FIRST)
        inside = Server("first-crate-api-in", ["serve", "--port", "22560", "--api"], folder, environment={"RUSTERPRET_TOKEN": "my-secret"}, cache=folder / "cache/rusterpret").start()
        code = inside.finish()
        message = " ".join(inside.text().split())[:300]
        hidden = Server("first-crate-api-dot", ["serve", "--port", "22560", "--api"], folder, environment={"RUSTERPRET_TOKEN": "my-secret"}, cache=folder / ".cache/rusterpret").start()
        one = Http.call(hidden.port, "GET", "/")
        below = next(path for path in sorted((folder / ".cache").rglob("*")) if path.is_file())
        relative = str(below.relative_to(folder))
        read = Http.api(hidden.port, "read", {"file": relative})
        hidden.stop()
        ok = code == 2 and "cache" in message and one.body.strip() == "1" and read.status == 403
        Table.record(
            30,
            "first-crate mit --api, RUSTERPRET_CACHE=<Kopie>/cache/rusterpret, dann <Kopie>/.cache/rusterpret; read einer Datei unter .cache",
            f"erster: Exitcode {code}, Meldung: {message} ; zweiter: {one.short()} ; read {relative[:80]}: {read.short(160)}",
            Table.verdict(ok),
        )

    def local(self):
        folder = Paths.fresh("local-library", self.LOCAL)
        server = Server("local-library", ["serve", "--port", "22560"], folder).start()
        one = Http.call(server.port, "GET", "/")
        library = folder / "mylib/src/lib.rs"
        page_before = (folder / "index.rs").read_text()
        library.write_text(library.read_text().replace("self.start + 1", "self.start + 2"))
        two = Http.call(server.port, "GET", "/")
        server.stop()
        native = Paths.fresh("local-library-cargo", self.LOCAL)
        before = Cargo.run(native)
        native_library = native / "mylib/src/lib.rs"
        native_library.write_text(native_library.read_text().replace("self.start + 1", "self.start + 2"))
        after = Cargo.run(native)
        ok = one.body.strip() == "1" and two.body.strip() == "2" and page_before == (folder / "index.rs").read_text() and before == "1" and after == "2"
        Table.record(31, "serve in Kopie von local-library, curl /, self.start + 1 -> + 2 in mylib/src/lib.rs, curl /; cargo run --offline in zweiter Kopie", f"{one.short()} ; {two.short()} ; Seite unverändert, kein Neustart ; cargo run: {before} und {after}", Table.verdict(ok))


if __name__ == "__main__":
    rows = CrateRows()
    for name in sys.argv[1:]:
        getattr(rows, name)()
