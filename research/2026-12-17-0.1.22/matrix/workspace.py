import json
import os
import shutil
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from matrix import Case, Crate, Probe, Vendor


class Member(Case):
    def __init__(self, name, files, change, note="", environment=None, ways=("plain", "interface"), prepare=None, site="", native=True, api=False):
        super().__init__(name, files, change, note, environment, ways)
        self.prepare = prepare
        self.site = site
        self.runs = native
        self.api = api


class Shape:
    ONE = 'pub fn value() -> i32 {\n    1\n}\n'
    TWO = 'pub fn value() -> i32 {\n    2\n}\n'
    ASK = 'pub fn run() -> String {\n    format!("{}", a::value())\n}\n'
    LIB = '\n[lib]\npath = "index.rs"\n'

    @staticmethod
    def root(rest, body=None, name="page"):
        return {
            "Cargo.toml": Crate.manifest(name, lib=Shape.LIB, rest=rest),
            "index.rs": body or Shape.ASK,
            "src/main.rs": Crate.MAIN,
            "rust-toolchain.toml": Crate.TOOLCHAIN,
        }

    @staticmethod
    def top(members, more="", deps='a = { path = "a" }\n'):
        listed = ", ".join(f'"{member}"' for member in members)
        return f'\n[workspace]\nmembers = [{listed}]\n{more}\n[dependencies]\n{deps}'

    @staticmethod
    def moved(place, source, target):
        (place / target).parent.mkdir(parents=True, exist_ok=True)
        os.rename(place / source, place / target)

    @staticmethod
    def pipe(place, path):
        (place / path).unlink()
        os.mkfifo(place / path)

    @staticmethod
    def gone(place, folder):
        shutil.rmtree(place / folder)


class Catalogue:
    @staticmethod
    def cases():
        cases = []
        one, two = Shape.ONE, Shape.TWO

        files = Shape.root(Shape.top(["a"]))
        files |= Crate.local("a", "a", one)
        cases.append(Member("a member the page uses", files, ("a/src/lib.rs", two)))

        files = Shape.root('\n[workspace]\n\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", one)
        cases.append(Member("an empty [workspace] and a path dependency, which is a member by itself", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\nb = { path = "crates/b" }\n'), 'pub fn run() -> String {\n    format!("{} {}", a::value(), b::value())\n}\n')
        files |= Crate.local("crates/a", "a", one)
        files |= Crate.local("crates/b", "b", one, '\n[dependencies]\na = { path = "../a" }\n')
        cases.append(Member("members by a glob", files, [("crates/b/src/lib.rs", 'pub fn value() -> i32 {\n    a::value() + 10\n}\n'), ("crates/a/src/lib.rs", two)]))

        files = Shape.root(Shape.top(["crates/*"], more='exclude = ["crates/broken"]\n', deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files["crates/broken/Cargo.toml"] = "this is no manifest\n"
        cases.append(Member("a glob with an excluded folder whose manifest is broken", files, ("crates/a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "u"], more='default-members = ["u"]\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        cases.append(Member("default-members without the package at the root", files, ("a/src/lib.rs", two), note="cargo run at the root takes the default members"))

        files = Shape.root(Shape.top(["a", "u"], more='default-members = [".", "u"]\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        cases.append(Member("default-members with the package at the root", files, ("a/src/lib.rs", two)))

        inherit = '[package]\nname = "a"\nversion.workspace = true\nedition.workspace = true\npublish = false\n'
        top = '\n[workspace]\nmembers = ["a"]\n\n[workspace.package]\nversion = "1.2.3"\nedition = "2024"\n\n[dependencies]\na = { path = "a" }\n'
        files = Shape.root(top)
        files["a/Cargo.toml"] = inherit
        files["a/src/lib.rs"] = 'pub fn value() -> &\'static str {\n    env!("CARGO_PKG_VERSION")\n}\n'
        cases.append(Member("[workspace.package] gives a member its version and edition", files, [("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=top.replace("1.2.3", "4.5.6"))), ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=top.replace("1.2.3", "4.5.6").replace('"2024"', '"2015"'))), ("a/src/lib.rs", 'pub fn value() -> &\'static str {\n    let async = env!("CARGO_PKG_VERSION");\n    async\n}\n')], note="the last change compiles only in the edition 2015"))

        top = '\n[workspace]\nmembers = ["a", "b"]\n\n[workspace.dependencies]\na = { path = "a" }\nb = { path = "b" }\n\n[dependencies]\na.workspace = true\nb = { workspace = true }\n'
        files = Shape.root(top, 'pub fn run() -> String {\n    format!("{} {}", a::value(), b::value())\n}\n')
        files |= Crate.local("a", "a", one)
        files |= Crate.local("b", "b", 'pub fn value() -> i32 {\n    a::value() + 10\n}\n', '\n[dependencies]\na.workspace = true\n')
        cases.append(Member("[workspace.dependencies] with a path, taken by the page and by a member", files, ("a/src/lib.rs", two)))

        top = '\n[workspace]\nmembers = ["a", "c"]\n\n[workspace.dependencies]\nc = { path = "c", features = ["loud"] }\n\n[dependencies]\na = { path = "a", features = ["extra"] }\n'
        files = Shape.root(top)
        files |= Crate.local("a", "a", '#[cfg(feature = "extra")]\npub fn value() -> i32 {\n    c::value() + 100\n}\n\n#[cfg(not(feature = "extra"))]\npub fn value() -> i32 {\n    0\n}\n', '\n[dependencies]\nc = { workspace = true, optional = true }\n\n[features]\nextra = ["dep:c"]\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    if cfg!(feature = "loud") { 10 } else { 1 }\n}\n', '\n[features]\nloud = []\n')
        cases.append(Member("[workspace.dependencies] with features, taken as optional", files, [("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=top.replace(', features = ["loud"]', ""))), ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=top.replace(', features = ["loud"]', "").replace(', features = ["extra"]', "")))], note="the changes take the feature of the workspace away, then the one of the page"))

        top = '\n[workspace]\nmembers = ["a", "c"]\n\n[workspace.dependencies]\nc = { path = "c" }\n\n[dependencies]\na = { path = "a" }\n'
        files = Shape.root(top)
        files |= Crate.local("a", "a", one, '\n[dev-dependencies]\nc.workspace = true\n\n[build-dependencies]\nc.workspace = true\n')
        files |= Crate.local("c", "c", one)
        cases.append(Member("workspace = true in dev-dependencies and build-dependencies", files, [("c/src/lib.rs", "this does not compile\n"), ("a/src/lib.rs", two)], note="the member c is built by nothing cargo run asks for"))

        top = '\n[workspace]\nmembers = ["a"]\n\n[workspace.lints.rust]\nunused_variables = "deny"\n\n[dependencies]\na = { path = "a" }\n'
        files = Shape.root(top)
        files |= Crate.local("a", "a", one, '\n[lints]\nworkspace = true\n')
        unused = 'pub fn value() -> i32 {\n    let unused = 1;\n    2\n}\n'
        cases.append(Member("[workspace.lints] taken by a member", files, [("a/src/lib.rs", unused), ("a/Cargo.toml", Crate.manifest("a")), ("index.rs", 'pub fn run() -> String {\n    let unused = 1;\n    format!("{}", a::value())\n}\n')], note="the page does not take the lints of the workspace"))

        files = Shape.root(Shape.top(["a"], more='\n[workspace.metadata.tool]\nkey = "value"\n'))
        files |= Crate.local("a", "a", one)
        cases.append(Member("[workspace.metadata]", files, ("a/src/lib.rs", two)))

        grow = 'pub fn value() -> i32 {\n    let big = std::hint::black_box(i32::MAX);\n    (big + 1 == i32::MIN) as i32\n}\n'
        files = Shape.root(Shape.top(["a"]) + '\n[profile.dev]\noverflow-checks = false\n')
        files |= Crate.local("a", "a", grow)
        cases.append(Member("a profile at the root holds for a member", files, ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a"]))), note="the change takes the profile away, and the member panics"))

        files = Shape.root(Shape.top(["a"]))
        files |= Crate.local("a", "a", grow, '\n[profile.dev]\noverflow-checks = false\n')
        cases.append(Member("a profile in a member is not looked at", files, ("a/Cargo.toml", Crate.manifest("a"))))

        for resolver in ("1", "2", "3"):
            top = f'\n[workspace]\nmembers = ["a", "c", "u"]\nresolver = "{resolver}"\n\n[dependencies]\na = {{ path = "a" }}\n'
            files = Shape.root(top)
            files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    c::value()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
            files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    if cfg!(feature = "loud") { 10 } else { 1 }\n}\n', '\n[features]\nloud = []\n')
            files |= Crate.local("u", "u", one, '\n[dependencies]\nc = { path = "../c", features = ["loud"] }\n')
            cases.append(Member(f"a member the page does not use asks for a feature of a shared member, resolver {resolver}", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    c::value() + 100\n}\n')))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        files["u/build.rs"] = 'fn main() {\n    panic!("the build script of a member nobody uses ran");\n}\n'
        cases.append(Member("a member nobody uses has a build script", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", 'use proc_macro::TokenStream;\n\n#[proc_macro]\npub fn made(_: TokenStream) -> TokenStream {\n    "1".parse().unwrap()\n}\n', lib='\n[lib]\nproc-macro = true\n')
        cases.append(Member("a member nobody uses is a procedural macro", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        cases.append(Member("a member nobody uses, from the start", files, [("a/src/lib.rs", two), ("u/src/lib.rs", "this does not compile\n")]))

        arrive = [("u/Cargo.toml", Crate.manifest("u")), ("u/src/lib.rs", one), ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a", "u"]))), ("a/src/lib.rs", two), ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a"]))), ("a/src/lib.rs", one)]
        for api in (False, True):
            files = Shape.root(Shape.top(["a"]))
            files |= Crate.local("a", "a", one)
            cases.append(Member("a member nobody uses arrives in members and goes again" + (", written through the interface" if api else ""), files, list(arrive), api=api, ways=("interface",) if api else ("plain", "interface")))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        cases.append(Member("a folder arrives below a glob and goes again", files, [("crates/u/Cargo.toml", Crate.manifest("u")), ("crates/u/src/lib.rs", one), ("crates/a/src/lib.rs", two), (lambda place: Shape.gone(place, "crates/u"), None), ("crates/a/src/lib.rs", one)], note="no manifest that was there changes"))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one, '\n[features]\nloud = []\n')
        files |= Crate.local("u", "u", one)
        cases.append(Member("a member changes its version, another its, then features", files, [("a/Cargo.toml", Crate.manifest("a", version="0.2.0", rest='\n[features]\nloud = []\n')), ("u/Cargo.toml", Crate.manifest("u", version="0.9.0")), ("a/Cargo.toml", Crate.manifest("a", version="0.2.0", rest='\n[features]\ndefault = ["loud"]\nloud = []\n')), ("a/src/lib.rs", 'pub fn value() -> i32 {\n    if cfg!(feature = "loud") { 10 } else { 1 }\n}\n')]))

        files = Shape.root(Shape.top(["a", "u"]), 'pub fn run() -> String {\n    format!("{}", a::value())\n}\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    probe_outer::outer()\n}\n', '\n[dependencies]\nprobe-outer = "0.1"\n')
        files |= Crate.local("u", "u", one, '\n[dependencies]\nprobe-inner = "0.2"\n')
        cases.append(Member("members with crates from the registry, one of them used by nobody", files, [("u/Cargo.toml", Crate.manifest("u")), ("a/src/lib.rs", 'pub fn value() -> i32 {\n    probe_outer::outer() + 1\n}\n')], note="the first change takes the crate of the member nobody uses out of the lockfile"))

        files = Shape.root(Shape.top(["a"]), 'pub fn run() -> String {\n    format!("{} {}", a::value(), cfg!(fast))\n}\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    if cfg!(fast) { 100 } else { 1 }\n}\n')
        cases.append(Member("RUSTFLAGS reach a member", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    if cfg!(fast) { 200 } else { 2 }\n}\n'), environment={"RUSTFLAGS": "--cfg fast"}, ways=("plain",)))

        files = Shape.root(Shape.top(["a"]))
        files |= Crate.local("a", "a", 'pub fn value() -> &\'static str {\n    env!("WORKSPACE_WORD")\n}\n')
        files[".cargo/config.toml"] = '[env]\nWORKSPACE_WORD = "first"\n'
        cases.append(Member("[env] of the configuration reaches a member", files, (".cargo/config.toml", '[env]\nWORKSPACE_WORD = "second"\n'), ways=("plain",)))

        files = Shape.root(Shape.top(["a"]) + '\n[lints.rust]\nunused_variables = "deny"\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    let unused = 1;\n    1\n}\n')
        cases.append(Member("[lints] of the page do not reach a member", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    let unused = 1;\n    2\n}\n')))

        files = Shape.root(Shape.top(["a", "b"]) + '\n[patch.crates-io]\nprobe-inner = { path = "b" }\n')
        files |= Crate.local("a", "a", one)
        files |= Crate.local("b", "probe-inner", one)
        cases.append(Member("[patch] at the root of a workspace", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top([".u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local(".u", "u", one)
        cases.append(Member("a member below a name with a dot", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("v", "u", one)
        cases.append(Member("a member through a link inside", files, ("a/src/lib.rs", two), prepare=lambda place: os.symlink("v", place / "u")))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("../outside-u", "u", one)
        cases.append(Member("a member through a link to the outside", files, ("a/src/lib.rs", two), prepare=lambda place: os.symlink(place.parent / "outside-u", place / "u")))

        files = Shape.root(Shape.top(["a", "../beside-u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("../beside-u", "u", one)
        cases.append(Member("a member outside the served folder", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        cases.append(Member("the manifest of a member is a named pipe", files, ("a/src/lib.rs", two), prepare=lambda place: Shape.pipe(place, "u/Cargo.toml"), native=False))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        files["u/Cargo.toml"] += "# padding of a manifest that is too large\n" * 420_000
        cases.append(Member("the manifest of a member is too large", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files["crates/README.md"] = "no package\n"
        files["crates/empty/notes.txt"] = "no manifest\n"
        cases.append(Member("a glob meets a file and a folder without a manifest", files, ("crates/a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "a", one)
        cases.append(Member("two members with one package name", files, ("a/src/lib.rs", two)))

        files = {"Cargo.toml": '[workspace]\nmembers = ["a"]\nresolver = "3"\n', "index.rs": Shape.ASK, "rust-toolchain.toml": Crate.TOOLCHAIN}
        files |= Crate.local("a", "a", one)
        cases.append(Member("a workspace without a package at its root", files, ("a/src/lib.rs", two)))

        files = {"Cargo.toml": '[workspace]\nmembers = ["app", "a"]\nresolver = "3"\n\n[profile.dev]\noverflow-checks = false\n', "rust-toolchain.toml": Crate.TOOLCHAIN}
        files |= {f"app/{path}": content for path, content in Shape.root('\n[dependencies]\na = { path = "../a" }\n').items() if path != "rust-toolchain.toml"}
        files |= Crate.local("a", "a", grow)
        cases.append(Member("the served folder is a member of a workspace above", files, ("a/src/lib.rs", two), site="app", note="lockfile and profile lie above the served folder"))

        files = Shape.root(Shape.top(["a"]))
        files |= Crate.local("a", "a", one)
        cases.append(Member("a member below a name with a dot is written through the interface", files, [(".u/Cargo.toml", Crate.manifest("u")), (".u/src/lib.rs", one), ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a", ".u"]))), ("a/src/lib.rs", two)], api=True, ways=("interface",)))

        files = Shape.root(Shape.top(["a"], deps='a = { path = "a" }\n') )
        files["a/Cargo.toml"] = '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\npublish = false\nworkspace = ".."\n\n[dependencies]\npage = { path = ".." }\n'
        files["a/src/lib.rs"] = one
        cases.append(Member("a member that names its workspace and depends on the page in a circle", files, ("a/src/lib.rs", two), note="cargo refuses the circle"))

        files = Shape.root(Shape.top(["a", "tool"], more='default-members = [".", "tool"]\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("tool", "tool", one)
        files["tool/src/main.rs"] = 'fn main() {\n    println!("tool");\n}\n'
        cases.append(Member("default-members with the package at the root and a member with a binary", files, ("a/src/lib.rs", two), note="cargo run cannot tell which binary to run"))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files["crates/u/notes.txt"] = "no manifest yet\n"
        cases.append(Member("a folder below a glob has no manifest, then gets one", files, [("crates/u/Cargo.toml", Crate.manifest("u")), ("crates/u/src/lib.rs", one), ("crates/a/src/lib.rs", two)], note="no file that was read before changes at the first two steps"))

        files = Shape.root(Shape.top(["crates/**"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        cases.append(Member("members by a pattern with **", files, ("crates/a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files |= Crate.local("crates/.h", "h", one)
        cases.append(Member("a glob meets a folder whose name starts with a dot", files, ("crates/a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["crates/[ab]", "crates/?x"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files |= Crate.local("crates/b", "b", one, '\n[dependencies]\nprobe-inner = "0.2"\n')
        files |= Crate.local("crates/cx", "cx", one, '\n[dependencies]\nprobe-inner = "0.1"\n')
        files["crates/d/Cargo.toml"] = "this is no manifest\n"
        cases.append(Member("patterns with a set and with a question mark", files, ("crates/a/src/lib.rs", two), note="the lockfile shows which folders the patterns met"))

        top = '\n[workspace]\nmembers = ["a"]\n\n[workspace.lints.rust]\ndead_code = "deny"\n\n[lints]\nworkspace = true\n\n[dependencies]\na = { path = "a" }\n\n[profile.dev]\noverflow-checks = false\n'
        files = Shape.root(top, 'pub fn run() -> String {\n    let big = std::hint::black_box(i32::MAX);\n    format!("{} {}", a::value(), big + 1 == i32::MIN)\n}\n')
        files |= Crate.local("a", "a", one)
        cases.append(Member("the page takes the lints of the workspace and the profile of the root", files, [("index.rs", 'fn unused() {}\n\npub fn run() -> String {\n    format!("{}", a::value())\n}\n'), ("index.rs", 'pub fn run() -> String {\n    let big = std::hint::black_box(i32::MAX);\n    format!("{} {}", a::value(), big + 1 == i32::MIN)\n}\n'), ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=top.replace('\n[profile.dev]\noverflow-checks = false\n', "")))], note="dead code in the page is denied, and without the profile the page overflows"))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        files["a/build.rs"] = 'fn main() {\n    panic!("the build script of a member the page uses ran");\n}\n'
        cases.append(Member("a member the page uses has a build script", files, ("a/src/lib.rs", two), note="natively the build script stops the build"))

        top = '\n[workspace]\nmembers = ["a", "b"]\n\n[workspace.lints.rust]\nunused_variables = "deny"\n\n[dependencies]\na = { path = "a" }\nb = { path = "b" }\n\n[profile.dev.package.a]\noverflow-checks = false\n'
        over = 'pub fn value() -> i32 {\n    let big = std::hint::black_box(i32::MAX);\n    (big + 1 == i32::MIN) as i32\n}\n'
        files = Shape.root(top, 'pub fn run() -> String {\n    format!("{} {}", a::value(), b::value())\n}\n')
        files |= Crate.local("a", "a", over)
        files |= Crate.local("b", "b", one, '\n[lints]\nworkspace = true\n')
        cases.append(Member("the profile of one member and the lints of another", files, [("a/src/lib.rs", 'pub fn value() -> i32 {\n    let unused = 1;\n    7\n}\n'), ("b/src/lib.rs", 'pub fn value() -> i32 {\n    let unused = 1;\n    2\n}\n'), ("b/src/lib.rs", over)], note="a may overflow and may hold an unused variable, b may do neither"))

        return cases


class Sweep(Probe):
    def written(self, port, path, content):
        body = json.dumps({"file": path, "content": content}).encode()
        asked = urllib.request.Request(f"http://127.0.0.1:{port}/.rusterpret/api/write", data=body, headers={"Authorization": "Bearer matrix-token", "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(asked, timeout=120) as answer:
                return f"{answer.status}"
        except urllib.error.HTTPError as error:
            return f"{error.code} {error.read().decode().strip()[:160]}"
        except Exception as error:
            return f"no answer: {error}"

    def lock(self, place):
        return (place / "Cargo.lock").read_bytes() if (place / "Cargo.lock").exists() else None

    def compared(self, mine, theirs):
        return "equal" if mine == theirs else ("missing" if mine is None else ("none natively" if theirs is None else "other bytes"))

    def verdict(self, native, served):
        if native == "not run":
            return "refused" if served.startswith("501") else "LOOK"
        return super().verdict(native, served)

    def run(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        Vendor.lay(self.vendor)
        self.home.mkdir(parents=True)
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.vendor}"\n')
        index = 0
        for number, case in enumerate(Catalogue.cases(), 1):
            if self.only and number not in self.only:
                continue
            folder = self.work / f"case-{number:02d}"
            twin = folder / "native" / "site"
            places = {way: folder / way / "site" for way in case.ways}
            for place in [twin] + list(places.values()):
                self.lay(place, case.files)
                if case.prepare:
                    case.prepare(place)
            before = self.native(twin / case.site, case, "before") if case.runs else "not run"
            lock = self.lock(twin)
            results = {}
            for way, place in places.items():
                port = self.BASE_PORT + index % 12
                index += 1
                first = self.serve(place / case.site, way, case, port, folder / f"{way}-first.log")
                one = self.get(port)
                again = self.get(port)
                if again != one:
                    one = f"{one} BUT THEN {again}"
                written = self.lock(place)
                self.stop(first)
                second = self.serve(place / case.site, way, case, port, folder / f"{way}-second.log")
                two = self.get(port)
                results[way] = [one, two, [], self.compared(written, lock), second, port, []]
            afters = []
            for step, (path, content) in enumerate(case.changes, 1):
                for place in [twin] + list(places.values()):
                    way = next((name for name, known in places.items() if known == place), None)
                    if callable(path):
                        path(place)
                    elif case.api and way == "interface":
                        results[way][6].append(self.written(results[way][5], path, content))
                    else:
                        (place / path).parent.mkdir(parents=True, exist_ok=True)
                        (place / path).write_text(content)
                afters.append(self.native(twin / case.site, case, f"after-{step}") if case.runs else "not run")
                for way, result in results.items():
                    result[2].append(self.get(result[5]))
            final = self.lock(twin)
            for way, result in results.items():
                self.stop(result[4])
                result.append(self.compared(self.lock(places[way]), final))
            for way, (one, two, threes, lockfile, _, _, writes, lastlock) in results.items():
                verdicts = [self.verdict(before, one), self.verdict(before, two)] + [self.verdict(after, three) for after, three in zip(afters, threes)]
                self.rows.append({"number": number, "case": case.name, "note": case.note, "way": way, "native before": before, "first start": one, "second start": two, "native after": afters, "after the change": threes, "lockfile": lockfile, "lockfile at the end": lastlock, "writes": writes, "verdicts": verdicts})
                print(f"{number:02d} {way:9s} {' / '.join(verdicts)} | lock {lockfile} then {lastlock} | {case.name}", flush=True)
                print(f"     native {before!r} -> {afters!r}", flush=True)
                print(f"     served {one!r} | {two!r} -> {threes!r}", flush=True)
                if writes:
                    print(f"     writes {writes!r}", flush=True)
        (self.work / "rows.json").write_text(json.dumps(self.rows, indent=1))


if __name__ == "__main__":
    Sweep(sys.argv[1], sys.argv[2], [int(number) for number in sys.argv[3:]]).run()
