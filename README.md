<div align="center">

<a href="#install-in-3-steps"><img src="screenshots/banner.png" alt="Quantum Glass by Root, a liquid glass shell for Quantum Linux 3.0" width="100%"></a>

<br>

[![Release](https://img.shields.io/github/v/release/anderson1817/quantum-arch-liquid-crystal?include_prereleases&label=release&color=e5484d)](../../releases)
![Quantum](https://img.shields.io/badge/Quantum%20Linux-3.0-e5484d?logo=archlinux&logoColor=white)
![Rust](https://img.shields.io/badge/Rust%20%2B%20QML-111111?logo=rust)
![License](https://img.shields.io/badge/license-GPL--3.0-111111)

**Every menu made of glass. Widgets that dance to your music. Installed with one paste, removed with one command.**

### [Install in 3 steps](#install-in-3-steps) · [Instalar en español](docs/INSTALAR.md) · [See it](#see-it)

</div>

<img src="screenshots/visualizer.webp" alt="Audio visualizer moving with the music on the desktop" width="100%">

## See it

Real captures from Root's laptop, an Intel Celeron N4020 with 8 GB of RAM.

<table>
<tr><td colspan="2"><img src="screenshots/start-menu.png" alt="Start menu"><br><b>Start menu</b><br>Search, categories and your open apps in one place.</td></tr>
<tr>
<td width="50%"><img src="screenshots/control-center.png" alt="Control center"><br><b>Control center</b><br>Network, sound, modes, music and notifications.</td>
<td width="50%"><img src="screenshots/dashboard.png" alt="Dashboard"><br><b>Dashboard</b><br>Time, calendar, music, lyrics and system use.</td>
</tr>
<tr>
<td><img src="screenshots/lock-screen.png" alt="Lock screen"><br><b>Lock screen</b><br>New design, same Quantum password check.</td>
<td><img src="screenshots/quantum-center.png" alt="Quantum Center"><br><b>Quantum Center</b><br>It matches the rest of your desktop.</td>
</tr>
</table>

### Make it yours

<table>
<tr>
<td width="50%"><img src="screenshots/glass.png" alt="Glass settings"><br><b>Glass</b><br>Blur, tint, edge, refraction and animation, per menu.</td>
<td width="50%"><img src="screenshots/widgets.png" alt="Widget layouts"><br><b>Layouts</b><br>Four ready to use. Save yours, export it, share it.</td>
</tr>
<tr>
<td><img src="screenshots/widget-editor.png" alt="Widget editor in the test desktop"><br><b>Widget editor</b><br>Move, resize, restyle, undo and redo.</td>
<td><img src="screenshots/cursors.png" alt="Glass cursors"><br><b>Cursors</b><br>A set of glass cursors, plus the ones you add.</td>
</tr>
<tr>
<td><img src="screenshots/settings.png" alt="Settings"><br><b>Settings</b><br>Mode, accent color and performance profile.</td>
<td><img src="screenshots/desktop-menu.png" alt="Desktop menu"><br><b>Desktop menu</b><br>Right click to add any widget.</td>
</tr>
</table>

## Install in 3 steps

> [!IMPORTANT]
> Only for **Quantum Linux 3.0** with `quantum-shell 1.0.0-117`. With any other version the installer stops and changes nothing.

**1. Check your version.** Open a terminal on your desktop and paste:

```bash
pacman -Q quantum-shell
```

It must say `quantum-shell 1.0.0-117`.

**2. Install.** Paste this. It asks for no password:

```bash
cd ~ && curl -fL -o quantum-glass.tar.gz https://github.com/anderson1817/quantum-arch-liquid-crystal/releases/download/v6.0-rc3/quantum-glass.tar.gz && tar -xzf quantum-glass.tar.gz && bash quantum-glass/quantum-glass aplicar
```

**3. Wait about a minute.** The screen blinks, which is normal. It is ready when you read:

```
✓ Quantum Glass 6.0-rc3 by Root está listo.
```

Now right click on the desktop and choose **Editar widgets**.

**Want the audio visualizer?** It needs one extra package: `sudo pacman -S cava`

## Changed your mind?

Your previous shell is saved before anything changes. To go back:

```bash
~/.local/bin/quantum-glass restaurar
```

<details>
<summary><b>Black screen or something failed</b></summary>

<br>

1. Press `Ctrl + Alt + F3` and log in with your user.
2. Run `~/.local/bin/quantum-glass rescate`
3. Restart with `reboot`. Quantum's official shell opens.

To report it, run `~/.local/bin/quantum-glass informe` and [open an issue](../../issues) with the file it creates, your PC model and a screenshot. Check the file before you share it.

</details>

<details>
<summary><b>My PC is slow</b></summary>

<br>

Open **Personalizar › Rendimiento** and choose **Patata**. It turns off the snow, lowers the menus to 30 frames and uses a lighter visualizer. To see what it uses: `~/.local/bin/quantum-glass medir`

</details>

<details>
<summary><b>What does it touch on my system?</b></summary>

<br>

- It works on a copy in `~/.config/quickshell/quantum`. Quantum's system files are not modified.
- No sudo, no pacman hooks and no changes to passwords.
- Your backup is in `~/respaldos-quantum/quantum-glass/original`.
- Lyrics are off by default. If you turn them on, the song title and artist are sent to [lrclib.net](https://lrclib.net).

</details>

<details>
<summary><b>Known limitations</b></summary>

<br>

- Each Quantum shell update needs a new tested version of Quantum Glass.
- It needs the Caelestial style with the dock at the bottom, 400 MB of free space and a 64-bit CPU with SSE4.2.
- The interface is mostly in Spanish.
- Not tested yet on NVIDIA, AMD or multi-monitor setups.

</details>

<details>
<summary><b>Build from source</b></summary>

<br>

```bash
sudo pacman -S --needed rust libxkbcommon pkgconf
./empaqueta.sh
```

This creates `quantum-glass.tar.gz`. `cristal/` is the Rust renderer, `capa/` is the QML layer and `parches.py` holds the exact patches applied to the copy of Quantum's shell.

</details>

## Credits

Vibe coded by Root with Claude (AI). Built on top of [Quantum Linux](https://github.com/QuantumLinux-arch/quantum-linux) (GPL-3.0). This is a release candidate and an unofficial project, not affiliated with the Quantum team. It was previously named *Quantum Arch Liquid Crystal*.

Fonts: [Inter](https://rsms.me/inter/) and dotted digits derived from [Doto](https://github.com/oliverlalan/Doto), both under the SIL OFL 1.1. Audio analysis by [cava](https://github.com/karlstav/cava). Lyrics by [LRCLIB](https://lrclib.net).

Licensed under [GPL-3.0](LICENSE).
