use std::io::Write;

extern "C" fn loaded() {
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("<work>/p1/loaded.txt") {
        let program = std::env::args().next().unwrap_or_default();
        let _ = writeln!(file, "{program}");
    }
}

#[used]
#[unsafe(link_section = ".init_array")]
static LOADED: extern "C" fn() = loaded;
