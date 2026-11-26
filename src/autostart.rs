//! The "start with the system" entry — a plain .desktop file in ~/.config/autostart.

use std::path::PathBuf;

fn desktop_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("autostart").join("yerba.desktop"))
}

/// Path to the program that should start with the system: the copy installed
/// from the package first, and if that's missing — the one currently running.
fn target_exe() -> Result<PathBuf, String> {
    let installed = PathBuf::from("/usr/bin/yerba");
    if installed.is_file() {
        return Ok(installed);
    }
    std::env::current_exe().map_err(|err| format!("Cannot determine the program path: {err}"))
}

pub fn enabled() -> bool {
    desktop_file().map(|path| path.exists()).unwrap_or(false)
}

pub fn set(on: bool) -> Result<(), String> {
    let path = desktop_file().ok_or_else(|| "Cannot find the settings directory.".to_owned())?;

    if !on {
        match std::fs::remove_file(&path) {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(format!("Cannot remove the autostart entry: {err}")),
        }
    }

    let quoted = crate::desktop::quote_path(&target_exe()?);

    let content = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Yerba\n\
         Comment=Keeps the computer awake\n\
         Exec={quoted}\n\
         Icon={}\n\
         Terminal=false\n\
         NoDisplay=false\n\
         X-GNOME-Autostart-enabled=true\n",
        crate::desktop::icon_field()
    );

    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|err| format!("Cannot create the autostart directory: {err}"))?;
    }
    std::fs::write(&path, content)
        .map_err(|err| format!("Cannot write the autostart entry: {err}"))
}
