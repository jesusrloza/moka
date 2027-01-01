# moka

[![Release](https://img.shields.io/github/v/release/jesusrloza/moka)](https://github.com/jesusrloza/moka/releases/latest)
[![CI](https://github.com/jesusrloza/moka/actions/workflows/ci.yml/badge.svg)](https://github.com/jesusrloza/moka/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/github/license/jesusrloza/moka)](LICENSE)
[![Written in Rust](https://img.shields.io/badge/Rust-2024_edition-b7410e?logo=rust)](Cargo.toml)
[![Linux GNOME](https://img.shields.io/badge/Linux_GNOME-333?logo=linux&logoColor=white)](#install)
[![Windows](https://img.shields.io/badge/Windows-0078d4)](#install)
[![macOS](https://img.shields.io/badge/macOS-555?logo=apple&logoColor=white)](#install)

**One click and your computer stays awake.** moka is a coffee pot in your tray: fill it before a long download, a build or
a presentation, or set a timer and let it empty itself. One small Rust app for Linux with GNOME, Windows and macOS.

![moka window in light and dark themes, with the timed mode on](assets/screenshot.png)

## Why moka

The usual fix is to change your power settings and then forget to change them back. moka never touches them. If you know
Caffeine or the Awake mode in PowerToys, it is the same idea, with the same app on three systems.

- **Safe by design.** moka asks the system not to suspend, and the system drops that request if moka closes or crashes. A
  crash cannot leave your laptop awake all night.
- **Clear at a glance.** The coffee pot in the tray shows the mode: empty, full or on a timer.
- **Light.** The background process uses about 8 MB of memory and practically no CPU while idle.[^measured] There is no
  browser engine inside, just one native executable of 17 MB.
- **Private.** No network code, no account and no telemetry. It only saves the language and whether to keep the screen on.

[^measured]: Resident memory of `moka daemon` 0.1.0 on Ubuntu with GNOME, with the window closed. Windows and macOS have
    not been measured.

## Modes

| Mode | What it does | Coffee pot |
|---|---|---|
| Off | Your system settings apply | Empty |
| Always on | The computer does not suspend when idle | Full, with steam |
| Timed | The same, for 1 minute to 24 hours, then turns itself off | Base full |

A separate option also keeps the screen on, without dimming or locking. If you leave it off, the screen turns off as usual
while the computer keeps working.

Closing the lid or suspending by hand still suspends the computer.

The interface is in English or Spanish. Change it at the top of the window.

## User guide

The full guide covers setup and use on each system. It is a web page inside the repository: clone it and open
`docs/index.html` in your browser. Use the selector at the top to switch between English and Spanish (`docs/es.html`).

## Install

Download moka for your system. There is no account.

| System | Download |
|---|---|
| **Ubuntu 24.04 or later, Debian 13 or later** (GNOME) | [moka-linux-x64.deb](https://github.com/jesusrloza/moka/releases/latest/download/moka-linux-x64.deb) |
| **Other Linux with GNOME** (x64, glibc 2.39 or later) | [moka-linux-x64.tar.gz](https://github.com/jesusrloza/moka/releases/latest/download/moka-linux-x64.tar.gz) |
| **Windows** (x64) | [moka-windows-x64.zip](https://github.com/jesusrloza/moka/releases/latest/download/moka-windows-x64.zip) |
| **macOS** (Apple Silicon) | [moka-macos-arm64.zip](https://github.com/jesusrloza/moka/releases/latest/download/moka-macos-arm64.zip) |

**Ubuntu and Debian.** In the folder with the download, run `sudo apt install ./moka-linux-x64.deb`, then open moka from
your applications. From the next session it starts by itself. To remove it, run `sudo apt remove moka`.

**Other Linux.** You need the AppIndicator extension. In the folder with the download, run:

```bash
mkdir -p ~/.local && tar xzf moka-linux-x64.tar.gz -C ~/.local --strip-components=1
systemctl --user daemon-reload && systemctl --user enable --now moka
```

**Windows.** Right-click the ZIP, choose **Extract All** and open `moka.exe`. The first time, Windows may say that it
protected your PC: choose **More info** and then **Run anyway**. The coffee pot may be behind the arrow next to the clock.
To start it with Windows, press `Win+R`, type `shell:startup` and put a shortcut to `moka.exe` in that folder.

**macOS.** Open the ZIP and move moka to Applications. The first time, macOS will not open it: go to **System Settings →
Privacy & Security** and choose **Open Anyway**. To start it with your Mac, add it in **General → Login Items**.

Windows and macOS show those warnings because moka is not signed with a paid certificate. If you prefer, build it
yourself. To update, quit moka from its menu, download the new version and repeat the steps.
[All versions](https://github.com/jesusrloza/moka/releases).

### Build it yourself

This also works on a Mac with Intel. You need a recent version of [Rust](https://rustup.rs).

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

The installer builds moka, adds it to your session startup and puts the coffee pot in the tray. To update, run `git pull`
and then the installer again.

- **Linux** needs a GNOME session, a C compiler (`sudo apt install build-essential`) and the AppIndicator extension, which
  Ubuntu includes.
- **Windows** needs the Visual Studio C++ build tools.
- **macOS** needs the command line tools (`xcode-select --install`).

The guide has the exact commands for each system.

## How it works

moka is one executable with two roles. `moka daemon` owns the tray icon and talks to the system. `moka` opens the window,
which sends orders to the daemon and starts it if needed.

| System | How it prevents suspend | How the window reaches the daemon |
|---|---|---|
| Linux | GNOME session inhibitor | D-Bus session bus |
| Windows | `SetThreadExecutionState` | D-Bus protocol over a local socket |
| macOS | `caffeinate`, included with the system | D-Bus protocol over a local socket |

- **Fails safe.** In all three, the request belongs to a process, so a crash never leaves the computer awake for good.
- **One protocol.** Windows and macOS have no session bus, so the same D-Bus interface runs over a socket in moka's folder.
- **Native title bar on GNOME.** The window uses X11 through XWayland on purpose. On Wayland it would have to draw its own
  title bar, with buttons that do not match the system.
- **Tested on the three systems.** CI runs clippy and the tests on Linux for every code change in `main`, and on all three for
  every release. On Windows and macOS it also installs moka and checks that the daemon is listening.

I develop moka and use it daily on Ubuntu with GNOME. The Windows and macOS versions have had much less real use, so please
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

Versions follow [Semantic Versioning](https://semver.org). [RELEASING.md](RELEASING.md) explains which number to raise, how
to publish a release and when CI runs.

## Credits and license

[MIT](LICENSE). The bundled font is Atkinson Hyperlegible Next, under the [SIL OFL](assets/LICENSE-OFL.txt). The icons are
original.
