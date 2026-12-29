use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};

unsafe extern "C" {
    fn pthread_create(thread: *mut usize, attr: *const c_void, start: extern "C" fn(*mut c_void) -> *mut c_void, arg: *mut c_void) -> i32;
    fn pthread_join(thread: usize, value: *mut *mut c_void) -> i32;
    fn pthread_detach(thread: usize) -> i32;
    fn pthread_self() -> usize;
    fn pthread_equal(a: usize, b: usize) -> i32;
    fn pthread_attr_init(attr: *mut [u64; 8]) -> i32;
    fn pthread_attr_setstacksize(attr: *mut [u64; 8], size: usize) -> i32;
    fn pthread_attr_getstacksize(attr: *const [u64; 8], size: *mut usize) -> i32;
    fn pthread_attr_setdetachstate(attr: *mut [u64; 8], state: i32) -> i32;
    fn pthread_attr_destroy(attr: *mut [u64; 8]) -> i32;
    fn dlsym(handle: *mut c_void, name: *const u8) -> *mut c_void;
    fn syscall(number: i64, ...) -> i64;
    fn sched_yield() -> i32;
    fn pthread_exit(value: *mut c_void) -> !;
    fn pthread_kill(thread: usize, signal: i32) -> i32;
    fn pthread_cancel(thread: usize) -> i32;
}

static SEEN: AtomicU32 = AtomicU32::new(0);
static WORD: AtomicU32 = AtomicU32::new(0);

extern "C" fn start(arg: *mut c_void) -> *mut c_void {
    SEEN.fetch_add(arg as usize as u32, Ordering::SeqCst);
    arg
}

extern "C" fn waker(_: *mut c_void) -> *mut c_void {
    WORD.store(1, Ordering::SeqCst);
    unsafe { syscall(202, WORD.as_ptr(), 1 | 128, 1) };
    std::ptr::null_mut()
}

extern "C" fn exiting(_: *mut c_void) -> *mut c_void {
    SEEN.fetch_add(100, Ordering::SeqCst);
    unsafe { pthread_exit(std::ptr::null_mut()) }
}

fn e() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

fn sys(r: i64) -> String {
    if r < 0 { format!("{r}/{}", e()) } else { format!("{r}") }
}

pub fn run(n: i32) -> String {
    SEEN.store(0, Ordering::SeqCst);
    WORD.store(0, Ordering::SeqCst);
    let mut t = 0usize;
    let null = std::ptr::null_mut::<c_void>();
    unsafe {
        match n {
            0 => {
                let c = pthread_create(&mut t, std::ptr::null(), start, 5 as *mut c_void);
                let j = pthread_join(t, std::ptr::null_mut());
                format!("{c} {j} {}", SEEN.load(Ordering::SeqCst))
            }
            1 => {
                let c = pthread_create(&mut t, std::ptr::null(), start, 7 as *mut c_void);
                let mut value = null;
                let j = pthread_join(t, &mut value);
                format!("{c} {j} {}", value as usize)
            }
            2 => {
                let c = pthread_create(&mut t, std::ptr::null(), start, 3 as *mut c_void);
                let d = pthread_detach(t);
                for _ in 0..200 {
                    sched_yield();
                }
                format!("{c} {d} {}", SEEN.load(Ordering::SeqCst) == 3 || SEEN.load(Ordering::SeqCst) == 0)
            }
            3 => {
                let own = pthread_self();
                format!("{} {}", pthread_equal(own, pthread_self()) != 0, own != 0)
            }
            4 => {
                let mut attr = [0u64; 8];
                let mut size = 0usize;
                let a = pthread_attr_init(&mut attr);
                let b = pthread_attr_setstacksize(&mut attr, 1 << 20);
                let g = pthread_attr_getstacksize(&attr, &mut size);
                let c = pthread_create(&mut t, attr.as_ptr() as *const c_void, start, 2 as *mut c_void);
                let d = pthread_attr_destroy(&mut attr);
                let j = pthread_join(t, std::ptr::null_mut());
                format!("{a} {b} {g} {size} {c} {d} {j} {}", SEEN.load(Ordering::SeqCst))
            }
            5 => {
                let mut attr = [0u64; 8];
                pthread_attr_init(&mut attr);
                let b = pthread_attr_setstacksize(&mut attr, 1);
                format!("{b}")
            }
            6 => {
                let found = dlsym(null, b"pthread_create\0".as_ptr());
                let missing = dlsym(null, b"no_such_symbol_here\0".as_ptr());
                format!("{} {}", !found.is_null(), missing.is_null())
            }
            7 => sys(syscall(202, WORD.as_ptr(), 1 | 128, 1)),
            8 => sys(syscall(202, WORD.as_ptr(), 128, 5, 0usize)),
            9 => sys(syscall(202, WORD.as_ptr(), 0, 5, 0usize)),
            10 => sys(syscall(202, WORD.as_ptr(), 9 | 128, 5, 0usize, 0usize, u32::MAX)),
            11 => {
                let limit = [0i64, 1_000_000];
                sys(syscall(202, WORD.as_ptr(), 128, 5, limit.as_ptr()))
            }
            12 => {
                let limit = [0i64, 1_000_000];
                sys(syscall(202, WORD.as_ptr(), 128, 0, limit.as_ptr()))
            }
            13 => sys(syscall(202, WORD.as_ptr(), 99, 0, 0usize)),
            14 => sys(syscall(202, WORD.as_ptr(), 1, 1)),
            15 => {
                pthread_create(&mut t, std::ptr::null(), waker, null);
                let mut r = String::new();
                while WORD.load(Ordering::SeqCst) == 0 {
                    r = sys(syscall(202, WORD.as_ptr(), 128, 0, 0usize));
                }
                pthread_join(t, std::ptr::null_mut());
                format!("woken {}", r == "0" || r == "-1/11" || r.is_empty())
            }
            16 => format!("{}", syscall(39) > 0),
            17 => format!("{}", syscall(186) > 0),
            18 => sys(syscall(100000)),
            19 => sys(syscall(202, WORD.as_ptr(), 5 | 128, 1, 1usize, WORD.as_ptr(), 0)),
            20 => sys(syscall(202, WORD.as_ptr(), 3 | 128, 1, 1usize, WORD.as_ptr())),
            21 => {
                let j = pthread_join(pthread_self(), std::ptr::null_mut());
                format!("{j}")
            }
            22 => {
                pthread_create(&mut t, std::ptr::null(), start, 1 as *mut c_void);
                let a = pthread_join(t, std::ptr::null_mut());
                format!("{a}")
            }
            23 => {
                let c = pthread_create(&mut t, std::ptr::null(), exiting, null);
                let j = pthread_join(t, std::ptr::null_mut());
                format!("{c} {j} {}", SEEN.load(Ordering::SeqCst))
            }
            24 => {
                pthread_create(&mut t, std::ptr::null(), start, 1 as *mut c_void);
                let k = pthread_kill(t, 0);
                pthread_join(t, std::ptr::null_mut());
                format!("{k}")
            }
            25 => {
                pthread_create(&mut t, std::ptr::null(), start, 1 as *mut c_void);
                let k = pthread_cancel(t);
                pthread_join(t, std::ptr::null_mut());
                format!("{}", k == 0 || k == 3)
            }
            26 => {
                let mut attr = [0u64; 8];
                pthread_attr_init(&mut attr);
                let s = pthread_attr_setdetachstate(&mut attr, 1);
                let c = pthread_create(&mut t, attr.as_ptr() as *const c_void, start, 4 as *mut c_void);
                for _ in 0..200 {
                    sched_yield();
                }
                format!("{s} {c}")
            }
            27 => sys(syscall(202, 8usize, 128, 0, 0usize)),
            28 => sys(syscall(202, WORD.as_ptr(), 1 | 128, -1)),
            _ => String::new(),
        }
    }
}
