//! Per-physical-key debounce. Times come from CGEvent, never callback arrival time.
#[derive(Clone, Copy, Default)]
enum Phase {
    #[default]
    Idle,
    Down(bool), // Shift state at press
    Released {
        ns: u64,
        shift: bool,
    },
    Suppressed {
        release_ns: u64,
        shift: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Decision {
    Pass,
    BlockPress,
    BlockContinuation,
}

pub struct Event {
    pub code: u16,
    pub ns: u64,
    pub down: bool,
    pub repeat: bool,
    pub shortcut: bool,
    pub shift: bool,
}

#[derive(Default)]
pub struct Filter {
    // Only configured keys have state.
    keys: std::collections::BTreeMap<u16, (u16, Phase)>,
}

impl Filter {
    pub fn configure(&mut self, delays: &std::collections::BTreeMap<u16, u16>) {
        self.keys = delays
            .iter()
            .filter(|(_, ms)| **ms > 0)
            .map(|(&code, &ms)| (code, (ms, Phase::Idle)))
            .collect();
    }

    pub fn reset(&mut self) {
        for (_, phase) in self.keys.values_mut() {
            *phase = Phase::Idle;
        }
    }

    pub fn process(&mut self, e: Event) -> Decision {
        use Decision::*;
        use Phase::*;
        let Some((ms, phase)) = self.keys.get_mut(&e.code) else {
            return Pass;
        };
        if !e.down {
            *phase = match *phase {
                Suppressed { release_ns, shift } => {
                    // Anchor the window to the last accepted release.
                    *phase = Released {
                        ns: release_ns,
                        shift,
                    };
                    return BlockContinuation;
                }
                Down(shift) if !e.shortcut => Released { ns: e.ns, shift },
                _ => Idle,
            };
            return Pass;
        }
        if e.repeat {
            return if matches!(phase, Suppressed { .. }) {
                BlockContinuation
            } else {
                Pass
            };
        }
        if e.shortcut {
            *phase = Idle;
            return Pass;
        }
        if let Released { ns, shift } = *phase
            && shift == e.shift
            && e.ns
                .checked_sub(ns)
                .is_some_and(|dt| dt < u64::from(*ms) * 1_000_000)
        {
            *phase = Suppressed {
                release_ns: ns,
                shift,
            };
            return BlockPress;
        }
        // A fresh non-repeat down recovers from a lost keyup.
        *phase = Down(e.shift);
        Pass
    }
}

#[cfg(test)]
mod tests {
    use super::{Decision::*, *};
    fn filter() -> Filter {
        let mut f = Filter::default();
        f.configure(&[(0, 40), (1, 10), (2, 0)].into());
        f
    }
    fn key(ms: u64, down: bool) -> Event {
        Event {
            code: 0,
            ns: ms * 1_000_000,
            down,
            repeat: false,
            shortcut: false,
            shift: false,
        }
    }
    fn released() -> Filter {
        let mut f = filter();
        assert_eq!(f.process(key(1, true)), Pass);
        assert_eq!(f.process(key(10, false)), Pass);
        f
    }
    #[test]
    fn exact_boundary_and_clock_regression() {
        for (t, want) in [
            (9, Pass),
            (10, BlockPress),
            (12, BlockPress),
            (49, BlockPress),
            (50, Pass),
        ] {
            assert_eq!(released().process(key(t, true)), want);
        }
    }
    #[test]
    fn rejected_hold_counts_once_and_does_not_extend_window() {
        let mut f = released();
        assert_eq!(f.process(key(20, true)), BlockPress);
        assert_eq!(
            f.process(Event {
                repeat: true,
                ..key(30, true)
            }),
            BlockContinuation
        );
        assert_eq!(f.process(key(45, false)), BlockContinuation);
        assert_eq!(f.process(key(51, true)), Pass);
    }
    #[test]
    fn accepted_hold_and_shortcuts() {
        let mut f = filter();
        assert_eq!(f.process(key(1, true)), Pass);
        assert_eq!(
            f.process(Event {
                repeat: true,
                ..key(2, true)
            }),
            Pass
        );
        assert_eq!(f.process(key(10, false)), Pass);
        assert_eq!(
            f.process(Event {
                shortcut: true,
                ..key(11, true)
            }),
            Pass
        );
        assert_eq!(f.process(key(12, false)), Pass);
        assert_eq!(f.process(key(13, true)), Pass);
        assert_eq!(
            released().process(Event {
                shift: true,
                ..key(11, true)
            }),
            Pass
        );
    }
    #[test]
    fn independent_delays_and_unconfigured_keys() {
        let mut f = released();
        for code in [1, 2, 999] {
            for (ms, down) in [(11, true), (12, false), (22, true), (23, false)] {
                assert_eq!(
                    f.process(Event {
                        code,
                        ..key(ms, down)
                    }),
                    Pass
                );
            }
            assert_eq!(
                f.process(Event {
                    code,
                    ..key(24, true)
                }),
                if code == 1 { BlockPress } else { Pass }
            );
        }
        assert_eq!(f.process(key(25, true)), BlockPress);
    }
    #[test]
    fn missing_release_and_listener_reset_fail_open() {
        let mut f = released();
        assert_eq!(f.process(key(14, true)), BlockPress);
        assert_eq!(f.process(key(15, true)), Pass);
        f.process(key(16, false));
        f.reset();
        assert_eq!(f.process(key(17, true)), Pass);
    }
}
