import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-17-0.1.22" / "matrix"))
import workspace
from matrix import Crate, Vendor
from workspace import Member, Shape, Sweep


class Part:
    LOUD = 'pub fn value() -> i32 {\n    if cfg!(feature = "loud") { 100 } else { 1 }\n}\n'
    FEATURE = '\n[features]\nloud = []\n'
    THROUGH = 'pub fn value() -> i32 {\n    a::value()\n}\n'
    WRAPS = 'pub fn value() -> i32 {\n    std::hint::black_box(i32::MAX) + std::hint::black_box(1)\n}\n'
    MARKS = "MARKS"

    @staticmethod
    def script(name):
        return 'fn main() {\n    let folder = "' + Part.MARKS + '";\n    let _ = std::fs::create_dir_all(folder);\n    let place = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();\n    let _ = std::fs::write(format!("{folder}/' + name + '-{}", std::process::id()), place);\n}\n'

    @staticmethod
    def linked_folder(place):
        os.rename(place / "crates", place / "real")
        os.symlink("real", place / "crates")

    @staticmethod
    def linked_entry(place):
        outside = place.parent / "outside-x"
        (outside / "src").mkdir(parents=True)
        (outside / "Cargo.toml").write_text(Crate.manifest("x"))
        (outside / "src/lib.rs").write_text(Shape.ONE)
        (outside / "build.rs").write_text(Part.script("outside-x"))
        os.symlink(outside, place / "crates" / "x")

    @staticmethod
    def outside(place):
        outside = place.parent / "outside"
        (outside / "src").mkdir(parents=True)
        (outside / "Cargo.toml").write_text(Crate.manifest("outside"))
        (outside / "src/lib.rs").write_text(Shape.ONE)

    @staticmethod
    def pipe(place):
        (place / "crates/p/Cargo.toml").unlink()
        os.mkfifo(place / "crates/p/Cargo.toml")

    @staticmethod
    def arrives(place, back):
        folder = place / "crates"
        before = folder.stat()
        (folder / "c/src").mkdir(parents=True)
        (folder / "c/src/lib.rs").write_text(Shape.ONE)
        (folder / "c/Cargo.toml").write_text(Crate.manifest("c", rest='\n[dependencies]\nprobe-step = "=1.0.0"\n'))
        if back:
            os.utime(folder, ns=(before.st_atime_ns, before.st_mtime_ns))

    @staticmethod
    def arrives_with_the_old_time(place):
        Part.arrives(place, True)

    @staticmethod
    def arrives_plainly(place):
        Part.arrives(place, False)


class Cases:
    @staticmethod
    def cases():
        cases = []
        one, two = Shape.ONE, Shape.TWO
        plain_u = Crate.manifest("u", rest='\n[dependencies]\na = { path = "../a" }\n')
        loud_u = '\n[dependencies]\na = { path = "../a", features = ["loud"] }\n'

        for resolver in ("", 'resolver = "1"\n', 'resolver = "2"\n'):
            files = Shape.root(Shape.top(["a", "u"], more=resolver + 'default-members = [".", "u"]\n'))
            files |= Crate.local("a", "a", Part.LOUD, Part.FEATURE)
            files |= Crate.local("u", "u", Part.THROUGH, loud_u)
            cases.append(Member(f"a default member that is a library switches a feature of a shared member on, {resolver.strip() or 'the resolver of the edition'}", files, ("u/Cargo.toml", plain_u)))

        files = Shape.root(Shape.top(["u"], more='default-members = [".", "u"]\n', deps='probe-inner = "0.1"\n'), 'pub fn run() -> String {\n    format!("{}", probe_inner::level())\n}\n')
        files |= Crate.local("u", "u", one, '\n[dependencies]\nprobe-inner = { version = "0.1", features = ["loud"] }\n')
        cases.append(Member("a default member that is a library switches a feature of a crate of the registry on", files, ("u/Cargo.toml", Crate.manifest("u", rest='\n[dependencies]\nprobe-inner = "0.1"\n'))))

        files = Shape.root(Shape.top(["a", "u"], more='default-members = [".", "u"]\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", 'pub fn value() -> i32 {\n    "no number"\n}\n')
        cases.append(Member("a default member that is a library does not compile", files, ("u/src/lib.rs", one)))

        files = Shape.root(Shape.top(["a", "u"], more='default-members = [".", "u"]\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", 'pub fn value() -> i32 {\n    let unused = 1;\n    1\n}\n', '\n[lints.rust]\nunused_variables = "deny"\n')
        cases.append(Member("a default member that is a library fails by a lint of its own", files, ("u/src/lib.rs", one)))

        files = Shape.root(Shape.top(["a", "u"], more='default-members = [".", "u"]\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one)
        files["u/build.rs"] = Part.script("default-member")
        cases.append(Member("a default member that is a library has a build script", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "crates/*"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("crates/bs", "bs", one)
        files["crates/bs/build.rs"] = Part.script("unused-script")
        files |= Crate.local("crates/pm", "pm", 'use proc_macro::TokenStream;\n\n#[proc_macro]\npub fn nothing(_: TokenStream) -> TokenStream {\n    TokenStream::new()\n}\n', lib='\n[lib]\nproc-macro = true\n')
        files["crates/pm/build.rs"] = Part.script("unused-macro")
        files |= Crate.local("crates/user", "user", 'pm::nothing!();\n\npub fn value() -> i32 {\n    bs::value()\n}\n', '\n[dependencies]\nbs = { path = "../bs" }\npm = { path = "../pm" }\n')
        cases.append(Member("members nobody uses below a pattern: a build script, a procedural macro and their user", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "d"], deps='a = { path = "a" }\n\n[dev-dependencies]\nd = { path = "d" }\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("d", "d", one)
        files["d/build.rs"] = Part.script("dev-dependency")
        cases.append(Member("a member with a build script that the page names as a dev dependency only", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "d"], deps='a = { path = "a" }\n\n[build-dependencies]\nd = { path = "d" }\n'))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("d", "d", one)
        files["d/build.rs"] = Part.script("build-dependency")
        cases.append(Member("a member with a build script that the page names as a build dependency, and the page has no build script", files, ("a/src/lib.rs", two)))

        dev = 'a = { path = "a" }\n\n[dev-dependencies]\na = { path = "a", features = ["loud"] }\n'
        files = Shape.root(Shape.top(["a"], more='resolver = "1"\n', deps=dev))
        files |= Crate.local("a", "a", Part.LOUD, Part.FEATURE)
        cases.append(Member("resolver 1 unites the feature a dev dependency asks for", files, ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a"], more='resolver = "2"\n', deps=dev)))))

        other = "a = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\na = { path = \"a\", features = [\"loud\"] }\n"
        files = Shape.root(Shape.top(["a"], more='resolver = "1"\n', deps=other))
        files |= Crate.local("a", "a", Part.LOUD, Part.FEATURE)
        cases.append(Member("resolver 1 unites the feature a dependency for another platform asks for", files, ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a"], more='resolver = "2"\n', deps=other)))))

        asks_b = 'pub fn run() -> String {\n    format!("{}", b::value())\n}\n'
        given = '\n[workspace.dependencies]\na = { path = "libs/a", features = ["loud"] }\n'
        files = Shape.root(Shape.top(["crates/b"], deps='b = { path = "crates/b" }\n') + given, asks_b)
        files |= Crate.local("libs/a", "a", Part.LOUD, Part.FEATURE)
        files |= Crate.local("crates/b", "b", 'pub fn value() -> i32 {\n    a::value() + 1000\n}\n', '\n[dependencies]\na.workspace = true\n')
        cases.append(Member("a path of [workspace.dependencies] counts from the root, and its feature reaches a member two folders down", files, ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["crates/b"], deps='b = { path = "crates/b" }\n') + given.replace(', features = ["loud"]', "")))))

        unchecked = '\n[profile.dev]\noverflow-checks = false\n'
        files = Shape.root(Shape.top(["a"]))
        files |= Crate.local("a", "a", Part.WRAPS, unchecked)
        cases.append(Member("a profile in the manifest of a member is not taken, at the root it is", files, ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a"]) + unchecked))))

        wraps = 'pub fn run() -> String {\n    let sum = std::hint::black_box(i32::MAX) + std::hint::black_box(1);\n    format!("{sum} {}", a::value())\n}\n'
        files = Shape.root(Shape.top(["a"]) + unchecked, wraps)
        files |= Crate.local("a", "a", one)
        cases.append(Member("an overflow in the page itself with the profile of the root, then without it", files, ("Cargo.toml", Crate.manifest("page", lib=Shape.LIB, rest=Shape.top(["a"])))))

        lints = '\n[lints]\nworkspace = true\n\n[workspace.lints.rust]\ndead_code = "deny"\n'
        files = Shape.root(Shape.top(["a"]) + lints, 'fn spare() -> i32 {\n    3\n}\n\n' + Shape.ASK)
        files |= Crate.local("a", "a", one)
        cases.append(Member("dead code in the page itself, denied by [workspace.lints]", files, ("index.rs", Shape.ASK)))

        files = Shape.root(Shape.top(["a"], deps='a = { path = "a" }\nprobe-inner = "0.1"\n'), 'pub fn run() -> String {\n    format!("{} {}", a::value(), probe_inner::level())\n}\n')
        files |= Crate.local("a", "a", one, '\n[patch.crates-io]\nprobe-inner = { path = "../fake" }\n')
        cases.append(Member("[patch] in the manifest of a member, which cargo does not take", files, ("a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["crates/*"], more='exclude = ["./crates/broken"]\n', deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files["crates/broken/Cargo.toml"] = "this is no manifest\n"
        cases.append(Member("exclude names its folder with ./ in front", files, ("crates/a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["./crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files |= Crate.local("crates/b", "b", one)
        cases.append(Member("a pattern with ./ in front", files, ("crates/a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["pi"], deps='probe-inner = "0.1"\n'), 'pub fn run() -> String {\n    format!("{}", probe_inner::level())\n}\n')
        files |= Crate.local("pi", "probe-inner", 'pub fn level() -> i32 {\n    777\n}\n')
        cases.append(Member("a member nobody uses has the name and version of the crate of the registry the page uses", files, ("pi/src/lib.rs", 'pub fn level() -> i32 {\n    888\n}\n')))

        files = Shape.root(Shape.top(["a", "z"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("z", "z", 'pub fn value() -> i32 {\n    777\n}\n', lib='\n[lib]\nname = "a"\n')
        cases.append(Member("a member nobody uses whose library has the crate name of the member the page uses", files, [("z/src/lib.rs", 'pub fn value() -> i32 {\n    888\n}\n'), ("a/src/lib.rs", two)]))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        cases.append(Member("a pattern through a folder that is a link to a folder inside", files, ("real/a/src/lib.rs", two), prepare=Part.linked_folder))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        cases.append(Member("a pattern meets a link to a folder outside, with a build script there", files, ("crates/a/src/lib.rs", two), prepare=Part.linked_entry))

        files = Shape.root(Shape.top(["a", "u"]))
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one, '\n[dependencies]\noutside = { path = "../../outside" }\n')
        cases.append(Member("a member nobody uses names a path dependency outside the served folder", files, ("a/src/lib.rs", two), prepare=Part.outside))

        files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files |= Crate.local("crates/p", "p", one)
        cases.append(Member("a pattern meets a folder whose manifest is a named pipe", files, ("crates/a/src/lib.rs", two), prepare=Part.pipe, native=False))

        for members in (['.', 'a'], ['a/'], ['a/../a'], ['']):
            files = Shape.root(Shape.top(members))
            files |= Crate.local("a", "a", one)
            cases.append(Member(f"members = {json.dumps(members)}", files, ("a/src/lib.rs", two)))

        given = '[package]\nname = "page"\nversion = "0.1.0"\nedition.workspace = true\npublish = false\n' + Shape.LIB + Shape.top(["a"]) + '\n[workspace.package]\nedition = "EDITION"\n'
        files = Shape.root("", 'pub fn run() -> String {\n    let async = a::value();\n    format!("{async}")\n}\n')
        files["Cargo.toml"] = given.replace("EDITION", "2015")
        files["src/main.rs"] = 'extern crate page;\n\nfn main() {\n    println!("{}", page::run());\n}\n'
        files |= Crate.local("a", "a", one)
        cases.append(Member("the page takes its edition from [workspace.package]: 2015, then 2024", files, ("Cargo.toml", given.replace("EDITION", "2024"))))

        filling = "# filling\n" * 1_800_000
        files = Shape.root(Shape.top(["a"]))
        files |= Crate.local("a", "a", Part.LOUD, '\n[features]\ndefault = ["loud"]\nloud = []\n' + filling)
        cases.append(Member("a member the page uses with a manifest over 16 MiB changes to another content of the same length", files, ("a/Cargo.toml", Crate.manifest("a", rest='\n[features]\ndefault = ["soft"]\nsoft = []\n' + filling))))

        files = Shape.root(Shape.top(["a", "u"], deps='a = { path = "a" }\nprobe-step = "1"\n'), 'pub fn run() -> String {\n    format!("{} {}", a::value(), probe_step::step())\n}\n')
        files |= Crate.local("a", "a", one)
        files |= Crate.local("u", "u", one, '\n[dependencies]\nprobe-step = "1.0.0"\n' + filling)
        cases.append(Member("a member nobody uses with a manifest over 16 MiB begins to pin a crate of the page, in the same length", files, ("u/Cargo.toml", Crate.manifest("u", rest='\n[dependencies]\nprobe-step = "=1.0.0"\n' + "#" + filling[2:]))))

        for change in (Part.arrives_with_the_old_time, Part.arrives_plainly):
            files = Shape.root(Shape.top(["crates/*"], deps='a = { path = "crates/a" }\nprobe-step = "1"\n'), 'pub fn run() -> String {\n    format!("{} {}", a::value(), probe_step::step())\n}\n')
            files |= Crate.local("crates/a", "a", one)
            cases.append(Member(f"a member nobody uses that pins a crate of the page to an older version: {change.__name__}", files, [(change, None), ("crates/a/src/lib.rs", two)]))

        files = Shape.root(Shape.top(["crates/*"], more='exclude = ["a/../crates/broken"]\n', deps='a = { path = "crates/a" }\n'))
        files |= Crate.local("crates/a", "a", one)
        files |= Crate.local("crates/broken", "broken", 'pub fn value() -> i32 {\n    "no number"\n}\n', '\n[dependencies]\na = { path = "../a", features = ["loud"] }\n')
        files["crates/a/src/lib.rs"] = Part.LOUD
        files["crates/a/Cargo.toml"] = Crate.manifest("a", rest=Part.FEATURE)
        files["a/keep.txt"] = "x"
        cases.append(Member("exclude names its folder over x/.., which cargo does not take for an exclusion", files, ("crates/a/src/lib.rs", two)))

        files = Shape.root(Shape.top(["a", "*" * 1 + "a" + "*b" * 16]))
        files |= Crate.local("a", "a", one)
        cases.append(Member("a pattern with 17 stars that meets nothing", files, ("a/src/lib.rs", two)))

        odd = "\u00e4 b"
        asks = 'pub fn run() -> String {\n    format!("{} {}", a::value(), b::value())\n}\n'
        for label, members, deps in (
            ("a member and a path dependency in a folder with a space and a letter that is not ASCII", [f"{odd}/m"], f'a = {{ path = "{odd}/m" }}\nb = {{ path = "{odd}/b" }}\n'),
            ("path dependencies written with //, ./ and x/..", [], f'a = {{ path = "{odd}//m/" }}\nb = {{ path = "./{odd}/m/../b" }}\n'),
            ("a pattern below a folder with a space and a letter that is not ASCII", [f"{odd}/[a-z]"], f'a = {{ path = "{odd}/m" }}\nb = {{ path = "{odd}/b" }}\n'),
        ):
            files = Shape.root(Shape.top(members, deps=deps), asks)
            files |= Crate.local(f"{odd}/m", "a", one)
            files |= Crate.local(f"{odd}/b", "b", one)
            cases.append(Member(label, files, (f"{odd}/b/src/lib.rs", two)))

        return cases


class Review(Sweep):
    BASE_PORT = 29580
    STEPS = {
        "1.0.0": 'pub fn step() -> i32 {\n    1\n}\n',
        "1.1.0": 'pub fn step() -> i32 {\n    11\n}\n',
    }

    def lay(self, folder, files):
        marks = str(self.work / "marks")
        super().lay(folder, {path: content.replace(Part.MARKS, marks) for path, content in files.items()})

    def run(self):
        for version, body in self.STEPS.items():
            Vendor.CRATES[("probe-step", version)] = {
                "Cargo.toml": f'[package]\nname = "probe-step"\nversion = "{version}"\nedition = "2021"\n\n[lib]\npath = "src/lib.rs"\n',
                "src/lib.rs": body,
            }
        workspace.Catalogue = Cases
        super().run()
        marks = self.work / "marks"
        found = sorted(marks.iterdir()) if marks.exists() else []
        print(f"marks: {len(found)}")
        for mark in found:
            print(f"     {mark.name} from {mark.read_text()}")
        for row in self.rows:
            refused = [verdict for verdict in row["verdicts"] if verdict == "refused"]
            if refused and (row["lockfile"] != "missing" or row["lockfile at the end"] != "missing") and row["native before"] == "not run":
                print(f"LOCK {row['number']:02d} {row['way']} refused, and the lockfile is {row['lockfile']} then {row['lockfile at the end']}")


if __name__ == "__main__":
    Review(sys.argv[1], sys.argv[2], [int(number) for number in sys.argv[3:]]).run()
