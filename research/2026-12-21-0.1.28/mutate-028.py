import sys
from pathlib import Path
p = Path("src/main.rs"); s = p.read_text()
M = {
 "type-at-path": ("""    fn read(&self, path: &Path, text: bool) -> io::Result<Vec<u8>> {
        let options = Files::unfollowed(false);""", """    fn read(&self, path: &Path, text: bool) -> io::Result<Vec<u8>> {
        if fs::metadata(self.root.join(path)).is_ok_and(|found| !found.is_file() && !found.is_dir()) {
            self.sources.specially(&self.root.join(path));
            return Err(io::Error::other(Self::SPECIAL));
        }
        let options = Files::unfollowed(false);"""),
 "stock-kept": ("""        if changed || stock.image.len() > Gate::stock() {""", """        if (changed && false) || stock.image.len() > Gate::stock() {"""),
}
a, b = M[sys.argv[1]]
assert s.count(a) == 1
s = s.replace(a, b)
if sys.argv[1] == "type-at-path":
    c = """            if Sources::regular(&opened).is_err() {
                return Err(Mishap::Code(Sources::SPECIAL));
            }
"""
    assert s.count(c) == 1
    s = s.replace(c, "")
p.write_text(s)
