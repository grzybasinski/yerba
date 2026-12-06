//! Small settings that survive a restart.
//!
//! The language has a file of its own (`i18n.rs` → `~/.config/yerba/language`)
//! because it came first. Everything else lives here, one value per text file,
//! so it can be read and fixed with a plain editor.

use std::path::PathBuf;

use crate::icon;

/// The colour the leaf takes on the panel while the block is active.
///
/// Green is the default (a yerba leaf) and red is the second choice. `White`
/// means "no colour at all" — the leaf then looks the same running and idle,
/// exactly like the icon in the application menu (app drawer), and the running
/// block is told only by the tooltip and by the menu text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeafColor {
    Green,
    Red,
    White,
}

impl LeafColor {
    /// Every choice, in the order the menu shows them.
    pub const ALL: [LeafColor; 3] = [LeafColor::Green, LeafColor::Red, LeafColor::White];

    /// What we use when nobody has picked anything yet.
    pub const DEFAULT: LeafColor = LeafColor::Green;

    /// The colour that actually gets drawn (white = the plain leaf).
    pub fn rgb(self) -> [u8; 3] {
        match self {
            LeafColor::Green => icon::GREEN,
            LeafColor::Red => icon::RED,
            LeafColor::White => icon::WHITE,
        }
    }

    /// `false` only for `White`: the leaf then keeps one colour in both states.
    pub fn is_colored(self) -> bool {
        self != LeafColor::White
    }

    /// Position in the menu and in the pre-rendered image table.
    pub fn index(self) -> usize {
        LeafColor::ALL.iter().position(|c| *c == self).unwrap_or(0)
    }

    /// The value written into `~/.config/yerba/color`.
    pub fn code(self) -> &'static str {
        match self {
            LeafColor::Green => "green",
            LeafColor::Red => "red",
            LeafColor::White => "white",
        }
    }

    /// Reads a value from the file. `on` / `off` are what older versions wrote
    /// (a plain checkbox: colour or no colour), so they still have to work —
    /// otherwise an update would silently reset somebody's saved choice.
    pub fn from_code(text: &str) -> Option<LeafColor> {
        match text.trim().to_ascii_lowercase().as_str() {
            "green" | "on" => Some(LeafColor::Green),
            "red" => Some(LeafColor::Red),
            "white" | "off" => Some(LeafColor::White),
            _ => None,
        }
    }
}

fn config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("yerba"))
}

fn file(name: &str) -> Option<PathBuf> {
    Some(config_dir()?.join(name))
}

/// The colour chosen last time (green when nobody has picked one yet).
pub fn leaf_color() -> LeafColor {
    match file("color").and_then(|path| std::fs::read_to_string(path).ok()) {
        Some(text) => LeafColor::from_code(&text).unwrap_or(LeafColor::DEFAULT),
        None => LeafColor::DEFAULT,
    }
}

/// Remembers the colour choice. A failure is harmless — the default returns on restart.
pub fn save_leaf_color(color: LeafColor) -> Result<(), String> {
    let path = file("color").ok_or_else(|| "Cannot find the settings directory.".to_owned())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|err| format!("Cannot create the directory {}: {err}", dir.display()))?;
    }
    std::fs::write(&path, format!("{}\n", color.code()))
        .map_err(|err| format!("Cannot save the leaf colour: {err}"))
}

#[cfg(test)]
mod tests {
    use super::LeafColor;

    #[test]
    fn codes_round_trip() {
        for color in LeafColor::ALL {
            assert_eq!(LeafColor::from_code(color.code()), Some(color));
        }
    }

    #[test]
    fn old_values_still_work() {
        // What versions up to 0.5.0 wrote into the same file.
        assert_eq!(LeafColor::from_code("on\n"), Some(LeafColor::Green));
        assert_eq!(LeafColor::from_code("off"), Some(LeafColor::White));
    }

    #[test]
    fn unknown_value_is_rejected() {
        assert_eq!(LeafColor::from_code("purple"), None);
        assert_eq!(LeafColor::from_code(""), None);
    }

    #[test]
    fn menu_index_is_unique_and_stable() {
        // `index()` points into the pre-rendered image table, so the order of
        // `ALL` must not change silently.
        assert_eq!(LeafColor::Green.index(), 0);
        assert_eq!(LeafColor::Red.index(), 1);
        assert_eq!(LeafColor::White.index(), 2);
    }

    #[test]
    fn white_is_the_only_uncoloured_choice() {
        assert!(!LeafColor::White.is_colored());
        assert!(LeafColor::Green.is_colored());
        assert!(LeafColor::Red.is_colored());
    }
}
