use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

unsafe extern "C" {
    fn pthread_create(
        thread: *mut usize,
        attribute: *const c_void,
        start: extern "C" fn(*mut c_void) -> *mut c_void,
        argument: *mut c_void,
    ) -> i32;
    fn pthread_join(thread: usize, value: *mut *mut c_void) -> i32;
    fn syscall(number: i64, ...) -> i64;
    fn sched_yield() -> i32;
}

static WORD: AtomicU32 = AtomicU32::new(0);
static OTHER: AtomicU32 = AtomicU32::new(0);
static WOKEN: AtomicU32 = AtomicU32::new(0);

struct Futex;

impl Futex {
    const NUMBER: i64 = if cfg!(target_arch = "aarch64") {
        98
    } else {
        202
    };
    const WAKE: i32 = 1;
    const WAIT: i32 = 9;
    const PRIVATE: i32 = 128;
    const EVERY: u32 = u32::MAX;

    fn said(answer: i64) -> String {
        match answer {
            ..0 => format!(
                "{answer}/{}",
                std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
            ),
            _ => format!("{answer}"),
        }
    }

    fn wait(address: usize, operation: i32, value: u32, bits: u32) -> i64 {
        unsafe {
            syscall(
                Self::NUMBER,
                address,
                operation,
                value,
                0usize,
                0usize,
                bits,
            )
        }
    }

    fn wake(address: usize, operation: i32, count: i32) -> i64 {
        unsafe { syscall(Self::NUMBER, address, operation, count) }
    }

    fn word() -> usize {
        WORD.as_ptr() as usize
    }

    extern "C" fn waits(argument: *mut c_void) -> *mut c_void {
        let bits = argument as usize as u32;
        while WORD.load(Ordering::SeqCst) == 0 {
            Self::wait(Self::word(), Self::WAIT | Self::PRIVATE, 0, bits);
        }
        WOKEN.fetch_add(1, Ordering::SeqCst);
        std::ptr::null_mut()
    }

    fn started(bits: usize) -> usize {
        let mut thread = 0;
        unsafe {
            pthread_create(
                &mut thread,
                std::ptr::null(),
                Self::waits,
                bits as *mut c_void,
            );
        }
        thread
    }

    fn settled() {
        for _ in 0..50 {
            unsafe {
                sched_yield();
            }
        }
    }

    fn joined(threads: &[usize]) {
        for thread in threads {
            unsafe {
                pthread_join(*thread, std::ptr::null_mut());
            }
        }
    }
}

pub fn run(case: i32) -> String {
    WORD.store(0, Ordering::SeqCst);
    WOKEN.store(0, Ordering::SeqCst);
    let private = Futex::WAIT | Futex::PRIVATE;
    match case {
        0 => Futex::said(Futex::wait(Futex::word(), private, 0, 0)),
        1 => Futex::said(Futex::wait(Futex::word() + 1, private, 0, Futex::EVERY)),
        2 => Futex::said(Futex::wait(Futex::word() + 2, private, 0, 0)),
        3 => Futex::said(Futex::wait(Futex::word(), private, 5, 0)),
        4 => Futex::said(Futex::wait(Futex::word() + 3, private, 5, Futex::EVERY)),
        5 => Futex::said(Futex::wait(Futex::word(), private, 5, Futex::EVERY)),
        6 => Futex::said(Futex::wake(
            Futex::word() + 1,
            Futex::WAKE | Futex::PRIVATE,
            1,
        )),
        7 => Futex::said(Futex::wake(Futex::word(), Futex::WAKE | Futex::PRIVATE, 1)),
        8 => {
            let threads = [1, 2, 4].map(Futex::started);
            Futex::settled();
            let wrong = Futex::wake(OTHER.as_ptr() as usize, Futex::WAKE | Futex::PRIVATE, 10);
            WORD.store(1, Ordering::SeqCst);
            let woke = Futex::wake(Futex::word(), Futex::WAKE | Futex::PRIVATE, 10);
            Futex::joined(&threads);
            format!("{wrong} {} {}", woke <= 3, WOKEN.load(Ordering::SeqCst))
        }
        9 => {
            let threads = [Futex::started(1)];
            Futex::settled();
            let woke = Futex::wake(Futex::word(), Futex::WAKE, 1);
            Futex::joined(&threads);
            format!("{woke} {}", WOKEN.load(Ordering::SeqCst))
        }
        10 => Futex::said(Futex::wake(Futex::word(), Futex::WAKE, 0)),
        _ => Futex::said(Futex::wait(Futex::word(), Futex::WAIT, 5, Futex::EVERY)),
    }
}
