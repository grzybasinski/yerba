//! Tray icon for Ubuntu's system status bar (StatusNotifierItem).
//!
//! The leaf colour tells you whether the lock is active: the colour chosen in
//! the menu (green like a yerba leaf by default, or red) = the computer will not
//! sleep, white = it may sleep. The menu is handled by ksni — plain Rust
//! speaking D-Bus. Menu labels come from `i18n`, so the language follows the
//! choice in the "Language" submenu.

use ksni::menu::{
    CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem, SubMenu,
};
use ksni::{Icon, Status, ToolTip, Tray};

use crate::i18n::{self, Lang, Strings};
use crate::icon;
use crate::settings::LeafColor;
use crate::state::{self, Limit, Shared};

pub struct TrayIcon {
    pub ctl: Shared,
    /// Pre-rendered images for every colour choice — computed once, not on every
    /// refresh. The index is `LeafColor::index()`.
    images: Vec<Vec<Icon>>,
}

impl TrayIcon {
    pub fn new(ctl: Shared) -> Self {
        let sizes = [16u32, 22, 32, 48];
        let images = LeafColor::ALL
            .iter()
            .map(|color| {
                sizes
                    .iter()
                    .map(|size| Icon {
                        width: *size as i32,
                        height: *size as i32,
                        data: icon::leaf_argb(*size, color.rgb()),
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Self { ctl, images }
    }

    /// Colour the leaf gets in the given state: the chosen one while the block
    /// runs, white otherwise (and white always, when someone picked "no colour").
    fn leaf_for(blocked: bool, color: LeafColor) -> LeafColor {
        if blocked && color.is_colored() {
            color
        } else {
            LeafColor::White
        }
    }

    /// The images for a colour — ready to hand to the panel or the tooltip.
    fn images_for(&self, color: LeafColor) -> Vec<Icon> {
        self.images[color.index()].clone()
    }
}

fn standard(label: String) -> StandardItem<TrayIcon> {
    StandardItem {
        label,
        ..Default::default()
    }
}

fn disabled(label: String) -> MenuItem<TrayIcon> {
    let mut item = standard(label);
    item.enabled = false;
    item.into()
}

impl Tray for TrayIcon {
    /// A click on the leaf opens the menu — this program has no window to show.
    ///
    /// Without this flag the panel calls `Activate` (the item claims not to be a
    /// menu), and since Yerba has nothing to activate, the click silently does
    /// nothing: the menu never appears. With the flag, the panel asks for the
    /// menu instead; `ksni` then answers `Activate` with `UnknownMethod`, which
    /// is exactly what the GNOME AppIndicator extension expects.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "yerba".to_owned()
    }

    fn title(&self) -> String {
        "Yerba".to_owned()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::SystemServices
    }

    fn status(&self) -> Status {
        Status::Active
    }

    /// The status bar does not exist yet (this happens when starting up together
    /// with the system). We say so in the log and wait — `true` means "keep going".
    fn watcher_offline(&self, reason: ksni::OfflineReason) -> bool {
        eprintln!("[yerba] status bar not ready yet ({reason:?}); waiting for it to appear");
        true
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        // The chosen colour only while the block runs; white the rest of the time.
        let color = {
            let ctl = state::lock(&self.ctl);
            Self::leaf_for(ctl.blocked_since.is_some(), ctl.color)
        };
        self.images_for(color)
    }

    fn tool_tip(&self) -> ToolTip {
        let ctl = state::lock(&self.ctl);
        let blocked = ctl.blocked_since.is_some();
        let color = Self::leaf_for(blocked, ctl.color);
        let text: &Strings = ctl.text();
        let mut description = ctl.status.clone();
        if let Some(note) = &ctl.note {
            description.push('\n');
            description.push_str(note);
        }
        ToolTip {
            title: if blocked {
                text.tooltip_on.to_owned()
            } else {
                text.tooltip_off.to_owned()
            },
            description,
            icon_pixmap: self.images_for(color),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let (blocked, limit, screen_too, color, autostart_on, status, note, lang) = {
            let ctl = state::lock(&self.ctl);
            (
                ctl.blocked_since.is_some(),
                ctl.limit,
                ctl.screen_too,
                ctl.color,
                ctl.autostart,
                ctl.status.clone(),
                ctl.note.clone(),
                ctl.lang,
            )
        };
        let text: &Strings = lang.strings();

        let mut items: Vec<MenuItem<Self>> = Vec::new();

        // ——— what is happening ———
        let headline = if status.is_empty() {
            if blocked {
                text.will_not_sleep.to_owned()
            } else {
                text.can_sleep.to_owned()
            }
        } else {
            status
        };
        items.push(disabled(headline));
        if let Some(note) = note {
            items.push(disabled(note));
        }
        items.push(MenuItem::Separator);

        // ——— the lock ———
        let mut toggle = standard(
            if blocked {
                text.deactivate.to_owned()
            } else {
                text.activate.to_owned()
            },
        );
        toggle.activate = Box::new(|tray: &mut TrayIcon| {
            let mut ctl = state::lock(&tray.ctl);
            ctl.want_blocked = ctl.blocked_since.is_none();
            ctl.note = None;
        });
        items.push(toggle.into());
        items.push(MenuItem::Separator);

        // ——— lock duration ———
        items.push(disabled(text.block_duration.to_owned()));
        items.push(
            RadioGroup {
                selected: limit.index(),
                select: Box::new(|tray: &mut TrayIcon, index: usize| {
                    let mut ctl = state::lock(&tray.ctl);
                    ctl.limit = Limit::from_index(index);
                }),
                options: Limit::ALL
                    .iter()
                    .map(|limit| RadioItem {
                        label: limit.menu_label(text).to_owned(),
                        ..Default::default()
                    })
                    .collect(),
            }
            .into(),
        );
        items.push(MenuItem::Separator);

        // ——— options ———
        items.push(
            CheckmarkItem {
                label: text.keep_screen.to_owned(),
                checked: screen_too,
                activate: Box::new(|tray: &mut TrayIcon| {
                    let mut ctl = state::lock(&tray.ctl);
                    ctl.screen_too = !ctl.screen_too;
                }),
                ..Default::default()
            }
            .into(),
        );
        // ——— leaf colour: a list that hides in a submenu ———
        // Same trick as the language: the three choices stay one menu row.
        let mut colors = SubMenu::<TrayIcon> {
            label: text.color_menu.to_owned(),
            ..Default::default()
        };
        colors.submenu = LeafColor::ALL
            .iter()
            .map(|option| {
                let option = *option;
                CheckmarkItem {
                    label: text.color_menu_items[option.index()].to_owned(),
                    checked: option == color,
                    activate: Box::new(move |tray: &mut TrayIcon| {
                        let mut ctl = state::lock(&tray.ctl);
                        ctl.color = option;
                        // If saving fails, the colour still works until the next start.
                        let _ = crate::settings::save_leaf_color(option);
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect();
        items.push(colors.into());
        items.push(
            CheckmarkItem {
                label: text.start_at_login.to_owned(),
                checked: autostart_on,
                activate: Box::new(|tray: &mut TrayIcon| {
                    let mut ctl = state::lock(&tray.ctl);
                    match crate::autostart::set(!ctl.autostart) {
                        Ok(()) => {
                            ctl.autostart = crate::autostart::enabled();
                            ctl.note = None;
                        }
                        Err(err) => ctl.note = Some(err),
                    }
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(MenuItem::Separator);

        // ——— language: one entry, the language list hides in a submenu ———
        // This keeps the menu five rows shorter while language selection is
        // still a plain list — just collapsed.
        let mut language = SubMenu::<TrayIcon> {
            label: text.language.to_owned(),
            ..Default::default()
        };
        language.submenu = Lang::ALL
            .iter()
            .map(|option| {
                let option = *option;
                CheckmarkItem {
                    label: option.native().to_owned(),
                    checked: option == lang,
                    activate: Box::new(move |tray: &mut TrayIcon| {
                        let mut ctl = state::lock(&tray.ctl);
                        ctl.lang = option;
                        // If saving fails, the language still works until the end of this run.
                        let _ = i18n::save(option);
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect();
        items.push(language.into());
        items.push(MenuItem::Separator);

        // ——— the end ———
        let mut quit = standard(text.quit.to_owned());
        quit.activate = Box::new(|tray: &mut TrayIcon| {
            let mut ctl = state::lock(&tray.ctl);
            ctl.quit = true;
        });
        items.push(quit.into());

        items
    }
}

/// Puts the icon in the status bar. `Err` means the system has nowhere to show it.
pub fn spawn(ctl: Shared) -> Result<ksni::blocking::Handle<TrayIcon>, String> {
    use ksni::blocking::TrayMethods;
    // `assume_sni_available(true)`: when starting up together with the system the
    // panel is often not ready yet and nothing is registered under the name
    // `org.kde.StatusNotifierWatcher`. Previously the program then exited with
    // code 2, so it looked as if it had never started at all. Now we do not stop,
    // we wait, and ksni places the icon as soon as the panel appears.
    TrayIcon::new(ctl)
        .assume_sni_available(true)
        .spawn()
        .map_err(|err| format!("Cannot show the tray icon: {err}"))
}

/// Refreshes the image, tooltip and menu after a state change.
pub fn refresh(handle: &ksni::blocking::Handle<TrayIcon>) {
    let _ = handle.update(|_tray| {});
}

#[cfg(test)]
mod tests {
    use super::{Tray, TrayIcon};
    use crate::settings::LeafColor;

    /// The chosen colour is shown only while the block runs; otherwise (and for
    /// "no colour") the leaf is white.
    #[test]
    fn leaf_shows_the_chosen_colour_only_while_blocked() {
        assert_eq!(TrayIcon::leaf_for(true, LeafColor::Green), LeafColor::Green);
        assert_eq!(TrayIcon::leaf_for(true, LeafColor::Red), LeafColor::Red);
        assert_eq!(TrayIcon::leaf_for(false, LeafColor::Red), LeafColor::White);
        assert_eq!(TrayIcon::leaf_for(false, LeafColor::Green), LeafColor::White);
        assert_eq!(TrayIcon::leaf_for(true, LeafColor::White), LeafColor::White);
    }

    /// The panel must ask for the menu on a click instead of calling `Activate`
    /// (this app has no window). Dropping this flag makes the icon dead on click.
    #[test]
    fn a_click_opens_the_menu() {
        assert!(<TrayIcon as Tray>::MENU_ON_ACTIVATE);
    }
}
