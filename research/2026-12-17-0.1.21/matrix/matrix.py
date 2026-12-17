import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path


class Crate:
    MAIN = 'fn main() {\n    println!("{}", page::run());\n}\n'
    TOOLCHAIN = '[toolchain]\nchannel = "nightly-2026-11-14"\n'

    @staticmethod
    def manifest(name, version="0.1.0", edition="2024", lib="", rest=""):
        return f'[package]\nname = "{name}"\nversion = "{version}"\nedition = "{edition}"\npublish = false\n{lib}\n{rest}'

    @staticmethod
    def local(folder, name, body, rest="", version="0.1.0", lib=""):
        return {
            f"{folder}/Cargo.toml": Crate.manifest(name, version=version, lib=lib, rest=rest),
            f"{folder}/src/lib.rs": body,
        }

    @staticmethod
    def page(body, rest):
        return {
            "Cargo.toml": Crate.manifest("page", lib='\n[lib]\npath = "index.rs"\n', rest=rest),
            "index.rs": body,
            "src/main.rs": Crate.MAIN,
            "rust-toolchain.toml": Crate.TOOLCHAIN,
        }


class Vendor:
    CRATES = {
        ("probe-inner", "0.1.0"): {
            "Cargo.toml": '[package]\nname = "probe-inner"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\npath = "src/lib.rs"\n\n[features]\nloud = []\n',
            "src/lib.rs": 'pub struct Token(pub i32);\n\npub fn read(token: Token) -> i32 {\n    token.0\n}\n\npub fn level() -> i32 {\n    let unused = 1;\n    if cfg!(fast) {\n        100\n    } else if cfg!(feature = "loud") {\n        10\n    } else {\n        1\n    }\n}\n',
        },
        ("probe-inner", "0.2.0"): {
            "Cargo.toml": '[package]\nname = "probe-inner"\nversion = "0.2.0"\nedition = "2021"\n\n[lib]\npath = "src/lib.rs"\n',
            "src/lib.rs": 'pub struct Token(pub i32);\n\npub fn level() -> i32 {\n    2\n}\n',
        },
        ("probe-outer", "0.1.0"): {
            "Cargo.toml": '[package]\nname = "probe-outer"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\npath = "src/lib.rs"\n\n[dependencies]\nprobe-inner = "0.1"\n',
            "src/lib.rs": 'pub fn outer() -> i32 {\n    probe_inner::level() + 1000\n}\n\npub fn make(value: i32) -> probe_inner::Token {\n    probe_inner::Token(value)\n}\n',
        },
    }

    @staticmethod
    def lay(folder):
        for (name, version), files in Vendor.CRATES.items():
            place = folder / f"{name}-{version}"
            sums = {}
            for path, content in files.items():
                (place / path).parent.mkdir(parents=True, exist_ok=True)
                (place / path).write_text(content)
                sums[path] = hashlib.sha256(content.encode()).hexdigest()
            package = hashlib.sha256(f"{name}-{version}".encode()).hexdigest()
            (place / ".cargo-checksum.json").write_text(json.dumps({"files": sums, "package": package}))


class Case:
    def __init__(self, name, files, change, note="", environment=None, ways=("plain", "interface")):
        self.name = name
        self.files = files
        self.changes = change if isinstance(change, list) else [change]
        self.note = note
        self.environment = environment or {}
        self.ways = ways


class Catalogue:
    C = 'use std::sync::atomic::{AtomicI32, Ordering};\n\npub static COUNT: AtomicI32 = AtomicI32::new(0);\n\npub const STEP: i32 = 1;\n\npub fn bump() -> i32 {\n    COUNT.fetch_add(STEP, Ordering::Relaxed) + STEP\n}\n'

    @staticmethod
    def cases(absolute):
        cases = []

        files = Crate.page(
            'pub fn run() -> String {\n    format!("{} {} {}", a::twice(), b::once(), c::COUNT.load(std::sync::atomic::Ordering::Relaxed))\n}\n',
            '\n[dependencies]\na = { path = "a" }\nb = { path = "b" }\nc = { path = "c" }\n',
        )
        files |= Crate.local("a", "a", 'pub fn twice() -> i32 {\n    c::bump();\n    c::bump()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("b", "b", 'pub fn once() -> i32 {\n    c::bump()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("c", "c", Catalogue.C)
        cases.append(Case("diamond, one static of the shared library", files, ("c/src/lib.rs", Catalogue.C.replace("STEP: i32 = 1", "STEP: i32 = 10"))))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    b::value() + 100\n}\n', '\n[dependencies]\nb = { path = "../b" }\n')
        files |= Crate.local("b", "b", 'pub fn value() -> i32 {\n    c::value() + 10\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("chain of three libraries", files, ("c/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", alias::value())\n}\n', '\n[dependencies]\nalias = { package = "mylib", path = "mylib" }\n')
        files |= Crate.local("mylib", "mylib", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("a dependency renamed with package", files, ("mylib/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n')))

        files = Crate.page(
            'use std::any::TypeId;\n\npub fn run() -> String {\n    let same = TypeId::of::<one::Kind>() == TypeId::of::<two::Kind>();\n    format!("{} {} {same}", one::value(), two::value())\n}\n',
            '\n[dependencies]\none = { package = "mylib", path = "mylib" }\ntwo = { package = "mylib", path = "mylib" }\n',
        )
        files |= Crate.local("mylib", "mylib", 'pub struct Kind;\n\npub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("one library under two names", files, ("mylib/src/lib.rs", 'pub struct Kind;\n\npub fn value() -> i32 {\n    2\n}\n')))

        files = Crate.page(
            'use std::any::TypeId;\n\npub fn run() -> String {\n    let same = TypeId::of::<old::Kind>() == TypeId::of::<new::Kind>();\n    format!("{} {} {} {same}", old::value(), new::value(), a::value())\n}\n',
            '\n[dependencies]\nold = { package = "ver", path = "v1" }\nnew = { package = "ver", path = "v2" }\na = { path = "a" }\n',
        )
        files |= Crate.local("v1", "ver", 'pub struct Kind;\n\npub fn value() -> i32 {\n    1\n}\n')
        files |= Crate.local("v2", "ver", 'pub struct Kind;\n\npub fn value() -> i32 {\n    2\n}\n', version="0.2.0")
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    ver::value() + 100\n}\n', '\n[dependencies]\nver = { path = "../v1" }\n')
        cases.append(Case("two versions of one local library", files, ("v1/src/lib.rs", 'pub struct Kind;\n\npub fn value() -> i32 {\n    5\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", a::value(), b::value())\n}\n', '\n[dependencies]\na = { path = "a" }\nb = { path = "b" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    c::value()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("b", "b", 'pub fn value() -> i32 {\n    c::value()\n}\n', '\n[dependencies]\nc = { path = "../c", features = ["loud"] }\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    if cfg!(feature = "loud") { 100 } else { 1 }\n}\n', '\n[features]\nloud = []\n')
        cases.append(Case("features of a shared library are united", files, ("b/Cargo.toml", Crate.manifest("b", rest='\n[dependencies]\nc = { path = "../c" }\n')), note="the change takes the feature away in a manifest"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a", features = ["extra"] }\n')
        files |= Crate.local("a", "a", '#[cfg(feature = "extra")]\npub fn value() -> i32 {\n    c::value() + 100\n}\n\n#[cfg(not(feature = "extra"))]\npub fn value() -> i32 {\n    0\n}\n', '\n[dependencies]\nc = { path = "../c", optional = true }\n\n[features]\nextra = ["dep:c"]\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("an optional library behind a feature", files, ("Cargo.toml", Crate.manifest("page", lib='\n[lib]\npath = "index.rs"\n', rest='\n[dependencies]\na = { path = "a" }\n')), note="the change takes the feature away in the manifest of the page"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    c::value()\n}\n', '\n[dependencies]\nc = { path = "../c", default-features = false }\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    if cfg!(feature = "std") { 100 } else { 1 }\n}\n', '\n[features]\ndefault = ["std"]\nstd = []\n')
        cases.append(Case("default features of a library switched off", files, ("a/Cargo.toml", Crate.manifest("a", rest='\n[dependencies]\nc = { path = "../c" }\n')), note="the change switches them on in a manifest"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", probe_outer::outer())\n}\n', '\n[dependencies]\nprobe-outer = "0.1"\n')
        cases.append(Case("a crate from the registry with a crate of its own", files, ("index.rs", 'pub fn run() -> String {\n    format!("{}", probe_outer::outer() + 1)\n}\n'), note="the change is in the page"))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", probe_inner::read(a::made()), probe_inner::read(probe_outer::make(7)))\n}\n', '\n[dependencies]\na = { path = "a" }\nprobe-inner = "0.1"\nprobe-outer = "0.1"\n')
        files |= Crate.local("a", "a", 'pub fn made() -> probe_inner::Token {\n    probe_inner::Token(3)\n}\n', '\n[dependencies]\nprobe-inner = "0.1"\n')
        cases.append(Case("a type of a crate crosses a library, a crate and the page", files, ("a/src/lib.rs", 'pub fn made() -> probe_inner::Token {\n    probe_inner::Token(4)\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {} {}", probe_inner::level(), probe_outer::outer(), a::value())\n}\n', '\n[dependencies]\nprobe-inner = "0.2"\nprobe-outer = "0.1"\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    probe_inner::level()\n}\n', '\n[dependencies]\nprobe-inner = { version = "0.1", features = ["loud"] }\n')
        cases.append(Case("two versions of one crate from the registry, one with a feature", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    probe_inner::level() + 5\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', "\n[target.'cfg(unix)'.dependencies]\na = { path = \"a\" }\n\n[target.'cfg(windows)'.dependencies]\nw = { path = \"w\" }\n")
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    1\n}\n')
        files |= Crate.local("w", "w", 'compile_error!("this library is for another target");\n')
        cases.append(Case("libraries named for a target", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    1\n}\n', '\n[dev-dependencies]\nt = { path = "../t" }\n\n[build-dependencies]\nu = { path = "../u" }\n')
        files |= Crate.local("t", "t", 'pub fn value() -> i32 {\n    1\n}\n')
        files |= Crate.local("u", "u", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("a library with a dev and a build dependency of its own", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", b::value())\n}\n', '\n[dependencies]\nb = { path = "b" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    1\n}\n', '\n[dev-dependencies]\nb = { path = "../b" }\n')
        files |= Crate.local("b", "b", 'pub fn value() -> i32 {\n    a::value() + 10\n}\n', '\n[dependencies]\na = { path = "../a" }\n')
        cases.append(Case("a cycle through a dev dependency", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", a::value(), c::value())\n}\n', f'\n[dependencies]\na = {{ path = "a" }}\nc = {{ path = "{absolute}/c" }}\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    c::value() + 10\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("one library by a relative and by an absolute path", files, ("c/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n'), note="an absolute path is refused while the interface is on"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n\n[lints.rust]\nunused_variables = "deny"\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    let unused = 1;\n    1\n}\n')
        cases.append(Case("lints of the page do not reach a library", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    let unused = 1;\n    2\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    b::value()\n}\n', '\n[dependencies]\nb = { path = "../b" }\n')
        files |= Crate.local("b", "b", 'pub fn value() -> i32 {\n    let unused = 1;\n    1\n}\n', '\n[lints.rust]\nunused_variables = "deny"\n')
        cases.append(Case("lints of an inner library fail it", files, ("b/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n'), note="natively an error first, and the change repairs it"))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", a::value(), probe_inner::level())\n}\n', '\n[dependencies]\na = { path = "a" }\nprobe-inner = "0.1"\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    if cfg!(fast) { 100 } else { 1 }\n}\n')
        cases.append(Case("--cfg from RUSTFLAGS reaches the page, a library and a crate", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    if cfg!(fast) { 200 } else { 2 }\n}\n'), environment={"RUSTFLAGS": "--cfg fast"}, ways=("plain",)))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", a::value(), probe_inner::level())\n}\n', '\n[dependencies]\na = { path = "a" }\nprobe-inner = "0.1"\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    if cfg!(fast) { 100 } else { 1 }\n}\n')
        files |= {".cargo/config.toml": '[build]\nrustflags = ["--cfg", "fast"]\n'}
        cases.append(Case("--cfg from build.rustflags reaches the page, a library and a crate", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    if cfg!(fast) { 200 } else { 2 }\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", a::value(), probe_inner::level())\n}\n', '\n[dependencies]\na = { path = "a" }\nprobe-inner = "0.1"\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    1\n}\n')
        files |= {".cargo/config.toml": '[build]\nrustflags = ["-D", "unused_variables"]\n'}
        cases.append(Case("-D from build.rustflags is capped for a crate and holds for a library", files, ("a/src/lib.rs", 'pub fn value() -> i32 {\n    let unused = 1;\n    2\n}\n'), note="the change adds an unused variable to the library: natively an error"))

        files = Crate.page(
            'pub fn run() -> String {\n    format!("{} {} {} {}", cfg!(debug_assertions), a::checked(), c::checked(), c::added(i32::MAX))\n}\n',
            '\n[dependencies]\na = { path = "a" }\nc = { path = "c" }\n\n[profile.dev.package.c]\noverflow-checks = false\ndebug-assertions = false\n',
        )
        files |= Crate.local("a", "a", 'pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n')
        files |= Crate.local("c", "c", 'pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n\npub fn added(value: i32) -> i32 {\n    std::hint::black_box(value) + std::hint::black_box(1)\n}\n')
        cases.append(Case("a profile for one package of the chain", files, ("c/src/lib.rs", 'pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n\npub fn added(value: i32) -> i32 {\n    std::hint::black_box(value) + std::hint::black_box(2)\n}\n')))

        files = Crate.page(
            'pub fn run() -> String {\n    format!("{} {}", a::checked(), probe_inner::level())\n}\n',
            '\n[dependencies]\na = { path = "a" }\nprobe-inner = "0.1"\n\n[profile.dev.package."*"]\ndebug-assertions = false\n',
        )
        files |= Crate.local("a", "a", 'pub fn checked() -> bool {\n    cfg!(debug_assertions)\n}\n')
        cases.append(Case("a profile for every package but the page", files, ("a/src/lib.rs", 'pub fn checked() -> bool {\n    !cfg!(debug_assertions)\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    c::value()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    1\n}\n')
        files |= {"c/build.rs": 'fn main() {}\n'}
        cases.append(Case("a build script in the leaf of a chain", files, ("c/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n'), note="refused; the answer should name c"))

        files = Crate.page(
            'pub fn run() -> String {\n    {\n        let _first = a::Guard("a");\n        let _second = b::Guard("b");\n        c::note("body");\n    }\n    c::taken()\n}\n',
            '\n[dependencies]\na = { path = "a" }\nb = { path = "b" }\nc = { path = "c" }\n',
        )
        files |= Crate.local("a", "a", 'pub struct Guard(pub &\'static str);\n\nimpl Drop for Guard {\n    fn drop(&mut self) {\n        c::note(self.0);\n    }\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("b", "b", 'pub struct Guard(pub &\'static str);\n\nimpl Drop for Guard {\n    fn drop(&mut self) {\n        c::note(self.0);\n    }\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        log = 'use std::sync::Mutex;\n\nstatic LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());\n\npub fn note(text: &str) {\n    LOG.lock().unwrap().push(String::from(text));\n}\n\npub fn taken() -> String {\n    std::mem::take(&mut *LOG.lock().unwrap()).join(SEPARATOR)\n}\n\nconst SEPARATOR: &str = ",";\n'
        files |= Crate.local("c", "c", log)
        cases.append(Case("destructors of two libraries write to a static of a third", files, ("c/src/lib.rs", log.replace('= ",";', '= ";";'))))

        files = Crate.page(
            'use std::any::TypeId;\n\npub fn run() -> String {\n    let boxed: Box<dyn c::Named> = a::boxed();\n    let same = a::kind() == b::kind() && a::kind() == TypeId::of::<c::Shared>();\n    format!("{} {} {} {same}", b::described(&a::Own), b::through(boxed.as_ref()), b::sum::<a::Own>())\n}\n',
            '\n[dependencies]\na = { path = "a" }\nb = { path = "b" }\nc = { path = "c" }\n',
        )
        files |= Crate.local("a", "a", 'use std::any::TypeId;\n\npub struct Own;\n\nimpl c::Named for Own {\n    fn name(&self) -> String {\n        String::from("own")\n    }\n}\n\nimpl c::Weighed for Own {\n    const WEIGHT: i32 = 7;\n}\n\npub fn boxed() -> Box<dyn c::Named> {\n    Box::new(c::Shared)\n}\n\npub fn kind() -> TypeId {\n    TypeId::of::<c::Shared>()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("b", "b", 'use std::any::TypeId;\n\npub fn described<T: c::Named>(value: &T) -> String {\n    value.name()\n}\n\npub fn through(value: &dyn c::Named) -> String {\n    value.name()\n}\n\npub fn sum<T: c::Weighed>() -> i32 {\n    T::WEIGHT + <c::Shared as c::Weighed>::WEIGHT\n}\n\npub fn kind() -> TypeId {\n    TypeId::of::<c::Shared>()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        named = 'pub trait Named {\n    fn name(&self) -> String;\n}\n\npub trait Weighed {\n    const WEIGHT: i32;\n}\n\npub struct Shared;\n\nimpl Named for Shared {\n    fn name(&self) -> String {\n        String::from("shared")\n    }\n}\n\nimpl Weighed for Shared {\n    const WEIGHT: i32 = 1;\n}\n'
        files |= Crate.local("c", "c", named)
        cases.append(Case("a trait of a third library: generic, dyn, associated const, TypeId", files, ("c/src/lib.rs", named.replace("WEIGHT: i32 = 1", "WEIGHT: i32 = 100").replace('"shared"', '"common"'))))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", other::value(), inner_lib::value())\n}\n', '\n[dependencies]\na-pkg = { path = "a" }\nb = { path = "b" }\n')
        files |= Crate.local("a", "a-pkg", 'pub fn value() -> i32 {\n    1\n}\n', lib='\n[lib]\nname = "other"\n')
        files |= Crate.local("b", "b", 'pub fn value() -> i32 {\n    2\n}\n', lib='\n[lib]\nname = "inner_lib"\npath = "source/entry.rs"\n')
        files["b/source/entry.rs"] = files.pop("b/src/lib.rs")
        cases.append(Case("libraries whose crate name and source path differ from the package", files, ("b/source/entry.rs", 'pub fn value() -> i32 {\n    3\n}\n')))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub use b::value;\n', '\n[dependencies]\nb = { path = "nested/b" }\n')
        files |= Crate.local("a/nested/b", "b", 'mod part;\n\npub fn value() -> i32 {\n    part::VALUE\n}\n')
        files["a/nested/b/src/part.rs"] = 'pub const VALUE: i32 = 1;\n'
        cases.append(Case("a library inside the folder of another, a change in its module", files, ("a/nested/b/src/part.rs", 'pub const VALUE: i32 = 2;\n')))

        files = Crate.page('pub fn run() -> String {\n    let point = a::made();\n    format!("{} {} {}", c::sum(&point), std::mem::size_of::<c::Point>(), a::listed().len())\n}\n', '\n[dependencies]\na = { path = "a" }\nc = { path = "c" }\n')
        files |= Crate.local("a", "a", 'pub fn made() -> c::Point {\n    c::Point::new(3)\n}\n\npub fn listed() -> Vec<c::Point> {\n    vec![c::Point::new(1), c::Point::new(2)]\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        small = 'pub struct Point {\n    x: i32,\n}\n\nimpl Point {\n    pub fn new(x: i32) -> Point {\n        Point { x }\n    }\n}\n\npub fn sum(point: &Point) -> i64 {\n    i64::from(point.x)\n}\n'
        large = 'pub struct Point {\n    x: i32,\n    y: i64,\n    z: [u8; 3],\n}\n\nimpl Point {\n    pub fn new(x: i32) -> Point {\n        Point { x, y: 1000, z: [1, 2, 3] }\n    }\n}\n\npub fn sum(point: &Point) -> i64 {\n    i64::from(point.x) + point.y + i64::from(point.z[2])\n}\n'
        files |= Crate.local("c", "c", small)
        cases.append(Case("the layout of a type of the leaf changes, and back", files, [("c/src/lib.rs", large), ("c/src/lib.rs", small), ("c/src/lib.rs", large)]))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", x::value(), a::value())\n}\n', '\n[dependencies]\nx = { package = "first", path = "first" }\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    x::value() + 100\n}\n', '\n[dependencies]\nx = { package = "second", path = "../second" }\n')
        files |= Crate.local("first", "first", 'pub fn value() -> i32 {\n    1\n}\n')
        files |= Crate.local("second", "second", 'pub fn value() -> i32 {\n    2\n}\n')
        cases.append(Case("one name for two different libraries in two crates", files, [("second/src/lib.rs", 'pub fn value() -> i32 {\n    3\n}\n'), ("first/src/lib.rs", 'pub fn value() -> i32 {\n    4\n}\n')]))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", a::value(), b::value())\n}\n', '\n[dependencies]\na = { path = "a" }\nb = { path = "b" }\n')
        files |= Crate.local("a", "a", 'mod util;\n\npub fn value() -> i32 {\n    util::VALUE\n}\n')
        files |= Crate.local("b", "b", 'mod util;\n\npub fn value() -> i32 {\n    util::VALUE\n}\n')
        files["a/src/util.rs"] = 'pub const VALUE: i32 = 1;\n'
        files["b/src/util.rs"] = 'pub const VALUE: i32 = 2;\n'
        cases.append(Case("modules of the same name in two libraries", files, [("b/src/util.rs", 'pub const VALUE: i32 = 20;\n'), ("a/src/util.rs", 'pub const VALUE: i32 = 10;\n')]))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    1\n}\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    7\n}\n')
        with_c = Crate.manifest("a", rest='\n[dependencies]\nc = { path = "../c" }\n')
        cases.append(Case("a library begins to use another, and stops again", files, [("a/Cargo.toml", with_c), ("a/src/lib.rs", 'pub fn value() -> i32 {\n    c::value() + 1\n}\n'), ("c/src/lib.rs", 'pub fn value() -> i32 {\n    8\n}\n'), ("a/src/lib.rs", 'pub fn value() -> i32 {\n    1\n}\n'), ("a/Cargo.toml", Crate.manifest("a"))], note="the first change alone adds the edge in the manifest"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    b::value() + 100\n}\n', '\n[dependencies]\nb = { path = "../b" }\n')
        files |= Crate.local("b", "b", 'pub fn value() -> i32 {\n    c::value::<i32>() + 10\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        generic = 'pub const BASE: i32 = 1;\n\n#[inline]\npub fn value<T: From<i32>>() -> T {\n    T::from(BASE)\n}\n'
        files |= Crate.local("c", "c", generic)
        cases.append(Case("a const behind a generic inline function of the leaf, changed, the middle changed, the leaf back", files, [("c/src/lib.rs", generic.replace("BASE: i32 = 1", "BASE: i32 = 2")), ("b/src/lib.rs", 'pub fn value() -> i32 {\n    c::value::<i32>() + 20\n}\n'), ("c/src/lib.rs", generic)]))

        files = Crate.page('pub fn run() -> String {\n    format!("{} {}", a::value(), probe_inner::level())\n}\n', '\n[dependencies]\na = { path = "a" }\nprobe-inner = "0.1"\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    probe_inner::level() + 100\n}\n', '\n[dependencies]\nprobe-inner = "0.1"\n')
        cases.append(Case("a feature of a crate is switched on by a library, then the page moves to its other version", files, [("a/Cargo.toml", Crate.manifest("a", rest='\n[dependencies]\nprobe-inner = { version = "0.1", features = ["loud"] }\n')), ("Cargo.toml", Crate.manifest("page", lib='\n[lib]\npath = "index.rs"\n', rest='\n[dependencies]\na = { path = "a" }\nprobe-inner = "0.2"\n'))], note="both changes are in manifests and change the lockfile"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    c::value()\n}\n', '\n[dependencies]\nc = { path = "../c" }\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("the version of the leaf changes, then its edition", files, [("c/Cargo.toml", Crate.manifest("c", version="0.3.0")), ("c/Cargo.toml", Crate.manifest("c", version="0.3.0", edition="2018")), ("c/src/lib.rs", 'pub fn value() -> i32 {\n    let async = 2;\n    async\n}\n')], note="the last change compiles only in the edition 2015"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", '#[cfg(feature = "extra")]\npub fn value() -> i32 {\n    c::value() + 100\n}\n\n#[cfg(not(feature = "extra"))]\npub fn value() -> i32 {\n    0\n}\n', '\n[dependencies]\nc = { path = "../c", optional = true }\n\n[features]\nextra = ["dep:c"]\n')
        files |= Crate.local("c", "c", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("an optional library whose feature is off, then on", files, [("c/src/lib.rs", 'pub fn value() -> i32 {\n    2\n}\n'), ("Cargo.toml", Crate.manifest("page", lib='\n[lib]\npath = "index.rs"\n', rest='\n[dependencies]\na = { path = "a", features = ["extra"] }\n'))]))

        files = Crate.page('#[cfg(target_os = "macos")]\npub fn run() -> String {\n    format!("mac {}", m::value())\n}\n\n#[cfg(target_os = "linux")]\npub fn run() -> String {\n    format!("linux {}", l::value())\n}\n', "\n[target.'cfg(target_os = \"macos\")'.dependencies]\nm = { path = \"m\" }\n\n[target.'cfg(target_os = \"linux\")'.dependencies]\nl = { path = \"l\" }\n")
        files |= Crate.local("m", "m", 'pub fn value() -> i32 {\n    1\n}\n', '\n[dependencies]\ndeep = { path = "../deep" }\n')
        files |= Crate.local("l", "l", 'pub fn value() -> i32 {\n    2\n}\n')
        files |= Crate.local("deep", "deep", 'pub fn value() -> i32 {\n    3\n}\n')
        cases.append(Case("a library for macOS with a library of its own, and one for Linux", files, [("l/src/lib.rs", 'pub fn value() -> i32 {\n    20\n}\n'), ("m/src/lib.rs", 'pub fn value() -> i32 {\n    10\n}\n'), ("m/Cargo.toml", Crate.manifest("m"))], note="the last change takes the edge to deep away in the manifest of the library that is not built"))

        files = Crate.page('pub fn run() -> String {\n    format!("{}", a::value())\n}\n', '\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", 'pub fn value() -> i32 {\n    1\n}\n')
        cases.append(Case("a crate from the registry comes into a library and goes again", files, [("a/Cargo.toml", Crate.manifest("a", rest='\n[dependencies]\nprobe-outer = "0.1"\n')), ("a/src/lib.rs", 'pub fn value() -> i32 {\n    probe_outer::outer()\n}\n'), ("a/src/lib.rs", 'pub fn value() -> i32 {\n    1\n}\n'), ("a/Cargo.toml", Crate.manifest("a"))]))

        return cases


class Probe:
    BASE_PORT = 21104

    def __init__(self, program, work, only):
        self.program = program
        self.work = Path(work)
        self.only = only
        self.home = self.work / "cargo-home"
        self.vendor = self.work / "vendor"
        self.cache = self.work / "cache"
        self.rows = []

    def environment(self, extra):
        kept = {name: value for name, value in os.environ.items() if not name.startswith(("CARGO_", "RUST", "RUSTERPRET_"))}
        kept |= {"CARGO_HOME": str(self.home), "RUSTERPRET_CACHE": str(self.cache), "RUSTERPRET_TOKEN": "matrix-token"}
        return kept | extra

    def lay(self, folder, files):
        for path, content in files.items():
            (folder / path).parent.mkdir(parents=True, exist_ok=True)
            (folder / path).write_text(content)

    def native(self, folder, case, step):
        done = subprocess.run(["cargo", "run", "--offline", "-q", "--target-dir", str(folder.parent / "native-target")], cwd=folder, env=self.environment(case.environment), capture_output=True, text=True)
        (folder.parent / f"native-{step}.txt").write_text(f"exit {done.returncode}\n{done.stdout}\n{done.stderr}")
        if done.returncode == 0:
            return f"0 {done.stdout.strip()}"
        said = done.stderr
        kind = "panic" if "panicked at" in said else "error"
        first = next((line for line in said.splitlines() if line.startswith(("error", "thread"))), "")
        return f"{done.returncode} {kind}: {first[:90]}"

    def serve(self, site, way, case, port, log):
        options = ["serve", "--port", str(port)] + (["--api"] if way == "interface" else [])
        out = open(log, "w")
        child = subprocess.Popen([self.program] + options, cwd=site, env=self.environment(case.environment), stdout=out, stderr=subprocess.STDOUT)
        for _ in range(3000):
            if child.poll() is not None:
                return child
            if any(line.startswith("http://") for line in Path(log).read_text().splitlines()):
                return child
            time.sleep(0.02)
        return child

    def get(self, port):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/", timeout=120) as answer:
                return f"{answer.status} {answer.read().decode().strip()}"
        except urllib.error.HTTPError as error:
            body = error.read().decode()
            lines = [line.strip() for line in body.splitlines() if line.strip()]
            first = next((line for line in lines[1:] if line), lines[0] if lines else "")
            return f"{error.code} {error.headers.get('X-Rusterpret-Error')}: {first[:110]}"
        except Exception as error:
            return f"no answer: {error}"

    def stop(self, child):
        child.terminate()
        try:
            child.wait(timeout=20)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()

    def verdict(self, native, served):
        code = served.split(" ", 1)[0]
        if native.startswith("0 "):
            if served == f"200 {native[2:]}":
                return "as native"
            if code == "501":
                return "refused"
            return "DIFFERENT"
        if code == "501":
            return "refused"
        if code == "500" and ("panic" in native) == ("runtime" in served):
            return "fails as native"
        return "DIFFERENT"

    def run(self):
        if self.work.exists():
            shutil.rmtree(self.work)
        Vendor.lay(self.vendor)
        self.home.mkdir(parents=True)
        (self.home / "config.toml").write_text(f'[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "{self.vendor}"\n')
        index = 0
        for number, case in enumerate(Catalogue.cases("ABSOLUTE"), 1):
            if self.only and number not in self.only:
                continue
            folder = self.work / f"case-{number:02d}"
            twin = folder / "native"
            sites = {way: folder / way / "site" for way in case.ways}
            for place in [twin] + list(sites.values()):
                files = {path: content.replace("ABSOLUTE", str(place)) for path, content in case.files.items()}
                self.lay(place, files)
            before = self.native(twin, case, "before")
            lock = (twin / "Cargo.lock").read_bytes() if (twin / "Cargo.lock").exists() else None
            results = {}
            for way, site in sites.items():
                port = self.BASE_PORT + index % 12
                index += 1
                first = self.serve(site, way, case, port, folder / f"{way}-first.log")
                one = self.get(port)
                again = self.get(port)
                if again != one:
                    one = f"{one} BUT THEN {again}"
                written = (site / "Cargo.lock").read_bytes() if (site / "Cargo.lock").exists() else None
                self.stop(first)
                second = self.serve(site, way, case, port, folder / f"{way}-second.log")
                two = self.get(port)
                results[way] = [one, two, [], "equal" if written == lock else ("missing" if written is None else "other bytes"), second, port]
            afters = []
            for step, (path, content) in enumerate(case.changes, 1):
                for place in [twin] + list(sites.values()):
                    if content is None:
                        (place / path).unlink()
                    else:
                        (place / path).parent.mkdir(parents=True, exist_ok=True)
                        (place / path).write_text(content.replace("ABSOLUTE", str(place)))
                afters.append(self.native(twin, case, f"after-{step}"))
                for way, result in results.items():
                    result[2].append(self.get(result[5]))
            final = (twin / "Cargo.lock").read_bytes() if (twin / "Cargo.lock").exists() else None
            for way, result in results.items():
                self.stop(result[4])
                site = sites[way]
                kept = (site / "Cargo.lock").read_bytes() if (site / "Cargo.lock").exists() else None
                result.append("equal" if kept == final else ("missing" if kept is None else "other bytes"))
            for way, (one, two, threes, lockfile, _, _, lastlock) in results.items():
                verdicts = [self.verdict(before, one), self.verdict(before, two)] + [self.verdict(after, three) for after, three in zip(afters, threes)]
                self.rows.append({"number": number, "case": case.name, "note": case.note, "way": way, "native before": before, "first start": one, "second start": two, "native after": afters, "after the change": threes, "lockfile": lockfile, "lockfile at the end": lastlock, "verdicts": verdicts})
                print(f"{number:02d} {way:9s} {' / '.join(verdicts):45s} lock {lockfile:11s} then {lastlock:11s} {case.name}", flush=True)
                print(f"     native {before!r} -> {afters!r}", flush=True)
                print(f"     served {one!r} | {two!r} -> {threes!r}", flush=True)
        (self.work / "rows.json").write_text(json.dumps(self.rows, indent=1))


if __name__ == "__main__":
    Probe(sys.argv[1], sys.argv[2], [int(number) for number in sys.argv[3:]]).run()
