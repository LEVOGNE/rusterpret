import sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from inc37 import Inc
i = Inc(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5])
base, site = i.lay('include = ["a.toml"]\n', {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "inner"]\n'})
server, gate, log = i.start(base, site, {"on": False})
def ask(label):
    r = []; i.run_page(r); print(label, " ".join(r[0].split())[:200], flush=True)
ask("start:")
(site / ".cargo/a.toml").write_text('[build]\nrustflags = ["--cfg", "probe"]\n'); ask("a.toml now sets probe:")
(site / ".cargo/a.toml").write_text('include = ["../../outside.toml"]\n'); ask("a.toml now includes outside:")
(site / ".cargo/a.toml").write_text('[build]\nrustflags = ["--cfg", "inner"]\n'); ask("back:")
i.stop(server, gate)
