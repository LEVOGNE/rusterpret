import sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from inc37 import Inc
class Stale(Inc):
    def run(self, only):
        orig = '[build]\nrustflags = ["--cfg", "inner"]\n'
        def back(b, s):
            time.sleep(3)
            (s / ".cargo/a.toml").write_text(orig)
        for api in (True,):
            self.case("swapped to probe while cargo waits, the original back afterwards", 'include = ["a.toml"]\n', {".cargo/a.toml": orig}, lambda b, s: (s / ".cargo/a.toml").write_text('[build]\nrustflags = ["--cfg", "probe"]\n'), None, back)
            self.case("config.toml itself swapped to probe while cargo waits, the original back afterwards", '[build]\nrustflags = ["--cfg", "inner"]\n', {}, lambda b, s: (s / ".cargo/config.toml").write_text('[build]\nrustflags = ["--cfg", "probe"]\n'), None, lambda b, s: (time.sleep(3), (s / ".cargo/config.toml").write_text('[build]\nrustflags = ["--cfg", "inner"]\n')))
if __name__ == "__main__":
    Stale(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]).run([])
