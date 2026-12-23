#!/bin/bash
# mkcase.sh <name>  : legt cases/<name>/proj an, die Konfiguration kommt von stdin nach proj/.cargo/config.toml
K=$WORK/keys-036
c=$K/cases/$1
rm -rf "$c"; mkdir -p "$c/proj/src" "$c/proj/.cargo" "$c/home"
cp -r "$K/home/registry" "$c/home/"
printf '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nadler2 = "=2.0.1"\n' > "$c/proj/Cargo.toml"
printf 'pub fn run(x: u32) -> u32 { adler2::adler32_slice(&x.to_le_bytes()) }\n' > "$c/proj/src/lib.rs"
cp "$K/base.lock" "$c/proj/Cargo.lock"
sed "s#@K@#$K#g; s#@C@#$c#g" > "$c/proj/.cargo/config.toml"
