pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.UPower
import Quickshell.Wayland
import qs.services

// Los widgets del escritorio: la lista (en appearance.desktopWidgets, la misma de Quantum con campos de más),
// su edición con deshacer, las disposiciones y cuándo deben quedarse quietos.
Singleton {
    id: root

    readonly property var lista: Settings.appearance.desktopWidgets ?? []
    property bool edita: false
    property string sel: ""
    property string mueve: ""                    // el que se está moviendo o estirando
    property var geo: ({})                       // id → {x, y, w, h} en el escritorio
    readonly property var elegido: lista.find(o => o.id === sel) ?? null
    // mientras editas, el teclado es del editor: se cierra al abrir Personalizar o el menú
    Connections { target: Shell; function onPersonalizeOpenChanged() { if (Shell.personalizeOpen) root.edita = false; } function onLauncherOpenChanged() { if (Shell.launcherOpen) root.edita = false; } }
    onEditaChanged: { if (!edita) { sel = ""; mueve = ""; } }

    // ---------------------------------------------------- cuándo no se dibuja nada
    readonly property bool ahorro: (UPower.onBattery ?? false)
    readonly property bool tapado: Wm.windows.some(w => w && !w.minimized && ((w.maximized ?? false) || (w.fullscreen ?? false)) && (!Wm.firstScreen || (w.screens?.includes(Wm.firstScreen) ?? true)))
    readonly property bool quieto: !edita && (tapado || Shell.gameMode || Shell.locked || Wm.screens.length === 0)

    // ¿tu fondo es claro? Lo que va sin vidrio cambia a tinta oscura para que se vea
    ColorQuantizer { id: medio; source: root.lista.length ? Settings.stillUrl(Settings.appearance.wallpaper) : ""; depth: 0; rescaleSize: 24 }
    readonly property bool fondoClaro: medio.colors.length > 0 && (0.3 * medio.colors[0].r + 0.59 * medio.colors[0].g + 0.11 * medio.colors[0].b) > 0.58
    readonly property color contraste: fondoClaro ? "#141416" : "#ffffff"

    // ---------------------------------------------------- tipos
    readonly property var tipos: [
        { type: "clock", i: "schedule", t: I18n.t("Reloj"), w: 280, h: 280, mw: 150, mh: 80, x: 0.02, y: 0.04 },
        { type: "calendar", i: "calendar_month", t: I18n.t("Calendario"), w: 280, h: 250, mw: 120, mh: 110, x: 0.02, y: 0.75 },
        { type: "weather", i: "partly_cloudy_day", t: I18n.t("Clima"), w: 290, h: 128, mw: 120, mh: 84, x: 0.98, y: 0.06 },
        { type: "sysmon", i: "monitoring", t: I18n.t("Uso del PC"), w: 290, h: 140, mw: 130, mh: 84, x: 0.98, y: 0.34 },
        { type: "music", i: "music_note", t: I18n.t("Música"), w: 290, h: 168, mw: 170, mh: 76, x: 0.98, y: 0.72 },
        { type: "cava", i: "graphic_eq", t: I18n.t("Visualizador"), w: 520, h: 150, mw: 90, mh: 40, x: 0.5, y: 0.97 },
        { type: "notes", i: "sticky_note_2", t: I18n.t("Notas"), w: 260, h: 220, mw: 150, mh: 110, x: 0.5, y: 0.3 },
        { type: "letra", i: "lyrics", t: I18n.t("Letra"), w: 420, h: 170, mw: 200, mh: 70, x: 0.5, y: 0.62 }]
    function tipo(t: string): var { return tipos.find(o => o.type === t) ?? tipos[0]; }
    // lo de fábrica de un visualizador
    readonly property var ondaBase: ({ estilo: "barras", n: 32, hueco: 0.35, redondo: 1, piso: 2, origen: "abajo", gana: 1, realce: "parejo", calma: 70, grueso: 3, fps: 30, color: "auto", color2: "igual", opaco: 1 })
    readonly property var ondas: [
        { v: "barras", t: I18n.t("Barras"), i: "equalizer" }, { v: "espejo", t: I18n.t("Espejo"), i: "graphic_eq" }, { v: "puntos", t: I18n.t("Puntos"), i: "blur_on" }, { v: "linea", t: I18n.t("Línea"), i: "show_chart" },
        { v: "onda", t: I18n.t("Onda"), i: "waves" }, { v: "anillo", t: I18n.t("Anillo"), i: "radio_button_unchecked" }, { v: "orbita", t: I18n.t("Órbita"), i: "hub" }, { v: "franja", t: I18n.t("Franja"), i: "horizontal_rule" }]
    readonly property var ondaPresets: ({
        barras: [{ n: 32, hueco: 0.35, redondo: 1 }, { n: 72, hueco: 0.25, redondo: 0.2 }, { n: 14, hueco: 0.3, redondo: 0.6 }],
        espejo: [{ n: 40, hueco: 0.45, redondo: 1 }, { n: 80, hueco: 0.4, redondo: 0 }, { n: 18, hueco: 0.35, redondo: 1 }],
        puntos: [{ n: 40, hueco: 0.35 }, { n: 64, hueco: 0.2 }, { n: 22, hueco: 0.5 }],
        linea: [{ n: 24, grueso: 3, calma: 80 }, { n: 48, grueso: 2, calma: 65 }, { n: 12, grueso: 5, calma: 88 }],
        onda: [{ n: 20, grueso: 2, calma: 82 }, { n: 44, grueso: 1, calma: 68 }, { n: 10, grueso: 4, calma: 88 }],
        anillo: [{ n: 48, hueco: 0.4, redondo: 1 }, { n: 90, hueco: 0.3, redondo: 0 }, { n: 28, hueco: 0.3, redondo: 1 }],
        orbita: [{ n: 24, grueso: 2, calma: 72 }, { n: 24, grueso: 4, calma: 84 }, { n: 24, grueso: 1, calma: 55 }],
        franja: [{ n: 96, hueco: 0.3, redondo: 1 }, { n: 48, hueco: 0.2, redondo: 0.5 }, { n: 96, hueco: 0, redondo: 0 }] })

    // ---------------------------------------------------- cambios, con deshacer (40 pasos)
    property var atras: []
    property var delante: []
    function pon(l: var, sinHistoria: bool): void {
        if (!sinHistoria) { atras = atras.concat([JSON.stringify(lista)]).slice(-40); delante = []; }
        Settings.set("appearance", "desktopWidgets", l);
    }
    function deshace(): void { if (!atras.length) return; const a = atras.slice(), s = a.pop(); delante = delante.concat([JSON.stringify(lista)]); atras = a; pon(JSON.parse(s), true); }
    function rehace(): void { if (!delante.length) return; const d = delante.slice(), s = d.pop(); atras = atras.concat([JSON.stringify(lista)]); delante = d; pon(JSON.parse(s), true); }
    function cambia(id: string, c: var): void { pon(lista.map(o => o.id === id ? Object.assign({}, o, c) : o), false); }
    function opcion(id: string, c: var): void { pon(lista.map(o => o.id === id ? Object.assign({}, o, { opts: Object.assign({}, o.opts ?? {}, c) }) : o), false); }
    property int _n: 0
    function abreEditor(): void { edita = true; }
    function nuevoId(t: string): string { return t + Date.now() + "-" + (++_n); }
    function agrega(t: string, x: real, y: real): void {
        const o = tipo(t), id = nuevoId(t);
        pon(lista.concat([{ id, type: o.type, x: x >= 0 ? Math.min(1, x) : o.x, y: y >= 0 ? Math.min(1, y) : o.y, w: o.w, h: o.h, z: tope() + 1, text: "" }]), false);
        sel = id;
    }
    function tope(): int { return lista.reduce((m, o) => Math.max(m, o.z ?? 0), 0); }
    function duplica(id: string): void { const o = lista.find(a => a.id === id); if (!o) return; const c = JSON.parse(JSON.stringify(o)); c.id = nuevoId(o.type); c.x = Math.min(1, (o.x ?? 0) + 0.03); c.y = Math.min(1, (o.y ?? 0) + 0.04); c.z = tope() + 1; c.locked = false; pon(lista.concat([c]), false); sel = c.id; }
    function borra(id: string): void { pon(lista.filter(o => o.id !== id), false); if (sel === id) sel = ""; }
    function frente(id: string): void { cambia(id, { z: tope() + 1 }); }
    function fondo(id: string): void { cambia(id, { z: lista.reduce((m, o) => Math.min(m, o.z ?? 0), 0) - 1 }); }
    function anota(id: string, g: var): void { const a = geo[id]; if (a && a.x === g.x && a.y === g.y && a.w === g.w && a.h === g.h) return; const n = Object.assign({}, geo); n[id] = g; geo = n; }
    function olvida(id: string): void { if (!(id in geo)) return; const n = Object.assign({}, geo); delete n[id]; geo = n; }

    // ---------------------------------------------------- disposiciones
    function w(t: string, x: real, y: real, an: int, al: int, opts: var): var { return { type: t, x, y, w: an, h: al, text: "", opts: opts ?? {} }; }
    readonly property var disposiciones: [
        { t: "Quásar", i: "flare", l: [w("clock", 0.018, 0.05, 280, 280), w("calendar", 0.018, 0.93, 280, 250), w("weather", 0.982, 0.05, 290, 128), w("sysmon", 0.982, 0.36, 290, 140), w("music", 0.982, 0.80, 290, 168), w("cava", 0.5, 0.98, 560, 130, { estilo: "puntos", n: 48 })] },
        { t: "Música", i: "library_music", l: [w("cava", 0.5, 0.36, 330, 330, { estilo: "anillo", n: 64 }), w("music", 0.5, 0.92, 420, 150), w("cava", 0.5, 1, 400, 120, { estilo: "franja", n: 96, opaco: 0.55 }), w("clock", 0.018, 0.04, 240, 110, { estilo: "digital" })] },
        { t: "Mínimo", i: "circle", l: [w("clock", 0.5, 0.12, 420, 150, { estilo: "digital", vidrio: false }), w("cava", 0.5, 0.42, 420, 70, { estilo: "linea", n: 28, grueso: 2, opaco: 0.8 })] },
        { t: "Trabajo", i: "work", l: [w("calendar", 0.982, 0.05, 300, 270), w("notes", 0.982, 0.93, 300, 300), w("sysmon", 0.018, 0.05, 260, 110), w("clock", 0.018, 0.30, 260, 110, { estilo: "digital" })] }]
    function usa(l: var): void { sel = ""; pon(l.map((o, i) => Object.assign({}, o, { id: nuevoId(o.type), z: i + 1 })), false); }
    readonly property var mias: caja.mias ?? []
    function guardaMia(): void { caja.mias = (caja.mias ?? []).concat([{ t: I18n.t("Mía ") + ((caja.mias ?? []).length + 1), l: lista.map(o => { const c = Object.assign({}, o); delete c.id; delete c.text; return c; }) }]).slice(-6); archivo.writeAdapter(); }
    function borraMia(i: int): void { caja.mias = caja.mias.filter((o, k) => k !== i); archivo.writeAdapter(); }
    FileView {
        id: archivo
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/quantum/orbita.json"
        printErrors: false
        JsonAdapter { id: caja; property var mias: []; property var vivo: ({}) }
    }

    // ---------------------------------------------------- lo que hace el escritorio solo
    // borroso: el fondo se desenfoca con ventanas abiertas. hora: cambia en cada franja del día. letra: se permite buscarla.
    // rinde: patata | equilibrado | completo
    readonly property var vivo: {
        const v = caja.vivo ?? {}, s = x => typeof x === "string" ? x : "";
        return { borroso: v.borroso === true, velo: typeof v.velo === "number" ? Math.max(0, Math.min(0.7, v.velo)) : 0.25, hora: v.hora === true,
                 franjas: [0, 1, 2, 3].map(i => s((v.franjas ?? [])[i])), puesta: s(v.puesta), letra: v.letra === true, nieve: ["season", "always"].includes(v.nieve) ? v.nieve : "",
                 rinde: ["patata", "equilibrado", "completo"].includes(v.rinde) ? v.rinde : "equilibrado" };
    }
    function pon_(c: var): void { caja.vivo = Object.assign({}, vivo, c); archivo.writeAdapter(); }

    // ---- fondo según la hora: 0 madrugada (0 a 6), 1 mañana (6 a 12), 2 tarde (12 a 19), 3 noche (19 a 24)
    SystemClock { id: reloj; precision: SystemClock.Hours; enabled: root.vivo.hora }
    function franjaDe(h: int): int { return h < 6 ? 0 : h < 12 ? 1 : h < 19 ? 2 : 3; }
    readonly property int franja: franjaDe(vivo.hora ? reloj.hours : new Date().getHours())
    function ponFranja(i: int, p: string): void { if (i < 0 || i > 3) return; const f = vivo.franjas.slice(); f[i] = f[i] === p ? "" : p; pon_({ franjas: f, puesta: i === franja ? marca(i) : vivo.puesta }); }
    function marca(i: int): string { const d = new Date(); return d.getFullYear() + "-" + (d.getMonth() + 1) + "-" + d.getDate() + "/" + i; }
    // se pone una sola vez al entrar en la franja: si después eliges otro fondo a mano, se respeta hasta la siguiente
    function revisaHora(): void {
        if (!vivo.hora || !Settings.loaded || !archivo.loaded) return;
        const i = franja, p = vivo.franjas[i], m = marca(i);
        if (!p || vivo.puesta === m) return;
        pon_({ puesta: m });
        if (Settings.appearance.wallpaper !== p) existe.mira(p);
    }
    Process { id: existe; property string cual: ""; function mira(p: string): void { cual = p; command = ["test", "-r", p]; running = true; } onExited: c => { if (c === 0) Settings.set("appearance", "wallpaper", cual); } }
    Timer { id: mirar; interval: 1500; onTriggered: root.revisaHora() }
    onFranjaChanged: mirar.restart()
    onVivoChanged: if (vivo.hora) mirar.restart()

    // ---- rendimiento
    readonly property int topeFps: vivo.rinde === "patata" ? 20 : vivo.rinde === "equilibrado" ? 30 : 60
    readonly property int topeBarras: vivo.rinde === "patata" ? 32 : 96
    readonly property bool quietas: vivo.rinde === "patata"      // los relojes avanzan por minuto, sin segundos
    readonly property var rindes: [
        { v: "patata", t: I18n.t("Patata"), i: "eco", s: I18n.t("Lo mínimo: sin nieve, menús a 30 cuadros y visualizador ligero.") },
        { v: "equilibrado", t: I18n.t("Equilibrado"), i: "balance", s: I18n.t("Todo el diseño, con el visualizador a 30 cuadros.") },
        { v: "completo", t: I18n.t("Completo"), i: "bolt", s: I18n.t("Todo a 60 cuadros, también el visualizador.") }]
    function usaRinde(v: string): void {
        if (!rindes.some(o => o.v === v)) return;
        // la nieve y los cuadros de antes se guardan al entrar en Patata y vuelven al salir
        const era = vivo.rinde === "patata", va = v === "patata", nieve = Settings.appearance.snow ?? "off";
        pon_({ rinde: v, nieve: va && !era ? nieve : vivo.nieve });
        if (typeof Cristal !== "undefined") Cristal.general("fps", va ? 30 : 60);
        if (va) { if (nieve !== "off") Settings.set("appearance", "snow", "off"); }
        else if (era && vivo.nieve && vivo.nieve !== nieve) Settings.set("appearance", "snow", vivo.nieve);
    }

    // ---------------------------------------------------- compartir disposiciones
    // Lo que entra de un archivo se revisa pieza por pieza: solo pasan tipos, números y opciones conocidas.
    function num(v: var, a: real, b: real, de: real): real { return typeof v === "number" && isFinite(v) ? Math.max(a, Math.min(b, v)) : de; }
    readonly property var opciones: ({ estilo: 16, vidrio: 0, tono: 12, oscuro: [0, 1], radio: [0, 200], opaco: [0.05, 1], n: [6, 96], hueco: [0, 0.9], redondo: [0, 1], piso: [0, 40], origen: 12, gana: [0.1, 4], realce: 12, calma: [0, 99], grueso: [1, 20], fps: [10, 60], color: 12, color2: 12 })
    function limpia(l: var): var {
        if (!Array.isArray(l)) return [];
        let ondas = 0;       // cada visualizador es una ventana: con cuatro sobra
        return l.slice(0, 24).filter(o => o && typeof o === "object" && tipos.some(t => t.type === o.type) && (o.type !== "cava" || ++ondas <= 4)).map((o, i) => {
            const t = tipo(o.type), q = {}, e = o.opts && typeof o.opts === "object" ? o.opts : {};
            for (const k in opciones) {
                const r = opciones[k], v = e[k];
                if (v === undefined) continue;
                if (Array.isArray(r)) { if (typeof v === "number" && isFinite(v)) q[k] = Math.max(r[0], Math.min(r[1], v)); }
                else if (r === 0) { if (typeof v === "boolean") q[k] = v; }
                else if (typeof v === "string" && /^#?[A-Za-z0-9]+$/.test(v)) q[k] = v.slice(0, r);
            }
            return { type: o.type, x: num(o.x, 0, 1, t.x), y: num(o.y, 0, 1, t.y), w: Math.round(num(o.w, t.mw, 4000, t.w)), h: Math.round(num(o.h, t.mh, 3000, t.h)), z: i + 1, locked: o.locked === true, text: "", opts: q };
        });
    }
    property string dicho: ""                    // el resultado de exportar o importar, para mostrarlo
    property bool mal: false
    Timer { id: calla; interval: 7000; onTriggered: root.dicho = "" }
    function di(s: string, e: bool): void { dicho = s; mal = e; calla.restart(); }
    // las notas no se exportan: son tuyas
    function exporta(nombre: string, l: var): void {
        const t = JSON.stringify({ quantumGlass: 1, nombre: nombre.slice(0, 40), widgets: limpia(l).map(o => { const c = Object.assign({}, o); delete c.text; return c; }) }, null, 2) + "\n";
        const a = (nombre.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "disposicion").slice(0, 40);
        saca.command = ["sh", "-c", 'd=$(xdg-user-dir DOWNLOAD 2>/dev/null); [ -d "$d" ] || d=$HOME; f="$d/quantum-glass-$1.json"; n=2; while [ -e "$f" ]; do f="$d/quantum-glass-$1-$n.json"; n=$((n+1)); done; printf %s "$2" > "$f" && printf %s "$f"', "sh", a, t];
        saca.running = true;
    }
    Process { id: saca; stdout: StdioCollector { id: salio } onExited: c => c === 0 && salio.text ? root.di(I18n.t("Guardada en ") + salio.text.replace(Quickshell.env("HOME"), "~"), false) : root.di(I18n.t("No pude guardar el archivo."), true) }
    function importa(ruta: string): void { lee_.command = ["head", "-c", "200000", "--", ruta]; lee_.running = true; }
    Process { id: lee_; stdout: StdioCollector { id: entro } onExited: c => c === 0 ? root.recibe(entro.text) : root.di(I18n.t("No pude abrir ese archivo."), true) }
    function recibe(t: string): bool {
        let o = null;
        try { o = JSON.parse(t); } catch (e) {}
        const l = o && typeof o === "object" && (o.quantumGlass === 1 || o.orbita === 1) ? limpia(o.widgets) : [];
        if (!l.length) { di(I18n.t("Ese archivo no es una disposición."), true); return false; }
        const n = typeof o.nombre === "string" && o.nombre.trim() ? o.nombre.replace(/[<>\n]/g, " ").trim().slice(0, 24) : I18n.t("Importada");
        caja.mias = (caja.mias ?? []).concat([{ t: n, l: l }]).slice(-6); archivo.writeAdapter();
        usa(l);
        di(I18n.t("Puesta y guardada como «") + n + "».", false);
        return true;
    }

    IpcHandler {
        target: "orbita"
        function editar(): void { root.edita = !root.edita; }
        function disposicion(n: int): void { const d = root.disposiciones[n]; if (d) root.usa(d.l); }
        function estado(): string { return JSON.stringify({ widgets: root.lista.length, quieto: root.quieto, cava: Cava.quiero, suena: Cava.suena, barras: Cava.barras, fps: Cava.fps, falta: Cava.falta }); }
        function importar(ruta: string): void { root.importa(ruta); }
        function exportar(nombre: string): void { root.exporta(nombre, root.lista); }
        function agrega(t: string): void { if (root.tipos.some(o => o.type === t)) root.agrega(t, -1, -1); }
        function rendimiento(v: string): void { root.usaRinde(v); }
        function vivo(k: string, v: string): string { if (k === "borroso" || k === "hora" || k === "letra") root.pon_({ [k]: v === "si" }); return JSON.stringify(root.vivo); }
        function franja(n: int, p: string): void { root.ponFranja(n, p); }
        function elige(n: int): void { root.sel = root.lista[n]?.id ?? ""; }
    }
}
