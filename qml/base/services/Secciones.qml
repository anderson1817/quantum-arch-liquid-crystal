pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

// secciones-parche: pestañas por categoría y apps recientes del menú de inicio
Singleton {
    id: root
    property string sel: "Todas"
    readonly property var names: ["Recientes", "Juegos", "Internet", "Multimedia", "Herramientas", "Sistema", "Otros"]
    readonly property bool chipsOn: cfg.chipsOn
    readonly property bool recentFirst: cfg.recentFirst
    readonly property int recentCount: cfg.recentCount

    function setChips(v: bool): void { cfg.chipsOn = v; if (!v) sel = "Todas"; }
    function setRecentFirst(v: bool): void { cfg.recentFirst = v; }
    function clearRecents(): void { cfg.counts = ({}); cfg.last = ({}); }

    function bump(key: string): void {
        if (!key) return;
        const c = {}, l = {};
        for (const k in cfg.counts) c[k] = cfg.counts[k];
        for (const k in cfg.last) l[k] = cfg.last[k];
        c[key] = (c[key] ?? 0) + 1;
        l[key] = Date.now();
        cfg.counts = c; cfg.last = l;
    }

    function categoryOf(app: var): string {
        const c = Array.from(app.categories ?? []);
        const has = arr => arr.some(x => c.indexOf(x) >= 0);
        if (has(["Game"])) return "Juegos";
        if (has(["Network", "WebBrowser", "Email", "Chat", "InstantMessaging", "FileTransfer"])) return "Internet";
        if (has(["AudioVideo", "Audio", "Video", "Music", "Player", "Graphics", "Photography", "Recorder"])) return "Multimedia";
        if (has(["System", "Settings", "PackageManager", "Monitor", "TerminalEmulator", "HardwareSettings"])) return "Sistema";
        if (has(["Utility", "Development", "Office", "TextEditor", "Science", "Education", "Calculator"])) return "Herramientas";
        return "Otros";
    }

    // pulsar-inicio
    function recents(list, n) {
        const counts = cfg.counts ?? {}, last = cfg.last ?? {};
        const key = a => a.id || a.name || "";
        return Array.from(list).filter(a => (counts[key(a)] ?? 0) > 0)
            .sort((a, b) => (last[key(b)] ?? 0) - (last[key(a)] ?? 0)).slice(0, n);
    }
    // pulsar-fin

    function arrange(list: var, searching: bool): var {
        const apps = Array.from(list);
        if (searching) return apps;
        const counts = cfg.counts ?? {}, last = cfg.last ?? {};
        const key = a => a.id || a.name || "";
        const rec = apps.filter(a => (counts[key(a)] ?? 0) > 0)
                        .sort((a, b) => (last[key(b)] ?? 0) - (last[key(a)] ?? 0));
        if (sel === "Recientes") return rec.slice(0, 12);
        if (sel !== "Todas") return apps.filter(a => categoryOf(a) === sel);
        if (!cfg.recentFirst) return apps;
        const top = rec.slice(0, cfg.recentCount);
        return top.concat(apps.filter(a => top.indexOf(a) < 0));
    }

    FileView {
        path: (Quickshell.env("XDG_CONFIG_HOME") || Quickshell.env("HOME") + "/.config") + "/quantum/launcher-secciones.json"
        printErrors: false
        onAdapterUpdated: writeAdapter()
        JsonAdapter {
            id: cfg
            property bool chipsOn: true
            property bool recentFirst: true
            property int recentCount: 8
            property var counts: ({})
            property var last: ({})
        }
    }
}
