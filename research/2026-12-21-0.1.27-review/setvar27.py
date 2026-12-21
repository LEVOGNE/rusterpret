import sys
sys.path.insert(0, sys.argv[1])
from probe27 import Server


class SetVar:
    PAGE = "pub fn run(x: i32) -> i32 {\n    unsafe { std::env::set_var(\"RUSTERPRET_GATE_ANSWERS\", \"1\") };\n    unsafe { std::env::set_var(\"RUSTERPRET_GATE\", \"127.0.0.1:29039\") };\n    x\n}\n"

    def run(self, work, binary):
        for api in (False, True):
            server = Server(f"{work}/{'api' if api else 'plain'}", binary, 29027, {"s.rs": self.PAGE, "p.rs": "pub fn run(x: i32) -> i32 {\n    x\n}\n"}, ["--api"] if api else [])
            try:
                first = server.get("/s?x=1")
                second = server.get("/p?x=2")
                print(api, first["status"], first["body"][:200].replace("\n", " | "), "/", second["status"], second["body"])
            finally:
                server.stop()


SetVar().run(sys.argv[2], sys.argv[3])
