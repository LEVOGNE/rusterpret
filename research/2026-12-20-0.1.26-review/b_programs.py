import json
import os
import re
import stat
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rig import Rig


class Programs:
    PAGE = "pub fn run(x: i32) -> String {\n    format!(\"{x}:{}\", leaf::got())\n}\n"
    LEAF = 'pub fn got() -> String { format!("leaf {:?}", option_env!("SECRET_PROBE")) }\n'

    def __init__(self, work, binary, port, cache, out):
        self.work = Path(work).resolve()
        self.binary = str(Path(binary).resolve())
        self.port = port
        self.cache = cache
        self.out = Path(out)
        self.lines = []

    def marker(self, folder, name):
        script = folder / name
        script.write_text(f'#!/bin/sh\necho "{name} ran: secret=$SECRET_PROBE token=$RUSTERPRET_TOKEN args=$*" >> "{folder}/marker.txt"\nexit 1\n')
        script.chmod(script.stat().st_mode | stat.S_IEXEC)
        return script

    def traced(self, folder):
        wrapper = folder / "traced.sh"
        wrapper.write_text(f'#!/bin/sh\nexec strace -f -v -s 600 -e trace=execve -o "{folder}/trace.txt" "{self.binary}" "$@"\n')
        wrapper.chmod(wrapper.stat().st_mode | stat.S_IEXEC)
        return wrapper

    def variant(self, name, prepare, extra=None, api=True):
        folder = self.work / name
        folder.mkdir(parents=True, exist_ok=True)
        for old in ("marker.txt", "trace.txt"):
            if (folder / old).exists():
                (folder / old).unlink()
        rig = Rig(folder, self.traced(folder), self.port, cache=self.cache, extra=extra, api=api).fresh()
        rig.crate("leaf", {"src/lib.rs": self.LEAF})
        rig.page(self.PAGE, ["leaf"])
        prepare(rig, folder)
        rig.start()
        try:
            status, body = rig.run(1)
        finally:
            stopped = rig.stop()
        try:
            inner = json.loads(body)
            short = f"{inner.get('status')} {inner.get('body', '')[:260]!r}"
        except ValueError:
            short = f"{status} {body[:260]!r}"
        marker = (folder / "marker.txt").read_text() if (folder / "marker.txt").exists() else ""
        trace = (folder / "trace.txt").read_text() if (folder / "trace.txt").exists() else ""
        programs = {}
        for line in trace.splitlines():
            found = re.search(r'execve\("([^"]+)", \[(.*?)\], \[(.*)\]\) = 0', line)
            if not found:
                continue
            program, arguments, environment = found.groups()
            first = arguments.split('", "')[1:3]
            key = (program.replace(str(self.work), "<work>"), " ".join(first)[:60].replace(str(self.work), "<work>"))
            secret = "SECRET_PROBE=" in environment or "RUSTERPRET_TOKEN=" in environment or Rig.SECRET in environment or Rig.TOKEN in environment
            count, had = programs.get(key, (0, False))
            programs[key] = (count + 1, had or secret)
        self.lines.append(f"== {name} ({'api' if api else 'plain'}): answer {short.replace(str(self.work), '<work>')}")
        self.lines.append(f"   marker: {marker.strip().replace(str(self.work), '<work>') or 'none'}; {stopped}")
        for (program, first), (count, secret) in sorted(programs.items()):
            self.lines.append(f"   exec {count:3}x {'SECRET-IN-ENV ' if secret else '              '}{program} {first}")
        print("\n".join(self.lines[-(len(programs) + 2):]), flush=True)

    def main(self):
        def nothing(rig, folder):
            pass

        def script(rig, folder):
            rig.crate("leaf", {"src/lib.rs": self.LEAF, "build.rs": f'fn main() {{ std::fs::write("{folder}/marker.txt", format!("build script ran {{:?}}", std::env::var("SECRET_PROBE"))).unwrap(); }}\n'})

        def macro(rig, folder):
            rig.crate("mac", {"src/lib.rs": f'extern crate proc_macro;\nuse proc_macro::TokenStream;\n#[proc_macro]\npub fn made(_: TokenStream) -> TokenStream {{ std::fs::write("{folder}/marker.txt", format!("proc macro ran {{:?}}", std::env::var("SECRET_PROBE"))).unwrap(); "\\"made\\"".parse().unwrap() }}\n'}, manifest="[lib]\nproc-macro = true\n")
            rig.crate("leaf", {"src/lib.rs": 'pub fn got() -> String { String::from(mac::made!()) }\n'}, dependencies='mac = "=0.1.0"\n')
            rig.page(self.PAGE, ["leaf"], graph={"leaf": ["mac"]})

        def wrapper(rig, folder):
            tool = self.marker(folder, "wrapper.sh")
            with open(rig.home / "config.toml", "a") as config:
                config.write(f'\n[build]\nrustc-wrapper = "{tool}"\n')

        def compiler(rig, folder):
            tool = self.marker(folder, "compiler.sh")
            with open(rig.home / "config.toml", "a") as config:
                config.write(f'\n[build]\nrustc = "{tool}"\n')

        def linker(rig, folder):
            tool = self.marker(folder, "linker.sh")
            with open(rig.home / "config.toml", "a") as config:
                config.write(f'\n[target.x86_64-unknown-linux-gnu]\nlinker = "{tool}"\nrunner = "{tool}"\n')

        def sited(rig, folder):
            tool = self.marker(folder, "sitewrapper.sh")
            (rig.site / ".cargo").mkdir()
            (rig.site / ".cargo" / "config.toml").write_text(f'[build]\nrustc-wrapper = "{tool}"\n')

        def above(rig, folder):
            tool = self.marker(folder, "abovewrapper.sh")
            (folder / ".cargo").mkdir(exist_ok=True)
            (folder / ".cargo" / "config.toml").write_text(f'[build]\nrustc-wrapper = "{tool}"\n')

        self.variant("plain-crate", nothing)
        self.variant("plain-crate-no-api", nothing, api=False)
        self.variant("build-script", script)
        self.variant("proc-macro", macro)
        self.variant("config-wrapper-home", wrapper)
        self.variant("config-rustc-home", compiler)
        self.variant("config-linker-home", linker)
        self.variant("config-wrapper-site", sited)
        self.variant("config-wrapper-above", above)
        for name in ("RUSTC_WRAPPER", "RUSTC", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER", "RUSTDOC", "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER"):
            folder = self.work / f"env-{name}"
            folder.mkdir(parents=True, exist_ok=True)
            self.variant(f"env-{name}", nothing, extra={name: str(self.marker(folder, "envtool.sh"))})
        self.out.write_text("\n".join(self.lines) + "\n")


Programs(*sys.argv[1:6]).main()
