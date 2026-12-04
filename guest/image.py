import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


class Image:
    GUEST = "/sbin/rusterpret-guest"
    PROGRAM = "/usr/bin/rusterpret"
    CACHE = "/cache"
    SOURCES = "lib/rustlib/src"
    EMPTY = ("proc", "dev", "work", "tmp")
    LEFT = ("cargo", "project", "lock")
    CALL = '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"about","arguments":{}}}\n'

    def __init__(self, program, cache, image):
        self.base = Path(__file__).resolve().parent
        self.program = Path(program).resolve()
        self.cache = Path(cache).resolve()
        self.image = Path(image).resolve()
        self.lines = []

    def output(self, command, **options):
        return subprocess.run(command, check=True, text=True, capture_output=True, **options).stdout

    def guest(self):
        target = self.base.parent / "target/guest"
        self.output(["cargo", "build", "--release", "--target-dir", str(target)], cwd=self.base)
        return target / "release/rusterpret-guest"

    def libraries(self, program):
        found = []
        for line in self.output(["ldd", str(program)]).splitlines():
            parts = line.split()
            named = parts[2] if "=>" in parts and len(parts) > 2 else parts[0]
            if named.startswith("/"):
                found.append(Path(os.path.normpath(named)))
        return found

    def place(self, stage, source, inside):
        target = stage / str(inside).lstrip("/")
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
        shutil.copymode(source, target)
        return target

    def toolchain(self):
        for library in self.libraries(self.program):
            if library.name.startswith("librustc_driver"):
                return library.parent.parent
        raise SystemExit("image.py: the program is not linked against the compiler")

    def prepared(self, stage):
        cache = stage / self.CACHE.lstrip("/")
        cache.mkdir(parents=True)
        for folder in self.cache.iterdir():
            if (folder / "ready").is_file():
                shutil.copytree(folder, cache / folder.name, ignore=shutil.ignore_patterns(*self.LEFT, "seed-*"))
        with tempfile.TemporaryDirectory() as site:
            environment = dict(os.environ, RUSTERPRET_CACHE=str(cache))
            answer = subprocess.run(
                [str(self.program), "mcp", site],
                input=self.CALL,
                text=True,
                capture_output=True,
                env=environment,
                timeout=600,
            )
        if '"isError":false' not in answer.stdout:
            raise SystemExit(f"image.py: the program did not answer with the staged cache: {answer.stdout} {answer.stderr}")
        for folder in cache.iterdir():
            for name in self.LEFT:
                left = folder / name
                if left.is_dir():
                    shutil.rmtree(left)
                elif left.exists():
                    left.unlink()
        if not list(cache.glob("*/seed-*")):
            raise SystemExit("image.py: the program left no kept library functions in the staged cache")

    def size(self, path):
        if path.is_file():
            return path.stat().st_size
        return sum(entry.stat().st_size for entry in path.rglob("*") if entry.is_file())

    def note(self, stage, inside):
        path = stage / str(inside).lstrip("/")
        self.lines.append(f"{self.size(path):>12} {inside}")

    def digest(self, path):
        digest = hashlib.sha256()
        with path.open("rb") as source:
            for block in iter(lambda: source.read(1 << 20), b""):
                digest.update(block)
        return digest.hexdigest()

    def build(self):
        guest = self.guest()
        toolchain = self.toolchain()
        with tempfile.TemporaryDirectory() as folder:
            stage = Path(folder) / "stage"
            stage.mkdir()
            self.place(stage, guest, self.GUEST)
            self.place(stage, self.program, self.PROGRAM)
            for inside in (self.GUEST, self.PROGRAM):
                self.note(stage, inside)
            libraries = sorted(set(self.libraries(self.program) + self.libraries(guest)))
            for library in libraries:
                self.place(stage, library, library)
                self.note(stage, library)
            sources = toolchain / self.SOURCES
            shutil.copytree(sources, stage / str(sources).lstrip("/"), symlinks=True)
            self.note(stage, sources)
            self.prepared(stage)
            self.note(stage, self.CACHE)
            for name in self.EMPTY:
                (stage / name).mkdir(exist_ok=True)
            self.image.parent.mkdir(parents=True, exist_ok=True)
            self.output(
                ["mksquashfs", str(stage), str(self.image), "-all-root", "-noappend", "-comp", "zstd", "-quiet", "-no-progress"]
            )
            total = self.size(stage)
        self.lines.append(f"{total:>12} all files before compression")
        self.lines.append(f"{self.image.stat().st_size:>12} {self.image.name}")
        self.lines.append(f"SHA-256 {self.digest(self.image)}  {self.image.name}")
        report = "\n".join(self.lines) + "\n"
        self.image.with_name(self.image.name + ".txt").write_text(report)
        print(report, end="")

    @classmethod
    def main(cls):
        if len(sys.argv) != 4:
            print("usage: image.py <rusterpret program> <cache folder> <image>", file=sys.stderr)
            return 2
        cls(*sys.argv[1:]).build()
        return 0


if __name__ == "__main__":
    sys.exit(Image.main())
