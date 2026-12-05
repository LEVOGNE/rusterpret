import json
import os
import pathlib
import subprocess
import sys

source = pathlib.Path(__file__).with_name("probe2.py").read_text()
source = source.rsplit("Probe(Settings(sys.argv[1:])).run()", 1)[0]
exec(compile(source, "probe2.py", "exec"))


class Place:
    def __init__(self, settings):
        self.settings = settings
        self.root = settings.runs / "place"
        self.results = []

    def started(self, name, site, cache):
        environment = {
            "PATH": os.environ["PATH"],
            "HOME": os.environ["HOME"],
            "TMPDIR": os.environ["TMPDIR"],
            "RUSTERPRET_CACHE": str(cache),
            "RUSTERPRET_TOKEN": Settings.TOKEN,
        }
        process = subprocess.Popen(
            [str(self.settings.binary), "serve", str(site), "--port", str(Settings.SERVER_PORTS[1]), "--api"],
            env=environment,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            start_new_session=True,
        )
        try:
            _, error = process.communicate(timeout=20)
            outcome = {"exit": process.returncode, "stderr": error.strip()[:300]}
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.communicate()
            outcome = {"exit": "still running after 20 s, its group killed", "stderr": ""}
        result = {"case": name, "cache": str(cache).replace(os.environ["TMPDIR"], "T"), **outcome}
        result["stderr"] = result["stderr"].replace(os.environ["TMPDIR"], "T")
        self.results.append(result)
        print(json.dumps(result, ensure_ascii=False, indent=2), flush=True)

    def run(self):
        self.root.mkdir(parents=True, exist_ok=True)
        site = self.root / "site"
        (site / "inner").mkdir(parents=True, exist_ok=True)
        (site / "index.rs").write_text(Settings.PLAIN)
        link = self.root / "link-into-site"
        if not link.is_symlink():
            link.symlink_to(site / "inner")
        self.started("P1 RUSTERPRET_CACHE is a link that leads into the served folder", site, link)
        self.started("P2 RUSTERPRET_CACHE is a missing folder below such a link", site, link / "not-yet")
        self.started("P3 RUSTERPRET_CACHE is written with .. and ends inside", site, self.root / "elsewhere" / ".." / "site" / "inner2")
        (self.settings.cache / "served-inside-cache").mkdir(parents=True, exist_ok=True)
        (self.settings.cache / "served-inside-cache" / "index.rs").write_text(Settings.PLAIN)
        self.started("P4 the served folder lies inside the cache (control of the reverse direction)", self.settings.cache / "served-inside-cache", self.settings.cache)
        (self.settings.runs / "place.json").write_text(json.dumps(self.results, ensure_ascii=False, indent=2))


Place(Settings(sys.argv[1:])).run()
