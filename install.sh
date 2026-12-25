#!/bin/sh
set -eu

version="0.1.39"
toolchain="nightly-2026-11-14"
path_before="$PATH"
PATH="$PATH:${CARGO_HOME:-$HOME/.cargo}/bin"
folder=""
previous=""
for argument in "$@"; do
    case "$argument" in
        --root=*) folder="${argument#--root=}/bin" ;;
    esac
    if [ "$previous" = "--root" ]; then
        folder="$argument/bin"
    fi
    previous="$argument"
done

if [ "$(uname -s)" = "Darwin" ] && ! xcode-select -p >/dev/null 2>&1; then
    echo "Rusterpret needs the Command Line Tools of Xcode to link programs." >&2
    echo "Install them with this command, then run the Rusterpret installer again:" >&2
    echo >&2
    echo "    xcode-select --install" >&2
    exit 1
fi

if [ "$(uname -s)" = "Linux" ] && ! command -v cc >/dev/null 2>&1; then
    echo "Rusterpret needs a C compiler to link programs, and the command cc was not found." >&2
    echo "Install the build tools of your distribution, then run the Rusterpret installer again." >&2
    echo "On Debian and Ubuntu:" >&2
    echo >&2
    echo "    sudo apt install build-essential" >&2
    exit 1
fi

if ! command -v rustup >/dev/null 2>&1; then
    echo "Rusterpret $version: installing rustup, the official installer of Rust from https://rustup.rs ..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
    if ! command -v rustup >/dev/null 2>&1; then
        echo "rustup could not be installed. Install it with the command shown on https://rustup.rs and run this installer again." >&2
        exit 1
    fi
fi

echo "Rusterpret $version: installing the Rust toolchain $toolchain (1.0 to 1.5 GB on disk) ..."
rustup toolchain install "$toolchain" --no-self-update --profile minimal --component rustc-dev --component llvm-tools --component rust-src

echo "Rusterpret $version: building the rusterpret command ..."
rustup run "$toolchain" cargo install "rusterpret@$version" "$@"

PATH="$path_before"
echo
echo "Rusterpret $version is installed. Try it:"
echo
echo "    echo 'pub fn run() -> i32 { 6 * 7 }' > hello.rs"
echo "    rusterpret serve hello.rs"
echo
echo "Then open http://127.0.0.1:8787/ in your browser."
echo "The first start prepares the standard library once, which takes about 15 seconds."
if [ -n "$folder" ]; then
    echo
    echo "The rusterpret command is in $folder. Start it from there, or add that folder to PATH."
elif ! command -v rusterpret >/dev/null 2>&1; then
    echo
    echo "The rusterpret command is not on your PATH yet. Open a new terminal, or add ~/.cargo/bin to PATH."
fi
