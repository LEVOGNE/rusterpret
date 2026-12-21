import sys
from pathlib import Path

p = Path("src/main.rs")
s = p.read_text()
M = {
    "by-content": ("""                let place = after.strip_suffix(b"\\n").unwrap_or(after);
                allowed.iter().any(|allowed| allowed.as_slice() == place)""", """                let place = after.strip_suffix(b"\\n").unwrap_or(after);
                allowed.is_empty() || place.starts_with(Stock::TOOLCHAIN.as_bytes())"""),
    "no-remap": ("""            .env("CARGO_ENCODED_RUSTFLAGS", Self::encoded(toolchain))""", """            .env("RUSTFLAGS", Self::FLAGS)"""),
    "no-place-back": ("""        if !library || !self.stock.veil.is_empty() {
            return None;
        }""", """        if true || !library || !self.stock.veil.is_empty() {
            return None;
        }"""),
    "no-path-back": ("""            let places = self.places(&diagnostic);""", """            let places = Vec::new();"""),
    "no-mapping": ("""                .remap_path_prefix
                .push((real,""", """                .remap_path_prefix
                .retain(|_| (real.clone(), 0).1 == 1);
            let _ = ((real,"""),
}
a, b = M[sys.argv[1]]
assert s.count(a) >= 1, sys.argv[1]
s = s.replace(a, b)
p.write_text(s)
