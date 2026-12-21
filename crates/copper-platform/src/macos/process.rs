//! Processes through `proc_listallpids` and `sysctl(KERN_PROCARGS2)` (macOS has no /proc).

use std::ffi::c_void;

use crate::process::Process;

pub fn list() -> Vec<Process> {
    // SAFETY: a null buffer asks for the count only.
    let n = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if n <= 0 {
        return Vec::new();
    }
    let mut pids = vec![0i32; n as usize + 32];
    let bytes = (pids.len() * std::mem::size_of::<i32>()) as libc::c_int;
    // SAFETY: the buffer holds `bytes` bytes.
    let n = unsafe { libc::proc_listallpids(pids.as_mut_ptr() as *mut c_void, bytes) };
    pids.truncate(n.max(0) as usize);
    pids.into_iter()
        .filter(|pid| *pid > 0)
        .filter_map(|pid| {
            let args = args(pid)?;
            let name = args
                .first()
                .map(|a| String::from_utf8_lossy(a.rsplit(|b| *b == b'/').next().unwrap_or(a)).into_owned())
                .unwrap_or_default();
            Some(Process { pid, name, args })
        })
        .collect()
}

/// A process's arguments; None for one this user may not read.
fn args(pid: i32) -> Option<Vec<Vec<u8>>> {
    let mut argmax: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    let mut mib = [libc::CTL_KERN, libc::KERN_ARGMAX];
    // SAFETY: `argmax` is an int and `size` its size.
    if unsafe {
        libc::sysctl(mib.as_mut_ptr(), 2, &mut argmax as *mut _ as *mut c_void, &mut size, std::ptr::null_mut(), 0)
    } != 0
    {
        return None;
    }
    let mut buf = vec![0u8; argmax.max(0) as usize];
    let mut size = buf.len();
    let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    // SAFETY: `buf` holds `size` bytes; the kernel writes at most that.
    if unsafe { libc::sysctl(mib.as_mut_ptr(), 3, buf.as_mut_ptr() as *mut c_void, &mut size, std::ptr::null_mut(), 0) }
        != 0
    {
        return None;
    }
    buf.truncate(size);
    // argc, the executable's path, NUL padding, then argv.
    let argc = i32::from_ne_bytes(buf.get(..4)?.try_into().ok()?) as usize;
    let rest = &buf[4..];
    let mut i = rest.iter().position(|b| *b == 0)?;
    while rest.get(i) == Some(&0) {
        i += 1;
    }
    Some(rest[i..].split(|b| *b == 0).take(argc).map(<[u8]>::to_vec).collect())
}
