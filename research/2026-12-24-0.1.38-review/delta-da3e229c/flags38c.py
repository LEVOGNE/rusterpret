import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import inst38
HOST = "x86_64-unknown-linux-gnu"
class F(inst38.Inst):
    EXTRA = {}
    def environment(self, base):
        env = super().environment(base)
        env.update(self.EXTRA)
        return env
    def run(self, only):
        off, on = {"overflow-checks": "false"}, {"overflow-checks": "true"}
        P = self.profile
        deps_off, page_off = P(star=off), P(dev=off, star=on)
        b = lambda flags: f'[build]\nrustflags = {flags}\n'
        cases = [
            ("deps off, RUSTFLAGS=-C overflow-checks=on", deps_off, "", {"RUSTFLAGS": "-C overflow-checks=on"}),
            ("page off deps on, RUSTFLAGS=-Coverflow-checks=off", page_off, "", {"RUSTFLAGS": "-Coverflow-checks=off"}),
            ("deps off, CARGO_ENCODED_RUSTFLAGS -C overflow-checks=on", deps_off, "", {"CARGO_ENCODED_RUSTFLAGS": "-C\x1foverflow-checks=on"}),
            ("deps off, config -Coverflow-checks=on in one word", deps_off, b('["-Coverflow-checks=on"]'), {}),
            ("deps off, config -C overflow-checks without a value", deps_off, b('["-C", "overflow-checks"]'), {}),
            ("deps off, config on then off", deps_off, b('["-C", "overflow-checks=on", "-C", "overflow-checks=off"]'), {}),
            ("deps off, config off then on", deps_off, b('["-C", "overflow-checks=off", "-C", "overflow-checks=on"]'), {}),
            ("deps off, config on, RUSTFLAGS off", deps_off, b('["-C", "overflow-checks=on"]'), {"RUSTFLAGS": "-C overflow-checks=off"}),
            ("deps off, config on, RUSTFLAGS only a cfg", deps_off, b('["-C", "overflow-checks=on"]'), {"RUSTFLAGS": "--cfg one"}),
            ("deps off, config -Coverflow-checks without a value in one word", deps_off, b('["-Coverflow-checks"]'), {}),
            ("deps off, config --codegen=overflow-checks=on", deps_off, b('["--codegen=overflow-checks=on"]'), {}),
            ("deps off, config --codegen overflow-checks=on", deps_off, b('["--codegen", "overflow-checks=on"]'), {}),
            ("deps off, config --codegen overflow-checks without a value", deps_off, b('["--codegen", "overflow-checks"]'), {}),
            ("deps off, config -C overflow-checks=yes", deps_off, b('["-C", "overflow-checks=yes"]'), {}),
            ("deps off, config -C debug-assertions without a value", deps_off, b('["-C", "debug-assertions"]'), {}),
            ("page off deps on, config -C overflow-checks=no", page_off, b('["-C", "overflow-checks=no"]'), {}),
            ("deps off, target.<triple>.rustflags on", deps_off, f'[target.{HOST}]\nrustflags = ["-C", "overflow-checks=on"]\n', {}),
            ("deps off, target.'cfg(unix)'.rustflags on", deps_off, '[target.\'cfg(unix)\']\nrustflags = ["-C", "overflow-checks=on"]\n', {}),
            ("deps off, target.'cfg(windows)'.rustflags on (does not apply)", deps_off, '[target.\'cfg(windows)\']\nrustflags = ["-C", "overflow-checks=on"]\n', {}),
            ("deps off, a cfg whose value is the word overflow-checks", deps_off, b('["--cfg", "feature=\\"overflow-checks\\""]'), {}),
            ("deps off, a cfg whose value is the word debug-assertions", deps_off, b('["--cfg", "feature=\\"debug-assertions\\""]'), {}),
            ("deps off, profile.dev.rustflags on", deps_off + '\n[profile.dev]\nrustflags = ["-C", "overflow-checks=on"]\n', "", {}),
            ("deps off, config -C debug-assertions=off", deps_off, b('["-C", "debug-assertions=off"]'), {}),
            ("uniform, config -C overflow-checks=off", "", b('["-C", "overflow-checks=off"]'), {}),
        ]
        for slot, (name, profile, config, extra) in enumerate(cases):
            if only and not any(o in name for o in only):
                continue
            F.EXTRA = extra
            base = self.work / f"g{slot}"
            site = self.lay(base, profile)
            if config:
                (site / ".cargo").mkdir(); (site / ".cargo/config.toml").write_text(config)
            native, served = self.native(base, site), self.served(base, site)
            F.EXTRA = {}
            if len(native) != len(inst38.CALLS):
                print(f"{name}: native {native[0][-160:]} | served {served[0][:160]}", flush=True); continue
            if all(a.startswith("501") for a in served):
                print(f"{name}: REFUSED {served[0][60:300]}", flush=True); continue
            differing = [(n, native[n], served[n]) for n in range(len(inst38.CALLS)) if native[n] != served[n]]
            print(f"{name}: {len(inst38.CALLS) - len(differing)} of {len(inst38.CALLS)} as cargo run" + ("" if not differing else f"  WRONG e.g. call {differing[0][0]} `{inst38.CALLS[differing[0][0]]}`: cargo run {differing[0][1]}, served {differing[0][2][:80]}"), flush=True)
if __name__ == "__main__":
    F(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]).run(sys.argv[5:])
