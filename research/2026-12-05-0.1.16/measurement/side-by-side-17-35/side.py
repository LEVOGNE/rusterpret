import os
import statistics
import sys
import tempfile
import time
from pathlib import Path

sys.dont_write_bytecode = True
tree, older, newer, port, rounds = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
sys.path.insert(0, str(tree))
import measure

pages = (("small", tree / "examples/calculator.rs", {}), ("large", tree / "tests/programs/abstractions.rs", {"x": 7}))
cache = tree / "target/tmp/cache"
for round in range(1, rounds + 1):
    for label, binary in (("0.1.15", older), ("0.1.16", newer)):
        folder = Path(tempfile.mkdtemp(dir=os.environ["TMPDIR"], prefix=f"side-{label}-"))
        for page, source, _ in pages:
            (folder / f"{page}.rs").write_text(source.read_text())
        load = os.getloadavg()[0]
        with measure.Interface(binary, folder, port, cache) as interface:
            for page, source, values in pages:
                text = source.read_text()
                expected = interface.browser_run(f"/{page}", values)[0]
                for way, run, write in interface.ways():
                    if way not in ("browser: GET", "mcp over stdio: run"):
                        continue
                    samples = []
                    for mark in range(100):
                        start = time.perf_counter()
                        write(f"{page}.rs", f"{text}\n// {way} {mark}\n")
                        body, prepared = run(f"/{page}", values)
                        samples.append((time.perf_counter() - start) * 1000.0)
                        if body != expected or prepared != "fresh":
                            raise RuntimeError(f"{label} {way} {page}: {body!r} {prepared}")
                    print(f"round {round} {label} {way:22} /{page:5} median {statistics.median(samples):7.3f} ms, load {load:.2f}", flush=True)
        measure.Port.free(port)
