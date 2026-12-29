<div align="center">

# Quantum Arch Liquid Crystal

**A liquid glass shell for Quantum Arch Linux, written in Rust.**

[![Release](https://img.shields.io/github/v/release/anderson1817/quantum-arch-liquid-crystal?include_prereleases&label=release&color=orange)](../../releases)
![Rust](https://img.shields.io/badge/built%20with-Rust-000000?logo=rust)
![Quantum](https://img.shields.io/badge/Quantum%20Arch-Linux-1793D1?logo=archlinux&logoColor=white)
![License](https://img.shields.io/badge/license-GPL--3.0-blue)

<img src="screenshots/start-menu.png" alt="Start menu" width="100%">

<a href="#gallery">Gallery</a> · <a href="#features">Features</a> · <a href="#install">Install</a> · <a href="#uninstall">Uninstall</a> · <a href="#known-limitations">Limitations</a> · <a href="#feedback">Feedback</a>

</div>

> **Public beta.** Used daily on one laptop (Intel Celeron N4020) and tested against the official Quantum shell in a simulated desktop. It may fail on other hardware. Unofficial project, not affiliated with the Quantum team.

## Gallery

| Desktop | Dashboard |
|:---:|:---:|
| <img src="screenshots/desktop.png" alt="Desktop"> | <img src="screenshots/dashboard.png" alt="Dashboard"> |
| **Control Center** | **Wallpaper picker** |
| <img src="screenshots/control-center.png" alt="Control Center"> | <img src="screenshots/wallpapers.png" alt="Wallpaper picker"> |
| **Power menu** | **Start menu** |
| <img src="screenshots/power-menu.png" alt="Power menu"> | <img src="screenshots/start-menu.png" alt="Start menu"> |

## Features

| Area | What you get |
|---|---|
| **Shell** | Liquid glass top bar, dynamic island and dock |
| **Menus** | Start menu, Dashboard, Control Center, power menu |
| **Tools** | Wi-Fi list, clipboard, Alt+Tab, wallpaper picker |
| **Customization** | Per-menu blur, tint, border, refraction, animation and speed |
| **Presets** | Original, Fast, Very liquid and Power saver |
| **Extras** | Liquid glass cursors, matching Quantum Center and optional login screen |

## Requirements
- Quantum Arch Linux, up to date (tested with `quantum-shell 1.0.0-108`)
- The Caelestial style with the taskbar at the bottom (Quantum's default)
- A 64-bit CPU with SSE4.2 (almost any PC since 2009)

The installer checks this first and changes nothing if your system is not compatible.

## Install

Open a terminal inside the desktop and paste:

```bash
cd ~ && curl -fLO https://github.com/anderson1817/quantum-arch-liquid-crystal/releases/download/v5.2-beta/quantum-liquid-crystal.tar.gz
tar -xzf quantum-liquid-crystal.tar.gz
bash quantum-liquid-crystal/instalar.sh
```

No sudo needed. System files are never modified: it works on a copy in `~/.config/quickshell/quantum`. If you already had your own shell there, a full backup is saved in `~/respaldos-quantum` first.

**After a Quantum update:** run `instalar.sh` again, so the copy gets the new Quantum files.

**Optional login screen** (this one does need sudo):

```bash
sudo ~/.local/bin/quantum-cristal acceso          # add
sudo ~/.local/bin/quantum-cristal acceso quitar   # remove
```

## Uninstall

```bash
~/.local/bin/quantum-cristal restaurar
```

**Black screen?** Press `Ctrl+Alt+F3`, log in and run `bash ~/quantum-liquid-crystal/instalar.sh rescate`. Then reboot.

## Known limitations
- The glass blurs the wallpaper, not the windows behind it
- On scaled displays (125%, 200%...) the menus look slightly soft
- The interface is in Spanish
- Not tested yet on NVIDIA, AMD or multi-monitor setups

## Build from source

```bash
sudo pacman -S --needed rust libxkbcommon pkgconf
cargo build --release
./target/release/quantum-cristal aplicar
```

## Feedback
Found a bug? [Open an issue](../../issues) with your PC model, screen resolution, the output of `~/.local/bin/quantum-cristal estado` and a screenshot.

## Credits
Vibe coded by Root with Claude (AI). Built on top of [Quantum Linux](https://github.com/QuantumLinux-arch/quantum-linux) (GPL-3.0). Uses the [Inter](https://rsms.me/inter/) font (license in `fuentes/`).

Licensed under [GPL-3.0](LICENSE).
