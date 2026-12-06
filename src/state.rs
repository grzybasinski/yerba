//! The state seen by the system tray icon and the blocking engine.
//!
//! The icon's menu only *requests* blocking (`want_blocked`). The real block
//! (`systemd-inhibit` and GNOME inhibitors) is managed by the engine in `engine.rs`,
//! so it is created and removed exactly once.
//!
//! By default blocking is **off** — the program starts quietly and waits
//! until someone clicks "Enable".

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use crate::i18n::{self, Lang, Strings};
use crate::settings::LeafColor;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Limit {
    Free,
    Min30,
    Hour1,
    Hour2,
}

impl Limit {
    pub const ALL: [Limit; 4] = [Limit::Free, Limit::Min30, Limit::Hour1, Limit::Hour2];

    pub fn minutes(self) -> Option<u64> {
        match self {
            Limit::Free => None,
            Limit::Min30 => Some(30),
            Limit::Hour1 => Some(60),
            Limit::Hour2 => Some(120),
        }
    }

    /// Longer label for the tray menu.
    pub fn menu_label(self, text: &Strings) -> &'static str {
        text.limit_menu[self.index()]
    }

    pub fn index(self) -> usize {
        Limit::ALL.iter().position(|l| *l == self).unwrap_or(0)
    }

    pub fn from_index(index: usize) -> Limit {
        Limit::ALL.get(index).copied().unwrap_or(Limit::Free)
    }
}

/// What the icon tells the engine, and vice versa.
pub struct Ctl {
    pub want_blocked: bool,
    pub limit: Limit,
    /// Whether the block should also cover the screen (so it neither blanks nor locks).
    pub screen_too: bool,
    /// What colour the leaf on the panel takes while the block is active
    /// (green, red, or white = no colour change at all, like the icon in the
    /// application menu).
    pub color: LeafColor,
    pub autostart: bool,
    pub lang: Lang,
    pub quit: bool,
    /// When the block started — for the tray tooltip.
    pub blocked_since: Option<Instant>,
    /// What to show in the tooltip (e.g. "12:41 left").
    pub status: String,
    /// Error message if something went wrong.
    pub note: Option<String>,
}

impl Ctl {
    /// Strings in the selected language.
    pub fn text(&self) -> &'static Strings {
        self.lang.strings()
    }
}

pub type Shared = Arc<Mutex<Ctl>>;

pub fn new_shared() -> Shared {
    Arc::new(Mutex::new(Ctl {
        // We start unblocked — the computer may sleep until someone clicks.
        want_blocked: false,
        limit: Limit::Free,
        screen_too: true,
        color: crate::settings::leaf_color(),
        autostart: crate::autostart::enabled(),
        lang: i18n::load_saved(),
        quit: false,
        blocked_since: None,
        status: String::new(),
        note: None,
    }))
}

/// Lock guard that doesn't panic when another thread died while holding it.
pub fn lock(shared: &Shared) -> MutexGuard<'_, Ctl> {
    shared.lock().unwrap_or_else(|err| err.into_inner())
}
