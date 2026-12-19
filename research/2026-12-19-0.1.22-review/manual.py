import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-17-0.1.22" / "matrix"))
from matrix import Case, Crate, Probe, Vendor
from workspace import Shape


class Bench(Probe):
    BASE_PORT = 29592

    def __init__(self, program, work):
        super().__init__(program, work, [])
        self.case = Case("manual", {}, ("", ""))

    def begin(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        Vendor.lay(self.vendor)
        self.home.mkdir(parents=True)
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.vendor}"\n')

    def answer(self, port, limit):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/", timeout=limit) as reply:
                return reply.status, "", reply.read().decode()
        except urllib.error.HTTPError as error:
            return error.code, error.headers.get("X-Rusterpret-Error"), error.read().decode()
        except Exception as error:
            return 0, "no answer", str(error)

    def asked(self, site, way, log, limit=120):
        port = self.BASE_PORT
        child = self.serve(site, way, self.case, port, log)
        started = time.monotonic()
        reply = self.answer(port, limit)
        took = time.monotonic() - started
        self.stop(child)
        return reply, took


class Oracle(Bench):
    @staticmethod
    def site(members, more=""):
        files = Shape.root(Shape.top(members, more=more))
        files |= Crate.local("a", "a", Shape.ONE)
        return files

    def variants(self):
        site = Oracle.site
        hidden = Crate.local(".hid/secret", "secret", Shape.ONE)
        with_path = Crate.local("a", "a", Shape.ONE, '\n[dependencies]\nlib = { path = "../.hid/lib" }\n')
        return [
            ("[.]hid, and .hid is a folder", site(["a", "[.]hid"]) | {".hid/keep.txt": "x"}),
            ("[.]hid, and .hid is not there", site(["a", "[.]hid"])),
            ("[.]hid, and .hid is a file", site(["a", "[.]hid"]) | {".hid": "x"}),
            ("?hid, and .hid is a folder", site(["a", "?hid"]) | {".hid/keep.txt": "x"}),
            ("?hid, and .hid is not there", site(["a", "?hid"])),
            ("[.]hid/*, and .hid/secret is a package", site(["a", "[.]hid/*"]) | hidden),
            ("[.]hid/*, and .hid is empty but for a file", site(["a", "[.]hid/*"]) | {".hid/keep.txt": "x"}),
            ("[.]hid/*, and .hid is not there", site(["a", "[.]hid/*"])),
            (".hid/s*, and .hid/secret is a package", site(["a", ".hid/s*"]) | hidden),
            (".hid/s*, and .hid/other is a package", site(["a", ".hid/s*"]) | Crate.local(".hid/other", "secret", Shape.ONE)),
            (".hid/s*, and .hid is not there", site(["a", ".hid/s*"])),
            (".hid/secret, and it is a package", site(["a", ".hid/secret"]) | hidden),
            (".hid/secret, and its manifest is broken", site(["a", ".hid/secret"]) | {".hid/secret/Cargo.toml": "no manifest\n"}),
            (".hid/secret, and .hid is not there", site(["a", ".hid/secret"])),
            ("default-members [.]hid/*, and .hid/secret is a package", site(["a"], more='default-members = [".", "[.]hid/*"]\n') | hidden),
            ("default-members [.]hid/*, and .hid is not there", site(["a"], more='default-members = [".", "[.]hid/*"]\n')),
            ("a path dependency of a member into .hid, and it is a package", site(["a"]) | with_path | Crate.local(".hid/lib", "lib", Shape.ONE)),
            ("a path dependency of a member into .hid, and it is not there", site(["a"]) | with_path),
            ("exclude .hid and a pattern *, and .hid is a package", site(["*"], more='exclude = [".hid", "src"]\n') | Crate.local(".hid", "secret", Shape.ONE)),
            ("exclude .hid and a pattern *, and .hid is not there", site(["*"], more='exclude = [".hid", "src"]\n')),
        ]

    def run(self):
        self.begin()
        for number, (name, files) in enumerate(self.variants(), 1):
            folder = self.work / f"oracle-{number:02d}"
            self.lay(folder / "site", files)
            (status, kind, body), took = self.asked(folder / "site", "interface", folder / "server.log")
            (folder / "body.txt").write_text(body)
            mark = hashlib.sha256(body.replace(str(folder), "FOLDER").encode()).hexdigest()[:12]
            lock = (folder / "site/Cargo.lock").exists()
            print(f"{number:02d} {status} {kind} body {mark} lock {lock} {took:.1f}s | {name}", flush=True)
            first = next((line for line in body.splitlines()[1:] if line.strip()), body[:160])
            print(f"     {first[:200]}", flush=True)


class Stall(Bench):
    def run(self, stars, length):
        self.begin()
        pattern = "*a" * stars + "*b"
        for way in ("native", "plain"):
            folder = self.work / f"stall-{way}"
            files = Shape.root(Shape.top(["a", pattern]))
            files |= Crate.local("a", "a", Shape.ONE)
            files |= Crate.local("aab", "aab", Shape.ONE)
            files["a" * length] = "x"
            self.lay(folder / "site", files)
        started = time.monotonic()
        native = self.native(self.work / "stall-native/site", self.case, "before")
        print(f"native {native!r} in {time.monotonic() - started:.1f}s, pattern {pattern}, a file of {length} letters", flush=True)
        folder = self.work / "stall-plain"
        (status, kind, body), took = self.asked(folder / "site", "plain", folder / "server.log", limit=90)
        print(f"served {status} {kind} in {took:.1f}s: {body.strip()[:200]!r}", flush=True)


class Deeper(Oracle):
    BASE_PORT = 29596

    def variants(self):
        site = Oracle.site
        hidden = Crate.local(".hid/secret", "secret", Shape.ONE)
        return [
            ("[.]hid/secret, and it is a package", site(["a", "[.]hid/secret"]) | hidden),
            ("[.]hid/secret, and .hid holds another name", site(["a", "[.]hid/secret"]) | {".hid/other/keep.txt": "x"}),
            ("[.]hid/secret, and .hid/secret is a file", site(["a", "[.]hid/secret"]) | {".hid/secret": "x"}),
            ("[.]hid/secret, and .hid is not there", site(["a", "[.]hid/secret"])),
            ("[.]hid/deep/er/name, and it is a file", site(["a", "[.]hid/deep/er/name"]) | {".hid/deep/er/name": "x"}),
            ("[.]hid/deep/er/name, and only .hid/deep/er is there", site(["a", "[.]hid/deep/er/name"]) | {".hid/deep/er/keep": "x"}),
            ("?/.hid/secret, and a/.hid/secret is a file", site(["a", "?/.hid/secret"]) | {"a/.hid/secret": "x"}),
            ("?/.hid/secret, and a/.hid holds another name", site(["a", "?/.hid/secret"]) | {"a/.hid/other": "x"}),
            ("exclude [.]hid/secret has no pattern, members * and exclude of the rest, .hid a package", site(["a", "?hid"], more='exclude = [".hid"]\n') | Crate.local(".hid", "secret", Shape.ONE)),
            ("members ?hid and exclude .hid, and .hid is not there", site(["a", "?hid"], more='exclude = [".hid"]\n')),
        ]


class Cached(Bench):
    BASE_PORT = 29598

    def run(self):
        self.begin()
        folder = self.work / "cached"
        files = Shape.root(Shape.top(["a", "cache/*/crates/*/manifests/*"]))
        files |= Crate.local("a", "a", Shape.ONE)
        for way in ("native", "plain", "interface"):
            self.lay(folder / way / "site", files)
        print(f"native {self.native(folder / 'native/site', self.case, 'before')!r}", flush=True)
        for way in ("plain", "interface"):
            self.cache = folder / way / "site" / "cache"
            for attempt in (1, 2, 3):
                (status, kind, body), took = self.asked(folder / way / "site", way, folder / f"{way}-{attempt}.log")
                first = next((line for line in body.splitlines()[1:] if line.strip()), body[:200])
                lock = (folder / way / "site/Cargo.lock").exists()
                print(f"{way} start {attempt}: {status} {kind} lock {lock} {took:.1f}s {first.strip()[:220]!r}", flush=True)


class Forms(Bench):
    BASE_PORT = 29596
    FORMS = [
        "[!]]hid", "[+-/]hid", "[.-.]hid", "[!a]hid", "[\u00e9.]hid", "[a-]hid", "[]hid", "[!]hid", "[!", "[", "[]", "[]]hid", "[!]hid]",
        "a*/[.]hid", "a*/.hid/secret", "[a]/../[.]hid", "[a-z]/.hid", "a/../.hid/*", "[a-z]*/../.hid/secret", ".hid/secret", ".hid", "./.hid/secret",
        "[.]hid/secret", "?hid/secret", "*/secret", "[a-z]*/[!x]hid/secret", "\u00e9*/.hid",
    ]
    STATES = {
        "nothing": {},
        "an empty folder": {".hid/keep/x": "x"},
        "a package": Crate.local(".hid/secret", "secret", Shape.ONE),
        "a file below": {".hid/secret": "x"},
        "a file": {".hid": "x"},
        "a package itself": Crate.local(".hid", "secret", Shape.ONE),
        "below a": Crate.local("a/.hid/secret", "secret", Shape.ONE),
    }

    def run(self, way):
        import re
        self.begin()
        for number, form in enumerate(self.FORMS, 1):
            seen = {}
            for state, more in self.STATES.items():
                for source in ("members", "exclude", "default-members"):
                    folder = self.work / f"form-{number:02d}" / source / state.replace(" ", "-")
                    listed = ["a", form] if source == "members" else ["a"]
                    extra = "" if source == "members" else f'{source} = [".", {json.dumps(form)}]\n' if source == "default-members" else f'{source} = [{json.dumps(form)}]\n'
                    self.lay(folder / "site", Oracle.site(listed, more=extra) | more)
                    (status, kind, body), took = self.asked(folder / "site", way, folder / "server.log")
                    body = re.sub(r"crates/[0-9a-f]{16}", "crates/H", body.replace(str(folder), "F"))
                    lock = (folder / "site/Cargo.lock").exists()
                    seen.setdefault(source, {})[state] = (status, kind, hashlib.sha256(body.encode()).hexdigest()[:8], lock)
            for source, states in seen.items():
                kinds = sorted(set(states.values()))
                verdict = "one answer" if len(kinds) == 1 else "ANSWERS DIFFER"
                print(f"{number:02d} {source:15s} {verdict:14s} {form!r}: " + (str(kinds[0]) if len(kinds) == 1 else "; ".join(f"{state}={value[0]}/{value[2]}/{value[3]}" for state, value in states.items())), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "oracle":
        Oracle(sys.argv[2], sys.argv[3]).run()
    if sys.argv[1] == "stall":
        Stall(sys.argv[2], sys.argv[3]).run(int(sys.argv[4]), int(sys.argv[5]))
    if sys.argv[1] == "deeper":
        Deeper(sys.argv[2], sys.argv[3]).run()
    if sys.argv[1] == "cached":
        Cached(sys.argv[2], sys.argv[3]).run()
    if sys.argv[1] == "forms":
        Forms(sys.argv[2], sys.argv[3]).run(sys.argv[4])
