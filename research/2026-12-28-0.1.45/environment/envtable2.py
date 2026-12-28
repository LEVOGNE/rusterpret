import os
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, os.environ["TMPDIR"])
from envtable import Seen


class Each(Seen):
    def pages(self, site):
        site.mkdir(parents=True, exist_ok=True)
        for at, name in enumerate(self.NAMES):
            (site / f"v{at}.rs").write_text(f'pub fn run() -> String {{\n    match option_env!("{name}") {{\n        Some(_) => String::from("set"),\n        None => String::from("-"),\n    }}\n}}\n')

    def asked(self, site, environment, options):
        log = site.parent / f"serve{len(options)}.log"
        with log.open("w") as out:
            child = subprocess.Popen([self.binary, "serve", ".", "--port", str(self.PORT), *options], cwd=site, stdout=out, stderr=subprocess.STDOUT,
                                     env=dict(environment, RUSTERPRET_CACHE=str(self.work / "cache"), RUSTERPRET_TOKEN="tok"))
        try:
            deadline = time.time() + 300
            while time.time() < deadline and "http://" not in log.read_text() and child.poll() is None:
                time.sleep(0.1)
            found = {}
            for at, name in enumerate(self.NAMES):
                told = subprocess.run(["curl", "-sS", "-m", "120", "-w", "\n%{http_code}", f"http://127.0.0.1:{self.PORT}/v{at}"], capture_output=True, text=True).stdout
                body, status = told.rsplit("\n", 1)
                found[name] = body.strip() if status == "200" else status
            return found
        finally:
            child.terminate()
            child.wait()

    def all(self):
        version = subprocess.run([self.binary, "--version"], capture_output=True, text=True).stdout.strip()
        print(version, "; cells: set / - / status of a refusal")
        for filled in (False, True):
            name = f"each-{'filled' if filled else 'empty'}"
            project = self.laid(f"native-{name}", True)
            site = self.work / name / "pages"
            self.pages(site)
            environment = self.environment(filled, site)
            native = self.read(self.native(project, environment))[0]
            columns = {"native": native}
            for label, options in (("plain", []), ("api", ["--api"]), ("plain+memory", ["--analysis-memory", "4096"]), ("api+memory", ["--api", "--analysis-memory", "4096"])):
                columns[label] = self.asked(site, environment, options)
            print(f"\n== server environment {'filled' if filled else 'empty'}; native is cargo run in the same environment")
            print(f"{'variable':28}" + "".join(f"{label:14}" for label in columns))
            for variable in self.NAMES:
                print(f"{variable:28}" + "".join(f"{columns[label].get(variable, '?'):14}" for label in columns))
            sys.stdout.flush()


if __name__ == "__main__":
    Each(sys.argv[1], sys.argv[2]).all()
