import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import snap37
snap37.NAMES[:] = ["PWD", "OLDPWD"]
class Pwd(snap37.Snap):
    def cases(self):
        return {
            "[env] PWD forced": ({"project": '[env]\nPWD = { value = "/forced", force = true }\n'}, {}),
            "[env] PWD relative and forced": ({"project": '[env]\nPWD = { value = "sub", relative = true, force = true }\n'}, {}),
            "[env] PWD not forced": ({"project": '[env]\nPWD = "/plain"\n'}, {}),
            "[env] OLDPWD forced": ({"project": '[env]\nOLDPWD = { value = "/old", force = true }\n'}, {}),
            "no setting": ({}, {}),
        }
if __name__ == "__main__":
    Pwd(sys.argv[1], sys.argv[2], int(sys.argv[3]), [tuple(a.split("=", 1)) for a in sys.argv[4:]]).run([])
