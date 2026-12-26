use std::ffi::{c_char, c_int, c_void};
use std::ptr::{null, null_mut};

#[link(name = "util")]
unsafe extern "C" {
    fn openpty(master: *mut c_int, slave: *mut c_int, name: *mut c_char,
               term: *const c_void, size: *const c_void) -> c_int;
    fn close(fd: c_int) -> c_int;
}

pub fn run() -> String {
    let (mut master, mut slave) = (-1, -1);
    let status = unsafe { openpty(&mut master, &mut slave, null_mut(), null(), null()) };
    if status != 0 {
        let e = std::io::Error::last_os_error();
        return format!("openpty={status}, kind={:?}, raw_os_error={:?}, message={e}",
            e.kind(), e.raw_os_error());
    }
    let close_slave = unsafe { close(slave) };
    let close_master = unsafe { close(master) };
    format!("openpty={status}, distinct_valid_fds={}, close_slave={close_slave}, close_master={close_master}",
        master >= 0 && slave >= 0 && master != slave)
}
