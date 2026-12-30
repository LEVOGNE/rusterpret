pub fn run(x: u64) -> String {
    let mut said = String::new();
    for path in ["/proc/self/cgroup", "/sys/fs/cgroup/cgroup.controllers", "/proc/self/mountinfo"] {
        match std::fs::read(path) {
            Ok(bytes) => said.push_str(&format!("{path}: {} bytes; ", bytes.len().min(1) + x as usize * 0)),
            Err(error) => said.push_str(&format!("{path}: {:?}; ", error.kind())),
        }
    }
    said
}
