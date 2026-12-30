use std::sync::atomic::{AtomicU32, Ordering};

unsafe extern "C" {
    fn clock_nanosleep(clock: i32, flags: i32, request: *const [i64; 2], remain: *mut [i64; 2]) -> i32;
    fn nanosleep(request: *const [i64; 2], remain: *mut [i64; 2]) -> i32;
    fn usleep(micros: u32) -> i32;
    fn sleep(seconds: u32) -> u32;
    fn clock_gettime(clock: i32, time: *mut [i64; 2]) -> i32;
    fn sched_getaffinity(pid: i32, size: usize, mask: *mut u8) -> i32;
    fn getpid() -> i32;
    fn syscall(number: i64, ...) -> i64;
}

static WORD: AtomicU32 = AtomicU32::new(0);

fn e() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

fn sys(r: i64) -> String {
    if r < 0 { format!("{r}/{}", e()) } else { format!("{r}") }
}

fn bits(mask: &[u8]) -> u32 {
    mask.iter().map(|b| b.count_ones()).sum()
}

pub fn run(n: i32) -> String {
    let null = std::ptr::null_mut::<[i64; 2]>();
    let mut rem = [7i64, 7];
    let short = [0i64, 20_000_000];
    unsafe {
        match n {
            0 => format!("{} {:?}", clock_nanosleep(1, 0, &short, &mut rem), rem),
            1 => format!("{}", clock_nanosleep(0, 0, &short, null)),
            2 => format!("{}", clock_nanosleep(7, 0, &short, null)),
            3 => format!("{}", clock_nanosleep(2, 0, &short, null)),
            4 => format!("{}", clock_nanosleep(3, 0, &short, null)),
            5 => format!("{}", clock_nanosleep(99, 0, &short, null)),
            6 => format!("{}", clock_nanosleep(1, 0, &[0, 1_000_000_000], null)),
            7 => format!("{}", clock_nanosleep(1, 0, &[-1, 0], null)),
            8 => format!("{}", clock_nanosleep(1, 0, &[0, -1], null)),
            9 => {
                let mut now = [0i64; 2];
                clock_gettime(1, &mut now);
                let past = [now[0] - 5, 0];
                let soon = [now[0], now[1] + 20_000_000];
                let soon = [soon[0] + soon[1] / 1_000_000_000, soon[1] % 1_000_000_000];
                format!("{} {}", clock_nanosleep(1, 1, &past, null), clock_nanosleep(1, 1, &soon, null))
            }
            10 => {
                let mut now = [0i64; 2];
                clock_gettime(0, &mut now);
                format!("{}", clock_nanosleep(0, 1, &[now[0] - 5, 0], null))
            }
            11 => format!("{}", clock_nanosleep(1, 2, &short, null)),
            12 => format!("{}", clock_nanosleep(1, 0, std::ptr::null(), null)),
            13 => format!("{}", clock_nanosleep(1, 0, 8 as *const [i64; 2], null)),
            14 => format!("{} {:?}", sys(nanosleep(&short, &mut rem) as i64), rem),
            15 => sys(usleep(20_000) as i64),
            16 => format!("{}", sleep(0)),
            17 => sys(syscall(202, WORD.as_ptr(), 128, 0, &short as *const [i64; 2])),
            18 => sys(syscall(202, WORD.as_ptr(), 128, 0, &[0i64, 1_000_000_000] as *const [i64; 2])),
            19 => sys(syscall(202, WORD.as_ptr(), 128, 0, &[-1i64, 0] as *const [i64; 2])),
            20 => sys(syscall(202, WORD.as_ptr(), 128, 0, &[0i64, 0] as *const [i64; 2])),
            21 => {
                let mut now = [0i64; 2];
                clock_gettime(1, &mut now);
                sys(syscall(202, WORD.as_ptr(), 9 | 128, 0, &[now[0] - 1, 0i64] as *const [i64; 2], 0usize, u32::MAX))
            }
            22 => {
                let mut now = [0i64; 2];
                clock_gettime(0, &mut now);
                let soon = [now[0], now[1] + 20_000_000];
                let soon = [soon[0] + soon[1] / 1_000_000_000, soon[1] % 1_000_000_000];
                sys(syscall(202, WORD.as_ptr(), 9 | 128 | 256, 0, &soon as *const [i64; 2], 0usize, u32::MAX))
            }
            23 => sys(syscall(202, WORD.as_ptr(), 128 | 256, 0, &short as *const [i64; 2])),
            24 => sys(syscall(202, WORD.as_ptr(), 0, 0, &short as *const [i64; 2])),
            25 => sys(syscall(202, WORD.as_ptr(), 128, 5, &short as *const [i64; 2])),
            26 => sys(syscall(202, WORD.as_ptr(), 128, 0, 8 as *const [i64; 2])),
            30 => {
                let mut mask = [0u8; 128];
                let r = sched_getaffinity(0, 128, mask.as_mut_ptr());
                format!("{r} {} {}", bits(&mask), mask[0])
            }
            31 => {
                let mut mask = [0u8; 8];
                let r = sched_getaffinity(0, 8, mask.as_mut_ptr());
                format!("{r} {} {}", bits(&mask), mask[0])
            }
            32 => {
                let mut mask = [0xffu8; 8];
                let r = sched_getaffinity(0, 1, mask.as_mut_ptr());
                format!("{r}/{} {}", if r < 0 { e() } else { 0 }, bits(&mask))
            }
            33 => {
                let mut mask = [0xffu8; 16];
                let r = sched_getaffinity(0, 12, mask.as_mut_ptr());
                format!("{r}/{} {}", if r < 0 { e() } else { 0 }, bits(&mask))
            }
            34 => {
                let mut mask = [0u8; 128];
                let r = sched_getaffinity(getpid(), 128, mask.as_mut_ptr());
                format!("{r} {}", bits(&mask))
            }
            35 => {
                let mut mask = [0u8; 128];
                let r = sched_getaffinity(999_999, 128, mask.as_mut_ptr());
                format!("{r}/{}", if r < 0 { e() } else { 0 })
            }
            36 => {
                let mut mask = [0u8; 128];
                let r = sched_getaffinity(1, 128, mask.as_mut_ptr());
                format!("{r} {}", bits(&mask) >= 1)
            }
            37 => {
                let r = sched_getaffinity(0, 128, std::ptr::null_mut());
                format!("{r}/{}", if r < 0 { e() } else { 0 })
            }
            38 => {
                let mut mask = [0u8; 8];
                let r = sched_getaffinity(0, 0, mask.as_mut_ptr());
                format!("{r}/{}", if r < 0 { e() } else { 0 })
            }
            39 => {
                let mut mask = [0u8; 128];
                let r = syscall(204, 0, 128usize, mask.as_mut_ptr());
                format!("{} {}", sys(r), bits(&mask))
            }
            _ => String::new(),
        }
    }
}
