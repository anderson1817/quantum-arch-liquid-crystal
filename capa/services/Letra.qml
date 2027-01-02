pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import qs.services

// La letra de lo que suena, de lrclib.net. Solo se pide si la activaste y alguien la está mirando
// (el widget o la pestaña de música); cada canción se pide una vez y se recuerda durante la sesión.
Singleton {
    id: root

    readonly property var md: typeof Media !== "undefined" ? Media : null
    property int widgets: 0                      // widgets de letra a la vista
    property bool tablero: false
    readonly property bool mira: Orbita.vivo.letra && (tablero || (widgets > 0 && !Orbita.quieto))
    property string est: "nada"
    readonly property string estado: !Orbita.vivo.letra ? "apagada" : est
    property var lineas: []                      // [{ s: segundos, t: texto }]
    property int linea: -1

    readonly property string titulo: (md?.title ?? "").replace(/[\(\[][^\)\]]*(official|oficial|video|audio|lyric|letra|visuali|remaster|hd|4k|mv)[^\)\]]*[\)\]]/ig, "").replace(/\s+/g, " ").trim()
    readonly property string artista: (md?.artist ?? "").replace(/\s*-\s*Topic$/i, "").trim()
    readonly property string clave: md?.player && titulo ? artista + "\n" + titulo : ""
    property var memoria: ({})
    property string pedida: ""

    onClaveChanged: cambia()
    onMiraChanged: cambia()
    function cambia(): void {
        if (clave !== pedida) { lineas = []; linea = -1; }
        if (!mira || !clave) { espera.stop(); if (!clave) { est = "nada"; pedida = ""; } return; }
        if (clave === pedida && est !== "red") return;
        const m = memoria[clave];
        if (m) { pedida = clave; pone(m); return; }
        est = "busca";
        espera.restart();                        // pasar varias canciones seguidas no pide todas
    }
    Timer { id: espera; interval: 700; onTriggered: root.pide() }

    readonly property string base: Quickshell.env("ORBITA_LETRAS") || "https://lrclib.net/api"
    function pide(): void {
        if (!mira || !clave || proc.running) { if (proc.running) espera.restart(); return; }
        pedida = clave;
        // «Artista - Título» en un video: se separan
        let a = artista, t = titulo;
        const p = t.split(/\s+[-–—]\s+/);
        if (p.length === 2) { a = p[0]; t = p[1]; }
        proc.para = clave;
        proc.command = ["curl", "-sS", "--max-time", "12", "--max-filesize", "2000000", "-A", "QuantumGlass/6.0 (Quantum Linux)", "-G", base + "/search", "--data-urlencode", "track_name=" + t, "--data-urlencode", "artist_name=" + a];
        proc.dura = (md?.length ?? 0);
        proc.running = true;
    }
    Process {
        id: proc
        property string para: ""
        property real dura: 0
        stdout: StdioCollector { id: sale }
        onExited: code => root.llega(proc.para, proc.dura, code, sale.text)
    }
    function llega(para: string, dura: real, code: int, texto: string): void {
        let v = null;
        if (code === 0) try { v = JSON.parse(texto); } catch (e) {}
        let m;
        if (!Array.isArray(v)) m = { est: "red", l: [] };
        else {
            // la que dura lo mismo; primero las que traen tiempos
            const lejos = o => dura > 1 && o.duration > 0 ? Math.abs(o.duration - dura) : 0;
            const c = v.filter(o => o && !o.instrumental && (o.syncedLyrics || o.plainLyrics) && lejos(o) < 12).sort((a, b) => (!!b.syncedLyrics - !!a.syncedLyrics) || lejos(a) - lejos(b))[0];
            const s = c?.syncedLyrics && (dura <= 1 || lejos(c) < 4) ? lee(String(c.syncedLyrics)) : [];
            if (s.length > 1) m = { est: "ok", l: s };
            else if (c) m = { est: "plana", l: String(c.plainLyrics || c.syncedLyrics).replace(/\[[\d:.]+\]/g, "").split("\n").slice(0, 300).map(t => ({ s: 0, t: t.trim().slice(0, 200) })) };
            else m = { est: "nada", l: [] };
            const k = Object.keys(memoria), n = {};
            for (const x of k.slice(-40)) n[x] = memoria[x];
            n[para] = m; memoria = n;
        }
        if (para === clave) pone(m); else cambia();
    }
    // formato LRC: una línea puede traer varios tiempos
    function lee(t: string): var {
        const l = [];
        for (const x of t.split("\n").slice(0, 600)) {
            const txt = x.replace(/\[[^\]]*\]/g, "").trim().slice(0, 200), re = /\[(\d{1,3}):(\d{1,2}(?:\.\d{1,3})?)\]/g;
            let m;
            while ((m = re.exec(x))) l.push({ s: (+m[1]) * 60 + (+m[2]), t: txt });
        }
        return l.sort((a, b) => a.s - b.s);
    }
    function pone(m: var): void { lineas = m.l; est = m.est; linea = -1; sigue(); }

    // ---- la línea que suena: un solo temporizador, justo hasta la próxima
    property real pos0: 0
    property real cuando: 0
    readonly property bool corre: mira && est === "ok" && (md?.playing ?? false)
    readonly property real posicion: md?.position ?? 0
    onPosicionChanged: { pos0 = posicion; cuando = Date.now(); sigue(); }
    onCorreChanged: { pos0 = posicion; cuando = Date.now(); sigue(); }
    function sigue(): void {
        salto.stop();
        if (est !== "ok" || !lineas.length) { linea = -1; return; }
        const p = pos0 + (corre && cuando ? (Date.now() - cuando) / 1000 : 0) + 0.15;
        let i = -1;
        while (i + 1 < lineas.length && lineas[i + 1].s <= p) i++;
        if (i !== linea) linea = i;
        if (corre && i + 1 < lineas.length) { salto.interval = Math.max(60, Math.min(1500, (lineas[i + 1].s - p) * 1000 + 20)); salto.start(); }
    }
    Timer { id: salto; onTriggered: root.sigue() }
}
