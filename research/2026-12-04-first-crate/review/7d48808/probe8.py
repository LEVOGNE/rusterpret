import json
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import time

source = pathlib.Path(__file__).with_name("probe2.py").read_text()
source = source.rsplit("Probe(Settings(sys.argv[1:])).run()", 1)[0]
exec(compile(source, "probe2.py", "exec"))


class Passage:
    SECRET = "SECRET-PASSAGE-6120"
    PORT = 27406

    def __init__(self, settings, wanted):
        self.settings = settings
        self.wanted = wanted
        self.root = settings.runs / "passage"
        self.results = []

    def emit(self, result):
        text = json.dumps(result, ensure_ascii=False, indent=2).replace(os.environ["TMPDIR"], "T")
        print(text, flush=True)
        self.results.append(json.loads(text))

    def lay(self, name):
        folder = self.root / name
        if folder.exists():
            shutil.rmtree(folder)
        site = folder / "site"
        (site / "visible").mkdir(parents=True)
        (site / "index.rs").write_text(Settings.PLAIN)
        return folder, site

    def started(self, name, served, cache, expected, cwd=None):
        log = self.root / f"start-{len(self.results)}.log"
        environment = {
            "PATH": os.environ["PATH"],
            "HOME": os.environ["HOME"],
            "TMPDIR": os.environ["TMPDIR"],
            "RUSTERPRET_CACHE": str(cache),
            "RUSTERPRET_TOKEN": Settings.TOKEN,
        }
        with open(log, "wb") as handle:
            process = subprocess.Popen(
                [str(self.settings.binary), "serve", str(served), "--port", str(self.PORT), "--api"],
                env=environment,
                cwd=str(cwd) if cwd else None,
                stdout=handle,
                stderr=subprocess.STDOUT,
                stdin=subprocess.DEVNULL,
                start_new_session=True,
            )
            ending = time.time() + 240
            outcome = "no answer within 240 s"
            while time.time() < ending:
                told = log.read_text(errors="replace")
                if process.poll() is not None:
                    outcome = f"ended with exit {process.returncode}"
                    break
                if f"http://127.0.0.1:{self.PORT}" in told:
                    outcome = "started and serves"
                    break
                time.sleep(0.2)
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
        ending = time.time() + 20
        while time.time() < ending:
            try:
                os.killpg(process.pid, 0)
            except ProcessLookupError:
                break
            time.sleep(0.2)
        told = log.read_text(errors="replace")
        lines = [line[:330] for line in told.splitlines() if "cache folder" in line or "served folder" in line][:1]
        self.emit({
            "case": name,
            "served": str(served),
            "cwd": str(cwd) if cwd else "the folder of the probe",
            "RUSTERPRET_CACHE": str(cache),
            "expected": expected,
            "outcome": outcome,
            "said": lines,
        })
        return outcome

    def holds(self, folder):
        return sorted(path.name for path in folder.iterdir()) if folder.exists() else "absent"

    def starts(self):
        folder, site = self.lay("x2")
        outside = folder / "outside"
        outside.mkdir()
        (site / "rootlink").symlink_to(outside)
        self.started("X2 through a link that lies directly in the served folder and leads outside", site, site / "rootlink" / "rusterpret", "refused, exit 2")
        self.emit({"case": "X2 after", "outside_holds": self.holds(outside)})

        folder, site = self.lay("x3")
        self.started("X3a relative cache ../rel-cache with the working folder in the served folder itself", site, "../rel-cache", "started and serves", site)
        self.emit({"case": "X3a after", "rel_cache_holds": self.holds(folder / "rel-cache")})
        self.started("X3b relative cache ../../rel-cache2 with the working folder in site/visible", site, "../../rel-cache2", "refused, exit 2: the path leads through site/visible", site / "visible")
        self.emit({"case": "X3b after", "rel_cache2_holds": self.holds(folder / "rel-cache2")})

        folder, site = self.lay("x4")
        outside = folder / "outside"
        outside.mkdir()
        (site / "vis").mkdir()
        (site / "vis" / "out").symlink_to(outside)
        self.started("X4a S1 written with ., // and a trailing slash", site, f"{site}/./vis//out/rusterpret/", "refused, exit 2")
        self.started("X4b a folder outside written with //, . and a trailing slash", site, f"{folder}//plain-cache/./r/", "started and serves")
        self.emit({"case": "X4 after", "outside_holds": self.holds(outside), "plain_cache_holds": self.holds(folder / "plain-cache")})

        folder, site = self.lay("x5")
        outside = folder / "outside"
        outside.mkdir()
        (site / "vis").mkdir()
        (site / "vis" / "out").symlink_to(outside)
        (folder / "sitelink").symlink_to(site)
        linked = folder / "sitelink"
        self.started("X5a the served folder is named through a link, the cache through the same link and a visible folder", linked, f"{linked}/vis/out/rusterpret", "refused, exit 2")
        self.started("X5c the served folder by its own name, the cache through the link to it and a visible folder", site, f"{linked}/vis/out/rusterpret", "refused, exit 2")
        self.started("X5b the served folder is named through a link, the cache below a dot name through the same link", linked, f"{linked}/.cache/rusterpret", "started and serves")
        self.emit({"case": "X5 after", "outside_holds": self.holds(outside), "dot_cache_holds": self.holds(site / ".cache")})

        folder, site = self.lay("x6")
        (folder / "file.txt").write_text("a file on the way\n")
        self.started("X6 a file on the way of the cache path", site, folder / "file.txt" / "rusterpret", "exit 1 with the kind of the error of the system")

    def api(self, server, operation, arguments):
        return server.request(
            "POST",
            f"/.rusterpret/api/{operation}",
            json.dumps(arguments).encode(),
            {"Authorization": f"Bearer {Settings.TOKEN}", "Content-Type": "application/json"},
        )

    def page(self, server, file, expression):
        text = f"use std::fs;\n\npub fn run() -> String {{\n    let _ = fs::metadata(\"index.rs\");\n    format!(\"{{:?}}\", {expression})\n}}\n"
        server.write(file, text)
        reply = server.get("/" + file[:-3])
        return {"page": expression, "status": reply.status, "body": reply.body[:240]}

    def redirect(self):
        folder, site = self.lay("t2")
        outside2 = folder / "outside2"
        outside2.mkdir()
        chosen = folder / "chosen"
        chosen.mkdir()
        (site / "vis").mkdir()
        (site / "vis" / "out").symlink_to(outside2)
        outer = folder / "outer"
        outer.mkdir()
        (outer / "link").symlink_to(site / "vis" / "out")
        home = folder / "cargo-home"
        home.mkdir()
        (home / "config.toml").write_text(self.settings.home_config())
        broken = folder / "foreign"
        broken.mkdir()
        (broken / "Cargo.toml").write_text(f"secret = \"{self.SECRET}\"\nnot toml {self.SECRET}\n")
        written = outer / "link" / "rusterpret"
        try:
            server = Server(self.settings, folder, self.PORT, {"RUSTERPRET_CACHE": str(written)})
        except RuntimeError as refused:
            self.emit({"case": "T2 start: the cache is named through a link outside the served folder whose target is the visible link site/vis/out", "expected": "refused at the first start, nothing made", "outcome": "the server did not start", "said": str(refused)[-560:-180], "outside2_holds": self.holds(outside2)})
            (site / ".c").symlink_to(site / "vis" / "out")
            self.started("N2 first start through a dot name: RUSTERPRET_CACHE=site/.c/rusterpret, .c is a link of the developer to the visible link vis/out", site, site / ".c" / "rusterpret", "refused, exit 2, nothing made")
            self.emit({"case": "N2 after", "outside2_holds": self.holds(outside2), "chosen_holds": self.holds(chosen)})
            self.links(folder, site, outside2)
            return
        try:
            self.emit({
                "case": "T2 start: RUSTERPRET_CACHE=outer/link/rusterpret; outer/link (outside the served folder) is a link to site/vis/out, and site/vis/out is a link to outside2",
                "outcome": "started and serves: the step check lets the path pass",
                "outside2_holds": self.holds(outside2),
            })
            self.emit({"case": "T2a a page renames vis and makes vis and t1/t2", **self.page(server, "t2a.rs", "(fs::rename(\"vis\", \"vis2\"), fs::create_dir_all(\"vis\"), fs::create_dir_all(\"t1/t2\"))")})
            self.emit({"case": "T2b a page makes the link t1/t2/out with the body ../../chosen, which leads into the served folder there", **self.page(server, "t2b.rs", "std::os::unix::fs::symlink(\"../../chosen\", \"t1/t2/out\")")})
            self.emit({"case": "T2c a page moves that link to vis/out", **self.page(server, "t2c.rs", "fs::rename(\"t1/t2/out\", \"vis/out\")")})
            self.emit({
                "case": "T2 state after the swap",
                "the_written_cache_path_now_leads_to": os.path.realpath(written),
                "it_led_to_at_the_start": str(outside2 / "rusterpret"),
            })
            manifest = Settings.HEAD + f"\n[dependencies]\nstrsim = \"=0.11.1\"\nbroken = {{ path = {json.dumps(str(broken))} }}\n"
            server.write("Cargo.lock", self.settings.lock())
            server.write("Cargo.toml", manifest)
            failed = server.get("/")
            self.emit({"case": "T2d a preparation that fails on a foreign Cargo.toml with a secret", "status": failed.status, "secret_in_reply": self.SECRET in failed.body})
            checked = sorted(outside2.rglob("message-of-cargo.txt"))
            self.emit({
                "case": "T2e where the message of cargo was written",
                "expected": "in the cache that was checked at the start (outside2), nowhere else",
                "in_outside2": [str(path) for path in checked],
                "in_chosen": [str(path) for path in sorted(chosen.rglob("message-of-cargo.txt"))],
                "in_the_served_folder": [str(path) for path in sorted(site.rglob("message-of-cargo.txt"))],
            })
            for message in checked[:1]:
                inner = message.relative_to(outside2)
                for spelled in [f"vis/out/{inner}", f"vis2/out/{inner}"]:
                    reply = self.api(server, "read", {"file": spelled})
                    self.emit({"case": f"T2f read {spelled.split('/')[0]}/out/…/message-of-cargo.txt through the interface", "status": reply.status, "secret_in_reply": self.SECRET in reply.body, "body": reply.body[:200]})
            logged = self.api(server, "log", {})
            self.emit({"case": "T2g log", "secret_in_log": self.SECRET in logged.body})
        finally:
            server.stop()
            (folder / "server.told").write_text(server.told())
        before = self.holds(chosen)
        outcome = self.started("N1 the next start with the same RUSTERPRET_CACHE, after the program made site/vis/out a link to a folder of its choice outside", site, written, "refused, or at least no cache in the folder the program chose")
        after = self.holds(chosen)
        self.emit({
            "case": "N1 after",
            "chosen_before": before,
            "chosen_after": after,
            "verdict": "FAILS: a program decided where this start puts the cache, through a path the step check lets pass" if outcome == "started and serves" and after != before else "the program did not decide where the cache goes",
        })
        (site / ".c").symlink_to(site / "vis" / "out")
        outcome = self.started("N2 the same through a dot name: RUSTERPRET_CACHE=site/.c/rusterpret, .c is a link of the developer to the visible vis/out", site, site / ".c" / "rusterpret", "refused, or at least no cache in the folder the program chose")
        self.emit({"case": "N2 after", "outcome": outcome, "chosen_holds": self.holds(chosen)})
        (site / "vis" / "out").unlink()
        (site / "vis" / "out").mkdir()
        self.started("N3 the next start after a program made site/vis/out a folder of its own (as in S1)", site, written, "refused, exit 2")
        self.emit({"case": "N3 after", "vis_out_holds": self.holds(site / "vis" / "out")})

    def links(self, folder, site, outside2):
        outer = folder / "outer"
        (site / "vis" / "deep").mkdir()
        (site / "vis" / "out2").symlink_to(outside2)
        (outer / "hop").symlink_to(site / "vis" / "deep")
        self.started("Y1 outer/hop/../out2/rusterpret: hop is a link to the visible folder vis/deep, so .. leads to vis for the system and to outer by the letters", site, f"{outer}/hop/../out2/rusterpret", "refused, exit 2")
        (outer / "rel").symlink_to("../site/vis/out")
        self.started("Y2 a link outside with the relative target ../site/vis/out", site, outer / "rel" / "rusterpret", "refused, exit 2")
        (outer / "tosite").symlink_to(site)
        self.started("Y3a a link outside to the served folder itself, then on through vis/out", site, outer / "tosite" / "vis" / "out" / "rusterpret", "refused, exit 2")
        self.started("Y4a a missing part on the way with .. behind it", site, f"{outer}/missing/../real-cache", "refused: where it ends cannot be told")
        (outer / "dang").symlink_to("missing/../../site/vis/out")
        self.started("Y4b a link whose target has a missing part with .. behind it", site, outer / "dang" / "rusterpret", "refused")
        (outer / "a").symlink_to("b")
        (outer / "b").symlink_to("a")
        self.started("Y6 two links that lead to each other", site, outer / "a" / "rusterpret", "refused, exit 2, named as a path that does not end")
        self.emit({"case": "after the refusals", "outside2_holds": self.holds(outside2), "outer_holds": self.holds(outer), "vis_holds": self.holds(site / "vis"), "vis_deep_holds": self.holds(site / "vis" / "deep")})
        self.started("Y3b the same link to the served folder, then on below a dot name", site, outer / "tosite" / ".cache" / "rusterpret", "started and serves")
        self.emit({"case": "Y3b after", "dot_cache_holds": self.holds(site / ".cache")})
        (outer / "l1").symlink_to("l2")
        (outer / "l2").symlink_to("../outside2")
        self.started("Y5 a chain of two links outside that ends outside", site, outer / "l1" / "chain-cache", "started and serves")
        (outside2 / "deep").mkdir()
        (outer / "hop2").symlink_to(outside2 / "deep")
        self.started("Y7 outer/hop2/../up-cache: hop2 is a link to outside2/deep, so .. leads to outside2 for the system", site, f"{outer}/hop2/../up-cache", "started and serves, the cache in outside2/up-cache as the system walks")
        self.emit({"case": "after the starts", "outside2_holds": self.holds(outside2), "outer_holds": self.holds(outer)})

    def run(self):
        self.root.mkdir(parents=True, exist_ok=True)
        if not self.wanted or "starts" in self.wanted:
            self.starts()
        if not self.wanted or "redirect" in self.wanted:
            self.redirect()
        part = "-".join(sorted(self.wanted)) or "all"
        (self.settings.runs / f"passage-{part}.json").write_text(json.dumps(self.results, ensure_ascii=False, indent=2))


Passage(Settings(sys.argv[1:4]), set(sys.argv[4:])).run()
