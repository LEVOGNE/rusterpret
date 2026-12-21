import sys
from pathlib import Path

p = Path("src/main.rs")
s = p.read_text()
M = {
    "plain-behind": ("""            placed: guarded,""", """            placed: false,"""),
    "plain-folder": ("""        let (_, library, _) = Library::places(&cache, guarded);""", """        let (_, library, _) = Library::places(&cache, false);"""),
    "real-path-read": ("""        !self.own && path.is_absolute() && (text || !inside)""", """        !self.own
            && path.is_absolute()
            && match text {
                true => !plain.starts_with(Library::TOOLCHAIN),
                false => !inside,
            }"""),
    "no-placeholder-read": ("""            .chain(
                fs::canonicalize(Library::TOOLCHAIN)
                    .ok()
                    .map(|real| (String::from(Stock::TOOLCHAIN.trim_end_matches('/')), real)),
            )""", ""),
    "placed-plain": ("""        if !placed {
            return Self::FLAGS.replace(' ', "\\u{1f}");
        }""", """        if placed {
            return Self::FLAGS.replace(' ', "\\u{1f}");
        }"""),
    "mcp-plain": ("""        let (_, library, _) = Library::places(&cache, guarded);""", """        let guarded = guarded && served;
        let (_, library, _) = Library::places(&cache, guarded);"""),
    "playground-plain": ("""        if let Err((_, report)) = Library::prepare(&cache, &journal, limit, true) {""", """        if let Err((_, report)) = Library::prepare(&cache, &journal, limit, false) {"""),
    "present-always": ("""        let written = named && path.is_relative() && self.present(path);""", """        let written = (named || true) && path.is_relative() && self.present(path);"""),
}
a, b = M[sys.argv[1]]
assert s.count(a) == 1, sys.argv[1]
p.write_text(s.replace(a, b))
