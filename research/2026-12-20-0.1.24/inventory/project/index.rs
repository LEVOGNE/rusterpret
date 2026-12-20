use std::sync::Mutex;

static SEEN: Mutex<String> = Mutex::new(String::new());

fn caught(work: impl Fn() -> i32 + std::panic::UnwindSafe) -> String {
    std::panic::set_hook(Box::new(|info| {
        *SEEN.lock().unwrap() = format!("{} | {:?}", info.location().unwrap().file(), info.location());
    }));
    let _ = std::panic::catch_unwind(work);
    let _ = std::panic::take_hook();
    SEEN.lock().unwrap().clone()
}

pub fn run(x: i32) -> String {
    match x {
        1 => probe_paths::place().to_owned(),
        2 => caught(|| probe_paths::third(&[1])),
        3 => caught(|| probe_paths::generic(&[1])),
        4 => probe_paths::inner_caller().to_owned(),
        5 => probe_paths::here!().to_owned(),
        6 => probe_paths::there!().to_owned(),
        7 => probe_paths::module().to_owned(),
        8 => probe_paths::manifest().to_owned(),
        9 => probe_paths::manifest_path().to_owned(),
        10 => probe_paths::included().to_owned(),
        11 => probe_paths::located(),
        12 => file!().to_owned(),
        13 => mylib::place().to_owned(),
        14 => caught(|| mylib::third(&[1])),
        15 => env!("CARGO_MANIFEST_DIR").to_owned(),
        16 => mylib::manifest().to_owned(),
        17 => caught(|| std::time::Duration::from_secs_f64(-1.0).as_secs() as i32),
        18 => caught(|| (0..3).step_by(std::hint::black_box(0)).count() as i32),
        19 => caught(|| char::from_digit(1, std::hint::black_box(99)).map_or(0, |c| c as i32)),
        20 => format!("{:?}", std::env::current_dir()),
        21 => format!("{:?}", std::env::current_exe()),
        22 => format!("{:?}", std::env::args().collect::<Vec<_>>()),
        23 => format!("{:?}", std::env::temp_dir()),
        24 => format!("{:?}", std::env::home_dir()),
        25 => format!("{:?}", std::fs::canonicalize(".")),
        26 => format!("{:?}", std::fs::canonicalize("mylib/../index.rs")),
        27 => format!("{:?}", std::path::absolute("index.rs")),
        28 => format!("{:?}", std::fs::read_link("/proc/self/exe")),
        29 => format!("{:?}", std::fs::read_link("/proc/self/cwd")),
        30 => format!("{:?}", std::fs::read_to_string("/proc/self/environ").map(|t| t.len())),
        31 => format!("{:?}", std::fs::read_to_string("/proc/self/cmdline")),
        32 => format!("{:?}", std::fs::read("/nonexistent/file").map(|t| t.len())),
        33 => format!("{:?}", std::env::var("CARGO_MANIFEST_DIR")),
        34 => format!("{:?}", std::env::var("CARGO_HOME")),
        35 => format!("{:?}", std::env::var("HOME")),
        36 => format!("{:?}", std::env::var("PATH")),
        37 => format!("{:?}", std::env::var("CARGO")),
        38 => format!("{:?}", std::env::vars().map(|(name, value)| format!("{name}={}", value.len())).collect::<Vec<_>>()),
        39 => format!("{}", std::backtrace::Backtrace::force_capture()),
        40 => format!("{:?}", std::fs::read_dir(".").map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).collect::<Vec<_>>())),
        41 => format!("{:?}", option_env!("CARGO_HOME")),
        42 => format!("{:?} {:?}", option_env!("CARGO"), option_env!("RUSTC")),
        43 => format!("{:?}", std::fs::canonicalize("/proc/self/cwd")),
        44 => format!("{:?}", std::env::var("PWD")),
        45 => format!("{:?}", std::env::var("TMPDIR")),
        46 => format!("{:?}", std::env::var("RUSTERPRET_CACHE")),
        47 => format!("{:?}", std::env::var("RUSTUP_HOME")),
        48 => format!("{:?}", std::env::var("RUSTUP_TOOLCHAIN")),
        49 => format!("{:?}", std::env::var("LD_LIBRARY_PATH")),
        50 => format!("{:?}", std::env::var("OLDPWD")),
        51 => probe_paths::envs(),
        52 => format!("{:?}", probe_paths::WHERE),
        53 => format!("{:?}", probe_paths::NAMES),
        54 => format!("{:?}", std::fs::read_link("leads-out")),
        55 => format!("{:?}", std::fs::canonicalize("leads-out")),
        56 => format!("{:?} {:?} {:?}", option_env!("HOME"), option_env!("SECRET_PROBE"), option_env!("TMPDIR")),
        57 => mylib::envs(),
        58 => probe_paths::secret(),
        59 => format!("{:?}", probe_paths::ask!("SECRET_PROBE")),
        60 => format!("{:?}", probe_paths::ask!("HOME")),
        _ => x.to_string(),
    }
}
