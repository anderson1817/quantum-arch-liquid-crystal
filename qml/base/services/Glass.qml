pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import qs.services

// Vidrio de todo el escritorio: una sola fuente de color, desenfoque y contraste para la
// barra, la isla, el dock, el menú Inicio, el Centro de control y el Dashboard.
// El fondo se desenfoca UNA vez por fondo (quantum-cristal, en Rust; queda en caché) y las
// piezas solo recortan esa imagen: no hay desenfoque en vivo.
Singleton {
    id: root

    readonly property var presets: [
        { v: "auto",    t: "Automático", dark: true,  base: "",        a: 0.50 },
        { v: "cristal", t: "Cristal",    dark: true,  base: "#0E1318", a: 0.24 },
        { v: "gris",    t: "Gris",       dark: true,  base: "#3B3D42", a: 0.56 },
        { v: "negro",   t: "Negro",      dark: true,  base: "#08090C", a: 0.64 },
        { v: "blanco",  t: "Blanco",     dark: false, base: "#FFFFFF", a: 0.60 },
        { v: "oceano",  t: "Océano",     dark: true,  base: "#12365F", a: 0.56 },
        { v: "bosque",  t: "Bosque",     dark: true,  base: "#17382B", a: 0.58 },
        { v: "vino",    t: "Vino",       dark: true,  base: "#47172A", a: 0.58 },
        { v: "ambar",   t: "Ámbar",      dark: true,  base: "#4A2C10", a: 0.58 },
        { v: "sakura",  t: "Sakura",     dark: false, base: "#F9C6D7", a: 0.62 },
        { v: "menta",   t: "Menta",      dark: false, base: "#C4F1DF", a: 0.62 },
        { v: "lavanda", t: "Lavanda",    dark: false, base: "#D6CBFA", a: 0.62 }
    ]

    // ------------------------------------------------------------ elección guardada
    property alias saved: cfg.preset
    property alias strength: cfg.strength      // 0.6 … 1.4: cuánto tiñe
    property alias blur: cfg.blur              // 0 suave · 1 medio · 2 fuerte
    FileView {
        path: root.stateDir + "/vidrio.json"
        blockLoading: true
        printErrors: false
        onAdapterUpdated: writeAdapter()
        JsonAdapter {
            id: cfg
            property string preset: "cristal"
            property real strength: 1.0
            property int blur: 1
        }
    }
    readonly property string stateDir: (Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state") + "/quantum"

    // Serpantium y Nimbus traen sus propios colores: ahí el vidrio sigue al tema
    readonly property bool on: !Serp.on && !Nimbus.on
    readonly property var preset: (on ? presets.find(p => p.v === cfg.preset) : null) ?? presets[0]

    // ------------------------------------------------------------ colores
    function darkOf(p: var): bool { return p.base === "" ? Theme.dark : p.dark; }
    function baseOf(p: var): color { return p.base === "" ? Theme.panelBase : Qt.color(p.base); }
    function inkOf(p: var): color { return p.base === "" ? Theme.fg : p.dark ? "#F1F4F8" : "#121A26"; }

    readonly property bool dark: darkOf(preset)
    readonly property color base: baseOf(preset)
    readonly property color ink: inkOf(preset)
    readonly property color muted: Theme.alpha(ink, 0.72)
    readonly property color hover: Theme.alpha(ink, 0.09)
    readonly property color press: Theme.alpha(ink, 0.15)
    readonly property color line: Theme.alpha(ink, 0.13)
    readonly property color field: Theme.alpha(ink, 0.07)
    readonly property color accent: Qt.hsla(Math.max(0, Theme.primary.hslHue), Math.min(0.85, Theme.primary.hslSaturation), dark ? 0.76 : 0.32, 1)
    readonly property color accentInk: dark ? "#0B1116" : "#FFFFFF"
    // para lo que flota encima del vidrio (globos, selector): opaco
    readonly property color solid: Qt.tint(base, Theme.alpha(ink, dark ? 0.06 : 0.02))
    // filos: claro por dentro, oscuro por fuera
    readonly property color rim: Qt.rgba(1, 1, 1, dark ? 0.15 : 0.50)
    readonly property color shine: Qt.rgba(1, 1, 1, dark ? 0.09 : 0.26)
    readonly property color deckRim: Qt.rgba(1, 1, 1, Theme.dark ? 0.15 : 0.50)
    readonly property color deckShine: Qt.rgba(1, 1, 1, Theme.dark ? 0.09 : 0.26)
    readonly property int radius: Theme.corners === "sharp" ? 14 : Theme.corners === "round" ? 26 : 20

    // Centro de control y Dashboard comparten botones con el resto del shell, que usan los
    // colores del tema: si el preset es del tono contrario, su vidrio toma solo el matiz.
    readonly property color deckBase: dark === Theme.dark ? base : Qt.tint(Theme.surface, Theme.alpha(base, 0.20))

    // ------------------------------------------------------------ contraste
    function lum(c: color): real {
        const f = v => v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
        return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
    }
    // Opacidad del tinte: la pedida, o más si hace falta para que el texto se lea sobre ESTE fondo
    function solve(b: color, text: color, want: real, least: real): real {
        const lt = lum(text), up = lt > 0.4 ? 1 : 0;
        // el promedio del fondo, corrido hacia sus zonas más difíciles para este texto
        const w = Qt.rgba(wallColor.r * 0.78 + up * 0.22, wallColor.g * 0.78 + up * 0.22, wallColor.b * 0.78 + up * 0.22, 1);
        for (let a = Math.min(0.94, want); a < 0.94; a += 0.02) {
            const l = lum(Qt.rgba(b.r * a + w.r * (1 - a), b.g * a + w.g * (1 - a), b.b * a + w.b * (1 - a), 1));
            if ((Math.max(l, lt) + 0.05) / (Math.min(l, lt) + 0.05) >= least) return a;
        }
        return 0.94;
    }
    function tintOf(p: var, extra: real): color {
        const b = baseOf(p);
        return Theme.alpha(b, solve(b, inkOf(p), p.a * cfg.strength + extra, 6));
    }
    readonly property color tint: tintOf(preset, 0)
    readonly property color panelTint: tintOf(preset, 0.10)
    readonly property color deckTint: Theme.alpha(deckBase, solve(deckBase, Theme.fg, preset.a * cfg.strength + 0.14, 7))
    property var avg: null            // color promedio del fondo (lo calcula quantum-cristal)
    readonly property color wallColor: avg ? Qt.rgba(avg.r, avg.g, avg.b, 1) : Theme.dark ? "#30363D" : "#C8CDD2"

    // ------------------------------------------------------------ fondo desenfocado
    property string wall: ""          // imagen ya desenfocada
    property bool raw: false          // sin quantum-cristal: el fondo tal cual, reducido al mínimo
    readonly property string wallSrc: {
        const w = Settings.appearance.wallpaper;
        return w && w !== "quantum:live" ? Settings.stillFor(w) : "";
    }
    readonly property real screenW: Wm.screen?.width ?? 1366
    readonly property real screenH: Wm.screen?.height ?? 768
    readonly property string job: Settings.loaded && Wm.screen !== null && wallSrc ? [wallSrc, Math.round(screenW / 4), Math.round(screenH / 4), blur, Settings.stillRev].join("|") : ""
    onJobChanged: start.restart()
    Timer { id: start; interval: 60; running: true; onTriggered: root.make() }
    function make(): void {
        if (!job) { if (!wallSrc) { wall = ""; avg = null; } return; }
        if (proc.running) return;       // al terminar se revisa si cambió algo
        proc.job = job;
        proc.command = [Quickshell.env("HOME") + "/.local/bin/quantum-cristal", "fondo", wallSrc,
                        String(Math.round(screenW / 4)), String(Math.round(screenH / 4)), String(blur), stateDir + "/vidrio"];
        guard.restart();
        proc.running = true;
    }
    function done(text: string): void {
        guard.stop();
        if (proc.job !== root.job) { start.restart(); return; }
        try {
            const o = JSON.parse(text);
            avg = o;
            raw = false;
            wall = "file://" + stateDir + "/vidrio/" + o.img;
        } catch (e) { plain(); }
    }
    // si el motor falta o falla, el vidrio sigue: el fondo reducido al mínimo hace de desenfoque
    function plain(): void { raw = true; avg = null; wall = Settings.stillUrl(Settings.appearance.wallpaper); }
    Timer { id: guard; interval: 5000; onTriggered: if (root.wall === "" && root.wallSrc) root.plain() }
    Process {
        id: proc
        property string job: ""
        stdout: StdioCollector { onStreamFinished: root.done(text) }
    }

    // Lo que ocupan arriba la barra (o el dock arriba): los paneles empiezan debajo
    readonly property real topInset: Settings.dock.position === "top"
        ? (Settings.dock.autohide ? 0 : Math.round(62 * Theme.dockScale) + (Settings.dock.shape === "attached" || (Settings.dock.shape === "auto" && !Settings.dock.floating) ? 0 : 18))
        : Settings.layout.style === "single" || (Settings.layout.topBar.autohide ?? false) ? 0
        : Settings.layout.topBar.floating ? 54 : 46

    function pick(v: string): void { if (presets.some(p => p.v === v)) cfg.preset = v; }
    IpcHandler {
        target: "vidrio"
        function preset(v: string): void { root.pick(v); }
        function blur(n: int): void { cfg.blur = Math.max(0, Math.min(2, n)); }
        function strength(n: real): void { cfg.strength = Math.max(0.6, Math.min(1.4, n)); }
        function estado(): string { return JSON.stringify({ preset: cfg.preset, blur: cfg.blur, strength: cfg.strength, wall: root.wall, tint: String(root.tint), wallColor: String(root.wallColor) }); }
    }
}
