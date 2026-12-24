import os, sys, json, subprocess, time, signal, urllib.request
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from inc37 import Inc
i = Inc(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5])
def run(label, config, files, home=None, via_link=False):
    base, site = i.lay(config, files)
    os.symlink(site, base / "lnk")
    if home:
        (base / "home/config.toml").write_text(home.replace("LNK", str(base / "lnk")).replace("SITE", str(site)))
    armed = {"on": False}
    server, gate, log = i.start(base, (base / "lnk") if via_link else site, armed)
    r = []; i.run_page(r); i.stop(server, gate)
    print(label + ":", " ".join(r[0].split())[:220], flush=True)
inside = {".cargo/a.toml": '[build]\nrustflags = ["--cfg", "probe"]\n'}
run("served through a link, include inside", 'include = ["a.toml"]\n', inside, via_link=True)
run("home includes the site by its real path", "", {"inner.toml": '[build]\nrustflags = ["--cfg", "probe"]\n'}, 'include = ["SITE/inner.toml"]\n')
run("home includes the site through a link prefix", "", {"inner.toml": '[build]\nrustflags = ["--cfg", "probe"]\n'}, 'include = ["LNK/inner.toml"]\n')
run("home includes the site with a .. path", "", {"inner.toml": '[build]\nrustflags = ["--cfg", "probe"]\n'}, 'include = ["SITE/sub/../inner.toml"]\n')
run("include with a doubled slash inside", 'include = ["sub//a.toml"]\n', {".cargo/sub/a.toml": '[build]\nrustflags = ["--cfg", "probe"]\n'})
