import os, pathlib, subprocess, sys


class Forcing:
    NAME = "an_analysis_process_whose_server_was_killed_ends_before_it_writes_its_seed"

    def __init__(self, root, rounds):
        self.root = pathlib.Path(root)
        self.rounds = rounds
        cache = self.root / "target" / "tmp" / "cache"
        self.shared = next(p for p in sorted(cache.iterdir()) if p.name.startswith("0.1.45-") and not p.name.endswith("-placed") and "-for-" not in p.name and (p / "ready").exists())

    def churn(self):
        code = "import os,sys\nbase=sys.argv[1]\nwhile True:\n    for i in range(200):\n        os.makedirs(f'{base}/vanish-{i}/inner', exist_ok=True)\n    for i in range(200):\n        os.rmdir(f'{base}/vanish-{i}/inner')\n        os.rmdir(f'{base}/vanish-{i}')\n"
        return subprocess.Popen([sys.executable, "-I", "-c", code, str(self.shared)])

    def run(self):
        churn = self.churn()
        red = 0
        try:
            for number in range(self.rounds):
                done = subprocess.run(["cargo", "test", "--test", "acceptance", "--", "--exact", self.NAME], cwd=self.root, capture_output=True, text=True)
                text = done.stdout + done.stderr
                line = next((line for line in text.splitlines() if "panicked at" in line or line.startswith("a folder") or line.startswith("a size")), "")
                result = next((line for line in text.splitlines() if line.startswith("test result")), "no result")
                red += done.returncode != 0
                print(number, result, line[-80:], flush=True)
        finally:
            churn.kill()
            churn.wait()
            for i in range(200):
                for path in (self.shared / f"vanish-{i}" / "inner", self.shared / f"vanish-{i}"):
                    if path.is_dir():
                        os.rmdir(path)
        print(f"red {red} of {self.rounds}", flush=True)


Forcing(sys.argv[1], int(sys.argv[2])).run()
