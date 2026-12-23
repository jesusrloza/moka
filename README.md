# Moka

[![CI](https://github.com/jesusrloza/moka/actions/workflows/ci.yml/badge.svg)](https://github.com/jesusrloza/moka/actions/workflows/ci.yml)

Keeps your computer awake from a coffee pot in the tray. For Linux with GNOME, Windows and macOS, written in Rust. Similar
to Caffeine or the Awake mode in PowerToys.

![Moka window in light and dark themes, with the timed mode on](assets/screenshot.png)

## Modes

| Mode | In the app | What it does | Coffee pot |
|---|---|---|---|
| Off | Apagado | Your system settings apply | Empty |
| Always on | Siempre activo | The computer does not suspend when idle | Full, with steam |
| Timed | Por tiempo | The same, for 1 minute to 24 hours, then turns itself off | Base full |

A separate option also keeps the screen on, without dimming or locking. If you leave it off, the screen turns off as usual
while the computer keeps working.

Moka never edits your power settings. It asks the system not to suspend, and the system drops that request if Moka closes
or crashes. Closing the lid or suspending by hand still suspends the computer.

The interface is in Spanish. The user guide explains the labels in English.

## User guide

The full guide covers setup and use on each system. It is a web page inside the repository: clone it and open
`docs/index.html` in your browser. Use the selector at the top to switch between English and Spanish (`docs/es.html`).

## Install

You need a recent version of [Rust](https://rustup.rs).

**Linux and macOS**

```bash
git clone https://github.com/jesusrloza/moka
cd moka
./install.sh
```

**Windows**, in PowerShell

```powershell
git clone https://github.com/jesusrloza/moka
cd moka
powershell -ExecutionPolicy Bypass -File install.ps1
```

The installer builds Moka, adds it to your session startup and puts the coffee pot in the tray. To update, run `git pull`
and then the installer again.

- **Linux** needs a GNOME session, a C compiler (`sudo apt install build-essential`) and the AppIndicator extension, which
  Ubuntu includes.
- **Windows** needs the Visual Studio C++ build tools.
- **macOS** needs the command line tools (`xcode-select --install`).

The guide has the exact commands for each system.

## How it works

Moka is one executable with two roles. `moka daemon` owns the tray icon and talks to the system. `moka` opens the window,
which sends orders to the daemon and starts it if needed.

| System | How it prevents suspend | How the window reaches the daemon |
|---|---|---|
| Linux | GNOME session inhibitor | D-Bus session bus |
| Windows | `SetThreadExecutionState` | D-Bus protocol over a local socket |
| macOS | `caffeinate`, included with the system | D-Bus protocol over a local socket |

- **Fails safe.** In all three, the request belongs to a process, so a crash never leaves the computer awake for good.
- **One protocol.** Windows and macOS have no session bus, so the same D-Bus interface runs over a socket in Moka's folder.
- **Native title bar on GNOME.** The window uses X11 through XWayland on purpose. On Wayland it would have to draw its own
  title bar, with buttons that do not match the system.
- **Tested on the three systems.** On every push, CI runs clippy and the tests on all of them. On Windows and macOS it also
  installs Moka and checks that the daemon is listening.

I develop Moka and use it daily on Ubuntu with GNOME. The Windows and macOS versions have had much less real use, so please
open an issue if something fails.

## Development

```bash
cargo test
cargo run              # window (and daemon)
```

To see what is preventing suspend right now, run `gnome-session-inhibit --list` (Linux), `powercfg /requests` as
administrator (Windows) or `pmset -g assertions` (macOS).

Platform code lives in `power.rs`, `tray_linux.rs` and `tray_desktop.rs` (Windows and macOS). From Linux you can check that
it compiles for the other two systems, without running it:

```bash
rustup target add x86_64-pc-windows-gnu aarch64-apple-darwin
cargo check --target x86_64-pc-windows-gnu
cargo check --target aarch64-apple-darwin
```

Tray icons (`assets/moka-*-symbolic.svg`) use fills only: GNOME recolors them and ignores strokes.

## Credits and license

[MIT](LICENSE). The bundled font is Atkinson Hyperlegible Next, under the [SIL OFL](assets/LICENSE-OFL.txt). The icons are
original.
