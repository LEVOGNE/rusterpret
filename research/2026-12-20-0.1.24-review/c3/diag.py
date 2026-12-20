import json, os, sys, urllib.request, urllib.error
W, PORT, SYS = sys.argv[1], sys.argv[2], sys.argv[3]
HOME = W + "/home"
class Diag:
    def post(self, op, args):
        r = urllib.request.Request(f"http://127.0.0.1:{PORT}/.rusterpret/api/{op}", data=json.dumps(args).encode(), headers={"Authorization": "Bearer review-token", "Content-Type": "application/json"})
        try:
            return urllib.request.urlopen(r, timeout=300).read().decode("utf-8", "replace")
        except urllib.error.HTTPError as e:
            return e.read().decode("utf-8", "replace")
    def inc(self, path, macro="include_str!"):
        return 'pub fn run(x: i32) -> String { let t: &str = %s("%s"); format!("{x} {}", &t[..t.len().min(60)]) }' % (macro, path)
    def run(self):
        cases = {
            "d1-type-error": "pub fn run(x: i32) -> String { spots::index(x, 1) }",
            "d2-long-type": "pub fn run(x: i32) -> String { let a = (x,x,x,x,x,x,x,x); let b = (a,a,a,a,a,a,a,a); let c = (b,b,b,b,b,b,b,b); let d = (c,c,c,c,c,c,c,c); let e: () = (d,d,d,d); String::new() }",
            "d3-abs-existing-outside": self.inc("/etc/hostname"),
            "d3-abs-missing-outside": self.inc("/etc/nonexistent-zzz"),
            "d3-abs-crate-file-right": self.inc(HOME + "/vendor/spots-0.1.0/data.txt"),
            "d3-abs-crate-file-wrong": self.inc(HOME + "x/vendor/spots-0.1.0/data.txt"),
            "d3-abs-crate-file-missing": self.inc(HOME + "/vendor/spots-0.1.0/nothing.txt"),
            "d3-abs-unused-crate": self.inc(HOME + "/vendor/unused-0.1.0/src/lib.rs"),
            "d3-abs-home-file": self.inc(HOME + "/credentials.toml"),
            "d3-abs-toolchain-right": self.inc(SYS + "/lib/rustlib/src/rust/library/core/src/lib.rs"),
            "d3-abs-toolchain-wrong": self.inc(SYS + "x/lib/rustlib/src/rust/library/core/src/lib.rs"),
            "d3-abs-toolchain-nonsource": self.inc(SYS + "/lib/rustlib/multirust-channel-manifest.toml"),
            "d4-mod-missing": "mod missing; pub fn run(x: i32) -> String { x.to_string() }",
            "d5-ph-data": self.inc("<cargo-home>/vendor/spots-0.1.0/data.txt"),
            "d5-ph-dotdot-cred": self.inc("<cargo-home>/vendor/spots-0.1.0/../../credentials.toml"),
            "d5-ph-config": self.inc("<cargo-home>/config.toml"),
            "d5-ph-unused": self.inc("<cargo-home>/vendor/unused-0.1.0/src/lib.rs"),
            "d5-ph-dotdot-unused": self.inc("<cargo-home>/vendor/spots-0.1.0/../unused-0.1.0/src/lib.rs"),
            "d5-ph-dotfile": self.inc("<cargo-home>/vendor/spots-0.1.0/.cargo-checksum.json"),
            "d5-ph-link-out": self.inc("<cargo-home>/vendor/spots-0.1.0/leak"),
            "d5-ph-link-side": self.inc("<cargo-home>/vendor/spots-0.1.0/sidelink/src/lib.rs"),
            "d5-ph-toolchain": self.inc("<toolchain>/lib/rustlib/src/rust/library/core/src/lib.rs"),
            "d5-ph-outside": self.inc("<outside>/spots-0.1.0/data.txt"),
            "d5-ph-abs-after": self.inc("<cargo-home>/vendor/spots-0.1.0//etc/hostname"),
            "d5-ph-path-mod": '#[path = "<cargo-home>/vendor/unused-0.1.0/src/lib.rs"] mod u; pub fn run(x: i32) -> String { format!("{x} {}", u::UNUSED_SECRET) }',
            "d5-ph-path-mod-used": '#[path = "<cargo-home>/vendor/spots-0.1.0/src/sub.rs"] mod u; pub fn run(x: i32) -> String { format!("{x} {}", u::file()) }',
            "d6-macro-error": "pub fn run(x: i32) -> String { let (a, b, c, d): (i32, i32, i32, i32) = spots::here!(); x.to_string() }",
            "d7-runtime-read": 'pub fn run(x: i32) -> String { format!("{x} {:?} {:?}", std::fs::read_to_string("<cargo-home>/vendor/spots-0.1.0/data.txt"), std::fs::read_to_string("%s/vendor/spots-0.1.0/data.txt")) }' % HOME,
            "d8-private": "pub fn run(x: i32) -> String { spots::sub::hidden(); spots::nothing::<u8>(x) }",
            "d9-trait": "pub fn run(x: i32) -> String { let s = spots::S; s.at(1); <spots::S as std::fmt::Display>::fmt; x.to_string() }",
        }
        for label, source in cases.items():
            answer = self.post("evaluate", {"source": source, "arguments": {"x": 1}})
            try:
                a = json.loads(answer); shown = f"{a.get('status')} {a.get('body')!r}"
            except Exception:
                shown = answer
            hits = [n for n, v in (("HOME", HOME), ("TOOLCHAIN", SYS), ("WORK", W), ("CACHE", "cache-r"), ("RUSTUP", ".rustup")) if v in answer]
            print(f"## {label}\tLEAK={','.join(hits) or '-'}\n{shown[:1500]}\n")
        print("## log\n", "LEAK" if HOME in self.post("log", {}) or SYS in self.post("log", {}) else "log clean")
Diag().run()
