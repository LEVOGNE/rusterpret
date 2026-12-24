import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38
class Flags(inst38.Inst):
    CONFIG = {}
    def cases(self):
        off, on = {"overflow-checks": "false"}, {"overflow-checks": "true"}
        P = self.profile
        self.CONFIG = {
            "m off in the profile, rustflags -C overflow-checks=on": '[build]\nrustflags = ["-C", "overflow-checks=on"]\n',
            "m on, page off in the profile, rustflags -C overflow-checks=off": '[build]\nrustflags = ["-C", "overflow-checks=off"]\n',
            "m off in the profile, rustflags -C opt-level=3": '[build]\nrustflags = ["-C", "opt-level=3"]\n',
            "opt 3 and m off in the profile, rustflags -C opt-level=0": '[build]\nrustflags = ["-C", "opt-level=0"]\n',
            "m off in the profile, rustflags -C debug-assertions=off": '[build]\nrustflags = ["-C", "debug-assertions=off"]\n',
            "m debug-assertions off (overflow follows), page default": "",
            "page opt 2, m opt 0 and off": "",
            "page opt 3, m opt 1 and off": "",
        }
        return {
            "m off in the profile, rustflags -C overflow-checks=on": P(m=off),
            "m on, page off in the profile, rustflags -C overflow-checks=off": P(dev=off, m=on),
            "m off in the profile, rustflags -C opt-level=3": P(m=off),
            "opt 3 and m off in the profile, rustflags -C opt-level=0": P(dev={"opt-level": 3}, m=off),
            "m off in the profile, rustflags -C debug-assertions=off": P(m=off),
            "m debug-assertions off (overflow follows), page default": P(m={"debug-assertions": "false"}),
            "page opt 2, m opt 0 and off": P(dev={"opt-level": 2}, m={"opt-level": 0, "overflow-checks": "false"}),
            "page opt 3, m opt 1 and off": P(dev={"opt-level": 3}, m={"opt-level": 1, "overflow-checks": "false"}),
        }
    def lay(self, base, profile):
        site = super().lay(base, profile)
        name = [k for k, v in self.cases().items() if v == profile and not (site / ".cargo").exists()]
        return site
    def run(self, only):
        cases = self.cases()
        for slot, (name, profile) in enumerate(cases.items()):
            base = self.work / f"f{slot}"
            site = inst38.Inst.lay(self, base, profile)
            if self.CONFIG[name]:
                (site / ".cargo").mkdir(); (site / ".cargo/config.toml").write_text(self.CONFIG[name])
            native, served = self.native(base, site), self.served(base, site)
            if all(a.startswith("501") for a in served):
                print(f"{name}: REFUSED {served[0][:260]}", flush=True); continue
            differing = [(n, native[n], served[n]) for n in range(len(inst38.CALLS)) if native[n] != served[n]]
            print(f"{name}: {len(inst38.CALLS) - len(differing)} of {len(inst38.CALLS)} as cargo run", flush=True)
            for n, want, got in differing[:6]:
                print(f"   DIFFERENT call {n} `{inst38.CALLS[n]}`: cargo run {want}, served {got[:120]}", flush=True)
            if len(differing) > 6: print(f"   and {len(differing) - 6} more")
if __name__ == "__main__":
    Flags(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run([])
