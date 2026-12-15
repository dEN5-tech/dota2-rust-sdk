use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;



pub const TIMERS_THINK_INTERVAL: f32 = 0.01;

/// Clock source used by a timer (mirrors `useGameTime` in Element TD `timers.lua`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TimerClock {
    /// `GameRules:GetGameTime()` — pauses when the game is paused.
    GameTime,
    /// `Time()` — advances even while the game is paused.
    WallTime,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TimerOptions {
    pub delay: f32,
    pub clock: TimerClock,
    pub persist: bool,
}

impl Default for TimerOptions {
    fn default() -> Self {
        Self {
            delay: 0.0,
            clock: TimerClock::GameTime,
            persist: false,
        }
    }
}

pub type TimerCallback = Box<dyn FnMut() -> Option<f32>>;

struct TimerEntry {
    end_time: f32,
    clock: TimerClock,
    persist: bool,
    callback: TimerCallback,
}

/// Rust-first equivalent of Element TD's `libraries/timers.lua` (`Timers`).
/// Safe against re-entrant `create` / `remove` calls from inside timer callbacks.
pub struct TimerManager {
    timers: BTreeMap<String, TimerEntry>,
    next_id: u64,
    running_timer: Option<String>,
    remove_self: bool,
}

impl TimerManager {
    pub const fn new() -> Self {
        Self {
            timers: BTreeMap::new(),
            next_id: 1,
            running_timer: None,
            remove_self: false,
        }
    }

    pub fn len(&self) -> usize {
        self.timers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.timers.is_empty()
    }

    /// Schedules an anonymous one-shot or repeating timer after `delay` seconds (`GameTime`).
    pub fn create_after<F>(&mut self, delay: f32, now_game: f32, callback: F) -> String
    where
        F: FnMut() -> Option<f32> + 'static,
    {
        let name = format!("timer_{}", self.next_id);
        self.next_id = self.next_id.wrapping_add(1);
        self.create_named(
            &name,
            TimerOptions {
                delay,
                clock: TimerClock::GameTime,
                persist: false,
            },
            now_game,
            0.0,
            callback,
        );
        name
    }

    /// Schedules or replaces a named timer (`Timers:CreateTimer(name, args)`).
    pub fn create_named<F>(
        &mut self,
        name: &str,
        opts: TimerOptions,
        now_game: f32,
        now_wall: f32,
        callback: F,
    ) where
        F: FnMut() -> Option<f32> + 'static,
    {
        let base_now = match opts.clock {
            TimerClock::GameTime => now_game,
            TimerClock::WallTime => now_wall,
        };
        self.timers.insert(
            name.to_string(),
            TimerEntry {
                end_time: base_now + opts.delay.max(0.0),
                clock: opts.clock,
                persist: opts.persist,
                callback: Box::new(callback),
            },
        );
    }

    /// Cancels a timer by name (safe even if called from inside its own callback).
    pub fn remove_timer(&mut self, name: &str) {
        self.timers.remove(name);
        if self.running_timer.as_deref() == Some(name) {
            self.remove_self = true;
        }
    }

    /// Clears all timers, keeping `persist: true` entries unless `kill_all` is true.
    pub fn remove_timers(&mut self, kill_all: bool) {
        self.remove_self = true;
        if kill_all {
            self.timers.clear();
        } else {
            self.timers.retain(|_, entry| entry.persist);
        }
    }

    /// Collects due timers so callbacks can be invoked without holding a `RefCell` borrow.
    fn take_due(&mut self, now_game: f32, now_wall: f32) -> Vec<(String, TimerEntry)> {
        let mut due_names = Vec::new();
        for (name, entry) in &self.timers {
            let now = match entry.clock {
                TimerClock::GameTime => now_game,
                TimerClock::WallTime => now_wall,
            };
            if now >= entry.end_time {
                due_names.push(name.clone());
            }
        }
        let mut due = Vec::with_capacity(due_names.len());
        for name in due_names {
            if let Some(entry) = self.timers.remove(&name) {
                due.push((name, entry));
            }
        }
        due
    }

    /// Advances timers given explicit `now_game` and `now_wall` timestamps.
    /// Note: prefer `tick_global` when callbacks may call `with_timers(...)`.
    pub fn tick(&mut self, now_game: f32, now_wall: f32) {
        let due = self.take_due(now_game, now_wall);
        for (name, mut entry) in due {
            self.running_timer = Some(name.clone());
            self.remove_self = false;
            let next_delay = (entry.callback)();
            self.running_timer = None;

            if let Some(delay) = next_delay {
                if !self.remove_self && !self.timers.contains_key(&name) {
                    entry.end_time += delay;
                    self.timers.insert(name, entry);
                }
            }
        }
    }
}

pub struct SingleThreadTimers(RefCell<TimerManager>);
unsafe impl Sync for SingleThreadTimers {}

pub static TIMERS: SingleThreadTimers = SingleThreadTimers(RefCell::new(TimerManager::new()));

/// Registers a repeating game-time timer (`interval` seconds) using `TIMERS`.
pub fn every<F>(interval: f32, now_game: f32, mut callback: F) -> String
where
    F: FnMut() -> bool + 'static,
{
    with_timers(|t| {
        t.create_after(interval, now_game, move || {
            if callback() {
                Some(interval)
            } else {
                None
            }
        })
    })
}

pub fn with_timers<R, F: FnOnce(&mut TimerManager) -> R>(f: F) -> R {
    let mut guard = TIMERS.0.borrow_mut();
    f(&mut guard)
}

/// Re-entrancy-safe tick for global `TIMERS`: releases the `RefCell` borrow before invoking
/// each callback so callbacks can freely call `with_timers(|t| t.create_after(...))`.
pub fn tick_global(now_game: f32, now_wall: f32) {
    let due = {
        let mut mgr = TIMERS.0.borrow_mut();
        mgr.take_due(now_game, now_wall)
    };

    for (name, mut entry) in due {
        {
            let mut mgr = TIMERS.0.borrow_mut();
            mgr.running_timer = Some(name.clone());
            mgr.remove_self = false;
        }

        let next_delay = (entry.callback)();

        let mut mgr = TIMERS.0.borrow_mut();
        mgr.running_timer = None;
        if let Some(delay) = next_delay {
            if !mgr.remove_self && !mgr.timers.contains_key(&name) {
                entry.end_time += delay;
                mgr.timers.insert(name, entry);
            }
        }
    }
}

/// Convenience tick reading `GameRules:GetGameTime()` and `Time()` from Source 2.
#[cfg(target_arch = "wasm32")]
pub fn tick_source2() {
    let now_game = unsafe { crate::ffi::game_time() };
    let now_wall = crate::generated::api::time();
    tick_global(now_game, now_wall);
}
