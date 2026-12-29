#!/bin/bash
# Quantum Arch Liquid Crystal: instalar | restaurar | estado   (English: install | restore | status)
# No usa sudo. No toca los archivos del sistema. / No sudo. System files are never modified.
aqui=$(cd "$(dirname "$(readlink -f "$0")")" && pwd)
bin=$HOME/.local/bin/quantum-cristal; shell=${XDG_CONFIG_HOME:-$HOME/.config}/quickshell/quantum
no(){ echo "✗ $1"; echo "✗ $2"; exit 1; }
[ "$(id -u)" != 0 ] || [ -n "$CRISTAL_PRUEBA" ] || no "Córrelo sin sudo." "Run it without sudo."
case "${1:-instalar}" in
instalar|install)
  grep -qs '^ID="\?quantum"\?$' /etc/os-release || command -v quantum-shell-start >/dev/null || no "Esto solo funciona en Quantum Linux. No cambié nada." "This only works on Quantum Linux. Nothing was changed."
  [ "$(uname -m)" = x86_64 ] && grep -qm1 sse4_2 /proc/cpuinfo || no "Tu procesador no es compatible (x86-64-v2). No cambié nada." "Unsupported CPU (needs x86-64-v2). Nothing was changed."
  [ -n "$WAYLAND_DISPLAY" ] || no "Ábrelo desde una terminal dentro del escritorio." "Run it from a terminal inside the desktop."
  command -v qs >/dev/null || no "No encuentro Quickshell (qs)." "Quickshell (qs) not found."
  (cd "$aqui" && sha256sum -c --quiet SHA256SUMS >/dev/null 2>&1) || no "La descarga está incompleta. Descárgala otra vez." "Incomplete download. Please download it again."
  "$aqui/quantum-cristal" ayuda >/dev/null 2>&1 || no "El programa no arranca en tu equipo. Prueba: sudo pacman -S libxkbcommon" "The program does not start. Try: sudo pacman -S libxkbcommon"
  [ "$(df -Pm "$HOME" | awk 'NR==2{print $4}')" -gt 300 ] || no "Necesito 300 MB libres." "300 MB of free space needed."
  # si tienes tu propia shell en ~/.config, se guarda entera antes de tocarla
  if [ -f "$shell/shell.qml" ] && [ ! -f "$shell/.cristal-copia" ]; then
    r=$HOME/respaldos-quantum/shell-$(date +%Y%m%d-%H%M%S).tar.gz; mkdir -p "$HOME/respaldos-quantum"
    tar -czf "$r" -C "$(dirname "$shell")" quantum || no "No pude guardar el respaldo. No cambié nada." "Backup failed. Nothing was changed."
    echo "Respaldo completo / Full backup: $r"
  fi
  "$aqui/quantum-cristal" aplicar || exit 1
  echo; echo "Para quitarlo / To remove it:  ~/.local/bin/quantum-cristal restaurar"
  echo "Pantalla negra / Black screen:  Ctrl+Alt+F3, login,  bash $aqui/instalar.sh rescate";;
restaurar|restore|uninstall) [ -x "$bin" ] || no "No está instalado." "Not installed."; exec "$bin" restaurar;;
estado|status) [ -x "$bin" ] || no "No está instalado." "Not installed."; exec "$bin" estado;;
rescate|rescue)
  # sin escritorio: aparta la shell modificada y vuelve la de Quantum al iniciar sesión
  [ -f "$shell/services/Cristal.qml" ] || no "Cristal no está puesto." "Cristal is not installed."
  mv "$shell" "$shell.apartada-$(date +%H%M%S)" && echo "Listo: cierra sesión o reinicia y vuelve la shell de Quantum. / Done: log out or reboot to get Quantum's shell back.";;
*) echo "uso / usage: bash instalar.sh instalar | restaurar | estado | rescate";;
esac
