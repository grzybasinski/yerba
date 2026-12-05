//! Yerba — a system tray icon that keeps the computer from falling asleep.
//!
//! Usage:
//!   yerba  -> tray icon only, no window at all
//!
//! The program draws no window of its own: the only thing on screen is the
//! tray icon and its menu — the system one, sliding out on click.

mod autostart;
mod desktop;
mod engine;
mod i18n;
mod icon;
mod inhibit;
mod settings;
mod state;
mod tray;

use state::Shared;

fn main() {
    let ctl = state::new_shared();
    run_in_tray(ctl);
}

/// Normal launch: the tray icon and a quiet loop watching the block.
fn run_in_tray(ctl: Shared) {
    // Icon in the app drawer — installed on a normal start.
    if let Err(err) = desktop::install() {
        eprintln!("[yerba] {err}");
    }

    // The "start with the system" entry shows an icon too — we refresh it
    // so it doesn't point at the old image name.
    if autostart::enabled() {
        let _ = autostart::set(true);
    }

    let tray = match tray::spawn(ctl.clone()) {
        Ok(handle) => handle,
        Err(err) => {
            // Without the icon there's no way to control the program — say so and exit.
            eprintln!("[yerba] {err}");
            eprintln!("[yerba] {}", state::lock(&ctl).text().no_tray);
            std::process::exit(2);
        }
    };

    // No window: just the icon and a quiet loop watching the block.
    engine::run(ctl, tray);
}
