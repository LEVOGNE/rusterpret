import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from probe27 import Gate, Server


class Reserved:
    NAMES = ["RUSTERPRET_GATE_SEEDS", "RUSTERPRET_GATE_READS", "RUSTERPRET_GATE_STARTS", "RUSTERPRET_GATE_ANSWERS", "RUSTERPRET_GATE_STOCK"]
    MANIFEST = "[package]\nname = \"hooked\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\npath = \"index.rs\"\n"
    PAGE = "pub fn run() -> i32 {\n    7\n}\n"

    def __init__(self, work, port, gate_port, binary):
        self.work, self.port, self.gate_port, self.binary = Path(work), port, gate_port, binary

    def plain(self, address, force=False):
        if force:
            lines = [f"RUSTERPRET_GATE = {{ value = \"{address}\", force = true }}"] + [f"{name} = {{ value = \"1\", force = true }}" for name in self.NAMES]
        else:
            lines = [f"RUSTERPRET_GATE = \"{address}\""] + [f"{name} = \"1\"" for name in self.NAMES]
        return "[env]\n" + "\n".join(lines) + "\n"

    def tables(self, address, extra):
        parts = [f"[env.RUSTERPRET_GATE]\nvalue = \"{address}\"\nforce = true\n"]
        parts += [f"[env.{name}]\nvalue = \"1\"\n{extra}\n" for name in self.NAMES]
        return "\n".join(parts)

    def cases(self, address):
        base = {"index.rs": self.PAGE, "Cargo.toml": self.MANIFEST, "src/main.rs": "fn main() {}\n"}
        yield "config.toml, strings", {**base, ".cargo/config.toml": self.plain(address)}, {}, {}, True
        yield "config.toml, force = true", {**base, ".cargo/config.toml": self.plain(address, True)}, {}, {}, True
        yield "config without extension", {**base, ".cargo/config": self.plain(address, True)}, {}, {}, True
        yield "tables with force", {**base, ".cargo/config.toml": self.tables(address, "force = true")}, {}, {}, True
        yield "tables with relative", {**base, ".cargo/config.toml": self.tables(address, "relative = true")}, {}, {}, True
        yield "the folder above", base, {".cargo/config.toml": self.plain(address, True)}, {}, True
        yield "the cargo home", base, {}, {"home/config.toml": self.plain(address, True)}, True
        yield "include of another file", {**base, ".cargo/config.toml": "include = [\"more.toml\"]\n", ".cargo/more.toml": self.plain(address, True)}, {}, {}, None
        yield "names in small letters", {**base, ".cargo/config.toml": self.plain(address, True).replace("RUSTERPRET", "rusterpret")}, {}, {}, False
        yield "a build script with rustc-env", {**base, "build.rs": "fn main() {\n" + "".join(f"    println!(\"cargo:rustc-env={name}=1\");\n" for name in self.NAMES) + f"    println!(\"cargo:rustc-env=RUSTERPRET_GATE={address}\");\n}}\n"}, {}, {}, None
        yield "no setting at all", base, {}, {}, False

    def run(self):
        good = True
        slot = 0
        for api in (False, True):
            gate = Gate(self.gate_port + (1 if api else 0), lambda text: "go")
            for name, files, above, home, refused in self.cases(gate.address):
                slot += 1
                outer = self.work / f"case-{slot}"
                for path, text in {**above, **home}.items():
                    target = outer / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_text(text)
                environment = {"CARGO_HOME": str(outer / "home")} if home else {}
                before = len(gate.seen)
                server = Server(outer / "work", self.binary, self.port, files, ["--api"] if api else [], environment)
                try:
                    begun = time.time()
                    reply = server.get("/")
                    second = server.get("/")
                    log = server.text()
                finally:
                    server.stop()
                time.sleep(0.3)
                asked = gate.seen[before:]
                named = "a name reserved for Rusterpret" in reply["body"]
                verdict = "ok"
                if asked:
                    verdict = "THE GATE WAS ASKED"
                elif refused is True and not (reply["status"] == 501 and named):
                    verdict = "NOT REFUSED BY NAME"
                elif refused is False and named:
                    verdict = "refused, unexpected"
                good &= verdict == "ok"
                print(f"{'api' if api else 'plain'} | {name}: {reply['status']} in {round(time.time() - begun, 1)} s, second {second['status']}, gate asked {asked}, {verdict}: {reply['body'][:230]!r}")
            gate.close()
        print("all as expected:", good)
        return good


sys.exit(0 if Reserved(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]).run() else 1)
