use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

unsafe extern "C" {
    fn pthread_create(thread: *mut usize, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: usize, value: *mut *mut c_void) -> i32;
    fn syscall(number: i64, ...) -> i64;
    fn sched_yield() -> i32;
}

static WORD: AtomicU32 = AtomicU32::new(0);
static OTHER: AtomicU32 = AtomicU32::new(0);
static WOKEN: AtomicU32 = AtomicU32::new(0);

fn e() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

fn sys(r: i64) -> String {
    if r < 0 { format!("{r}/{}", e()) } else { format!("{r}") }
}

extern "C" fn waits(arg: *mut c_void) -> *mut c_void {
    let bits = arg as usize as u32;
    unsafe {
        while WORD.load(Ordering::SeqCst) == 0 {
            syscall(202, WORD.as_ptr(), 9 | 128, 0, 0usize, 0usize, bits);
        }
    }
    WOKEN.fetch_add(1, Ordering::SeqCst);
    std::ptr::null_mut()
}

extern "C" fn panics(_: *mut c_void) -> *mut c_void {
    panic!("across the boundary")
}

pub fn run(n: i32) -> String {
    WORD.store(0, Ordering::SeqCst);
    WOKEN.store(0, Ordering::SeqCst);
    let mut t = [0usize; 4];
    unsafe {
        match n {
            0 => sys(syscall(202, WORD.as_ptr(), 9 | 128, 0, 0usize, 0usize, 0u32)),
            1 => sys(syscall(202, 8usize, 9 | 128, 0, 0usize, 0usize, u32::MAX)),
            2 => sys(syscall(202, (WORD.as_ptr() as usize + 1), 9 | 128, 0, 0usize, 0usize, u32::MAX)),
            3 => {
                let limit = [0i64, 1_000_000];
                sys(syscall(202, WORD.as_ptr(), 9 | 128, 0, limit.as_ptr(), 0usize, u32::MAX))
            }
            4 => {
                for (at, bits) in [1usize, 2, 4].into_iter().enumerate() {
                    pthread_create(&mut t[at], std::ptr::null(), waits, bits as *mut c_void);
                }
                for _ in 0..50 {
                    sched_yield();
                }
                let wrong = syscall(202, OTHER.as_ptr(), 1 | 128, 10);
                WORD.store(1, Ordering::SeqCst);
                let woke = syscall(202, WORD.as_ptr(), 1 | 128, 10);
                for at in 0..3 {
                    pthread_join(t[at], std::ptr::null_mut());
                }
                format!("{wrong} {} {}", woke <= 3, WOKEN.load(Ordering::SeqCst))
            }
            5 => {
                for (at, bits) in [1usize, 2, 4].into_iter().enumerate() {
                    pthread_create(&mut t[at], std::ptr::null(), waits, bits as *mut c_void);
                }
                for _ in 0..50 {
                    sched_yield();
                }
                WORD.store(1, Ordering::SeqCst);
                let some = syscall(202, WORD.as_ptr(), 10 | 128, 10, 0usize, 0usize, 2u32);
                let rest = syscall(202, WORD.as_ptr(), 1 | 128, 10);
                for at in 0..3 {
                    pthread_join(t[at], std::ptr::null_mut());
                }
                format!("{} {} {}", some <= 1, rest <= 3, WOKEN.load(Ordering::SeqCst))
            }
            6 => {
                pthread_create(&mut t[0], std::ptr::null(), waits, 1 as *mut c_void);
                for _ in 0..50 {
                    sched_yield();
                }
                WORD.store(1, Ordering::SeqCst);
                let woke = syscall(202, WORD.as_ptr(), 1, 1);
                pthread_join(t[0], std::ptr::null_mut());
                format!("{} {}", woke <= 1, WOKEN.load(Ordering::SeqCst))
            }
            7 => {
                pthread_create(&mut t[0], std::ptr::null(), panics, std::ptr::null_mut());
                let j = pthread_join(t[0], std::ptr::null_mut());
                format!("{j}")
            }
            8 => sys(syscall(202, WORD.as_ptr(), 9 | 128 | 256, 5, 0usize, 0usize, u32::MAX)),
            9 => sys(syscall(202, WORD.as_ptr(), 1 | 128, 0)),
            _ => String::new(),
        }
    }
}
