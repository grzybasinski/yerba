# Yerba&nbsp;<img src="assets/leaf-title.svg" width="33" height="33" alt="The Yerba leaf">

**A status-bar leaf that keeps your computer awake.** Written in Rust, with no
window of its own: the leaf sits in the GNOME status bar and the menu is the
system one, dropped from the icon.

<img src="assets/menu.png" width="300" alt="The Yerba menu">

Yerba starts inactive. Click the leaf and choose **Activate** — the leaf leaves
its resting white and takes the colour you picked in the menu (green by
default), and while it is coloured the computer will not fall asleep, the screen
will not blank and the session will not lock. **Deactivate** releases all three
at once.

While it is active you can put a time limit on it — no limit, 30 minutes, 1 hour
or 2 hours — keep the screen on as well, and start Yerba automatically at login.

The colour is yours to choose. **Leaf colour while active** offers **Green**,
**Red**, or **No colour (white)** — with the last one the leaf looks the same
running and idle, and only the menu and the tooltip tell you the block is on.
The icon in the app grid is always the green leaf.

## Install

Ubuntu 22.04 or newer with GNOME. Download the `.deb` from
[Releases](https://github.com/grzybasinski/yerba/releases/latest), then install
it whichever way suits you:

- **Package installer:** double-click the file in Files and confirm — Ubuntu's
  Software Install handles the rest.
- **Terminal:**

```bash
sudo apt install ./yerba_0.6.1_amd64.deb
```

Start Yerba from the app grid. To remove it: `sudo apt remove yerba`.

## Languages

- English
- Polski
- Deutsch
- Español
- Français
- Italiano

Pick one in the **Language** row of the menu; the choice is remembered.

## Build from source

Rust, edition 2024 — so a toolchain of 1.85 or newer. There is no GUI toolkit in
the build: the icon talks to the status bar through StatusNotifierItem over
D-Bus, and the block itself goes through `systemd-inhibit` and the GNOME session
and screen-saver APIs.

```bash
cargo build --release        # binary: target/release/yerba
./packaging/build-deb.sh     # package: dist/yerba_<version>_amd64.deb
```

## License

MIT — see [LICENSE](LICENSE).
