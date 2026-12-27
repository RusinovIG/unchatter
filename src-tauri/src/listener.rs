use crate::{
    filter::{Decision, Event, Filter},
    settings::Settings,
};
use std::{
    ffi::c_void,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    thread,
    time::Duration,
};

unsafe extern "C" {
    fn trusted(prompt: bool) -> bool;
    fn listen_keys(
        state: *mut c_void,
        filter: extern "C" fn(*mut c_void, u16, u64, bool, bool, bool, bool) -> bool,
        keep_running: extern "C" fn(*mut c_void) -> bool,
    );
}

pub fn permission(prompt: bool) -> bool {
    // The adapter uses only the system Accessibility API.
    unsafe { trusted(prompt) }
}

#[derive(Default)]
pub struct Listener {
    // This lock never covers file I/O, IPC or UI updates.
    filter: Mutex<Filter>,
    pub configured: AtomicBool,
    pub paused: AtomicBool,
    active: AtomicBool,
    pub blocked: AtomicU64,
}

impl Listener {
    pub fn configure(&self, s: &Settings) {
        self.filter.lock().unwrap().configure(&s.delays);
        self.configured.store(!s.delays.is_empty(), Relaxed);
    }

    pub fn toggle(&self) {
        let mut filter = self.filter.lock().unwrap();
        self.paused.fetch_xor(true, Relaxed);
        filter.reset();
    }

    pub fn status(&self, allowed: bool) -> &'static str {
        if self.paused.load(Relaxed) {
            "Paused"
        } else if !self.configured.load(Relaxed) {
            "No keys configured"
        } else if !allowed {
            "Accessibility required"
        } else if !self.active.load(Relaxed) {
            "Connecting…"
        } else {
            "Active"
        }
    }

    fn enabled(&self) -> bool {
        self.configured.load(Relaxed) && !self.paused.load(Relaxed)
    }

    pub fn start(self: Arc<Self>) {
        thread::spawn(move || {
            loop {
                if self.enabled() && permission(false) {
                    self.filter.lock().unwrap().reset();
                    // self remains alive across this synchronous call. The native
                    // run loop removes its source before returning to this thread.
                    unsafe {
                        listen_keys(Arc::as_ptr(&self).cast_mut().cast(), receive, keep_running)
                    };
                    self.active.store(false, Relaxed);
                }
                // Limit retries after tap creation failure or interruption.
                thread::sleep(Duration::from_secs(1));
            }
        });
    }
}

extern "C" fn keep_running(state: *mut c_void) -> bool {
    // SAFETY: listen_keys receives a live Arc pointer in Listener::start.
    let listener = unsafe { &*state.cast::<Listener>() };
    let run = listener.enabled() && permission(false);
    listener.active.store(run, Relaxed);
    run
}

extern "C" fn receive(
    state: *mut c_void,
    code: u16,
    ns: u64,
    down: bool,
    repeat: bool,
    shortcut: bool,
    shift: bool,
) -> bool {
    // SAFETY: same lifetime as keep_running. Never wait on the UI to type.
    let listener = unsafe { &*state.cast::<Listener>() };
    if !listener.enabled() {
        return false;
    }
    let Ok(mut filter) = listener.filter.try_lock() else {
        return false;
    };
    match filter.process(Event {
        code,
        ns,
        down,
        repeat,
        shortcut,
        shift,
    }) {
        Decision::Pass => false,
        Decision::BlockPress => {
            listener.blocked.fetch_add(1, Relaxed);
            true
        }
        Decision::BlockContinuation => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_resets_history_and_bypasses_filter() {
        let l = Listener::default();
        let press = |t, down| {
            receive(
                (&raw const l).cast_mut().cast(),
                0,
                t,
                down,
                false,
                false,
                false,
            )
        };
        assert_eq!(l.status(false), "No keys configured");
        l.configure(&Settings {
            delays: [(0, 40)].into(),
        });
        assert_eq!(l.status(false), "Accessibility required");
        assert!(!press(1, true));
        assert!(!press(2, false));
        assert!(press(3, true));
        assert!(press(4, false));
        l.toggle();
        assert_eq!(l.status(true), "Paused");
        assert!(!press(5, true));
        assert!(!press(6, false));
        l.toggle();
        assert!(!press(7, true));
        assert_eq!(l.blocked.load(Relaxed), 1);
    }
}
