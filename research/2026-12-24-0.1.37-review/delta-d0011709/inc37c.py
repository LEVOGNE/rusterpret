import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from inc37 import Inc
class Un(Inc):
    def run(self, only):
        inside = {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n', ".cargo/new.toml": '[build]\nrustflags = ["--cfg", "probe"]\n'}
        self.case("content swapped for an include of a regular file inside that was not included before", 'include = ["a.toml"]\n', inside, lambda b, s: (s / ".cargo/a.toml").write_text('include = ["new.toml"]\n'))
if __name__ == "__main__":
    Un(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]).run([])
