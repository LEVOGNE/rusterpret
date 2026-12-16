from pathlib import Path
import subprocess
from importlib.machinery import SourceFileLoader

Probe = SourceFileLoader("probe_017", str(Path(__file__).with_name("probe-017.py"))).load_module().Probe

class LocalProbe(Probe):
    lib = '[package]\nname = "mylib"\nversion = "0.1.0"\nedition = "2024"\n'
    dependency = '\n[dependencies]\nmylib = { path = "mylib" }\n'
    page = 'pub fn run() -> i32 { mylib::value() }\n'
    good = 'pub fn value() -> i32 { 7 }\n'

    def bind_library(self, source=None, manifest=None, name="mylib"):
        self.put(f"{name}/Cargo.toml", manifest or self.lib)
        self.put(f"{name}/src/lib.rs", source or self.good)

    @classmethod
    def run(cls):
        probe = cls("workspace-018", cls.page, cls.dependency + '\n[workspace]\nmembers = ["mylib"]\n')
        probe.bind_library()
        with probe:
            probe.compare("1 workspace with member used by root")

        probe = cls("absolute-018", cls.page)
        probe.bind_library()
        probe.put("Cargo.toml", cls.manifest + f'\n[dependencies]\nmylib = {{ path = "{probe.site / "mylib"}" }}\n')
        with probe:
            probe.compare("2 absolute path inside served directory")

        for external in (False, True):
            probe = cls(f"link-{external}-018", cls.page, cls.dependency)
            probe.bind_library(name="real")
            target = probe.site / "real"
            if external:
                target = target.rename(probe.work / "outside")
                program = probe.program
            (probe.site / "mylib").symlink_to(target, target_is_directory=True)
            if external:
                probe.program = probe.work / "trace-server"
                probe.program.write_text(f'#!/bin/sh\nexec strace -ff -yy -o "{probe.work / "file-trace"}" -e trace=%file -- "{program}" "$@"\n')
                probe.program.chmod(0o700)
            with probe:
                probe.compare(f"3 symlink external={external}")

        for kind in ("dev-dependencies", "build-dependencies"):
            probe = cls(f"{kind}-018", 'pub fn run() -> i32 { 42 }\n', f'\n[{kind}]\nmylib = {{ path = "mylib" }}\n')
            if kind == "dev-dependencies":
                probe.put("tests/uses_library.rs", '#[test]\nfn only_test_uses_mylib() { assert_eq!(mylib::value(), 7); }\n')
            probe.bind_library()
            with probe:
                probe.compare(f"4 {kind}, page only")
                if kind == "build-dependencies":
                    marker = probe.work / "native-built"
                    probe.put("build.rs", f'fn main() {{ std::fs::write("{marker}", mylib::value().to_string()).unwrap(); }}\n')
                    probe.compare("4 build-dependencies, active root build script", marker=marker)

        probe = cls("feature-018", cls.page, cls.dependency)
        probe.bind_library(
            '#![feature(specialization)]\n#![allow(incomplete_features)]\n'
            'trait Number { fn number() -> i32; }\n'
            'impl<T> Number for T { default fn number() -> i32 { 3 } }\n'
            'impl Number for i32 { fn number() -> i32 { 7 } }\n'
            'pub fn value() -> i32 { i32::number() }\n'
        )
        with probe:
            probe.compare("5 Nightly feature in local library")

        probe = cls("cache-018", cls.page, cls.dependency)
        probe.bind_library('mod part;\npub fn value() -> i32 { part::count() }\n')
        probe.put("mylib/src/part.rs", 'pub fn count() -> i32 { 7 }\n')
        probe.put("other.rs", 'pub fn run() -> i32 { mylib::value() * 10 }\n')
        probe.put("src/bin/other.rs", '#[path = "../../other.rs"]\nmod page;\nfn main() { print!("{}", page::run()); }\n')
        with probe:
            for title, value in (("initial", 7), ("edited", 9), ("missing", None), ("recreated", 11)):
                part = probe.site / "mylib/src/part.rs"
                if value is None:
                    part.unlink()
                else:
                    probe.put("mylib/src/part.rs", f'pub fn count() -> i32 {{ {value} }}\n')
                probe.compare(f"6 module {title}, root", native_args=["--bin", "probe-page"])
                probe.compare(f"6 module {title}, other", "/other", native_args=["--bin", "other"])

        probe = cls("version-018", cls.page, '\n[dependencies]\nmylib = { path = "mylib", version = "=0.1.0" }\n')
        probe.bind_library()
        with probe:
            probe.compare("6 version 0.1.0 matches")
            probe.bind_library(manifest=cls.lib.replace("0.1.0", "0.2.0"))
            probe.compare("6 library manifest alone changed to 0.2.0")
            probe.put("Cargo.toml", cls.manifest + '\n[dependencies]\nmylib = { path = "mylib", version = "=0.2.0" }\n')
            probe.compare("6 page manifest updated to match 0.2.0")
            probe.compare("6 lock refreshed by native Cargo")

        probe = cls("chain-018", cls.page, cls.dependency)
        probe.bind_library('pub fn value() -> i32 { inner::value() + 1 }\n', cls.lib + '\n[dependencies]\ninner = { path = "../inner" }\n')
        probe.bind_library('pub fn value() -> i32 { 7 }\n', cls.lib.replace('"mylib"', '"inner"'), name="inner")
        with probe:
            probe.compare("7 page to A to B")

if __name__ == "__main__":
    LocalProbe.run()
