import QtQuick
import Quickshell.Io

// Quantum Glass: al abrir el escritorio compara la base de tu copia con la shell instalada y avisa si Quantum se actualizó.
// Corre una sola vez, 30 s después de abrir. Si falla, no afecta a nada más.
Item {
    Timer { interval: 30000; running: true; onTriggered: revisa.running = true }
    Process { id: revisa; command: ["sh", "-c", "exec \"$HOME/.local/bin/quantum-glass\" aviso"] }
}
