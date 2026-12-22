//! Runs the real goen-wait.exe and signals the event in place of Goen.

use std::ffi::c_void;
use std::process::{Child, Command, Stdio};
use std::ptr::null;
use std::thread::sleep;
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(
        security: *const c_void,
        manual: i32,
        initial: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn SetEvent(handle: *mut c_void) -> i32;
    fn CreateMutexW(security: *const c_void, owned: i32, name: *const u16) -> *mut c_void;
    fn ReleaseMutex(handle: *mut c_void) -> i32;
    fn WaitForSingleObject(handle: *mut c_void, ms: u32) -> u32;
}

/// Stands in for Goen and holds the event open until the test ends.
struct Goen {
    id: String,
    event: *mut c_void,
    waiter: *mut c_void,
}

impl Goen {
    fn new(test: &str) -> Self {
        let id = format!("test-{}-{test}", std::process::id());
        let name =
            |prefix| -> Vec<u16> { format!("{prefix}{id}").encode_utf16().chain([0]).collect() };
        let event = unsafe { CreateEventW(null(), 0, 0, name(r"Local\goen-").as_ptr()) };
        let waiter = unsafe { CreateMutexW(null(), 0, name(r"Local\goen.waiter-").as_ptr()) };
        assert!(!event.is_null() && !waiter.is_null());
        Goen { id, event, waiter }
    }

    fn notify(&self) {
        assert_ne!(unsafe { SetEvent(self.event) }, 0);
    }

    fn wait(&self) -> Waiter {
        start(&[&self.id])
    }

    /// Starts goen-wait and returns once it owns the wait. Use only when no other one is waiting.
    fn wait_ready(&self) -> Waiter {
        self.ready(self.wait())
    }

    fn ready(&self, waiter: Waiter) -> Waiter {
        let start = Instant::now();
        while !self.is_waiting() {
            assert!(start.elapsed() < Duration::from_secs(10));
            sleep(Duration::from_millis(1));
        }
        waiter
    }

    fn is_waiting(&self) -> bool {
        // 0 and 0x80 mean we acquired the mutex, so nobody is waiting.
        let free = matches!(unsafe { WaitForSingleObject(self.waiter, 0) }, 0 | 0x80);
        if free {
            unsafe { ReleaseMutex(self.waiter) };
        }
        !free
    }
}

/// Leaves no goen-wait behind, even when a test fails.
struct Waiter(Child);

impl Drop for Waiter {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Waiter {
    fn code_within(&mut self, limit: Duration) -> Option<i32> {
        let start = Instant::now();
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                return status.code();
            }
            if start.elapsed() > limit {
                return None;
            }
            sleep(Duration::from_millis(2));
        }
    }

    fn code(&mut self) -> Option<i32> {
        self.code_within(Duration::from_secs(10))
    }

    fn assert_waiting(&mut self) {
        assert_eq!(self.code_within(Duration::from_millis(300)), None);
    }
}

fn start(args: &[&str]) -> Waiter {
    let child = Command::new(env!("CARGO_BIN_EXE_goen-wait"))
        .args(args)
        .stderr(Stdio::null())
        .spawn();
    Waiter(child.unwrap())
}

#[test]
fn notify_while_waiting() {
    let goen = Goen::new("waiting");
    let mut waiter = goen.wait();
    waiter.assert_waiting();
    goen.notify();
    assert_eq!(waiter.code(), Some(0));
}

#[test]
fn notifies_before_waiting_are_merged() {
    let goen = Goen::new("before");
    goen.notify();
    goen.notify();
    assert_eq!(goen.wait().code(), Some(0));
    goen.wait().assert_waiting();
}

#[test]
fn notify_reaches_only_its_id() {
    let (a, b) = (Goen::new("id-a"), Goen::new("id-b"));
    let mut waiter = a.wait();
    b.notify();
    waiter.assert_waiting();
}

#[test]
fn new_waiter_replaces_old_one() {
    let goen = Goen::new("replace");
    let mut old = goen.wait_ready();
    let mut new = goen.wait();
    assert_eq!(old.code(), Some(3));
    new.assert_waiting();
    goen.notify();
    assert_eq!(new.code(), Some(0));
}

#[test]
fn notify_during_takeover_is_not_lost() {
    let goen = Goen::new("race");
    for i in 0..100 {
        let mut old = goen.wait_ready();
        let mut new = goen.wait();
        sleep(Duration::from_millis(i % 20));
        goen.notify();
        match old.code() {
            Some(0) => goen.notify(), // received before being asked to exit
            code => assert_eq!(code, Some(3)),
        }
        assert_eq!(new.code(), Some(0));
    }
}

#[test]
fn only_one_of_simultaneous_waiters_remains() {
    let goen = Goen::new("simultaneous");
    for _ in 0..20 {
        let mut waiters: Vec<_> = (0..5).map(|_| goen.wait()).collect();
        let start = Instant::now();
        while waiters
            .iter_mut()
            .filter_map(|w| w.0.try_wait().unwrap())
            .count()
            < 4
        {
            assert!(start.elapsed() < Duration::from_secs(10));
            sleep(Duration::from_millis(2));
        }
        goen.notify();
        let mut codes: Vec<_> = waiters.iter_mut().map(Waiter::code).collect();
        codes.sort();
        assert_eq!(codes, [Some(0), Some(3), Some(3), Some(3), Some(3)]);
    }
}

#[test]
fn waits_after_old_one_was_killed() {
    let goen = Goen::new("killed");
    let old = goen.wait_ready();
    drop(old);
    let mut new = goen.wait();
    new.assert_waiting();
    goen.notify();
    assert_eq!(new.code(), Some(0));
}

#[test]
fn ends_with_its_parent_and_leaves_the_notify() {
    let goen = Goen::new("parent");
    for _ in 0..20 {
        let shell = Command::new("cmd")
            .args(["/c", env!("CARGO_BIN_EXE_goen-wait"), &goen.id])
            .spawn();
        let shell = goen.ready(Waiter(shell.unwrap()));
        drop(shell);
        goen.notify();
        assert_eq!(goen.wait().code(), Some(0));
        let start = Instant::now();
        while goen.is_waiting() {
            assert!(start.elapsed() < Duration::from_secs(10));
            sleep(Duration::from_millis(1));
        }
    }
}

#[test]
fn invalid_arguments_are_errors() {
    for args in [&[][..], &[""], &[r"a\b"], &["a", "b"]] {
        assert_eq!(start(args).code(), Some(1), "{args:?}");
    }
}

#[test]
#[ignore = "takes 9 minutes; run with: cargo test -- --ignored"]
fn times_out_after_nine_minutes() {
    let goen = Goen::new("timeout");
    let start = Instant::now();
    assert_eq!(goen.wait().code_within(Duration::from_secs(570)), Some(2));
    assert!(start.elapsed() >= Duration::from_secs(539));
}
