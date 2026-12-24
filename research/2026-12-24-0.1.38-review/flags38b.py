import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38, flags38
class F(flags38.Flags):
    def cases(self):
        off, on = {"overflow-checks": "false"}, {"overflow-checks": "true"}
        P = self.profile
        self.CONFIG = {
            "all deps off in the profile, rustflags -C overflow-checks=on": '[build]\nrustflags = ["-C", "overflow-checks=on"]\n',
            "page off and deps on in the profile, rustflags -C overflow-checks=off": '[build]\nrustflags = ["-C", "overflow-checks=off"]\n',
            "all deps off in the profile, rustflags -C debug-assertions=off": '[build]\nrustflags = ["-C", "debug-assertions=off"]\n',
            "all deps off in the profile, no flags (control)": "",
        }
        return {
            "all deps off in the profile, rustflags -C overflow-checks=on": P(star=off),
            "page off and deps on in the profile, rustflags -C overflow-checks=off": P(dev=off, star=on),
            "all deps off in the profile, rustflags -C debug-assertions=off": P(star=off),
            "all deps off in the profile, no flags (control)": P(star=off),
        }
if __name__ == "__main__":
    F(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run([])
