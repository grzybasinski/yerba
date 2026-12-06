//! Windowless block engine.
//!
//! On a normal start Yerba creates no window at all — just the tray icon and
//! this small worker, which every half second checks whether the block should
//! be active and enforces the chosen duration.

use std::time::{Duration, Instant};

use crate::inhibit::{self, Session};
use crate::state::{self, Shared};
use crate::tray;

pub struct Core {
    ctl: Shared,
    session: Option<Session>,
    started: Option<Instant>,
    note: Option<String>,
    /// Whether the block also keeps the screen awake (to know when to re-arm it).
    screen_too: bool,
}

impl Core {
    fn new(ctl: Shared) -> Self {
        let screen_too = state::lock(&ctl).screen_too;
        Self {
            ctl,
            session: None,
            started: None,
            note: None,
            screen_too,
        }
    }

    fn is_on(&self) -> bool {
        self.session.is_some()
    }

    fn elapsed(&self) -> Duration {
        self.started.map(|s| s.elapsed()).unwrap_or_default()
    }

    fn start(&mut self) {
        self.screen_too = state::lock(&self.ctl).screen_too;
        match inhibit::start(self.screen_too) {
            Ok(session) => {
                self.session = Some(session);
                self.started = Some(Instant::now());
                self.note = None;
            }
            Err(err) => {
                self.session = None;
                self.started = None;
                self.note = Some(err);
            }
        }
    }

    fn stop(&mut self) {
        if let Some(mut session) = self.session.take() {
            session.stop();
        }
        self.started = None;
    }

    /// Reads the wishes from the tray menu and actually fulfils them. `true` = stop working.
    fn apply(&mut self) -> bool {
        let (want, screen_too, quit) = {
            let ctl = state::lock(&self.ctl);
            (ctl.want_blocked, ctl.screen_too, ctl.quit)
        };
        if quit {
            return true;
        }

        let running = self.is_on();
        if running && screen_too != self.screen_too {
            // different block scope — must start over
            self.stop();
            self.start();
        } else if want && !running {
            self.start();
        } else if !want && running {
            self.stop();
        }
        false
    }

    /// Enforces the chosen duration and checks that the block still exists in the system.
    fn tick(&mut self) {
        let limit = state::lock(&self.ctl).limit;
        if let Some(minutes) = limit.minutes() {
            if self.is_on() && self.elapsed() >= Duration::from_secs(minutes * 60) {
                self.stop();
                state::lock(&self.ctl).want_blocked = false;
                self.note = Some(
                    state::lock(&self.ctl)
                        .text()
                        .limit_reached
                        .to_owned(),
                );
            }
        }

        if let Some(session) = self.session.as_mut() {
            if !session.is_alive() {
                self.session = None;
                self.started = None;
                self.note = Some(state::lock(&self.ctl).text().interrupted.to_owned());
            }
        }
    }

    /// One sentence about the state — the same text shown in the tooltip and the tray menu.
    fn headline(&self) -> String {
        let (limit, lang) = {
            let ctl = state::lock(&self.ctl);
            (ctl.limit, ctl.lang)
        };
        let text = lang.strings();

        if !self.is_on() {
            return self.note.clone().unwrap_or_else(|| text.can_sleep.to_owned());
        }

        match limit.minutes() {
            Some(minutes) => {
                let total = Duration::from_secs(minutes * 60);
                format!(
                    "{} · {} {}",
                    text.will_not_sleep,
                    text.remaining,
                    clock(total.saturating_sub(self.elapsed()))
                )
            }
            None => format!(
                "{} · {} {} · {}",
                text.will_not_sleep,
                text.active,
                clock(self.elapsed()),
                text.no_limit
            ),
        }
    }
}

fn clock(d: Duration) -> String {
    let secs = d.as_secs();
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// Main loop: windowless until someone picks the quit entry in the tray menu.
pub fn run(ctl: Shared, tray: ksni::blocking::Handle<tray::TrayIcon>) {
    let mut core = Core::new(ctl.clone());
    let mut last_status = String::new();
    let mut last_note: Option<String> = None;
    let mut last_color = state::lock(&ctl).color;

    loop {
        if core.apply() {
            break;
        }
        core.tick();

        let status = core.headline();
        let note = core.note.clone();
        let color;
        {
            let mut guard = state::lock(&ctl);
            guard.blocked_since = core.started;
            guard.status = status.clone();
            guard.note = note.clone();
            color = guard.color;
        }

        // The icon and menu refresh only when the label or the leaf colour
        // changes — otherwise we would send D-Bus several messages per second.
        if status != last_status || note != last_note || color != last_color {
            last_status = status;
            last_note = note;
            last_color = color;
            tray::refresh(&tray);
        }

        std::thread::sleep(Duration::from_millis(500));
    }

    core.stop();
}
