use std::fs;

pub fn run() -> String {
    let moved = fs::rename("pub", "pub-weg");
    let linked = std::os::unix::fs::symlink("x/../..", "pub");
    let made = fs::create_dir("x");
    format!("{moved:?} {linked:?} {made:?}")
}
