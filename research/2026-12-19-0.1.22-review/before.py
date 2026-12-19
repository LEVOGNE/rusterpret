import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "2026-12-17-0.1.22" / "matrix"))
import workspace
from matrix import Crate
from workspace import Member, Shape, Sweep


class Cases:
    @staticmethod
    def cases():
        loud = 'pub fn value() -> i32 {\n    if cfg!(feature = "loud") { 100 } else { 1 }\n}\n'
        filling = "# filling\n" * 1_800_000
        files = Shape.root('\n[dependencies]\na = { path = "a" }\n')
        files |= Crate.local("a", "a", loud, '\n[features]\ndefault = ["loud"]\nloud = []\n' + filling)
        change = ("a/Cargo.toml", Crate.manifest("a", rest='\n[features]\ndefault = ["soft"]\nsoft = []\n' + filling))
        return [Member("a path dependency without a workspace, with a manifest over 16 MiB that changes in the same length", files, change)]


class Before(Sweep):
    BASE_PORT = 29592

    def run(self):
        workspace.Catalogue = Cases
        super().run()


if __name__ == "__main__":
    Before(sys.argv[1], sys.argv[2], []).run()
