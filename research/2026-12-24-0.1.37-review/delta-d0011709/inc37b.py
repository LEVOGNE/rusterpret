import os, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from inc37 import Inc
class More(Inc):
    def run(self, only):
        def tool(base, name):
            marker = base / f"{name}-ran"
            script = base / name
            script.write_text(f'#!/bin/sh\ntouch "{marker}"\nexec "$@"\n')
            script.chmod(0o755)
            return script, marker
        def wrapper(b, s):
            script, _ = tool(b, "wrap")
            (s / ".cargo/a.toml").write_text(f'[build]\nrustc-wrapper = "{script}"\nrustc-workspace-wrapper = "{script}"\n')
        def linker(b, s):
            script, _ = tool(b, "link")
            (s / ".cargo/a.toml").write_text(f'[target.x86_64-unknown-linux-gnu]\nlinker = "{script}"\nrunner = "{script}"\n')
        def rustc(b, s):
            script, _ = tool(b, "rustc")
            (s / ".cargo/a.toml").write_text(f'[build]\nrustc = "{script}"\nrustdoc = "{script}"\n')
        inside = {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'}
        for label, swap in (("swapped for a wrapper script", wrapper), ("swapped for a linker and runner script", linker), ("swapped for rustc and rustdoc", rustc)):
            self.case(label, 'include = ["a.toml"]\n', inside, swap)
            base = self.work / f"i{self.count}"
            print("   ran:", [p.name for p in base.glob("*-ran")], flush=True)
        base, site = self.lay("", {"inner.toml": 'include = ["../outside.toml"]\n'})
        armed = {"on": False}
        server, gate, log = self.start(base, site, armed, 'include = ["../site/inner.toml"]\n')
        r = []
        self.run_page(r)
        self.stop(server, gate)
        print("home includes a file inside, which includes outside with ..:", " ".join(r[0].split())[:250])
if __name__ == "__main__":
    More(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]).run([])
