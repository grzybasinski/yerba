//! Small settings that survive a restart.
//!
//! The language has a file of its own (`i18n.rs` → `~/.config/yerba/language`)
//! because it came first. Everything else lives here, one value per text file,
//! so it can be read and fixed with a plain editor.

use std::path::PathBuf;

/// The value used when nobody has chosen anything yet: the leaf on the panel
/// turns green while the block is active (that is how it was from the start).
pub const COLOR_DEFAULT: bool = true;

fn config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("yerba"))
}

fn file(name: &str) -> Option<PathBuf> {
    Some(config_dir()?.join(name))
}

/// Whether the leaf on the panel should be green while the block is active.
///
/// `false` = the leaf stays white in both states, exactly like the icon in the
/// application menu (app drawer). The running block is then told by the text
/// in the tooltip and in the icon's menu, without any colour change.
pub fn color_on() -> bool {
    match file("color").and_then(|path| std::fs::read_to_string(path).ok()) {
        Some(text) => match text.trim() {
            "on" => true,
            "off" => false,
            _ => COLOR_DEFAULT,
        },
        None => COLOR_DEFAULT,
    }
}

/// Remembers the colour choice. A failure is harmless — green returns on restart.
pub fn save_color_on(on: bool) -> Result<(), String> {
    let path = file("color").ok_or_else(|| "Cannot find the settings directory.".to_owned())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|err| format!("Cannot create the directory {}: {err}", dir.display()))?;
    }
    let value = if on { "on" } else { "off" };
    std::fs::write(&path, format!("{value}\n"))
        .map_err(|err| format!("Cannot save the leaf colour: {err}"))
}
