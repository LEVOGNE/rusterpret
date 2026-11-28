use std::env;
use std::process::Command;

struct CompilerLibraries;

impl CompilerLibraries {
    fn link() {
        let rustc = env::var("RUSTC").unwrap_or_else(|_| String::from("rustc"));
        let output = Command::new(rustc)
            .args(["--print", "sysroot"])
            .output()
            .expect("rustc --print sysroot must run");
        let sysroot = String::from_utf8(output.stdout).expect("sysroot path must be UTF-8");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}/lib", sysroot.trim());
        println!("cargo:rustc-env=RUSTERPRET_TOOLCHAIN={}", sysroot.trim());
        println!(
            "cargo:rustc-env=RUSTERPRET_HOST={}",
            env::var("TARGET").expect("cargo sets TARGET")
        );
        println!("cargo:rustc-check-cfg=cfg(fuzzing)");
        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rerun-if-changed=rust-toolchain.toml");
    }
}

fn main() {
    CompilerLibraries::link();
}
