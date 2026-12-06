//! Application menu (app drawer) icon.
//!
//! The Ubuntu application menu reads `.desktop` files from `~/.local/share/applications`
//! and images from `~/.local/share/icons`. We write them on first launch, so the
//! app shows up in the menu on its own — no installer required.

use std::path::PathBuf;

use crate::icon;

/// File name under which the program appears in the system.
pub const APP_ID: &str = "yerba";

fn data_home() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
}

fn desktop_path() -> Option<PathBuf> {
    Some(
        data_home()?
            .join("applications")
            .join(format!("{APP_ID}.desktop")),
    )
}

fn icon_path(size: u32, name: &str) -> Option<PathBuf> {
    Some(
        data_home()?
            .join(format!("icons/hicolor/{size}x{size}/apps"))
            .join(format!("{name}.png")),
    )
}

/// Vector icon — the icon theme and app menu prefer SVG over a scaled-up PNG.
fn vector_icon_path(name: &str) -> Option<PathBuf> {
    Some(
        data_home()?
            .join("icons/hicolor/scalable/apps")
            .join(format!("{name}.svg")),
    )
}

/// A copy of the image in `~/.local/share/pixmaps`. This directory is searched
/// by file name, without asking the icon theme for permission — useful when the
/// desktop somehow can't see the theme.
fn pixmap_path(name: &str) -> Option<PathBuf> {
    Some(data_home()?.join("pixmaps").join(format!("{name}.png")))
}

/// The largest saved PNG. We write this path directly into the `.desktop` file.
fn largest_png(name: &str) -> Option<PathBuf> {
    icon_path(*icon::ICON_SIZES.last()?, name)
}

/// Every name we place the image under: the new one (from the .desktop entry)
/// and the old ones the desktop may have cached.
fn all_icon_names() -> Vec<&'static str> {
    let mut names = vec![icon::ICON_NAME];
    names.extend(icon::ICON_ALIASES);
    names
}

/// The executable path in the form the .desktop file understands.
/// Quotes are needed because the folder name may contain spaces.
fn quoted_exe() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|err| format!("Cannot determine the program path: {err}"))?;
    Ok(quote_path(&exe))
}

/// A path in the form understood by the `Exec` field of a `.desktop` file.
/// Quotes are required because the program's folder name contains spaces.
pub fn quote_path(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('`', "\\`");
    format!("\"{escaped}\"")
}

/// Full path to the largest leaf file — for the `Icon=` field in `.desktop`
/// files. The desktop on this machine does not resolve a bare name to an image.
pub fn icon_field() -> String {
    largest_png(icon::ICON_NAME)
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| icon::ICON_NAME.to_owned())
}

fn desktop_text() -> Result<String, String> {
    let exe = quoted_exe()?;
    // We write the path to the file, not the icon name. The desktop may cache
    // the name and never refresh it, while a file always opens what lies on disk.
    let icon_field = icon_field();
    Ok(format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name=Yerba\n\
         GenericName=Sleep blocker\n\
         GenericName[pl]=Blokada usypiania\n\
         Comment=Keeps the computer awake while you need it\n\
         Comment[pl]=Nie pozwala komputerowi usnąć, kiedy tego potrzebujesz\n\
         Exec={exe}\n\
         Icon={icon_field}\n\
         Terminal=false\n\
         Categories=Utility;\n\
         Keywords=sleep;awake;inhibit;yerba;blokada;usypianie;\n\
         StartupNotify=false\n\
         StartupWMClass=yerba\n"
    ))
}

/// Write the file only when its content has changed (so we don't disturb the
/// application menu on every start). Reports whether the file was actually written.
fn write_if_different(path: &PathBuf, bytes: &[u8]) -> Result<bool, String> {
    if let Ok(existing) = std::fs::read(path) {
        if existing == bytes {
            return Ok(false);
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|err| format!("Cannot create directory {}: {err}", dir.display()))?;
    }
    std::fs::write(path, bytes)
        .map_err(|err| format!("Cannot write {}: {err}", path.display()))?;
    Ok(true)
}

/// Clears the icon theme cache. Without this the desktop keeps showing the
/// previously cached image even when a new one already sits on disk.
fn invalidate_icon_cache() {
    if let Some(home) = data_home() {
        let _ = std::fs::remove_file(home.join("icons/hicolor/icon-theme.cache"));
    }
}

/// Adds (or refreshes) the application icon in the application menu.
pub fn install() -> Result<(), String> {
    // Image: the same leaf as in the panel. We save the whole range of sizes
    // because each place in the system asks for a different one — without the
    // full set the icon can look blurry or not show up at all. We place the
    // same file under every name in `all_icon_names()`, so the icon is visible
    // regardless of which name the desktop has already cached.
    let mut icons_changed = false;
    let names = all_icon_names();
    for size in icon::ICON_SIZES {
        let png = icon::leaf_png(size, icon::GREEN)?;
        for name in &names {
            let file = icon_path(size, name).ok_or_else(|| "Nie znam folderu danych.".to_owned())?;
            icons_changed |= write_if_different(&file, &png)?;
        }
    }

    // Plus a vector version: a single graphic that scales without blurring.
    let svg = icon::leaf_svg(icon::GREEN);
    for name in &names {
        if let Some(vector) = vector_icon_path(name) {
            icons_changed |= write_if_different(&vector, svg.as_bytes())?;
        }
    }

    // Third copy: `~/.local/share/pixmaps`, where lookup is by bare file name.
    // If the icon theme fails to respond again, this path remains.
    let small = icon::leaf_png(128, icon::GREEN)?;
    for name in &names {
        if let Some(file) = pixmap_path(name) {
            icons_changed |= write_if_different(&file, &small)?;
        }
    }

    if icons_changed {
        invalidate_icon_cache();
    }

    let desktop_file = desktop_path().ok_or_else(|| "Nie znam folderu danych.".to_owned())?;
    let text = desktop_text()?;
    write_if_different(&desktop_file, text.as_bytes())?;
    Ok(())
}
