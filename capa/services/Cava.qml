pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import qs.services

// Un solo cava para todo el escritorio. Cada visualizador se anota con las barras y cuadros que necesita;
// sin nadie anotado, o con el escritorio tapado, el proceso se cierra.
Singleton {
    id: root

    property var pedidos: ({})                  // id → { n, fps }
    readonly property int cuantos: Object.keys(pedidos).length
    readonly property int barras: { let m = 8; for (const k in pedidos) m = Math.max(m, pedidos[k].n); return Math.min(Orbita.topeBarras, m + m % 2); }
    readonly property int fps: { let m = 15; for (const k in pedidos) m = Math.max(m, pedidos[k].fps); return Orbita.ahorro ? 15 : Orbita.vivo.rinde === "completo" ? 60 : Math.min(m, Orbita.topeFps); }
    readonly property real calma: { let m = 0; for (const k in pedidos) m = Math.max(m, pedidos[k].calma ?? 70); return m; }
    property var valores: []
    property bool suena: false
    property bool falta: false                  // cava no está instalado
    signal cuadro()

    function pide(id: string, n: int, fps: int, calma: int): void { const p = Object.assign({}, pedidos); p[id] = { n, fps, calma }; pedidos = p; }
    function deja(id: string): void { if (!(id in pedidos)) return; const p = Object.assign({}, pedidos); delete p[id]; pedidos = p; }

    readonly property bool quiero: cuantos > 0 && !Orbita.quieto && !falta
    // su propia configuración, en la carpeta de la sesión: la tuya de cava no se toca.
    // Con 2 s de silencio cava se duerme: no calcula ni envía nada.
    readonly property string conf: `[general]\nframerate = ${fps}\nbars = ${barras}\nautosens = 1\nsleep_timer = 2\n[output]\nmethod = raw\nraw_target = /dev/stdout\ndata_format = ascii\nascii_max_range = 1000\nbar_delimiter = 59\nframe_delimiter = 10\nchannels = mono\n[smoothing]\nnoise_reduction = ${Math.round(calma)}\n`
    onConfChanged: if (proc.running) { proc.running = false; vuelve.restart(); }
    onQuieroChanged: if (quiero) vuelve.restart(); else { vuelve.stop(); proc.running = false; root.suena = false; }
    Timer { id: vuelve; interval: 250; onTriggered: if (root.quiero) proc.running = true }

    Process {
        id: proc
        command: ["sh", "-c", 'command -v cava >/dev/null || exit 127; f="${XDG_RUNTIME_DIR:-/tmp}/orbita-cava.conf"; printf %s "$1" > "$f" && exec cava -p "$f"', "sh", root.conf]
        stdout: SplitParser {
            onRead: linea => {
                const v = linea.split(";"), o = [];
                let pico = 0;
                for (let i = 0; i < root.barras; i++) { const x = (+v[i] || 0) / 1000; o.push(x); if (x > pico) pico = x; }
                if (pico < 0.004) { if (root.suena && !callado.running) callado.restart(); if (!root.suena) return; }
                else { callado.stop(); root.suena = true; }
                root.valores = o;
                root.cuadro();
            }
        }
        onExited: code => { if (code === 127) root.falta = true; else if (root.quiero) vuelve.restart(); }
    }
    Timer { id: callado; interval: 600; onTriggered: root.suena = false }
}
