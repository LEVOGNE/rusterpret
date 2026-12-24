import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38
class F(inst38.Inst):
    def run(self, only):
        off, on = {"overflow-checks": "false"}, {"overflow-checks": "true"}
        P = self.profile
        b = lambda *words: "[build]\nrustflags = [" + ", ".join(f'"{w}"' for w in words) + "]\n"
        da = lambda v: b("-C", f"debug-assertions={v}")
        deps_off, page_off = P(star=off), P(dev=off, star=on)
        cases = [
            ("uniform; flags debug-assertions=off", "", da("off")),
            ("deps off; flags debug-assertions=off", deps_off, da("off")),
            ("deps off; flags debug-assertions=on", deps_off, da("on")),
            ("page off, deps on; flags debug-assertions=off", page_off, da("off")),
            ("page off, deps on; flags debug-assertions=on", page_off, da("on")),
            ("dev debug-assertions false, m overflow on; no flags", P(dev={"debug-assertions": "false"}, m=on), ""),
            ("dev debug-assertions false, m overflow on; flags debug-assertions=on", P(dev={"debug-assertions": "false"}, m=on), da("on")),
            ("dev debug-assertions false, m overflow false; flags debug-assertions without a value", P(dev={"debug-assertions": "false"}, m=off), b("-C", "debug-assertions")),
            ("m debug-assertions false; flags debug-assertions=on", P(m={"debug-assertions": "false"}), da("on")),
            ("m debug-assertions false; flags debug-assertions=off", P(m={"debug-assertions": "false"}), da("off")),
            ("m debug-assertions false and overflow on; flags debug-assertions=off", P(m={"debug-assertions": "false", "overflow-checks": "true"}), da("off")),
            ("opt 3, m off; flags debug-assertions=off", P(dev={"opt-level": 3}, m=off), da("off")),
            ("opt 3, m off; flags debug-assertions=on", P(dev={"opt-level": 3}, m=off), da("on")),
            ("opt 3 and dev debug-assertions false, m overflow on; flags debug-assertions=on", P(dev={"opt-level": 3, "debug-assertions": "false"}, m=on), da("on")),
            ("deps off; flags debug-assertions=off then overflow-checks=on", deps_off, b("-C", "debug-assertions=off", "-C", "overflow-checks=on")),
            ("deps off; flags overflow-checks=on then debug-assertions=off", deps_off, b("-C", "overflow-checks=on", "-C", "debug-assertions=off")),
            ("page off, deps on; flags debug-assertions=on then off", page_off, b("-C", "debug-assertions=on", "-Cdebug-assertions=off")),
            ("page off, deps on; flags debug-assertions=off then on", page_off, b("-Cdebug-assertions=off", "--codegen", "debug-assertions=on")),
        ]
        for v in ("n", "no", "false", "y", "yes", "true", "maybe"):
            cases.append((f"page off, deps on; flags debug-assertions={v}", page_off, da(v)))
        for words in (("-C", "overflow-checks"), ("-Coverflow-checks",), ("--codegen", "overflow-checks"), ("--codegen=overflow-checks",), ("--codegen=overflow-checks=yes",)):
            cases.append((f"deps off; flags {' '.join(words)}", deps_off, b(*words)))
        for v in ("y", "true", "on", "yes"):
            cases.append((f"deps off; flags -C overflow-checks={v}", deps_off, b("-C", f"overflow-checks={v}")))
        for v in ("n", "false", "off", "no", "maybe"):
            cases.append((f"page off, deps on; flags -Coverflow-checks={v}", page_off, b(f"-Coverflow-checks={v}")))
        good = True
        for slot, (name, profile, config) in enumerate(cases):
            if only and not any(o in name for o in only):
                continue
            base = self.work / f"h{slot}"
            site = self.lay(base, profile)
            if config:
                (site / ".cargo").mkdir(); (site / ".cargo/config.toml").write_text(config)
            native, served = self.native(base, site), self.served(base, site)
            if len(native) != len(inst38.CALLS):
                print(f"{name}: cargo run fails ({native[0].splitlines()[0][-90:] if native else ''}); served {served[0][:110]}", flush=True); continue
            if all(a.startswith("501") for a in served):
                print(f"{name}: REFUSED {served[0][60:240]}", flush=True); continue
            differing = [(n, native[n], served[n]) for n in range(len(inst38.CALLS)) if native[n] != served[n]]
            kinds = f"{native.count('panic')} panic natively"
            print(f"{name}: {len(inst38.CALLS) - len(differing)} of {len(inst38.CALLS)} ({kinds})" + ("" if not differing else f"  WRONG e.g. call {differing[0][0]} `{inst38.CALLS[differing[0][0]]}`: cargo run {differing[0][1]}, served {differing[0][2][:80]}"), flush=True)
if __name__ == "__main__":
    F(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run(sys.argv[5:])
