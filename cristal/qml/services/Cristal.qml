pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.UPower
import Quickshell.Wayland
import qs.services

// Cristal: la barra, la isla, el dock y los paneles (menú, tablero, centro de control, energía y fondos)
// los dibuja un programa en Rust (quantum-cristal).
// Este archivo le cuenta por una tubería lo que pasa (ventanas, música, avisos…) y hace lo que se toca.
// Si ese programa falta o falla, vuelven solos la barra, la isla y el dock de Quantum.
Singleton {
    id: root

    readonly property string bin: Quickshell.env("HOME") + "/.local/bin/quantum-cristal"
    // Solo con la forma que Cristal sabe dibujar; con otra, los de Quantum
    readonly property bool fits: Parts.top === "caelestial" && Parts.dock === "quantum" && !Serp.on && !Nimbus.on
        && Settings.layout.style !== "single" && Settings.dock.position !== "top"
        && !(Settings.dock.showWeather ?? false) && !(Settings.dock.showSysmon ?? false) && !(Settings.dock.showPerf ?? false)
    // Centro Quantum con el mismo vidrio; si Cristal no está encendido, el de siempre
    readonly property var centro: on ? [bin, "centro"] : ["quantum-center"]
    property bool failed: false
    property int falls: 0
    readonly property bool on: Settings.loaded && fits && !failed
    property bool ready: false          // ya dibujó la primera vez
    property bool hovered: false        // el mouse está sobre la isla
    property bool trayOpen: false
    property var trayVe: null           // la imagen de lo que hay detrás de la bandeja, y dónde está
    onTrayOpenChanged: if (!trayOpen) trayVe = null

    // ------------------------------------------------------------ Personalizar › Cristal
    // Lo elegido vive en ~/.config/quantum/cristal.json. «por» guarda solo lo que un menú tiene distinto.
    readonly property var base: ({ px: 18, tinte: -1, borde: 0.85, lente: 1, soluz: false, estilo: "rebote", vel: 1 })
    readonly property var zonas: [
        { v: "todo", t: I18n.t("Todo") }, { v: "menu", t: I18n.t("Menú Inicio") }, { v: "centro", t: I18n.t("Centro de control") }, { v: "tablero", t: I18n.t("Tablero") },
        { v: "fondos", t: I18n.t("Fondos") }, { v: "copias", t: I18n.t("Portapapeles") }, { v: "cambia", t: I18n.t("Alt + Tab") }, { v: "energia", t: I18n.t("Energía") },
        { v: "barra", t: I18n.t("Barra") }, { v: "dock", t: I18n.t("Dock") }, { v: "isla", t: I18n.t("Isla") }]
    readonly property var estilos: [{ v: "rebote", t: I18n.t("Rebote") }, { v: "suave", t: I18n.t("Suave") }, { v: "deslizar", t: I18n.t("Deslizar") }, { v: "fundido", t: I18n.t("Fundido") }, { v: "nada", t: I18n.t("Sin animación") }]
    readonly property var recetas: [
        { v: "original", t: I18n.t("Original"), s: I18n.t("Como el diseño"), todo: base, fps: 60 },
        { v: "rapido", t: I18n.t("Rápido"), s: I18n.t("Todo al instante"), todo: Object.assign({}, base, { estilo: "suave", vel: 1.7 }), fps: 60 },
        { v: "liquido", t: I18n.t("Muy líquido"), s: I18n.t("Más claro, más filo"), todo: Object.assign({}, base, { px: 8, borde: 1, lente: 1.8 }), fps: 60 },
        { v: "soluz", t: I18n.t("Líquido Soluz"), s: I18n.t("Lente ancha y botones de agua"), todo: Object.assign({}, base, { px: 8, borde: 0.8, lente: 1, soluz: true }), fps: 60 },
        { v: "ahorro", t: I18n.t("Ahorro"), s: I18n.t("Lo mínimo de CPU"), todo: Object.assign({}, base, { estilo: "fundido", vel: 1.5, lente: 0.6 }), fps: 30 }]
    property string zona: "todo"       // la que se está ajustando
    property var aj: lee(guardado.text())
    function lee(s: string): var {
        let o = {};
        try { o = JSON.parse(s) ?? {}; } catch (e) {}
        return { todo: Object.assign({}, base, o.todo ?? {}), por: o.por ?? {}, fps: o.fps ?? 60, fichas: o.fichas ?? true, cancion: o.cancion ?? false, detras: o.detras ?? true };
    }
    FileView { id: guardado; path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/quantum/cristal.json"; blockLoading: true; printErrors: false }
    // se guarda al dejar de mover, no en cada paso del control
    Timer { id: guarda; interval: 500; onTriggered: { guardado.setText(JSON.stringify(root.aj, null, 1) + "\n"); root.empareja(); } }
    function cambia(o: var): void { aj = Object.assign({}, aj, o); guarda.restart(); }
    function val(z: string, k: string): var { return aj.por[z]?.[k] ?? aj.todo[k] ?? base[k]; }
    function pon(z: string, k: string, v: var): void {
        const n = {}; n[k] = v;
        if (z === "todo") { cambia({ todo: Object.assign({}, aj.todo, n) }); return; }
        const p = Object.assign({}, aj.por); p[z] = Object.assign({}, p[z] ?? {}, n);
        cambia({ por: p });
    }
    function suelta(z: string): void { const p = Object.assign({}, aj.por); delete p[z]; cambia({ por: p }); }
    function iguala(): void { cambia({ por: {} }); }
    function general(k: string, v: var): void { const n = {}; n[k] = v; cambia(n); }
    function usa(r: string): void { const x = recetas.find(x => x.v === r); if (x) cambia({ todo: Object.assign({}, x.todo), por: {}, fps: x.fps }); }
    readonly property string receta: Object.keys(aj.por).length ? "" : recetas.find(r => r.fps === aj.fps && Object.keys(base).every(k => r.todo[k] === aj.todo[k]))?.v ?? ""
    readonly property real vel: aj.todo.estilo === "nada" ? 0 : aj.todo.vel
    readonly property string ajuste: { const z = {}; for (const x of zonas) z[x.v] = Object.assign({}, aj.todo, aj.por[x.v] ?? {}); return JSON.stringify({ t: "ajuste", z: z, fps: aj.fps, cancion: aj.cancion, fichas: aj.fichas, detras: aj.detras }); }
    // abre el menú de verdad un momento, para verlo
    function prueba(z: string): void {
        Shell.closeAll();
        const f = { menu: () => Shell.toggleLauncher(false), copias: () => Shell.toggleLauncher(true), centro: () => Shell.toggleControlCenter(), tablero: () => Shell.toggleDashboard(), fondos: () => Shell.toggleWallpapers(), energia: () => Shell.toggleSession() }[z];
        if (f) { f(); fin.restart(); }
    }
    Timer { id: fin; interval: 1300; onTriggered: Shell.closeAll() }
    // el desenfoque y la velocidad de siempre (Fondo y colores, Ventanas) siguen a estos, y al revés
    function empareja(): void { if (!on) return; const n = aj.todo.px < 12 ? 0 : aj.todo.px < 25 ? 1 : 2; if (Glass.blur !== n) Glass.blur = n; }
    readonly property string compas: Settings.windows.animations
    onCompasChanged: if (ready) mira()
    property string ritmo: ""
    function mira(): void {
        const a = Settings.windows.animations;
        if (ritmo && a !== ritmo && a !== "none") pon("todo", "vel", { fast: 1.5, normal: 1, smooth: 0.75 }[a] ?? 1);
        ritmo = a;
    }
    // el aspecto que Rust deja calculado: lo usan las ventanas de Quantum para llevar el mismo vidrio
    property var asp: ({})
    property int aspRev: 0
    readonly property real tinteAuto: asp.panel ? Qt.color(asp.panel).a : 0.5
    FileView {
        id: aspecto
        path: (Quickshell.env("XDG_CACHE_HOME") || Quickshell.env("HOME") + "/.cache") + "/quantum/cristal-look.json"
        watchChanges: true
        printErrors: false
        onFileChanged: reload()
        onLoaded: { try { const o = JSON.parse(text()); root.asp = o; root.aspRev++; } catch (e) {} }
    }

    // las piezas de Personalizar: del mismo vidrio y con el mismo acento que los paneles. Sin Cristal, los de siempre
    readonly property color medio: on ? Theme.alpha(Theme.fg, 0.09) : Theme.surfaceHigh
    readonly property color alto: on ? Theme.alpha(Theme.fg, 0.17) : Theme.surfaceHighest
    readonly property color dibujo: on ? Theme.fg : Theme.primary
    readonly property color acento: on ? Glass.accent : Theme.primary
    readonly property color acentoTinta: on ? Glass.accentInk : Theme.primaryFg
    readonly property color lleno: on ? Glass.accent : Theme.primaryContainer
    readonly property color llenoTinta: on ? Glass.accentInk : Theme.primaryContainerFg

    function send(o: var): void { if (proc.running) proc.write(JSON.stringify(o) + "\n"); }
    function hex(c: color): string { return String(c); }

    // ------------------------------------------------------------ lo que se le cuenta
    readonly property string look: JSON.stringify({ t: "look", dir: Quickshell.shellDir, wall: Glass.wallSrc, blur: Glass.blur, tint: hex(Glass.tint), panel: hex(Glass.panelTint), ink: hex(Glass.ink),
        accent: hex(Glass.accent), accent_ink: hex(Glass.accentInk), dark: Glass.dark, icons: iconTheme, cursor: String(Settings.mouse.cursorTheme ?? ""), cursor_t: Settings.mouse.cursorSize ?? 24, scale: Theme.dockScale, anim: Theme.animations === "none" ? 0 : 1 })
    readonly property string est: JSON.stringify({ t: "est", net: Net.icon, bt: Bt.enabled, vol: Audio.icon, bat: Battery.present, plugged: Battery.plugged, bat_text: Battery.percentText,
        updates: Settings.dock.showUpdates ? Updates.count : 0, reboot: Updates.rebootNeeded && !Updates.rebootAsk, notifs: Notifs.count, dnd: Settings.notifications.dnd, game: Shell.gameMode,
        cc: Shell.controlCenterOpen, wifi: Shell.wifiPage, clip: Shell.launcherOpen && Shell.clipboardMode, launcher: Shell.launcherOpen && !Shell.clipboardMode, dash: Shell.dashboardOpen, session: Shell.sessionOpen, ai: Shell.aiOpen,
        wall: Shell.wallpapersOpen, dash_hover: Shell.dashboardHover, pant: Wm.screen?.name ?? "", bar_hide: Settings.layout.topBar.autohide ?? false, bar_flat: !Settings.layout.topBar.floating,
        bar_op: (Settings.layout.topBar.opacity ?? -1) >= 0 ? Settings.layout.topBar.opacity : null,
        tray: Settings.dock.showTray, tray_open: trayOpen, island: Settings.layout.topBar.island, hide_max: Settings.layout.topBar.islandHide ?? true, bienvenida: Shell.welcome?.open ?? false, serie: serie })
    // Rust abre y cierra los paneles sin esperar, y avisa cuál quiere con un número. Aquí se deja igual y se contesta ese número:
    // mientras no lo vea, Rust no hace caso de lo que se cuente sobre los paneles (todavía habla del estado anterior)
    property int serie: 0
    function panel(k: string, wifi: bool, id: int): void {
        switch (k) {
        case "menu": if (!Shell.launcherOpen || Shell.clipboardMode) Shell.toggleLauncher(false); break;
        case "copias": if (!Shell.launcherOpen || !Shell.clipboardMode) Shell.toggleLauncher(true); break;
        case "centro": if (wifi) Shell.openWifi(); else if (!Shell.controlCenterOpen) Shell.toggleControlCenter(); else Shell.wifiPage = false; break;
        case "tablero": if (Shell.dashboardOpen && Shell.dashboardHover) Shell.dashboardHover = false; else if (!Shell.dashboardOpen) Shell.toggleDashboard(); break;
        case "fondos": if (!Shell.wallpapersOpen) Shell.toggleWallpapers(); break;
        case "energia": if (!Shell.sessionOpen) Shell.toggleSession(); break;
        default: Shell.closeAll();
        }
        serie = id;     // siempre al final: confirma lo que quedó de verdad
    }
    readonly property string reloj: {
        const l = I18n.qlocale, d = [], m = [], q = s => String(s).replace(".", "");
        for (let i = 0; i < 7; i++) d.push(q(l.dayName(i, Locale.ShortFormat)));
        for (let i = 0; i < 12; i++) m.push(q(l.monthName(i, Locale.ShortFormat)));
        return JSON.stringify({ t: "reloj", h24: Settings.clock.format24h, seg: Settings.clock.showSeconds, dias: d, meses: m });
    }
    readonly property var order: {
        const ids = ["start", "search", "quarki", "apps", "desktop"], o = (Settings.dock.order ?? []).filter(i => ids.includes(i));
        for (const i of ids) if (!o.includes(i)) o.push(i);
        const s = { start: Settings.dock.showStart, search: Settings.dock.showSearch, quarki: Settings.dock.showQuarki, apps: true, desktop: Settings.dock.showDesktop ?? false };
        return o.filter(i => s[i]);
    }
    readonly property string shape: Settings.dock.shape && Settings.dock.shape !== "auto" ? ({ floating: "flotante", attached: "pegada", dock: "dock" })[Settings.dock.shape] ?? "flotante" : Settings.dock.floating ? "dock" : "pegada"
    readonly property string dock: JSON.stringify({ t: "dock", order: order, forma: shape, left: Settings.dock.align === "left", hide: Settings.dock.autohide,
        op: (Settings.dock.opacity ?? -1) >= 0 ? Settings.dock.opacity : null, apps: Wm.groups.map(g => ({ id: String(g.id), name: String(g.name ?? ""), icon: String(g.icon ?? ""), pinned: !!g.pinned, entry: !!g.entry,
        wins: g.wins.filter(w => w).map(w => ({ t: String(w.title ?? ""), a: !!w.activated, m: !!w.minimized })) })) })
    readonly property string mus: JSON.stringify({ t: "mus", has: !!Media.player, playing: Media.playing, lately: Media.lately, title: Media.title, artist: Media.artist, from: Media.from,
        art: Media.artReady ? Media.artFull : "", icon: Media.entry?.icon ?? Media.player?.desktopEntry ?? "", tone_a: hex(vivid(0)), tone_b: hex(vivid(1)), len: Media.length, seek: Media.canSeek,
        vol: Media.volume, muted: Media.muted, vol_ready: Media.volumeReady, prev: Media.player?.canGoPrevious ?? false, next: Media.player?.canGoNext ?? false, ctl: Media.player?.canControl ?? false,
        many: Media.choices.length > 1, changing: Media.changing, browser: Media.browser })
    readonly property string pos: JSON.stringify({ t: "pos", pos: Media.position })
    readonly property var notif: on && !fsAny && !Shell.controlCenterOpen && Settings.layout.topBar.island ? (Notifs.popups[0] ?? null) : null
    readonly property var acts: (notif?.actions ?? []).filter(a => a.identifier !== "default").slice(0, 3)
    readonly property string aviso: JSON.stringify({ t: "aviso", n: !notif ? null : { title: notif.summary, body: String(notif.body).replace(/<[^>]+>/g, "").replace(/\s+/g, " "), app: notif.appName,
        icon: [notif.appIcon, notif.image, notif.desktopEntry].map(plainIcon).find(x => x) ?? "", acts: acts.map(a => a.text) } })
    readonly property string job: JSON.stringify({ t: "job", txt: "" })
    readonly property string nivel: JSON.stringify({ t: "nivel", vol: Audio.muted ? 0 : Audio.volume, bri: Brightness.value })
    readonly property var full: Wm.screens.filter(s => Wm.fsReal(s)).map(s => s.name)
    readonly property bool fsAny: Wm.screen ? full.includes(Wm.screen.name) : false
    readonly property string fs: JSON.stringify({ t: "fs", full: full, quiet: Wm.screens.filter(s => Wm.fsQuiet(s)).map(s => s.name),
        max: Wm.screens.filter(s => Wm.active && !Wm.active.minimized && Wm.active.screens.includes(s) && (Wm.active.maximized ?? false)).map(s => s.name) })

    // ------------------------------------------------------------ los paneles
    readonly property string startStyle: Settings.layout.launcher || "quantum"
    readonly property string menu: JSON.stringify({ t: "menu", estilo: startStyle, on: !Serp.on && (startStyle === "pulsar" || Parts.launcher !== "aurora"), apps: Apps.all.map(a => {
        const c = Secciones.categoryOf(a);
        return { id: String(a.id), name: String(a.name), icon: String(a.icon ?? ""), cat: c, sub: String(a.genericName || (c === "Otros" ? "" : c)), key: [a.genericName, a.keywords, a.comment, a.categories].map(x => String(x ?? "")).join(" ") };
    }) })
    readonly property string rec: JSON.stringify({ t: "rec", ids: Secciones.recents(Apps.all, 18).map(a => String(a.id)) })
    readonly property string cfg: JSON.stringify({ t: "cfg", saved: Glass.saved, fuerza: Glass.strength, blur: Glass.blur, wall: Glass.wallSrc,
        presets: Glass.presets.map(p => ({ v: p.v, n: p.t, tint: hex(Glass.tintOf(p, 0)), ink: hex(Glass.inkOf(p)) })) })
    readonly property var powers: [PowerProfile.PowerSaver, PowerProfile.Balanced, PowerProfile.Performance]
    readonly property int power: powers.indexOf(PowerProfiles.profile)
    function yes(b: bool): string { return b ? I18n.t("Activado") : I18n.t("Desactivado"); }
    readonly property string cc: JSON.stringify({ t: "cc", user: Quickshell.env("USER") ?? "", fotos: Avatar.sources.map(u => decodeURIComponent(String(u).replace("file://", "").split("?")[0])),
        bat: Battery.present ? String(Battery.label).replace(/^\s*[—–-]\s*·\s*/, "") : I18n.t("Quantum Linux"), bri: Brightness.available, pow: power, powm: PowerProfiles.hasPerformanceProfile,
        tiles: [
            { k: "wifi", ic: Net.icon, n: Net.wired ? I18n.t("Red") : I18n.t("Wi-Fi"), s: Net.wired ? I18n.t("Por cable") : Net.label, on: Net.wifiEnabled || Net.wired, mas: true },
            { k: "bt", ic: Bt.icon, n: I18n.t("Bluetooth"), s: Bt.label, on: Bt.enabled },
            { k: "dnd", ic: "do_not_disturb_on", n: I18n.t("No molestar"), s: yes(Settings.notifications.dnd), on: Settings.notifications.dnd },
            { k: "dark", ic: "dark_mode", n: I18n.t("Modo oscuro"), s: yes(Theme.dark), on: Settings.appearance.mode === "dark" },
            { k: "night", ic: "nightlight", n: I18n.t("Luz nocturna"), s: !Settings.display.nightLight ? I18n.t("Desactivada") : Settings.display.nightMode === "sunset" ? I18n.t("Al atardecer")
                : Settings.display.nightMode === "schedule" ? Settings.display.nightFrom + " a " + Settings.display.nightTo : I18n.t("Activada"), on: Settings.display.nightLight, mas: true },
            { k: "game", ic: "sports_esports", n: I18n.t("Modo juego"), s: Shell.gameMode ? I18n.t("Al máximo") : I18n.t("Desactivado"), on: Shell.gameMode },
            { k: "tiling", ic: "grid_view", n: I18n.t("Mosaico"), s: Settings.windows.tiling ? I18n.t("Ordenadas") : I18n.t("Ventanas libres"), on: Settings.windows.tiling },
            { k: "colors", ic: "palette", n: I18n.t("Color del fondo"), s: Settings.appearance.dynamicColors ? I18n.t("Activado") : I18n.t("Colores Quantum"), on: Settings.appearance.dynamicColors },
            { k: "modes", ic: Modes.active ? Modes.active.icon : "self_improvement", n: I18n.t("Modos"), s: Modes.active ? Modes.active.name : I18n.t("Ninguno"), on: !!Modes.active, mas: true },
            { k: "power", ic: power < 0 ? "battery_unknown" : ["eco", "balance", "bolt"][power], n: I18n.t("Energía"), s: power < 0 ? I18n.t("No disponible") : [I18n.t("Ahorro"), I18n.t("Equilibrado"), I18n.t("Rendimiento")][power], on: power === 2 }
        ].concat(KbdLight.available ? [{ k: "kbd", ic: "keyboard", n: I18n.t("Luz del teclado"), s: KbdLight.level <= 0 ? I18n.t("Apagada") : I18n.t("Nivel ") + KbdLight.level, on: KbdLight.level > 0 }] : []),
        avisos: Notifs.list.map(n => ({ title: String(n.summary), body: String(n.body).replace(/<[^>]+>/g, "").replace(/\s+/g, " "), app: String(n.appName),
            icon: [n.appIcon, n.image, n.desktopEntry].map(plainIcon).find(x => x) ?? "", acts: n.actions.filter(a => a.identifier !== "default").slice(0, 3).map(a => String(a.text)) })) })
    function tile(k: string): void {
        const v = { wifi: Net.wifiEnabled, bt: Bt.enabled, dnd: Settings.notifications.dnd, dark: Settings.appearance.mode === "dark", night: Settings.display.nightLight, game: Shell.gameMode,
                    tiling: Settings.windows.tiling, colors: Settings.appearance.dynamicColors, modes: !!Modes.active, power: power === 2, kbd: KbdLight.level > 0 }[k];
        Sounds.play(v ? "toggle-off" : "toggle-on");
        switch (k) {
        case "wifi": Net.toggleWifi(); break;
        case "bt": Bt.toggle(); break;
        case "dnd": Settings.set("notifications", "dnd", !v); break;
        case "dark": Settings.set("appearance", "mode", v ? "light" : "dark"); break;
        case "night": Shell.toggleNightLight(); break;
        case "game": Shell.setGameMode(!v); break;
        case "tiling": Settings.set("windows", "tiling", !v); break;
        case "colors": Settings.set("appearance", "dynamicColors", !v); break;
        case "modes": Modes.quickToggle(); break;
        case "kbd": KbdLight.cycle(); break;
        case "power": { let n = (power + 1) % 3; if (n === 2 && !PowerProfiles.hasPerformanceProfile) n = 0; PowerProfiles.profile = powers[n]; break; }
        }
    }
    function more(k: string): void {
        switch (k) {
        case "wifi": Shell.openWifi(); break;
        case "bt": Shell.closeAll(); Quickshell.execDetached(["blueman-manager"]); break;
        case "night": Shell.personalizePage("display"); break;
        case "modes": Shell.personalizePage("modes"); break;
        }
    }
    // ---- Alt+Tab: la última ventana usada primero
    property var mru: []
    function touch(w: var): void { if (w) mru = [w].concat(mru.filter(x => x !== w && x)).slice(0, 40); }
    Connections { target: ToplevelManager; function onActiveToplevelChanged() { root.touch(ToplevelManager.activeToplevel); } }
    readonly property var wins: {
        const all = Wm.windows.filter(w => w && ((w.title ?? "") !== "" || (w.appId ?? "") !== ""));
        return mru.filter(w => all.includes(w)).concat(all.filter(w => !mru.includes(w)));
    }
    readonly property string vent: JSON.stringify({ t: "vent", l: wins.map(w => {
        const g = Wm.groups.find(g => g.wins.includes(w));
        return { t: String(w.title ?? ""), n: String(g?.name ?? w.appId ?? ""), icon: String(g?.icon ?? w.appId ?? ""), a: !!w.activated, m: !!w.minimized };
    }) })
    function focusWin(i: int, title: string): void {
        const w = String(wins[i]?.title ?? "") === title ? wins[i] : wins.find(w => String(w.title ?? "") === title) ?? wins[i];
        if (!w) return;
        if (w.minimized) w.minimized = false;
        w.activate();
    }
    // ---- redes Wi-Fi (la lista solo se arma con la página abierta)
    function netHint(n: var): string {
        if (n.connected === true) return I18n.t("Conectada");
        if (Net.tracked === n && Net.connecting) return I18n.t("Conectando...");
        const k = Net.securityKind(n);
        return k === "open" ? I18n.t("Abierta") : k === "enterprise" ? I18n.t("Red empresarial") : k === "wep" ? I18n.t("WEP (no compatible)")
            : k === "unknown" ? I18n.t("No se puede conectar desde aquí") : n.known === true ? I18n.t("Guardada") : I18n.t("Protegida");
    }
    readonly property string red: !Shell.wifiPage ? '{"t":"red"}' : JSON.stringify({ t: "red", hay: Net.hasDevice || Net.demo, on: Net.wifiEnabled || Net.demo, pide: Net.pendingSsid, msj: Net.status, mal: Net.statusError,
        sub: !Net.hasDevice && !Net.demo ? I18n.t("Sin adaptador Wi-Fi") : !Net.wifiEnabled && !Net.demo ? I18n.t("Apagado") : Net.connectedName ? I18n.t("Conectado a ") + Net.connectedName : Net.networks.length ? Net.networks.length + I18n.t(" redes cerca") : I18n.t("Buscando redes..."),
        // por escalones de señal: que no salten de lugar a cada rato bajo el mouse
        lista: Net.networks.filter(n => n && n.name).map(n => ({ n: String(n.name), s: Net.signalOf(n), h: netHint(n), c: n.connected === true, llave: Net.securityKind(n) !== "open", k: n.known === true }))
            .sort((a, b) => (b.c - a.c) || (b.k - a.k) || (Math.round(b.s / 34) - Math.round(a.s / 34)) || a.n.localeCompare(b.n)).slice(0, 40) })
    // ---- portapapeles
    readonly property string clip: JSON.stringify({ t: "clip", l: Clipboard.entries.map(e => ({ id: String(e.id), t: String(e.text).slice(0, 300), img: !!e.isImage })) })
    // ---- las miniaturas de Cristal, también para Personalizar (así no quedan cuadros grises)
    readonly property string minis: (Quickshell.env("XDG_CACHE_HOME") || Quickshell.env("HOME") + "/.cache") + "/quantum/cristal-minis/"
    function mini(p: string): string { return "file://" + minis + Qt.md5(p) + ".jpg"; }

    // ---- los cursores se leen al abrir Personalizar: la página ya los encuentra
    property var cursores: []
    property string cursoresTxt: ""
    function leeCursores(t: string): void {
        if (t === cursoresTxt) return;
        try { cursores = JSON.parse(t); cursoresTxt = t; } catch (e) { console.warn("cristal: no pude leer la lista de cursores"); }
    }
    Process { id: cursorista; command: [Quickshell.env("QUANTUM_CURSORS") || "quantum-cursors", "list"]; stdout: StdioCollector { onStreamFinished: root.leeCursores(text) } }

    // los fondos: los tuyos primero, después los de Quantum
    property var walls: []
    property int filtro: 0             // 0 todos, 1 los tuyos, 2 los de Quantum
    readonly property string fondos: JSON.stringify({ t: "fondos", cur: Settings.appearance.wallpaper, dark: Settings.appearance.mode === "dark", dinam: Settings.appearance.dynamicColors,
        fil: filtro, vivo: true, borr: Orbita.vivo.borroso, hora: Orbita.vivo.hora, franjas: Orbita.vivo.franjas, ahora: Orbita.franja,
        lista: walls.filter(p => !filtro || p.startsWith(sysWalls) === (filtro === 2)).map(p => ({ p: p, s: Settings.stillFor(p) })) })
    readonly property string sysWalls: Quickshell.env("QUANTUM_WALLPAPERS") || "/usr/share/backgrounds/quantum"
    Process {
        id: lister
        command: ["bash", "-c", Settings.wallListScript, "bash"].concat(Settings.appearance.customWallpapers ?? []).concat([root.sysWalls, root.sysWalls + "/animados", Quickshell.env("HOME") + "/Imágenes/Fondos", Quickshell.env("HOME") + "/Pictures/Wallpapers"])
        stdout: StdioCollector { onStreamFinished: root.walls = text.trim().split("\n").filter((s, i, a) => s.length && a.indexOf(s) === i) }
    }
    Connections {
        target: Shell
        enabled: root.on
        function onPersonalizeOpenChanged() { if (Shell.personalizeOpen) cursorista.running = true; }
        function onWallpapersOpenChanged() { if (Shell.wallpapersOpen) lister.running = true; }
        function onLauncherOpenChanged() { if (Shell.launcherOpen && Shell.clipboardMode) Clipboard.refresh(); }
        function onClipboardModeChanged() { if (Shell.launcherOpen && Shell.clipboardMode) Clipboard.refresh(); }
        // lo que ya viste en el Centro de control no vuelve a saltar en la isla
        function onControlCenterOpenChanged() { if (Shell.controlCenterOpen) Notifs.popups = []; }
        function onSessionOpenChanged() { if (Shell.sessionOpen) Sounds.play("whoosh"); }
    }
    // con el escritorio ya tranquilo se arma la lista de fondos, para dejar listas las miniaturas
    Timer { running: root.ready && !root.walls.length; interval: 9000; onTriggered: lister.running = true }
    // el tablero que se abrió solo con el mouse arriba se va solo al salir
    property bool tabHover: false
    readonly property bool away: on && Shell.dashboardHover && Shell.dashboardOpen && !tabHover && !Shell.dashboardZoneHovered
    Timer { running: root.away; interval: 300; onTriggered: Shell.dashboardOpen = false }
    onFsAnyChanged: if (on && fsAny && Shell.dashboardHover) Shell.dashboardOpen = false

    function raw(s: string): void { if (proc.running) proc.write(s + "\n"); }
    onAjusteChanged: raw(ajuste)
    onLookChanged: raw(look)
    onEstChanged: raw(est)
    onRelojChanged: raw(reloj)
    onDockChanged: raw(dock)
    onMusChanged: raw(mus)
    onPosChanged: if (watching) raw(pos)
    // ---- la letra: solo se busca con la pestaña de música a la vista y si la activaste
    readonly property string letra: JSON.stringify({ t: "letra", est: Letra.estado, i: Letra.linea, l: Letra.lineas.map(x => x.t) })
    onLetraChanged: if (Shell.dashboardOpen) raw(letra)
    Binding { target: Letra; property: "tablero"; value: root.on && Shell.dashboardOpen }
    onAvisoChanged: raw(aviso)
    onJobChanged: raw(job)
    onNivelChanged: raw(nivel)
    onFsChanged: raw(fs)
    onMenuChanged: raw(menu)
    onRecChanged: raw(rec)
    onCfgChanged: raw(cfg)
    onCcChanged: raw(cc)
    onFondosChanged: raw(fondos)
    onVentChanged: raw(vent)
    onRedChanged: raw(red)
    onClipChanged: raw(clip)
    function all(): void { for (const s of [ajuste, look, reloj, dock, fs, nivel, mus, pos, letra, menu, rec, cfg, cc, fondos, vent, red, clip, est, aviso, job]) raw(s); }

    // el paquete de íconos que arrancó con el shell (quantum-shell-start lo elige)
    readonly property string iconTheme: Quickshell.env("QS_ICON_THEME") || conf.name || ""
    FileView {
        id: conf
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/qt6ct/qt6ct.conf"
        printErrors: false
        blockLoading: true
        readonly property string name: (/^icon_theme=(.+)$/m.exec(text() ?? "")?.[1] ?? "").trim()
    }
    // un nombre del tema o un archivo; las imágenes que solo existen dentro de Quickshell no sirven afuera
    function plainIcon(s: var): string {
        const x = String(s ?? "").trim();
        if (x.startsWith("image://icon/")) return x.slice(13).split("?")[0];
        return x.startsWith("image://") || x.startsWith("http") ? "" : x.startsWith("file://") ? decodeURI(x.slice(7)) : x;
    }
    // los tonos de la carátula, legibles sobre el vidrio (y para el resto del escritorio, como hacía la isla)
    function vivid(i: int): color {
        const cs = Media.colors;
        if (!cs.length) return Glass.accent;
        const q = Qt.color(cs[Math.min(i, cs.length - 1)]);
        return Qt.hsla(Math.max(0, q.hslHue), Math.max(0.5, Math.min(0.95, q.hslSaturation)), Glass.dark ? 0.72 : 0.38, 1);
    }
    readonly property var picked: !on || !Media.playing ? [] : Media.colors.map(c => {
        const q = Qt.color(c);
        return Qt.hsva(Math.max(0, q.hsvHue), Math.min(1, Math.max(0.45, q.hsvSaturation * 1.2)), Math.min(1, Math.max(0.75, q.hsvValue * 1.25)), 1);
    })
    onPickedChanged: if (on) Shell.musicColors = picked

    Connections { target: Audio; enabled: root.ready; function onChanged() { root.send({ t: "flash", k: "volume" }); } }
    Connections { target: Brightness; enabled: root.ready; function onChanged() { root.send({ t: "flash", k: "brightness" }); } }
    Connections { target: Shell; enabled: root.ready; function onGameModeChanged() { root.send({ t: "flash", k: "game" }); } }
    // la notificación se va sola a los 5 s, salvo que tengas el mouse encima
    Timer { running: !!root.notif && !root.hovered; interval: 5000; onTriggered: if (root.notif) Notifs.dismissPopup(root.notif) }
    // el tiempo de la canción solo se consulta con la isla abierta
    property bool watching: false
    onHoveredChanged: watch()
    Connections { target: Shell; function onDashboardOpenChanged() { root.watch(); if (Shell.dashboardOpen) { root.raw(root.pos); root.raw(root.letra); } } }
    Connections { target: Letra; function onMiraChanged() { root.watch(); } }
    function watch(): void { const w = on && (hovered || Shell.dashboardOpen || Letra.mira); if (w === watching) return; watching = w; Media.watchers += w ? 1 : -1; }

    // ------------------------------------------------------------ lo que se toca
    function group(id: string): var { return Wm.groups.find(g => String(g.id) === id) ?? null; }
    function heard(line: string): void {
        let m;
        try { m = JSON.parse(line); } catch (e) { return; }
        const g = m.id !== undefined ? group(m.id) : null;
        switch (m.do) {
        case "listo": ready = true; ritmo = Settings.windows.animations; aspecto.reload(); break;
        case "launcher": Shell.toggleLauncher(false); break;
        case "ai": Shell.toggleAi(); break;
        case "desktop": Wm.toggleDesktop(); break;
        case "cc": Shell.toggleControlCenter(); break;
        case "wifi": Shell.openWifi(); break;
        case "dash": Shell.toggleDashboard(); break;
        case "session": Shell.toggleSession(); break;
        case "updates": Updates.update(); break;
        case "reboot": Updates.rebootAsk = true; break;
        case "tray": if (!trayOpen) trayVe = m.f ? { f: "file://" + m.f + "?" + Date.now(), x: m.x, y: m.y, w: m.w, h: m.h, tinte: Qt.rgba(m.tinte[0], m.tinte[1], m.tinte[2], m.tinte[3]) } : null; trayOpen = !trayOpen; break;
        case "vol": Audio.setVolume(Audio.volume + m.d * 0.05); break;
        case "hover": hovered = m.v; break;
        case "launch": if (g?.entry) { Apps.launch(g.entry); Sounds.playAt("click", m.x ?? 0); } break;
        case "app": if (!g || !g.wins.length) break;
            if (g.wins.length === 1) Wm.toggle(g.wins[0]);
            else { const i = g.wins.findIndex(w => w.activated); g.wins[(i + 1) % g.wins.length].activate(); }
            break;
        case "win": g?.wins[m.i]?.activate(); break;
        case "winclose": g?.wins[m.i]?.close(); break;
        case "pin": if (g) Wm.togglePin(g.id); break;
        case "close": if (g) for (const w of g.wins.slice()) w.close(); break;
        case "move": if (g) Wm.moveGroup(g.id, m.to); raw(dock); break;
        case "play": Media.toggle(); break;
        case "prev": Media.skip(-1); break;
        case "next": Media.skip(1); break;
        case "seek": Media.seek(m.v); break;
        case "seekby": Media.seek(Media.position + m.d); break;
        case "desl": if (m.k === "mvol") Media.setVolume(m.v); else if (m.k === "vol") Audio.setVolume(m.v); else if (m.k === "bri") Brightness.set(m.v); break;
        case "atajo": shortcut(m.k); break;
        case "panel": panel(m.k, m.wifi === true, m.id); break;
        case "cierra": Shell.closeAll(); break;
        case "ventana": focusWin(m.i, m.t); break;
        case "wifi_atras": Net.cancelPending(); Shell.wifiPage = false; break;
        case "wifi_busca": Net.startScan(); break;
        case "wifi_avanzado": Shell.closeAll(); Quickshell.execDetached(["nm-connection-editor"]); break;
        case "red": Net.select(m.n); break;
        case "red_no": Net.cancelPending(); break;
        case "red_clave": Net.password = m.v; Net.connectPending(); break;
        case "copia": { const e = Clipboard.entries.find(e => String(e.id) === m.id); if (e) Clipboard.copy(e); Shell.closeAll(); break; }
        case "copias_borra": Clipboard.clear(); break;
        case "tab_hover": tabHover = m.v; break;
        case "abre": {
            const w = Wm.groups.find(g => String(g.id) === m.id)?.wins ?? [];
            const a = DesktopEntries.byId(m.id) ?? g?.entry;
            Shell.launcherOpen = false;
            if (w.length) w[w.length - 1].activate();
            else if (a) { Secciones.bump(a.id || a.name || ""); Apps.launch(a); }
            break;
        }
        case "lado": side(m.id); break;
        case "preset": Glass.pick(m.v); break;
        case "ajuste": pon("todo", m.k, m.v); break;
        case "tile": tile(m.k); break;
        case "mas": more(m.k); break;
        case "limpia": Notifs.clearAll(); break;
        case "mudo": Audio.toggleMute(); break;
        case "fondo_abre": Shell.toggleWallpapers(); break;
        case "candado": Shell.lock(); break;
        case "perfil": if (power >= 0 && m.n < powers.length && (m.n < 2 || PowerProfiles.hasPerformanceProfile)) PowerProfiles.profile = powers[m.n]; break;
        case "letra_si": Orbita.pon_({ letra: true }); break;
        case "ffil": filtro = m.n; break;
        case "fborr": Orbita.pon_({ borroso: !Orbita.vivo.borroso }); break;
        case "fhora": Orbita.pon_({ hora: !Orbita.vivo.hora }); break;
        case "franja": Orbita.ponFranja(m.n, Settings.appearance.wallpaper); break;
        case "dinam": Settings.set("appearance", "dynamicColors", !Settings.appearance.dynamicColors); break;
        case "modo": Settings.set("appearance", "mode", m.k); break;
        case "fondo": Settings.set("appearance", "wallpaper", m.p); break;
        case "aviso": {
            const n = Notifs.list[m.i];
            if (!n) break;
            if (m.j === -1) { n.dismiss(); break; }
            const a = m.j === 99 ? n.actions.find(a => a.identifier === "default") : n.actions.filter(a => a.identifier !== "default")[m.j];
            if (a) { a.invoke(); if (m.j === 99) Shell.closeAll(); }
            break;
        }
        case "energia":
            Shell.sessionOpen = false;
            if (m.k === "candado") Shell.lock();
            else if (m.k === "cierra_sesion") Wm.logout();
            else if (m.k === "suspende") Quickshell.execDetached(["systemctl", "suspend"]);
            else if (m.k === "reinicia") Quickshell.execDetached(["systemctl", "reboot"]);
            else if (m.k === "apaga") Quickshell.execDetached(["systemctl", "poweroff"]);
            break;
        case "mmute": Media.toggleMute(); break;
        case "raise": Media.raise(); break;
        case "cycle": Media.cycle(); break;
        case "notif": {
            const n = notif;
            if (!n) break;
            const a = m.i === 99 ? n.actions.find(a => a.identifier === "default") : acts[m.i];
            if (a) a.invoke();
            Notifs.dismissPopup(n);
            break;
        }
        }
    }

    // las teclas que llegan directo a Cristal (ver «tecla» en quantum-cristal)
    function shortcut(k: string): void {
        switch (k) {
        case "launcher": Shell.toggleLauncher(false); break;
        case "clipboard": Shell.toggleLauncher(true); break;
        case "controlCenter": Shell.toggleControlCenter(); break;
        case "dashboard": Shell.toggleDashboard(); break;
        case "wallpapers": Shell.toggleWallpapers(); break;
        case "session": Shell.toggleSession(); break;
        }
    }
    function side(id: string): void {
        Shell.closeAll();
        const app = (ids, cmd) => { for (const i of ids) { const e = DesktopEntries.byId(i); if (e) { Apps.launch(e); return; } } Quickshell.execDetached(cmd); };
        if (id === "rusty") { const e = DesktopEntries.byId("rustyfiles") ?? DesktopEntries.heuristicLookup("rustyfiles"); if (e) Apps.launch(e); else Quickshell.execDetached([Quickshell.env("HOME") + "/.local/bin/rustyfiles.AppImage"]); }
        else if (id === "files") app(["quantum-files"], ["quantum-files"]);
        else if (id === "center") Quickshell.execDetached(centro);
        else if (id === "personalize") Shell.personalize();
        else if (id === "cristal") Shell.personalizePage("cristal");
        else if (id === "settings") Quickshell.execDetached(centro.concat(["--page", "ajustes"]));
        else if (id === "power") Shell.toggleSession();
    }

    // ------------------------------------------------------------ el programa
    Process {
        id: proc
        command: [root.bin, "barra"]
        running: root.on && !wait.running
        stdinEnabled: true
        stdout: SplitParser { onRead: line => root.heard(line) }
        stderr: SplitParser { onRead: line => console.warn("cristal:", line) }
        onStarted: { root.serie = 0; root.all(); }
        onExited: code => root.gone(code)
    }
    function gone(code: int): void {
        ready = false; hovered = false; tabHover = false; trayOpen = false;
        watch();
        if (!on) return;
        falls++;
        console.warn("cristal: se cerró (" + code + "), caída " + falls);
        calm.restart();
        if (falls >= 3) failed = true;      // no insiste: queda la barra de Quantum
        else wait.restart();
    }
    onOnChanged: if (!on) { ready = false; watch(); }
    Timer { id: wait; interval: 700 }
    Timer { id: calm; interval: 120000; onTriggered: root.falls = 0 }
    // si en 12 segundos no dibujó nada, algo anda mal: vuelve la de Quantum
    Timer { running: root.on && proc.running && !root.ready && Wm.screens.length > 0; interval: 12000; onTriggered: { console.warn("cristal: no llegó a dibujar"); root.failed = true; } }

    IpcHandler {
        target: "cristal"
        function estado(): string { return JSON.stringify({ cristal: "6.0", encendido: root.on, lista: root.ready, encaja: root.fits, fallo: root.failed, caidas: root.falls, iconos: root.iconTheme, apps: Wm.groups.length }); }
        function apagar(): void { root.failed = true; }
        function encender(): void { root.falls = 0; root.failed = false; }
        function bandeja(): void { root.trayOpen = !root.trayOpen; }
        function cursor(id: string): void { Settings.set("mouse", "cursorTheme", id); }
        function eco(linea: string): void { root.heard(linea); }
    }
}
