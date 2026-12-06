//! Tray menu translations.
//!
//! We speak English by default; the language can be changed in the tray menu and
//! the choice is remembered in `~/.config/yerba/language` so it survives a restart.

use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Pl,
    De,
    Es,
    Fr,
    It,
}

impl Lang {
    pub const ALL: [Lang; 6] = [Lang::En, Lang::Pl, Lang::De, Lang::Es, Lang::Fr, Lang::It];

    /// Short code to store in the file.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pl => "pl",
            Lang::De => "de",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::It => "it",
        }
    }

    /// The language's name in itself — the easiest way to recognise it in the menu.
    pub fn native(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Pl => "Polski",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::It => "Italiano",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        let code = code.trim().to_ascii_lowercase();
        Lang::ALL.into_iter().find(|lang| lang.code() == code)
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &EN,
            Lang::Pl => &PL,
            Lang::De => &DE,
            Lang::Es => &ES,
            Lang::Fr => &FR,
            Lang::It => &IT,
        }
    }
}

/// All the strings the program shows to a human.
pub struct Strings {
    pub will_not_sleep: &'static str,
    pub can_sleep: &'static str,
    /// "remaining" — precedes the timer.
    pub remaining: &'static str,
    /// "active" — precedes the timer when the block has no limit.
    pub active: &'static str,
    pub no_limit: &'static str,
    pub activate: &'static str,
    pub deactivate: &'static str,
    pub block_duration: &'static str,
    /// The four limit entries, in `Limit::ALL` order.
    pub limit_menu: [&'static str; 4],
    pub keep_screen: &'static str,
    /// "leaf colour while active" — the submenu that holds the colour choices.
    pub color_menu: &'static str,
    /// The three colour names, in `LeafColor::ALL` order: green, red, white.
    pub color_menu_items: [&'static str; 3],
    pub start_at_login: &'static str,
    pub language: &'static str,
    pub quit: &'static str,
    pub limit_reached: &'static str,
    pub interrupted: &'static str,
    pub no_tray: &'static str,
    pub tooltip_on: &'static str,
    pub tooltip_off: &'static str,
}

static EN: Strings = Strings {
    will_not_sleep: "Computer will not sleep",
    can_sleep: "Computer can sleep",
    remaining: "remaining",
    active: "active",
    no_limit: "no limit",
    activate: "Activate",
    deactivate: "Deactivate",
    block_duration: "Block duration",
    limit_menu: ["No time limit", "For 30 minutes", "For 1 hour", "For 2 hours"],
    keep_screen: "Also keep the screen awake",
    color_menu: "Leaf colour while active",
    color_menu_items: ["Green", "Red", "No colour (white)"],
    start_at_login: "Start at login",
    language: "Language",
    quit: "Quit Yerba",
    limit_reached: "Block ended — the chosen time is up.",
    interrupted: "The system interrupted the block.",
    no_tray: "this system has no status bar for icons — stopping.",
    tooltip_on: "Yerba — computer will not sleep",
    tooltip_off: "Yerba — computer can sleep",
};

static PL: Strings = Strings {
    will_not_sleep: "Komputer nie uśnie",
    can_sleep: "Komputer może usnąć",
    remaining: "pozostało",
    active: "aktywna",
    no_limit: "bez limitu",
    activate: "Aktywuj",
    deactivate: "Dezaktywuj",
    block_duration: "Czas blokady",
    limit_menu: [
        "Bez limitu czasu",
        "Przez 30 minut",
        "Przez 1 godzinę",
        "Przez 2 godziny",
    ],
    keep_screen: "Blokuj też wygaszanie ekranu",
    color_menu: "Kolor liścia, gdy blokada działa",
    color_menu_items: ["Zielony", "Czerwony", "Bez koloru (biały)"],
    start_at_login: "Uruchamiaj po zalogowaniu",
    language: "Język",
    quit: "Zakończ Yerba",
    limit_reached: "Blokada skończyła się — minął wybrany czas.",
    interrupted: "System przerwał blokadę.",
    no_tray: "ten system nie ma paska ikonek — przerywam.",
    tooltip_on: "Yerba — komputer nie zaśnie",
    tooltip_off: "Yerba — komputer może usnąć",
};

static DE: Strings = Strings {
    will_not_sleep: "Der Computer schläft nicht ein",
    can_sleep: "Der Computer kann einschlafen",
    remaining: "verbleibend",
    active: "aktiv",
    no_limit: "kein Limit",
    activate: "Aktivieren",
    deactivate: "Deaktivieren",
    block_duration: "Dauer der Blockierung",
    limit_menu: [
        "Kein Zeitlimit",
        "Für 30 Minuten",
        "Für 1 Stunde",
        "Für 2 Stunden",
    ],
    keep_screen: "Bildschirm ebenfalls wach halten",
    color_menu: "Blattfarbe, wenn die Sperre läuft",
    color_menu_items: ["Grün", "Rot", "Ohne Farbe (weiß)"],
    start_at_login: "Beim Anmelden starten",
    language: "Sprache",
    quit: "Yerba beenden",
    limit_reached: "Blockierung beendet – die gewählte Zeit ist abgelaufen.",
    interrupted: "Das System hat die Blockierung unterbrochen.",
    no_tray: "dieses System hat keine Symbolleiste – Abbruch.",
    tooltip_on: "Yerba – der Computer schläft nicht ein",
    tooltip_off: "Yerba – der Computer kann einschlafen",
};

static ES: Strings = Strings {
    will_not_sleep: "El equipo no se suspenderá",
    can_sleep: "El equipo puede suspenderse",
    remaining: "quedan",
    active: "activo",
    no_limit: "sin límite",
    activate: "Activar",
    deactivate: "Desactivar",
    block_duration: "Duración del bloqueo",
    limit_menu: [
        "Sin límite de tiempo",
        "Durante 30 minutos",
        "Durante 1 hora",
        "Durante 2 horas",
    ],
    keep_screen: "Mantener también la pantalla encendida",
    color_menu: "Color de la hoja con el bloqueo activo",
    color_menu_items: ["Verde", "Rojo", "Sin color (blanco)"],
    start_at_login: "Iniciar al entrar",
    language: "Idioma",
    quit: "Salir de Yerba",
    limit_reached: "Bloqueo terminado: se agotó el tiempo elegido.",
    interrupted: "El sistema interrumpió el bloqueo.",
    no_tray: "este sistema no tiene barra de iconos: se detiene.",
    tooltip_on: "Yerba: el equipo no se suspende",
    tooltip_off: "Yerba: el equipo puede suspenderse",
};

static FR: Strings = Strings {
    will_not_sleep: "L'ordinateur reste éveillé",
    can_sleep: "L'ordinateur peut dormir",
    remaining: "restant",
    active: "actif",
    no_limit: "sans limite",
    activate: "Activer",
    deactivate: "Désactiver",
    block_duration: "Durée du blocage",
    limit_menu: [
        "Sans limite de temps",
        "Pendant 30 minutes",
        "Pendant 1 heure",
        "Pendant 2 heures",
    ],
    keep_screen: "Garder aussi l'écran allumé",
    color_menu: "Couleur de la feuille quand le blocage est actif",
    color_menu_items: ["Verte", "Rouge", "Sans couleur (blanc)"],
    start_at_login: "Lancer à l'ouverture de session",
    language: "Langue",
    quit: "Quitter Yerba",
    limit_reached: "Blocage terminé : le temps choisi est écoulé.",
    interrupted: "Le système a interrompu le blocage.",
    no_tray: "ce système n'a pas de barre d'icônes — arrêt.",
    tooltip_on: "Yerba — l'ordinateur reste éveillé",
    tooltip_off: "Yerba — l'ordinateur peut dormir",
};

static IT: Strings = Strings {
    will_not_sleep: "Il computer non si sospende",
    can_sleep: "Il computer può sospendersi",
    remaining: "restano",
    active: "attivo",
    no_limit: "senza limite",
    activate: "Attiva",
    deactivate: "Disattiva",
    block_duration: "Durata del blocco",
    limit_menu: [
        "Senza limite di tempo",
        "Per 30 minuti",
        "Per 1 ora",
        "Per 2 ore",
    ],
    keep_screen: "Mantieni acceso anche lo schermo",
    color_menu: "Colore della foglia con il blocco attivo",
    color_menu_items: ["Verde", "Rosso", "Senza colore (bianco)"],
    start_at_login: "Avvia all'accesso",
    language: "Lingua",
    quit: "Chiudi Yerba",
    limit_reached: "Blocco terminato: il tempo scelto è scaduto.",
    interrupted: "Il sistema ha interrotto il blocco.",
    no_tray: "questo sistema non ha una barra delle icone — esco.",
    tooltip_on: "Yerba — il computer non si sospende",
    tooltip_off: "Yerba — il computer può sospendersi",
};

fn config_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("yerba").join("language"))
}

/// The language chosen last time (or English when nobody picked one).
pub fn load_saved() -> Lang {
    config_file()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| Lang::from_code(&text))
        .unwrap_or(Lang::En)
}

/// Remembers the language choice. An error is not dangerous — English simply comes back.
pub fn save(lang: Lang) -> Result<(), String> {
    let path = config_file().ok_or_else(|| "Cannot find the settings directory.".to_owned())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|err| format!("Cannot create directory {}: {err}", dir.display()))?;
    }
    std::fs::write(&path, format!("{}\n", lang.code()))
        .map_err(|err| format!("Cannot save the language: {err}"))
}
