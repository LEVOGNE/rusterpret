import sys, time, importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location("m", sys.argv[1]); 
src = Path(sys.argv[1]).read_text().rsplit("\nGrowth(", 1)[0]
scope = {}; exec(compile(src, sys.argv[1], "exec"), scope)
Growth = scope["Growth"]
g = Growth(sys.argv[2], sys.argv[3], sys.argv[4], "0", "1", sys.argv[5:])
for tag, program in g.programs:
    server = g.served(tag, program)
    try:
        time.sleep(1)
        def show(what):
            for w in g.workers(server):
                h = g.held(w); r = Path(f"/proc/{w}/smaps_rollup").read_text()
                print(tag, g.kind, what, w, {k: round(v, 1) for k, v in h.items()}, flush=True)
            print(tag, g.kind, what, "server", {k: round(v, 1) for k, v in g.held(server.pid).items()}, flush=True)
        show("before any request")
        pages = g.pages()
        for index, (name, _) in enumerate(pages):
            g.call("run", {"page": f"/{name}", "arguments": {"x": 3}})
            if index in (0, 1, 3, 7, 15, 23):
                show(f"after {index + 1} pages")
    finally:
        server.terminate(); server.wait()
