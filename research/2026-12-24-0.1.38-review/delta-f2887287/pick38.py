import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from miss38 import *
s = Small(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
off = lambda *names: "".join(f"\n[profile.dev.package.{name}]\noverflow-checks = false\n" for name in names)
libraries, edges = {"m": M, "a": USER, "b": USER}, {"a": ["m"], "b": ["m"]}
calls = ["m::dynamic(100u8).shown()", "a::use_it()", "b::use_it()"]
for folder in (sys.argv[5:] or ("one", "two", "three", "four", "five", "six")):
    for label, profile in (("a off", off("a")), ("b off", off("b"))):
        base = s.work / folder / label.replace(" ", "-")
        site = s.lay(base, libraries, calls, profile, edges)
        native = s.native(base, site)
        answers = []
        for start in range(2):
            server = s.start(base, site); answers.append(s.ask(1)[0]); s.stop(server)
        print(f"folder {folder}, {label}: cargo run {native[0]}; two starts of the server {answers}; {'as cargo run' if answers[0] == native[0] else 'OTHER THAN cargo run'}{'' if answers[0] == answers[1] else '; THE STARTS DIFFER'}", flush=True)
