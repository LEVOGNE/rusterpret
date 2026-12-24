import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from miss38 import *
s = Small(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4])
off = lambda *names: "".join(f"\n[profile.dev.package.{name}]\noverflow-checks = false\n" for name in names)
pageoff = lambda name: f"\n[profile.dev]\noverflow-checks = false\n\n[profile.dev.package.{name}]\noverflow-checks = true\n"
libraries, edges = {"m": M, "a": USER, "b": USER}, {"a": ["m"], "b": ["m"]}
slot = 0
for call in ("m::mk(100u8)(black_box(200))", "m::fp::<u8>()(black_box(100))", "m::dynamic(100u8).shown()", "m::quiet(black_box(7u8)).0"):
    for label, profile in (("a off", off("a")), ("b off", off("b")), ("page off, a on", pageoff("a")), ("page off, b on", pageoff("b"))):
        slot += 1
        s.compare(f"only `{call}`: {label}", s.work / f"s{slot}", libraries, [call, "a::use_it()", "b::use_it()"], profile, edges)
