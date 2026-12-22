import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from probe27 import Server


class Sections:
    def pages(self):
        static = lambda name: f'#[used]\n#[unsafe(link_section = "{name}")]\nstatic HOOK: extern "C" fn() = hook;\n\nextern "C" fn hook() {{}}\n\npub fn run(x: i32) -> i32 {{\n    x\n}}\n'
        function = lambda name: f'#[unsafe(link_section = "{name}")]\npub extern "C" fn hook() {{}}\n\npub fn run(x: i32) -> i32 {{\n    hook();\n    x\n}}\n'
        names = {"ctors": ".ctors", "dtors": ".dtors", "ctors_n": ".ctors.65535", "dtors_n": ".dtors.00001", "init": ".init_array", "init_n": ".init_array.00099", "fini": ".fini_array", "ctorsx": ".ctorsx", "my_ctors": ".my.ctors", "data_ctors": ".data.ctors", "ctors_": ".ctors_more", "plain": ".rodata.kept"}
        pages = {}
        for tag, name in names.items():
            pages[f"s_{tag}"] = static(name)
            pages[f"f_{tag}"] = function(name)
        pages["l_ctors"] = "pub fn run(x: i32) -> i32 {\n    mylib::value() + x\n}\n"
        return pages

    def run(self, work, port, old, new):
        import json
        pages = self.pages()
        files = {f"{name}.rs": text for name, text in pages.items() if name != "l_ctors"}
        results = {}
        for tag, binary in (("0.1.29", old), ("0.1.30", new)):
            for api in (False, True):
                server = Server(Path(work) / f"{tag}-{api}", binary, port, files, ["--api"] if api else [])
                try:
                    results[(tag, api)] = {name: server.get(f"/{name[:-3]}?x=3") for name in files}
                finally:
                    server.stop()
        for name in sorted(files):
            page = name[:-3]
            row = []
            for api in (False, True):
                o, n = results[("0.1.29", api)][name], results[("0.1.30", api)][name]
                leak = "/srv/" in n["body"] and api
                row.append(f"{'api' if api else 'plain'} {o['status']}->{n['status']}{' LEAK' if leak else ''}")
            print(f"{page}: {'; '.join(row)}; {results[('0.1.30', True)][name]['body'][:230]!r}")


Sections().run(sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4])
