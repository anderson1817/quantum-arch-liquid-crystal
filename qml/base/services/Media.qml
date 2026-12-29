pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import qs.services

// Lo que suena: qué reproductor manda, su carátula (lista en caché), de qué app o página viene,
// por dónde va y el volumen de ESA app. Lo usan la isla, el Centro de control y el Dashboard.
Singleton {
    id: root

    // ------------------------------------------------------------ reproductor
    // playerctld repite al reproductor activo: con él todo saldría dos veces
    readonly property var players: Mpris.players.values.filter(p => p && !/\.playerctld$/.test(p.dbusName ?? ""))
    readonly property var sounding: players.filter(p => p.isPlaying)
    property var before: []
    property var last: null
    onSoundingChanged: {
        // manda el último que empezó a sonar; si ese se detiene y otro sigue, pasa al otro
        const nuevo = sounding.find(p => !before.includes(p));
        if (nuevo) last = nuevo;
        else if (sounding.length && !sounding.includes(last)) last = sounding[0];
        before = sounding.slice();
    }
    readonly property var player: players.includes(last) ? last : (players.find(p => p.trackTitle) ?? null)
    readonly property bool said: player?.isPlaying ?? false      // lo que la app avisó
    // Hay apps que pausan sin avisarlo: la isla creía que seguía sonando y volvía a pedir pausa en vez de seguir.
    // El botón cambia al instante, se comprueba con la app y, si se contradicen, vale lo que la app conteste.
    property int forced: -1             // -1 = lo que avisó · 0 pausa · 1 suena
    readonly property bool playing: !!player && (forced < 0 ? said : forced === 1)
    property bool deaf: false           // esta app no avisa: se le pregunta también con la isla cerrada
    onSaidChanged: if (!order.running) forced = -1
    onPlayerChanged: { sane = false; forget(); lately = false; fresh = null; changing = false; forced = -1; deaf = false; }
    function toggle(): void {
        if (!player) return;
        const go = !playing;
        base = position; stamp = now = Date.now();
        forced = go ? 1 : 0;
        if (!order.running) send();         // si ya hay una orden en camino, al terminar se manda la última
    }
    function send(): void {
        order.who = player.dbusName;
        order.want = forced === 1;
        // si la app dijo la verdad, la orden sale directo desde aquí (sin abrir otro programa) y luego se comprueba
        const direct = said !== order.want && (order.want ? player.canPlay : player.canPause);
        if (direct) { if (order.want) player.play(); else player.pause(); }
        order.command = ["bash", "-c", 'p=(org.mpris.MediaPlayer2.Player); o=(/org/mpris/MediaPlayer2); '
            + 'c(){ busctl --user --timeout=2 call "$n" $o $p "$1" >/dev/null 2>&1; }; e(){ busctl --user --timeout=2 get-property "$n" $o $p PlaybackStatus 2>/dev/null | cut -d\\" -f2; }; '
            + 'v(){ for i in 1 2 3 4 5 6 7 8 9 10 11 12; do [ "$(e)" = "$w" ] && exit 0; sleep 0.1; done; }; '
            + 'n=$1; w=$2; if [ -n "$3" ]; then :; elif [ "$w" = Playing ]; then c Play; else c Pause; fi; v; c PlayPause; v; exit 1', "isla", order.who, order.want ? "Playing" : "Paused", direct ? "1" : ""];
        order.running = true;
    }
    Process {
        id: order
        property string who: ""
        property bool want: false
        onExited: code => {
            if (!root.player || order.who !== root.who) return;
            if ((root.forced === 1) !== order.want) { Qt.callLater(root.send); return; }
            if (code !== 0) { root.forced = -1; console.warn("isla: la app no obedeció la pausa"); }
            settle.restart();
        }
    }
    Timer { id: settle; interval: 120; onTriggered: root.query() }
    Timer { running: (root.deaf || root.closeEye) && root.watchers <= 0 && !!root.player; interval: root.closeEye ? 800 : 2500; repeat: true; onTriggered: root.query() }
    readonly property var choices: players.filter(p => p.isPlaying || p.trackTitle)
    function cycle(): void {
        if (choices.length < 2) return;
        last = choices[(choices.indexOf(player) + 1) % choices.length];
    }

    // ------------------------------------------------------------ carátula
    readonly property string dir: (Quickshell.env("XDG_CACHE_HOME") || Quickshell.env("HOME") + "/.cache") + "/quantum/caratulas"
    // Al cambiar de canción desde aquí no se espera el aviso de la app: se le pregunta sin parar unos segundos
    // y se muestra apenas ella lo sabe. Cuando llega el aviso normal, manda ese.
    property var fresh: null            // { title, artist, art, len }
    property bool changing: false       // ya se pidió otra canción y todavía no se sabe cuál es
    readonly property string title: fresh?.title ?? player?.trackTitle ?? ""
    readonly property string artist: fresh?.artist ?? player?.trackArtist ?? ""
    Connections {
        target: root.player
        function onMetadataChanged() { root.fresh = null; }
    }
    property int way: 0
    property bool again_: false
    property real clickAt: 0
    property real lastP: -1
    // «Anterior» en muchas apps primero devuelve la misma canción al inicio, y no lo avisan. Si se comprueba que
    // la misma volvió a empezar y ya corre, se pide otra vez: ahí sí pasa a la anterior.
    function where(p: real): void {
        const t = (Date.now() - clickAt) / 1000, runs = lastP >= 0 && p > lastP;
        lastP = p;
        if (!changing || !runs || t < 0.5 || p > t + 0.4) return;
        if (way < 0 && !again_ && t < 2) { again_ = true; clickAt = Date.now(); lastP = -1; changeEnd.restart(); player.previous(); return; }
        changing = false;                   // no hay anterior: es la misma, desde el inicio
        base = p; stamp = now = Date.now(); known = true; loading = false;
    }
    function skip(d: int): void {
        if (!player) return;
        changing = true;
        changeEnd.restart();
        way = d; again_ = false; clickAt = Date.now(); lastP = -1;
        if (d < 0) player.previous(); else player.next();
        hunt.running = false;
        hunt.command = ["bash", "-c", 'a=; for i in {1..36}; do t=$(busctl --user --timeout=2 --json=short get-property "$1" /org/mpris/MediaPlayer2 org.mpris.MediaPlayer2.Player Metadata 2>/dev/null); '
            + '[ -n "$t" ] && [ "$t" != "$a" ] && printf "%s\\n" "$t"; a=$t; busctl --user --timeout=2 get-property "$1" /org/mpris/MediaPlayer2 org.mpris.MediaPlayer2.Player Position 2>/dev/null; sleep 0.1; done', "isla", player.dbusName];
        hunt.who = player.dbusName;
        hunt.running = true;
    }
    Timer { id: changeEnd; interval: 2500; onTriggered: root.changing = false }
    Process {
        id: hunt
        property string who: ""
        stdout: SplitParser { onRead: line => root.found_(line) }
    }
    function found_(line: string): void {
        if (hunt.who !== player?.dbusName) return;
        if (line.startsWith("x ")) { where(Number(line.slice(2)) / 1e6); return; }
        try {
            const d = JSON.parse(line).data, g = k => d[k]?.data;
            const a = g("xesam:artist"), f = { title: String(g("xesam:title") ?? ""), artist: Array.isArray(a) ? a.join(", ") : String(a ?? ""), art: String(g("mpris:artUrl") ?? ""), len: Number(g("mpris:length") ?? 0) / 1e6 };
            if (f.title && (f.title !== title || f.art !== wanted)) fresh = f;
        } catch (e) {}
    }
    readonly property string wanted: fresh?.art ?? player?.trackArtUrl ?? ""
    property string artFor: ""          // de qué dirección es la carátula que está puesta
    readonly property bool artReady: !wanted || artFor === wanted
    // mientras se prepara, la imagen directo de internet (la de 300 px)
    readonly property string quick: !artReady && wanted.startsWith("http") ? wanted.replace("/image/ab67616d0000b273", "/image/ab67616d00001e02") : ""
    property string art: ""            // archivo local listo para mostrar; vacío = no hay
    property string artFull: ""        // la misma sin redondear, para usarla de fondo
    property var colors: []            // los tonos vivos de la carátula
    property int tries: 0
    property var ready: ({})           // las últimas de esta sesión: al volver a una canción sale al instante
    onWantedChanged: {
        tries = 0;
        const r = ready[wanted];
        if (r) { show(r, wanted); return; }
        if (wanted) { if (proc.running) proc.running = false; load.restart(); }     // no se espera a la que ya no hace falta
        else clear.restart();
    }
    function show(o: var, url: string): void { artFor = url; art = "file://" + dir + "/" + o.img; artFull = "file://" + dir + "/" + o.entera; colors = o.colores; }
    // entre canción y canción algunas apps mandan un momento sin carátula: no se parpadea
    Timer { id: clear; interval: 700; onTriggered: if (!root.wanted) { root.art = ""; root.artFull = ""; root.colors = []; } }
    Timer { id: load; interval: 10; onTriggered: root.fetch() }
    Timer { id: again; interval: 1500; onTriggered: root.fetch() }
    function fetch(): void {
        if (!wanted || proc.running || ready[wanted]) return;     // al terminar se revisa si cambió
        proc.url = wanted;
        proc.command = [Quickshell.env("HOME") + "/.local/bin/quantum-isla", "caratula", wanted, dir];
        proc.running = true;
    }
    Process {
        id: proc
        property string url: ""
        stdout: StdioCollector { id: out }
        stderr: StdioCollector { id: err }
        onExited: code => {
            if (proc.url !== root.wanted) { if (root.wanted) load.restart(); return; }
            if (code === 0) {
                try {
                    const o = JSON.parse(out.text);
                    const k = Object.keys(root.ready).slice(-40), n = {};
                    for (const u of k) n[u] = root.ready[u];
                    if (proc.url.startsWith("http")) n[proc.url] = o;      // un archivo local puede cambiar sin cambiar de nombre
                    root.ready = n;
                    root.show(o, proc.url);
                    return;
                } catch (e) {}
            }
            // el navegador a veces avisa antes de terminar de escribir la imagen: se insiste dos veces
            if (root.tries < 2) { root.tries++; again.restart(); return; }
            console.warn("isla: sin carátula:", err.text.trim());
            root.art = "";
            root.artFull = "";
            root.colors = [];
        }
    }

    // ------------------------------------------------------------ de dónde suena
    readonly property var entry: {
        if (!player) return null;
        const d = player.desktopEntry ?? "";
        return (d ? DesktopEntries.byId(d) ?? DesktopEntries.heuristicLookup(d) : null) ?? (player.identity ? DesktopEntries.heuristicLookup(player.identity) : null);
    }
    readonly property string app: player?.identity || entry?.name || ""
    readonly property string appIcon: Icons.src(entry?.icon ?? player?.desktopEntry ?? "", "")
    readonly property bool browser: /chrom|firefox|brave|edge|opera|vivaldi|zen|librewolf|waterfox|helium|floorp|thorium/i.test((player?.dbusName ?? "") + " " + (player?.desktopEntry ?? ""))
    readonly property var sites: [
        ["music.youtube.", "YouTube Music"], ["youtube.", "YouTube"], ["youtu.be", "YouTube"], ["open.spotify.", "Spotify"], ["soundcloud.", "SoundCloud"],
        ["twitch.tv", "Twitch"], ["netflix.", "Netflix"], ["tiktok.", "TikTok"], ["instagram.", "Instagram"], ["facebook.", "Facebook"], ["kick.com", "Kick"],
        ["music.apple.", "Apple Music"], ["deezer.", "Deezer"], ["tidal.", "TIDAL"], ["bandcamp.", "Bandcamp"], ["primevideo.", "Prime Video"],
        ["disneyplus.", "Disney+"], ["crunchyroll.", "Crunchyroll"], ["discord.", "Discord"], ["whatsapp.", "WhatsApp"], ["reddit.", "Reddit"], ["x.com", "X"]
    ]
    readonly property string siteNow: {
        // clientes de YouTube Music: el nombre de la app no dice de dónde es la música
        if (!browser) return /aeri|ytm|limusic|youtube.?music/i.test((player?.dbusName ?? "") + " " + (player?.identity ?? "")) ? "YouTube Music" : "";
        const u = String(player?.metadata?.["xesam:url"] ?? "");
        const m = /^https?:\/\/(?:www\.|m\.)?([^\/:?#]+)/i.exec(u);
        if (m) {
            const h = m[1].toLowerCase();
            return sites.find(s => h === s[0] || h.startsWith(s[0]) || h.includes("." + s[0]))?.[1] ?? h;
        }
        // sin dirección: el título de la ventana del navegador que tiene esta canción
        const t = (player?.trackTitle ?? "").slice(0, 24).toLowerCase();
        if (t.length < 3) return "";
        for (const w of Wm.windows) {
            const x = (w?.title ?? "").toLowerCase(), i = x.indexOf(t);
            if (i < 0) continue;
            const resto = x.slice(i + t.length);
            const s = sites.find(s => s[1].length > 1 && resto.includes(s[1].toLowerCase()));
            if (s) return s[1];
        }
        return "";
    }
    // al cambiar de pestaña el título ya no sirve: se conserva lo que se supo de esta canción
    readonly property string song: (player?.dbusName ?? "") + "|" + title + "|" + artist
    property string site: ""
    onSongChanged: { changing = false; if (!order.running) { forced = -1; if (deaf) settle.restart(); } site = siteNow; songAt = Date.now(); forget(); beats = 0; }
    onSiteNowChanged: if (siteNow) site = siteNow
    readonly property string from: site && site !== app ? site + " · " + app : app
    // ¿esta notificación es de un reproductor (no de un navegador)? Las urgentes sí se muestran.
    function announces(n: var): bool {
        if (!n || n.urgency === 2) return false;
        const a = [n.appName, n.desktopEntry].map(plain).filter(x => x.length > 2);
        return players.some(p => !/chrom|firefox|brave|edge|opera|vivaldi|zen|librewolf/i.test(p.dbusName ?? "")
            && [p.identity, p.desktopEntry].map(plain).some(x => x.length > 2 && a.includes(x)));
    }
    function raise(): void {
        const id = (player?.desktopEntry ?? "").toLowerCase();
        const w = id ? Wm.windows.find(w => { const a = (w?.appId ?? "").toLowerCase(); return a && (a === id || a === (entry?.startupClass ?? "").toLowerCase() || id.endsWith("." + a)); }) : null;
        if (w) w.activate();
        else if (player?.canRaise) player.raise();
    }

    // ------------------------------------------------------------ la pista
    property int revived: 0             // veces que la isla se congeló y volvió sola
    property int watchers: 0            // cuántas piezas muestran el tiempo o el volumen ahora mismo
    readonly property real length: fresh && fresh.len > 0 && fresh.len < 172800 ? fresh.len : (player?.lengthSupported ?? false) && player.length > 0 && player.length < 172800 ? player.length : 0
    readonly property bool canSeek: length > 0 && (player?.canSeek ?? false) && (player?.positionSupported ?? false)
    // Quickshell calcula la posición solo: si la app tarda en cargar la canción o se traba bajándola, la línea
    // seguía de largo. Con la isla abierta se le pregunta a la app por dónde va de verdad.
    property bool known: false          // la app contestó y su respuesta avanza
    property bool loading: false        // «sonando», pero todavía en 0:00
    property real base: 0
    property real stamp: 0
    property real now: 0
    property real lastReal: -1
    property real lastAsk: 0
    property real songAt: 0
    readonly property real position: {
        if (length <= 0) return 0;
        const p = changing ? 0 : forced === 0 ? base : loading ? 0 : known || forced === 1 ? base + (playing ? Math.max(0, now - stamp) / 1000 : 0) : (player?.position ?? 0);
        return Math.max(0, Math.min(length, p));
    }
    function forget(): void { known = false; loading = false; lastReal = -1; }
    property bool sane: false           // ya se comprobó que esta app contesta bien por dónde va
    property bool lately: false         // en pausa hace poco: la isla la sigue mostrando para poder seguir
    Timer { id: rest; interval: 600000; onTriggered: root.lately = false }
    property bool closeEye: false       // recién pausada: se mira seguido si la reanudas desde la app
    Timer { id: eye; interval: 60000; onTriggered: root.closeEye = false }
    onPlayingChanged: {
        const t = Date.now();
        if (known) { if (!playing) base += Math.max(0, t - stamp) / 1000; stamp = now = t; lastReal = -1; } else forget();
        if (playing) { lately = false; rest.stop(); closeEye = false; eye.stop(); }
        else { lately = !!player; rest.restart(); closeEye = true; eye.restart(); }
        settle.restart();
    }
    property int beats: 0
    // la posición no avisa sola: se consulta una vez por segundo y solo mientras alguien la mira
    Timer {
        running: root.watchers > 0 && !!root.player
        interval: 1000; repeat: true; triggeredOnStart: true
        onRunningChanged: { if (!root.sane) root.forget(); else root.lastReal = -1; root.beats = 0; }
        onTriggered: {
            root.now = Date.now();
            root.player?.positionChanged();
            if (root.beats < 2 || root.loading || root.deaf || root.beats % 3 === 0) root.query();
            root.beats++;
            if (root.beats === 1 && !root.sane) soon.restart();
        }
    }
    Timer { id: soon; interval: 300; onTriggered: root.query() }
    function query(): void {
        if (!player || ask.running) return;
        ask.who = song;
        ask.command = ["busctl", "--user", "--timeout=2", "get-property", player.dbusName, "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "PlaybackStatus", "Position"];
        ask.running = true;
    }
    Process {
        id: ask
        property string who: ""
        stdout: StdioCollector { onStreamFinished: root.answer(text) }
    }
    function answer(t: string): void {
        if (ask.who !== song || order.running) return;
        const st = /^s\s+"(\w+)"/m.exec(t);
        if (st) {
            const real = st[1] === "Playing";
            if (real !== said) { deaf = true; forced = real ? 1 : 0; }
            else if (forced >= 0) forced = -1;
        }
        const m = /^[xt]\s+(-?\d+)/m.exec(t);
        if (!m) return;
        if (changing) return;
        if (!playing) { base = Number(m[1]) / 1e6; stamp = Date.now(); known = true; return; }
        const real = Number(m[1]) / 1e6, at = Date.now();
        const went = real - lastReal, took = (at - lastAsk) / 1000;
        if (lastReal >= 0) {
            const began = loading && went > 0 && went < took + 0.7;     // terminó de cargar
            loading = real < 0.3 && Math.abs(went) < 0.05 && at - songAt < 20000;
            // solo se le cree si avanza como un reloj: hay apps que contestan siempre lo mismo
            if (!loading && (began || (went > 0 && Math.abs(went - took) < 0.7))) { base = real; stamp = at; now = at; known = true; sane = true; }
            else if (!loading) { known = false; sane = false; }
        } else if (real < 0.3 && at - songAt < 3000) loading = true;
        else if (sane) { loading = false; base = real; stamp = at; now = at; known = true; }
        lastReal = real;
        lastAsk = at;
    }
    function seek(s: real): void { if (canSeek) { forget(); if (sane) { base = Math.max(0, Math.min(length - 0.5, s)); stamp = now = Date.now(); known = true; } beats = 0; player.position = Math.max(0, Math.min(length - 0.5, s)); } }
    function time(s: real): string {
        const t = Math.max(0, Math.floor(s)), h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60, x = String(t % 60).padStart(2, "0");
        return h ? h + ":" + String(m).padStart(2, "0") + ":" + x : m + ":" + x;
    }

    // ------------------------------------------------------------ volumen de la app
    // Los que tienen volumen propio lo cambian ellos (y su ventana queda igual). A los demás, como los
    // navegadores, se les baja su canal en PipeWire.
    readonly property bool own: !browser && (player?.volumeSupported ?? false) && (player?.canControl ?? false)
                                && /aeri|ytm|vlc|mpv|strawberry|elisa|rhythmbox|clementine|celluloid|audacious|cider|feishin/i.test((player?.dbusName ?? "") + " " + (player?.identity ?? ""))
    readonly property var streams: (watchers > 0 || who in chosen) && !own ? Pipewire.nodes.values.filter(n => n && n.isStream && n.isSink && n.audio) : []
    PwObjectTracker { objects: root.streams }
    function plain(s: var): string { return String(s ?? "").toLowerCase().replace(/[^a-z0-9]/g, ""); }
    // hasta que PipeWire entrega el canal no se puede leer ni cambiar: el volumen se perdía
    readonly property var nodes: found.filter(n => n.ready)
    readonly property var found: {
        if (!player || !streams.length) return [];
        const yo = [player.identity, player.desktopEntry, (player.dbusName ?? "").replace("org.mpris.MediaPlayer2.", "").replace(/\.instance.*$/, "")].map(plain).filter(k => k.length > 2);
        const es = v => { const x = plain(v); return x.length > 2 && yo.some(k => x.includes(k) || k.includes(x)); };
        const q = n => n.properties ?? {};
        // por programa primero: Discord y otras dicen llamarse «Chromium» sin serlo
        const firme = streams.filter(n => es(q(n)["application.process.binary"]) || es(q(n)["application.id"]) || es(q(n)["pipewire.access.portal.app_id"]));
        if (firme.length) return firme;
        return streams.filter(n => (es(q(n)["application.name"]) || es(n.name) || es(n.description)) && !/discord|vesktop|electron|slack|teams|telegram/i.test(q(n)["application.process.binary"] ?? ""));
    }
    readonly property bool volumeReady: own || nodes.length > 0
    property var seen: ({})             // último volumen de cada app: en pausa el canal desaparece
    readonly property string who: player?.dbusName ?? ""
    readonly property real nodeVolume: nodes.length ? nodes[0].audio.volume : -1
    onNodeVolumeChanged: {
        if (nodeVolume < 0 || !who) return;
        const s = Object.assign({}, seen); s[who] = nodeVolume; seen = s;
        // lo cambiaste en otra parte (mezclador, la app): ese es el que vale ahora
        if (chosen[who] && nodes.every(n => ids.includes(n.id))) chosen[who].v = nodeVolume;
    }
    // Hay apps que abren un canal nuevo en cada canción y ese nace al 100 %: se le pone el volumen que elegiste.
    property var chosen: ({})
    property var ids: []
    readonly property string channels: nodes.map(n => n.id).join(",")
    onChannelsChanged: {
        const c = chosen[who];
        if (c) for (const n of nodes) {
            if (ids.includes(n.id)) continue;
            if (Math.abs(n.audio.volume - c.v) > 0.005) n.audio.volume = c.v;
            if (n.audio.muted !== c.m) n.audio.muted = c.m;
        }
        ids = nodes.map(n => n.id);
    }
    function choose(v: real, m: bool): void { if (nodes.length && who) { const c = Object.assign({}, chosen); c[who] = { v: v, m: m }; chosen = c; } }
    readonly property bool muted: own ? volume <= 0.001 : (nodes[0]?.audio?.muted ?? false)
    readonly property real volume: Math.max(0, Math.min(1, own ? player.volume : nodeVolume >= 0 ? nodeVolume : (seen[who] ?? 1)))
    property real unmute: 0.5
    function setVolume(v: real): void {
        v = Math.max(0, Math.min(1, v));
        if (own) { player.volume = v; return; }
        choose(v, false);
        for (const n of nodes) { if (n.audio.muted) n.audio.muted = false; n.audio.volume = v; }
    }
    function toggleMute(): void {
        if (own) { if (volume > 0.001) { unmute = volume; player.volume = 0; } else player.volume = unmute; return; }
        const m = !muted;
        choose(volume, m);
        for (const n of nodes) n.audio.muted = m;
    }

    IpcHandler {
        target: "isla"
        function estado(): string {
            return JSON.stringify({ isla: 1.4, avisa: !root.deaf, app_dice: root.said, revivida: root.revived, app: root.from, titulo: root.title, va: Math.round(root.position), cargando: root.loading, suena: root.playing, caratula: root.art !== "", pedida: root.wanted,
                                    pista: root.canSeek, volumen: root.own ? "de la app" : root.nodes.length ? "canal" : root.watchers ? "sin canal" : "sin mirar", nivel: Math.round(root.volume * 100) / 100, reproductores: root.players.map(p => p.dbusName.replace("org.mpris.MediaPlayer2.", "")) });
        }
        function siguiente(): void { root.cycle(); }
    }
}
