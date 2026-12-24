import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
from snap37 import Snap
class More(Snap):
    def cases(self):
        return {
            "include beside, relative env inside": ({"project": 'include = ["extra.toml"]\n', "extra": '[env]\nA = { value = "rel", relative = true }\nB = "from include"\n'}, {}),
            "include deeper, relative env inside": ({"project": 'include = ["deep/x/extra.toml"]\n', "deep": '[env]\nA = { value = "rel", relative = true }\n'}, {}),
            "include optional and missing": ({"project": 'include = [{ path = "none.toml", optional = true }]\n[env]\nB = "x"\n'}, {}),
            "reserved: STOOD under env": ({"project": '[env]\nRUSTERPRET_CALLS_STOOD = { value = "/etc", force = true }\n'}, {}),
            "reserved: STOOD with an escape in the key": ({"project": '[env]\n"RUSTERPRET_CALLS_STOO\\u0044" = { value = "/etc", force = true }\n'}, {}),
            "reserved: STOOD as dotted value key": ({"project": '[env]\nRUSTERPRET_CALLS_STOOD.value = "/etc"\nRUSTERPRET_CALLS_STOOD.force = true\n'}, {}),
            "reserved: STOOD in the home": ({"home": '[env]\nRUSTERPRET_CALLS_STOOD = { value = "/etc", force = true }\n'}, {}),
            "STOOD in the server environment": ({}, {"RUSTERPRET_CALLS_STOOD": "/etc", "A": "plain"}),
            "PWD in the server environment and [env] PWD forced": ({"project": '[env]\nPWD = { value = "/forced", force = true }\n'}, {}),
        }
    def lay(self, base, files):
        files = dict(files)
        extra = files.pop("extra", None); deep = files.pop("deep", None)
        site, home = super().lay(base, files)
        if extra: (site / ".cargo/extra.toml").write_text(extra)
        if deep:
            (site / ".cargo/deep/x").mkdir(parents=True); (site / ".cargo/deep/x/extra.toml").write_text(deep)
        return site, home
if __name__ == "__main__":
    More(sys.argv[1], sys.argv[2], int(sys.argv[3]), [tuple(a.split("=", 1)) for a in sys.argv[4:]]).run([])
