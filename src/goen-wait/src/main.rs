//! Waits for one Notify from Goen and reports the result as the exit code. See docs/Goen-wait.md for the specification.

#[cfg(not(windows))]
compile_error!("goen-wait is Windows only");

use std::ffi::{OsStr, OsString, c_void};
use std::os::windows::ffi::OsStrExt;
use std::process::exit;
use std::ptr::{null, null_mut};

const NOTIFIED: i32 = 0;
const ERROR: i32 = 1;
const TIMEOUT: i32 = 2;
const NOT_NEEDED: i32 = 3;

const WAIT_MS: u32 = 9 * 60 * 1000;
const TAKEOVER_MS: u32 = 50;
const TAKEOVER_ATTEMPTS: u32 = 100;

type Handle = *mut c_void;

const WAIT_OBJECT_0: u32 = 0;
const WAIT_OBJECT_1: u32 = 1;
const WAIT_OBJECT_2: u32 = 2;
const WAIT_ABANDONED: u32 = 0x80;
const WAIT_TIMEOUT: u32 = 258;
const SYNCHRONIZE: u32 = 0x0010_0000;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(security: *const c_void, manual: i32, initial: i32, name: *const u16)
    -> Handle;
    fn CreateMutexW(security: *const c_void, owned: i32, name: *const u16) -> Handle;
    fn SetEvent(handle: Handle) -> i32;
    fn ResetEvent(handle: Handle) -> i32;
    fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
    fn WaitForMultipleObjects(count: u32, handles: *const Handle, all: i32, ms: u32) -> u32;
    fn GetCurrentProcess() -> Handle;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQueryInformationProcess(
        process: Handle,
        class: u32,
        info: *mut usize,
        size: u32,
        returned: *mut u32,
    ) -> i32;
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next()) {
        (Some(id), None) if !id.is_empty() => exit(wait(&id)),
        _ => fail("usage: goen-wait <id_string>"),
    }
}

fn wait(id: &OsStr) -> i32 {
    // Handles are never closed: the OS closes them and releases the mutex when the process exits.
    unsafe {
        let parent = OpenProcess(SYNCHRONIZE, 0, parent_pid());
        if parent.is_null() {
            fail("cannot open the parent process");
        }
        let notify = CreateEventW(null(), 0, 0, name(r"Local\goen-", id).as_ptr());
        let replace = CreateEventW(null(), 0, 0, name(r"Local\goen.replace-", id).as_ptr());
        let waiter = CreateMutexW(null(), 0, name(r"Local\goen.waiter-", id).as_ptr());
        if notify.is_null() || replace.is_null() || waiter.is_null() {
            fail("cannot open the event; check id_string");
        }

        if !take_over(replace, waiter) {
            fail("cannot take over from the previous goen-wait");
        }

        // The first signaled handle wins, so a Notify is taken only when it can be delivered.
        // Otherwise it stays for the next goen-wait.
        match WaitForMultipleObjects(3, [parent, replace, notify].as_ptr(), 0, WAIT_MS) {
            WAIT_OBJECT_0 | WAIT_OBJECT_1 => NOT_NEEDED,
            WAIT_OBJECT_2 => NOTIFIED,
            WAIT_TIMEOUT => TIMEOUT,
            _ => fail("wait failed"),
        }
    }
}

/// Ends the goen-wait that is currently waiting and acquires ownership of `waiter`.
unsafe fn take_over(replace: Handle, waiter: Handle) -> bool {
    for _ in 0..TAKEOVER_ATTEMPTS {
        // Signal again on every attempt: another goen-wait starting now may have cleared it.
        unsafe { SetEvent(replace) };
        match unsafe { WaitForSingleObject(waiter, TAKEOVER_MS) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => {
                unsafe { ResetEvent(replace) };
                return true;
            }
            WAIT_TIMEOUT => {}
            _ => return false,
        }
    }
    false
}

fn parent_pid() -> u32 {
    // PROCESS_BASIC_INFORMATION; the last field is the parent process ID.
    let mut info = [0usize; 6];
    let size = size_of_val(&info) as u32;
    let status = unsafe {
        NtQueryInformationProcess(GetCurrentProcess(), 0, info.as_mut_ptr(), size, null_mut())
    };
    if status != 0 {
        fail("cannot find the parent process");
    }
    info[5] as u32
}

fn name(prefix: &str, id: &OsStr) -> Vec<u16> {
    let mut name = OsString::from(prefix);
    name.push(id);
    name.encode_wide().chain([0]).collect()
}

fn fail(message: &str) -> ! {
    eprintln!("goen-wait: {message}");
    exit(ERROR)
}
