use std::ffi::{c_int, c_long, c_void};
use std::sync::atomic::AtomicU32;
use std::thread;

unsafe extern "C" {
    fn syscall(number: c_long, ...) -> c_long;
    fn dlsym(handle: *mut c_void, name: *const u8) -> *mut c_void;
    fn pthread_self() -> usize;
    fn pthread_join(thread: usize, value: *mut *mut c_void) -> c_int;
    fn pthread_detach(thread: usize) -> c_int;
}

static WORD: AtomicU32 = AtomicU32::new(0);

struct Strands;

impl Strands {
    const FUTEX: c_long = if cfg!(target_arch = "aarch64") {
        98
    } else {
        202
    };
    const THREAD: c_long = if cfg!(target_arch = "aarch64") {
        178
    } else {
        186
    };
    const WAIT: c_int = 9 | 128;
    const WAKE: c_int = 1 | 128;

    fn name(text: &std::ffi::CStr) -> *const u8 {
        text.as_ptr().cast()
    }

    fn woken() -> String {
        let waiters: Vec<_> = (0..2)
            .map(|_| {
                thread::spawn(|| unsafe {
                    syscall(
                        Self::FUTEX,
                        WORD.as_ptr(),
                        Self::WAIT,
                        0u32,
                        0usize,
                        0usize,
                        !0u32,
                    )
                })
            })
            .collect();
        thread::yield_now();
        thread::yield_now();
        let one = unsafe { syscall(Self::FUTEX, WORD.as_ptr(), Self::WAKE, 1i32) };
        let rest = unsafe { syscall(Self::FUTEX, WORD.as_ptr(), Self::WAKE, i32::MAX) };
        let none = unsafe { syscall(Self::FUTEX, WORD.as_ptr(), Self::WAKE, i32::MAX) };
        let ended: Vec<_> = waiters
            .into_iter()
            .map(|handle| handle.join().ok())
            .collect();
        format!("{one} {rest} {none} {ended:?}")
    }
}

pub fn run(x: i32) -> String {
    let word = 0u32;
    let mut taken = std::ptr::null_mut();
    match x {
        0 => format!("{}", unsafe {
            syscall(999, &raw const word, 9i32, 0u32, 0usize, 0usize, 7u32)
        }),
        1 => format!("{:?}", unsafe {
            dlsym(
                std::ptr::null_mut(),
                Strands::name(c"__pthread_get_minstack"),
            )
        }),
        2 => format!("{:?}", unsafe {
            dlsym(
                std::ptr::null_mut(),
                Strands::name(c"__pthread_get_minstacks"),
            )
        }),
        3 => format!("{:?}", unsafe {
            dlsym(
                std::ptr::dangling_mut(),
                Strands::name(c"__pthread_get_minstack"),
            )
        }),
        4 => format!("{}", unsafe {
            syscall(Strands::FUTEX, &raw const word, 5i32, 1i32)
        }),
        5 => {
            let answer = unsafe {
                syscall(
                    Strands::FUTEX,
                    &raw const word,
                    Strands::WAIT,
                    1u32,
                    0usize,
                    0usize,
                    7u32,
                )
            };
            format!(
                "{answer} {:?}",
                std::io::Error::last_os_error().raw_os_error()
            )
        }
        6 => {
            let own = unsafe { syscall(Strands::THREAD) };
            let other = thread::spawn(|| unsafe { syscall(Strands::THREAD) })
                .join()
                .ok();
            format!("{}", other.is_some_and(|other| other != own))
        }
        7 => {
            let own = unsafe { pthread_self() };
            let other = thread::spawn(|| unsafe { pthread_self() }).join().ok();
            format!("{} {}", other.is_some_and(|other| other != own), unsafe {
                pthread_join(own, std::ptr::null_mut())
            })
        }
        8 => {
            let own = unsafe { pthread_self() };
            let other = thread::spawn(|| unsafe { pthread_self() }).join().ok();
            format!("{} {}", other.is_some_and(|other| other != own), unsafe {
                pthread_join(own, &raw mut taken)
            })
        }
        9 => format!(
            "{} {}",
            unsafe { pthread_join(77_777, std::ptr::null_mut()) },
            unsafe { pthread_detach(77_777) }
        ),
        10 => Strands::woken(),
        loose if loose < 0 => format!(
            "{}",
            (loose..0)
                .map(|round| {
                    drop(thread::spawn(move || round));
                    thread::yield_now();
                })
                .count()
        ),
        _ => format!(
            "{}",
            (0..x)
                .map(|round| thread::spawn(move || round).join())
                .filter(Result::is_ok)
                .count()
        ),
    }
}
