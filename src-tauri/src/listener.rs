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
    time::{Duration, SystemTime, UNIX_EPOCH},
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
    pause_until: AtomicU64,
    active: AtomicBool,
    pub blocked: AtomicU64,
}

impl Listener {
    pub fn stats(&self) -> Option<std::collections::BTreeMap<u16, crate::filter::Counts>> {
        self.filter.lock().unwrap().stats.clone()
    }

    pub fn collect_stats(&self, enabled: bool) {
        self.filter.lock().unwrap().collect_stats(enabled);
    }

    pub fn configure(&self, s: &Settings) {
        self.filter.lock().unwrap().configure(&s.delays);
        self.configured.store(!s.delays.is_empty(), Relaxed);
    }

    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    pub fn set_pause(&self, minutes: Option<u64>) -> Result<(), String> {
        let deadline = match minutes {
            None => u64::MAX,
            Some(0) => 0,
            Some(m @ (5 | 15 | 60)) => Self::now() + m * 60,
            _ => return Err("Unsupported pause duration".into()),
        };
        let mut filter = self.filter.lock().unwrap();
        filter.reset();
        self.pause_until.store(deadline, Relaxed);
        Ok(())
    }

    pub fn remaining(&self) -> Option<u64> {
        self.remaining_at(Self::now())
    }

    // Wall time includes sleep. Compare-and-swap protects a replacement timer.
    fn remaining_at(&self, now: u64) -> Option<u64> {
        loop {
            let end = self.pause_until.load(Relaxed);
            match end {
                0 => return Some(0),
                u64::MAX => return None,
                _ if end > now => return Some(end - now),
                _ if self
                    .pause_until
                    .compare_exchange(end, 0, Relaxed, Relaxed)
                    .is_ok() =>
                {
                    return Some(0);
                }
                _ => continue,
            }
        }
    }

    pub fn paused(&self) -> bool {
        self.pause_until.load(Relaxed) != 0
    }

    pub fn status(&self, allowed: bool) -> &'static str {
        if self.paused() {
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
        self.configured.load(Relaxed) && !self.paused()
    }

    pub fn start(self: Arc<Self>) {
        thread::spawn(move || {
            loop {
                if self.remaining() == Some(0) && self.enabled() && permission(false) {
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
    if listener.paused() {
        return false;
    }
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
    fn timers_survive_sleep_and_can_be_replaced_or_cancelled() {
        let l = Listener::default();
        l.set_pause(Some(5)).unwrap();
        let end = l.pause_until.load(Relaxed);
        assert_eq!(l.remaining_at(end - 1), Some(1));
        assert_eq!(l.remaining_at(end + 100), Some(0));
        assert!(!l.paused());
        l.set_pause(Some(15)).unwrap();
        l.set_pause(None).unwrap();
        assert_eq!(l.remaining_at(end + 9999), None);
        assert!(l.set_pause(Some(3)).is_err());
        l.set_pause(Some(0)).unwrap();
        assert_eq!(l.remaining(), Some(0));
    }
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
        l.set_pause(None).unwrap();
        assert_eq!(l.status(true), "Paused");
        assert!(!press(5, true));
        assert!(!press(6, false));
        l.set_pause(Some(0)).unwrap();
        assert!(!press(7, true));
        assert_eq!(l.blocked.load(Relaxed), 1);
    }
}
