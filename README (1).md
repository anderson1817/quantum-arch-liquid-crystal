<div align="center">

# Quantum Arch Liquid Crystal

**A liquid glass shell for Quantum Arch Linux, written in Rust.**

![Status](https://img.shields.io/badge/status-public%20beta-orange)
![Rust](https://img.shields.io/badge/built%20with-Rust-000000?logo=rust)
![Arch](https://img.shields.io/badge/Quantum%20Arch-Linux-1793D1?logo=archlinux&logoColor=white)

<img src="start-menu.png" alt="Start menu" width="100%">

</div>

> **Public beta.** Built and tested on one laptop (Intel Celeron N4020). It may fail on other hardware: use at your own risk and back up first. Unofficial project, not affiliated with the Quantum team.

<p align="center">
<a href="#gallery">Gallery</a> · <a href="#features">Features</a> · <a href="#install">Install</a> · <a href="#roadmap">Roadmap</a> · <a href="#feedback">Feedback</a>
</p>

## Gallery

| Desktop | Dashboard |
|:---:|:---:|
| <img src="desktop.png" alt="Desktop"> | <img src="dashboard.png" alt="Dashboard"> |
| **Control Center** | **Wallpaper picker** |
| <img src="control-center.png" alt="Control Center"> | <img src="wallpapers.png" alt="Wallpaper picker"> |
| **Power menu** | **Start menu** |
| <img src="power-menu.png" alt="Power menu"> | <img src="start-menu.png" alt="Start menu"> |

## Features

| Area | What you get |
|---|---|
| **Shell** | Liquid glass top bar, dynamic island and dock |
| **Menus** | Start menu (7 styles), Dashboard, Control Center, power menu |
| **Tools** | Wi-Fi list, clipboard, Alt+Tab, wallpaper picker |
| **Customization** | Per-menu blur, tint, border, refraction, animation and speed |
| **Presets** | Original, Fast, Very liquid and Power saver |
| **Extras** | Liquid glass cursor sets |

Rendered on the CPU in Rust and developed on a low-end laptop.

## Requirements
- Quantum Arch Linux with Wayfire and Quickshell

## Install
**Not available yet.** The installer will be published in [Releases](../../releases) once it has been made compatible with more hardware.

## Uninstall
The shell is reversible. This restores your previous setup:

```bash
quantum-cristal restaurar
```

## Roadmap
- [x] Liquid glass shell working on the development laptop
- [ ] Support for more laptops, PCs and screen resolutions
- [ ] Public installer and first release
- [ ] English interface
- [ ] Better text contrast in the power menu
- [ ] Choose a license

## Known limitations
- The glass blurs the wallpaper only, not the windows behind it
- The interface is currently in Spanish
- Tested on a limited setup

## Feedback
Found a bug or have an idea? [Open an issue](../../issues) and include your laptop or PC model, screen resolution and a screenshot.

## Credits
Vibe coded by Root with Claude (AI).
