import sys
import time

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from probe import Project, Record, Server


class Smoke:
    def run(self):
        record = Record("00-smoke")
        project = Project("smoke")
        server = Server(project, 24480).ready()
        record.note("pid %d" % server.pid)
        try:
            started = time.time()
            reply = server.get("/")
            record.note("GET / -> %s (%.1f s)" % (reply.short(), time.time() - started))
            started = time.time()
            reply = server.page("read", "index.rs")
            record.note("fsop read index.rs -> %s (%.1f s)" % (reply.short(), time.time() - started))
            reply = server.page("write", ".cargo/config.toml", "[build]\n")
            record.note("fsop write .cargo/config.toml -> %s %s" % (reply.short(), reply.headers))
            reply = server.api("write", {"file": ".cargo/config.toml", "content": "[build]\n"})
            record.note("api write .cargo/config.toml -> %s" % reply.short())
            reply = server.mcp("write", {"file": ".cargo/config.toml", "content": "[build]\n"})
            record.note("mcp write .cargo/config.toml -> %s" % reply.short(800))
            reply = server.mcp("write", {"file": "note.txt", "content": "x\n"})
            record.note("mcp write note.txt -> %s" % reply.short(800))
            record.note("\n".join(project.tree()))
            record.note("mark: %r" % project.marked())
            record.note("--- log\n" + server.told())
        finally:
            server.stop()


Smoke().run()
