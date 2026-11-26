//! Sleep and screen-blanking inhibition engine.
//!
//! Three layers, each one real — if a system program refuses, we return an error
//! instead of pretending the lock works:
//!
//!  1. `systemd-inhibit` — a child `sleep infinity` process holding the
//!     "sleep" and "idle" locks; this keeps the whole machine from sleeping.
//!  2. `org.gnome.SessionManager.Inhibit` (flags 12 = suspend + idle) —
//!     GNOME knows the session must not go idle.
//!  3. `org.freedesktop.ScreenSaver.Inhibit` — this is the layer that was
//!     missing before: it is what actually stops blanking and screen locking
//!     in GNOME. It has to be held on an **open D-Bus connection**, because
//!     GNOME drops the lock the moment the connection is lost (that is why a
//!     single `gdbus call` achieved nothing).

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use zbus::blocking::Connection;

const SESSION_MANAGER: &str = "org.gnome.SessionManager";
const SESSION_PATH: &str = "/org/gnome/SessionManager";
const SCREEN_SAVER: &str = "org.freedesktop.ScreenSaver";
const SCREEN_SAVER_PATH: &str = "/org/freedesktop/ScreenSaver";

/// gnome-session flags: 4 = suspend, 8 = idle.
const SESSION_FLAGS: u32 = 12;

pub struct Session {
    child: Option<Child>,
    /// Open connection on which the GNOME locks are held.
    conn: Option<Connection>,
    session_cookie: Option<u32>,
    screen_cookie: Option<u32>,
}

impl Session {
    /// Whether the lock is still alive.
    pub fn is_alive(&mut self) -> bool {
        if let Some(child) = self.child.as_mut() {
            if !matches!(child.try_wait(), Ok(None)) {
                return false;
            }
        }
        match &self.conn {
            Some(conn) => {
                // The D-Bus connection may die (e.g. gnome-shell restart).
                conn.call_method(
                    Some("org.freedesktop.DBus"),
                    "/org/freedesktop/DBus",
                    Some("org.freedesktop.DBus"),
                    "GetId",
                    &(),
                )
                .is_ok()
                    && (self.session_cookie.is_some() || self.screen_cookie.is_some())
            }
            None => self.child.is_some(),
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(conn) = self.conn.take() {
            if let Some(cookie) = self.screen_cookie.take() {
                let _ = conn.call_method(
                    Some(SCREEN_SAVER),
                    SCREEN_SAVER_PATH,
                    Some(SCREEN_SAVER),
                    "UnInhibit",
                    &(cookie,),
                );
            }
            if let Some(cookie) = self.session_cookie.take() {
                let _ = conn.call_method(
                    Some(SESSION_MANAGER),
                    SESSION_PATH,
                    Some(SESSION_MANAGER),
                    "Uninhibit",
                    &(cookie,),
                );
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Turns the lock on. `block_screen` = also keep the screen from blanking.
pub fn start(block_screen: bool) -> Result<Session, String> {
    let what = if block_screen { "idle:sleep" } else { "sleep" };
    let mut problems: Vec<String> = Vec::new();

    let child = match spawn_systemd_inhibit(what) {
        Ok(Some(child)) => Some(child),
        Ok(None) => None,
        Err(err) => {
            problems.push(err);
            None
        }
    };

    let mut conn = None;
    let mut session_cookie = None;
    let mut screen_cookie = None;

    if block_screen {
        match Connection::session() {
            Ok(bus) => {
                match session_manager_inhibit(&bus) {
                    Ok(cookie) => session_cookie = Some(cookie),
                    Err(err) => problems.push(err),
                }
                match screen_saver_inhibit(&bus) {
                    Ok(cookie) => screen_cookie = Some(cookie),
                    Err(err) => problems.push(err),
                }
                conn = Some(bus);
            }
            Err(err) => problems.push(format!("No D-Bus connection ({err}).")),
        }
    }

    if child.is_none() && session_cookie.is_none() && screen_cookie.is_none() {
        return Err(if problems.is_empty() {
            "Cannot enable the inhibit lock.".to_owned()
        } else {
            problems.join(" ")
        });
    }

    Ok(Session {
        child,
        conn,
        session_cookie,
        screen_cookie,
    })
}

/// Layer 2: the GNOME session will not go idle or sleep.
fn session_manager_inhibit(conn: &Connection) -> Result<u32, String> {
    let reply = conn
        .call_method(
            Some(SESSION_MANAGER),
            SESSION_PATH,
            Some(SESSION_MANAGER),
            "Inhibit",
            &(
                "Yerba",
                0u32,
                "Yerba keeps the computer awake",
                SESSION_FLAGS,
            ),
        )
        .map_err(|err| format!("GNOME refused the session inhibit ({err})."))?;
    let cookie: u32 = reply
        .body()
        .deserialize()
        .map_err(|err| format!("GNOME returned no session inhibit cookie ({err})."))?;
    Ok(cookie)
}

/// Layer 3: the screen will not blank or lock.
fn screen_saver_inhibit(conn: &Connection) -> Result<u32, String> {
    let reply = conn
        .call_method(
            Some(SCREEN_SAVER),
            SCREEN_SAVER_PATH,
            Some(SCREEN_SAVER),
            "Inhibit",
            &("Yerba", "Yerba keeps the screen awake"),
        )
        .map_err(|err| format!("GNOME refused the screen inhibit ({err})."))?;
    let cookie: u32 = reply
        .body()
        .deserialize()
        .map_err(|err| format!("GNOME returned no screen inhibit cookie ({err})."))?;
    Ok(cookie)
}

/// Layer 1: systemd-logind will not let the machine sleep.
fn spawn_systemd_inhibit(what: &str) -> Result<Option<Child>, String> {
    let args: Vec<String> = vec![
        format!("--what={what}"),
        "--who=Yerba".to_owned(),
        "--why=Yerba keeps the computer awake".to_owned(),
        "--mode=block".to_owned(),
        "sleep".to_owned(),
        "infinity".to_owned(),
    ];

    let mut command = Command::new("systemd-inhibit");
    command
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // If Yerba is killed (even by SIGKILL), the child process
        // dies with it and the lock is not left "orphaned".
        unsafe {
            command.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
    }

    let mut child = command
        .spawn()
        .map_err(|err| format!("Brak programu systemd-inhibit ({err})."))?;

    // Brief pause to catch a refusal (e.g. polkit denial) instead of
    // reporting "works" for a process that has just exited.
    std::thread::sleep(Duration::from_millis(180));
    match child.try_wait() {
        Ok(None) => Ok(Some(child)),
        Ok(Some(status)) => Err(format!(
            "systemd-inhibit exited with code {}.",
            status.code().unwrap_or(-1)
        )),
        Err(err) => Err(format!("Cannot tell whether systemd-inhibit works ({err}).")),
    }
}
