use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
struct Bench;
impl Bench {
    fn canonical(root: &Path, name: &str) -> bool {
        fs::canonicalize(root.join(name)).is_ok()
    }
    fn listed(root: &Path, name: &str) -> bool {
        fs::read_dir(root).is_ok_and(|entries| entries.flatten().any(|entry| entry.file_name() == name))
    }
    fn time(label: &str, rounds: u32, mut work: impl FnMut() -> bool) {
        let mut samples = Vec::new();
        for _ in 0..rounds {
            let start = Instant::now();
            assert!(work());
            samples.push(start.elapsed().as_nanos() as f64 / 1000.0);
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let at = |q: f64| samples[((samples.len() as f64 - 1.0) * q) as usize];
        println!("{label}\tmedian {:.2} µs\tp95 {:.2} µs", at(0.5), at(0.95));
    }
}
fn main() {
    let base = PathBuf::from(std::env::args().nth(1).unwrap());
    for size in [14usize, 100, 1000, 5000] {
        let root = base.join(format!("d{size}"));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        for index in 0..size {
            fs::write(root.join(format!("file{index:05}.txt")), "x").unwrap();
        }
        fs::write(root.join("page.rs"), "x").unwrap();
        let rounds = 20000;
        Bench::time(&format!("{size}\tcanonicalize"), rounds, || Bench::canonical(&root, "page.rs"));
        Bench::time(&format!("{size}\tread_dir to the end"), if size > 1000 { 2000 } else { rounds }, || Bench::listed(&root, "page.rs"));
        Bench::time(&format!("{size}\tread_dir, first entry"), if size > 1000 { 2000 } else { rounds }, || {
            fs::read_dir(&root).is_ok_and(|mut entries| entries.next().is_some())
        });
    }
}
