import json
import os
import re
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Again:
    CRATES = {
        "homey": 'pub fn v() -> String { format!("{:?}", option_env!("HOME")) }\n',
        "pathy": 'pub fn v() -> String { format!("{:?}", option_env!("PATH")) }\n',
        "tmpy": 'pub fn v() -> String { format!("{:?}", option_env!("TMPDIR")) }\n',
        "multi": 'pub fn v() -> String { format!("{:?} {:?} {:?}", option_env!("HOME"), option_env!("NOT_SET_ANYWHERE"), option_env!("SECRET_PROBE")) }\n',
        "icy": 'pub fn v() -> String { format!("{:?}", option_env!("RUSTC_ICE")) }\n',
        "spoken": 'pub fn v() -> String { format!("{} {}", env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_DESCRIPTION")) }\n',
        "plainy": 'pub fn v() -> String { String::from("plain-1") }\n',
        "top": "pub fn v() -> String { homey::v() }\n",
    }
    PAGE = 'pub fn run(x: i32) -> String {\n    format!("{x} homey={} pathy={} tmpy={} multi={} icy={} spoken={} plainy={} top={}", homey::v(), pathy::v(), tmpy::v(), multi::v(), icy::v(), spoken::v(), plainy::v(), top::v())\n}\n'

    def __init__(self, work, binary, port, out, mode="api"):
        self.rig = Rig(work, binary, port, api=mode == "api").fresh()
        self.out = Path(out)
        self.mark = self.rig.work / "mark"
        self.lines = []

    def recompiled(self):
        names = []
        for found in self.rig.cache.rglob("lib*.rmeta"):
            if "/crates/" in str(found) and found.stat().st_mtime > self.mark.stat().st_mtime:
                names.append(re.sub(r"^lib|-[0-9a-f]+\.rmeta$", "", found.name))
        return " ".join(sorted(set(names))) or "nothing"

    def step(self, label, change=None):
        self.mark.write_text("")
        time.sleep(0.05)
        if change:
            change()
        status, body = self.rig.run(1)
        try:
            inner = json.loads(body)
            short = f"{inner.get('status')} {inner.get('body', '')[:400]}"
        except ValueError:
            short = f"{status} {body[:400]}"
        times = re.findall(r"prepared the dependencies of .* in (\d+) ms", self.rig.log.read_text())
        line = f"{label}\tprepared {len(times)}x, last {times[-1] if times else '-'} ms\trecompiled: {self.recompiled()}\t{short.replace(str(self.rig.work), '<work>')}"
        self.lines.append(line)
        print(line, flush=True)

    def edit(self, text):
        return lambda: open(self.rig.site / "Cargo.toml", "a").write(text)

    def main(self):
        rig = self.rig
        for name, source in self.CRATES.items():
            rig.crate(name, {"src/lib.rs": source}, dependencies='homey = "=0.1.0"\n' if name == "top" else "", manifest='description = "first"' if name == "spoken" else "")
        rig.page(self.PAGE, list(self.CRATES), graph={"top": ["homey"]})
        vendor = rig.home / "vendor"
        for round in (1, 2, 3):
            self.mark.write_text("")
            time.sleep(0.05)
            rig.start()
            try:
                self.step(f"start {round}")
                self.step(f"start {round}, again")
                self.step(f"start {round}, Cargo.toml 1", self.edit(f"# {round} a\n"))
                self.step(f"start {round}, Cargo.toml 2", self.edit(f"# {round} b\n"))
                if round == 2:
                    self.step("source of plainy changed", lambda: (vendor / "plainy-0.1.0" / "src" / "lib.rs").write_text(self.CRATES["plainy"].replace("plain-1", "plain-2")))
                    self.step("then Cargo.toml", self.edit("# after plainy\n"))
                    self.step("description of spoken changed", lambda: (vendor / "spoken-0.1.0" / "Cargo.toml").write_text((vendor / "spoken-0.1.0" / "Cargo.toml").read_text().replace("first", "second")))
                    self.step("then Cargo.toml", self.edit("# after spoken\n"))
                    self.step("source of homey changed", lambda: (vendor / "homey-0.1.0" / "src" / "lib.rs").write_text(self.CRATES["homey"].replace("{:?}", "changed {:?}")))
                    self.step("then Cargo.toml", self.edit("# after homey\n"))
            finally:
                print(rig.stop())
        self.out.write_text("\n".join(self.lines) + "\n")


Again(*sys.argv[1:6]).main()
