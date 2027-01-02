import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import Quickshell.Widgets
import Quickshell.Services.Mpris
import qs.services
import qs.components
import "../orbita"

// Un widget del escritorio. Se mueve y se estira solo al editar; el contenido se reacomoda según el tamaño.
// La posición se guarda como fracción de la pantalla y el tamaño en píxeles: un widget viejo sin tamaño usa el de fábrica.
Item {
    id: w
    required property var data_           // {id, type, x, y, w, h, z, locked, text, opts}
    required property Item area
    signal menu(var data, real x, real y)

    readonly property string type: data_.type ?? ""
    readonly property var tipo: Orbita.tipo(type)
    readonly property var o: data_.opts ?? ({})
    readonly property bool edita: Orbita.edita
    readonly property bool sel: edita && Orbita.sel === data_.id
    readonly property bool cava: type === "cava"
    readonly property bool vidrio: o.vidrio ?? !cava
    readonly property color tinta: o.tono === "acento" ? Theme.primary : vidrio ? Theme.fg : Orbita.contraste
    readonly property color fino: Theme.alpha(vidrio ? Theme.fg : Orbita.contraste, 0.66)
    z: 5 + (data_.z ?? 0) * 0.001

    // tamaño y lugar: los guardados, sin salirse nunca de esta pantalla
    readonly property real gw: Math.min(area.width, Math.max(tipo.mw, data_.w ?? tipo.w))
    readonly property real gh: Math.min(area.height, Math.max(tipo.mh, data_.h ?? tipo.h))
    property bool tomado: false
    property rect r: Qt.rect(0, 0, 0, 0)
    width: tomado ? r.width : gw
    height: tomado ? r.height : gh
    x: tomado ? r.x : Math.round(Math.max(0, Math.min(1, data_.x ?? 0.7)) * Math.max(0, area.width - gw))
    y: tomado ? r.y : Math.round(Math.max(0, Math.min(1, data_.y ?? 0.1)) * Math.max(0, area.height - gh))
    readonly property rect sitio: Qt.rect(x, y, width, height)
    function anota(): void { if (!tomado && area.width > 1) Orbita.anota(data_.id, { x: x, y: y, w: width, h: height }); }
    onSitioChanged: anota()
    onTomadoChanged: anota()
    Component.onCompleted: { anota(); if (type === "weather") Weather.refresh(); }
    Component.onDestruction: Orbita.olvida(data_.id)
    function save(c: var): void { Orbita.cambia(data_.id, c); }

    // ---------------------------------------------------- imán: rejilla de 8, bordes y otros widgets (Alt lo suelta)
    function pega(v: real, largo: real, tope: real, eje: string): real {
        const marcas = [0, tope];
        for (const k in Orbita.geo) { if (k === data_.id) continue; const g = Orbita.geo[k], a = eje === "x" ? g.x : g.y, l = eje === "x" ? g.w : g.h; marcas.push(a, a + l, a + l + 12, a - 12, a + l / 2); }
        let mejor = Math.round(v / 8) * 8, d = 5;
        for (const m of marcas) for (const q of largo > 0 ? [0, largo, largo / 2] : [0]) if (Math.abs(v + q - m) < d) { d = Math.abs(v + q - m); mejor = m - q; }
        return mejor;
    }
    function suelta(): void {
        const q = r; tomado = false; Orbita.mueve = "";
        save({ w: Math.round(q.width), h: Math.round(q.height), x: q.x / Math.max(1, area.width - q.width), y: q.y / Math.max(1, area.height - q.height) });
    }

    Panel {
        anchors.fill: parent
        visible: w.vidrio
        radio: w.o.radio ?? 26
        oscuro: Math.min(0.95, (w.o.oscuro ?? 0.56) + (Theme.dark && Orbita.fondoClaro ? 0.24 : 0))
        px: w.x; py: w.y; pw: w.area.width; ph: w.area.height
    }
    Loader {
        anchors.fill: parent
        opacity: w.o.opaco ?? 1
        active: !w.cava
        sourceComponent: ({ clock: reloj, calendar: calendario, weather: clima, sysmon: equipo, music: musica, notes: notas, letra: letra })[w.type] ?? null
    }
    // el visualizador se dibuja en su propia ventana: aquí solo queda su lugar
    Rectangle {
        anchors.fill: parent
        visible: w.cava && (w.edita || Cava.falta)
        radius: 18; color: Qt.rgba(1, 1, 1, w.tomado ? 0.10 : 0.03); border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.22)
        Column {
            anchors.centerIn: parent; spacing: 4; visible: w.tomado || Cava.falta
            Icon { anchors.horizontalCenter: parent.horizontalCenter; text: "graphic_eq"; size: 26; color: Theme.fg }
            Txt { visible: Cava.falta; text: I18n.t("Falta cava: sudo pacman -S cava"); color: Theme.fg }
        }
    }

    TapHandler { acceptedButtons: Qt.RightButton; onTapped: p => w.menu(w.data_, w.x + p.position.x, w.y + p.position.y) }

    // ---------------------------------------------------- edición
    MouseArea {
        anchors.fill: parent
        enabled: w.edita
        visible: enabled
        acceptedButtons: Qt.LeftButton
        cursorShape: w.data_.locked ? Qt.ArrowCursor : pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor
        property point p0
        property rect r0
        onPressed: e => { Orbita.sel = w.data_.id; p0 = mapToItem(w.area, e.x, e.y); r0 = w.sitio; }
        onPositionChanged: e => {
            if (!pressed || w.data_.locked) return;
            const p = mapToItem(w.area, e.x, e.y), dx = p.x - p0.x, dy = p.y - p0.y;
            if (!w.tomado) { if (Math.abs(dx) + Math.abs(dy) < 6) return; w.r = r0; w.tomado = true; Orbita.mueve = w.data_.id; }
            let x = r0.x + dx, y = r0.y + dy;
            if (!(e.modifiers & Qt.AltModifier)) { x = w.pega(x, r0.width, w.area.width, "x"); y = w.pega(y, r0.height, w.area.height, "y"); }
            w.r = Qt.rect(Math.max(0, Math.min(w.area.width - r0.width, x)), Math.max(0, Math.min(w.area.height - r0.height, y)), r0.width, r0.height);
        }
        onReleased: if (w.tomado) w.suelta()
        onCanceled: if (w.tomado) w.suelta()
    }
    Rectangle {
        anchors.fill: parent; anchors.margins: -3; visible: w.edita
        radius: (w.o.radio ?? 26) + 3; color: "transparent"
        border.width: w.sel ? 2 : 1; border.color: Theme.alpha(w.sel ? Theme.primary : Theme.fg, w.sel ? 1 : 0.3)
        Icon { visible: w.data_.locked ?? false; anchors { right: parent.right; top: parent.top; margins: 10 } text: "lock"; size: 16; color: Theme.fg }
    }
    // cuatro bordes y cuatro esquinas
    Repeater {
        model: w.edita && !(w.data_.locked ?? false) ? [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]] : []
        MouseArea {
            id: asa
            required property var modelData
            readonly property int ax: modelData[0]
            readonly property int ay: modelData[1]
            readonly property bool esquina: ax !== 0 && ay !== 0
            x: ax < 0 ? -9 : ax > 0 ? w.width - 9 : 14
            y: ay < 0 ? -9 : ay > 0 ? w.height - 9 : 14
            width: ax === 0 ? w.width - 28 : 18
            height: ay === 0 ? w.height - 28 : 18
            cursorShape: !esquina ? (ax === 0 ? Qt.SizeVerCursor : Qt.SizeHorCursor) : ax === ay ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor
            Rectangle { anchors.centerIn: parent; visible: asa.esquina && w.sel; width: 11; height: 11; radius: 6; color: Theme.primary; border.width: 2; border.color: "#101012" }
            property point p0
            property rect r0
            onPressed: e => { Orbita.sel = w.data_.id; p0 = mapToItem(w.area, e.x, e.y); r0 = w.sitio; w.r = r0; w.tomado = true; Orbita.mueve = w.data_.id; }
            onPositionChanged: e => {
                if (!pressed) return;
                const p = mapToItem(w.area, e.x, e.y), iman = !(e.modifiers & Qt.AltModifier), A = w.area;
                let x1 = r0.x, y1 = r0.y, x2 = r0.x + r0.width, y2 = r0.y + r0.height;
                const fx = v => iman ? w.pega(v, 0, A.width, "x") : v, fy = v => iman ? w.pega(v, 0, A.height, "y") : v;
                if (ax < 0) x1 = Math.max(0, Math.min(x2 - w.tipo.mw, fx(x1 + p.x - p0.x))); if (ax > 0) x2 = Math.min(A.width, Math.max(x1 + w.tipo.mw, fx(x2 + p.x - p0.x)));
                if (ay < 0) y1 = Math.max(0, Math.min(y2 - w.tipo.mh, fy(y1 + p.y - p0.y))); if (ay > 0) y2 = Math.min(A.height, Math.max(y1 + w.tipo.mh, fy(y2 + p.y - p0.y)));
                w.r = Qt.rect(Math.round(x1), Math.round(y1), Math.round(x2 - x1), Math.round(y2 - y1));
            }
            onReleased: w.suelta()
            onCanceled: w.suelta()
        }
    }

    // ==================================================== contenidos
    FontLoader { id: puntos; source: "../orbita/puntos.ttf" }
    component Num: Text { font.family: puntos.name; font.weight: Font.Black; color: w.tinta; lineHeight: 0.8 }
    // hora: la corriente cambia cada minuto; con órbitas, cada segundo. Tapado no corre.
    property date ahora: new Date()
    readonly property bool orbital: type === "clock" && (o.estilo ?? "orbital") === "orbital" && height >= 150 && width >= 150
    readonly property bool segundos: orbital && !Orbita.quietas
    Timer {
        running: (w.type === "clock" || w.type === "calendar") && !Orbita.quieto
        interval: w.segundos ? 1000 : 1000 * (60 - new Date().getSeconds()) + 50
        repeat: true; triggeredOnStart: true
        onTriggered: { w.ahora = new Date(); if (!w.segundos) interval = 1000 * (60 - w.ahora.getSeconds()) + 50; }
    }
    readonly property string hora: { const h = ahora.getHours(), m = String(ahora.getMinutes()).padStart(2, "0"); return (Settings.clock.format24h ? String(h).padStart(2, "0") : String(h % 12 || 12)) + ":" + m; }

    Component {
        id: reloj
        Item {
            id: rl
            readonly property real lado: Math.min(width, height)
            Repeater {
                model: w.orbital ? 3 : 0
                Item {
                    id: orb
                    required property int index
                    anchors.centerIn: parent
                    width: rl.lado * 0.92; height: rl.lado * 0.70
                    rotation: index * 60
                    Shape {
                        anchors.fill: parent
                        preferredRendererType: Shape.CurveRenderer
                        ShapePath { strokeColor: Theme.alpha(Theme.fg, 0.28); strokeWidth: 1; fillColor: "transparent"
                            PathAngleArc { centerX: orb.width / 2; centerY: orb.height / 2; radiusX: orb.width / 2 - 1; radiusY: orb.height / 2 - 1; startAngle: 0; sweepAngle: 360 } }
                    }
                    readonly property real t: { const d = w.ahora, s = d.getSeconds(), m = d.getMinutes(); return ([(d.getHours() % 12 + m / 60) / 12, (m + s / 60) / 60, s / 60][index] - 0.25) * 2 * Math.PI; }
                    Rectangle {
                        readonly property real d: [13, 10, 8][orb.index]
                        width: d; height: d; radius: d / 2
                        color: orb.index === 2 ? Theme.primary : Theme.fg
                        x: orb.width / 2 + (orb.width / 2 - 1) * Math.cos(orb.t) - d / 2
                        y: orb.height / 2 + (orb.height / 2 - 1) * Math.sin(orb.t) - d / 2
                    }
                }
            }
            Column {
                anchors.centerIn: parent
                spacing: 4
                Row {
                    id: hh
                    anchors.horizontalCenter: parent.horizontalCenter
                    readonly property real t: w.orbital ? rl.lado * 0.27 : Math.min(rl.width * 0.32, rl.height * (rl.height > 96 ? 0.62 : 0.8))
                    Num { id: nh; text: w.hora.split(":")[0]; font.pixelSize: hh.t }
                    Item {      // los dos puntos, dibujados: los de la letra parecen cruces
                        width: hh.t * 0.34; height: nh.height        // la de la fila no: se mide con esta y no volvía a encoger
                        Repeater { model: [0.36, 0.64]; Rectangle { required property real modelData; width: hh.t * 0.11; height: width; x: (parent.width - width) / 2; y: parent.height * modelData - height / 2; color: w.tinta } }
                    }
                    Num { text: w.hora.split(":")[1]; font.pixelSize: hh.t }
                }
                Txt {
                    anchors.horizontalCenter: parent.horizontalCenter
                    visible: rl.height > 96
                    text: { const s = I18n.qlocale.toString(w.ahora, rl.width > 200 ? I18n.t("dddd d 'de' MMMM") : "ddd d MMM"); return s.charAt(0).toUpperCase() + s.slice(1); }
                    color: w.tinta; font.weight: Font.DemiBold; font.pixelSize: Math.max(12, Math.min(19, rl.lado * 0.052))
                }
            }
        }
    }
    Component {
        id: calendario
        Item {
            id: ca
            readonly property bool mes: width >= 210 && height >= 190
            readonly property var dias: {
                const a = w.ahora.getFullYear(), m = w.ahora.getMonth(), f = (new Date(a, m, 1).getDay() + 6) % 7, n = new Date(a, m + 1, 0).getDate(), l = [];
                for (let i = 0; i < f; i++) l.push(0);
                for (let i = 1; i <= n; i++) l.push(i);
                return l;
            }
            Column {
                anchors.centerIn: parent; visible: !ca.mes
                Txt { anchors.horizontalCenter: parent.horizontalCenter; text: I18n.qlocale.toString(w.ahora, "ddd").replace(".", "").toUpperCase(); color: Theme.primary; font.weight: Font.Bold }
                Num { anchors.horizontalCenter: parent.horizontalCenter; text: w.ahora.getDate(); font.pixelSize: Math.min(ca.height * 0.5, ca.width * 0.5) }
                Txt { anchors.horizontalCenter: parent.horizontalCenter; text: I18n.qlocale.toString(w.ahora, "MMMM"); color: w.fino }
            }
            ColumnLayout {
                anchors.fill: parent; anchors.margins: 18; visible: ca.mes; spacing: 6
                RowLayout {
                    Txt { Layout.fillWidth: true; text: { const s = I18n.qlocale.toString(w.ahora, "MMMM"); return s.charAt(0).toUpperCase() + s.slice(1); } color: w.tinta; font.weight: Font.Bold; font.pixelSize: 16 }
                    Txt { text: w.ahora.getFullYear(); color: w.fino }
                }
                Grid {
                    id: gr
                    Layout.fillWidth: true; Layout.fillHeight: true
                    columns: 7
                    readonly property real cw: width / 7
                    readonly property real ch: height / (1 + Math.ceil(ca.dias.length / 7))
                    Repeater {
                        model: ["L", "M", "X", "J", "V", "S", "D"].concat(ca.dias)
                        Item {
                            required property var modelData
                            readonly property bool hoy: modelData === w.ahora.getDate()
                            width: gr.cw; height: gr.ch
                            Rectangle { anchors.centerIn: parent; visible: parent.hoy; width: Math.min(gr.cw, gr.ch * 1.3); height: Math.min(gr.ch, 28); radius: height / 2; color: Theme.primary }
                            Txt { anchors.centerIn: parent; text: parent.modelData || ""; color: parent.hoy ? Theme.primaryFg : typeof parent.modelData === "string" ? w.fino : w.tinta; font.pixelSize: Math.max(11, Math.min(15, gr.ch * 0.52)); font.weight: parent.hoy ? Font.Bold : Font.Medium }
                        }
                    }
                }
            }
        }
    }
    Timer { interval: 30 * 60 * 1000; repeat: true; running: w.type === "weather"; onTriggered: Weather.refresh() }
    Component {
        id: clima
        Item {
            id: cl
            readonly property bool ancho: width >= 220
            Row {
                anchors.centerIn: parent
                spacing: cl.ancho ? 22 : 10
                Column {
                    anchors.verticalCenter: parent.verticalCenter; spacing: 4
                    Num { text: Weather.ready ? Math.round(Weather.temp) + "°" : "--"; font.pixelSize: Math.min(cl.height * 0.44, cl.width * 0.26) }
                    Txt { visible: cl.height > 100; text: Weather.ready ? Weather.text : I18n.t("Sin datos del clima"); color: w.tinta; font.weight: Font.DemiBold; width: Math.min(implicitWidth, cl.width * 0.6); elide: Text.ElideRight }
                    Txt { visible: cl.height > 100 && Weather.ready; text: Math.round(Weather.high) + "° / " + Math.round(Weather.low) + "°" + (cl.width > 260 ? "  ·  " + I18n.t("sensación ") + Math.round(Weather.feels) + "°" : ""); color: w.fino; font.pixelSize: Theme.textSmall }
                }
                Icon { anchors.verticalCenter: parent.verticalCenter; text: Weather.ready ? Weather.icon : "cloud_off"; size: Math.min(cl.height * 0.5, cl.width * 0.24, 110); color: w.tinta }
            }
        }
    }
    Component {
        id: equipo
        Item {
            id: eq
            Component.onCompleted: SysInfo.users++
            Component.onDestruction: SysInfo.users--
            readonly property bool alto: height > width * 1.25
            readonly property real d: alto ? Math.min(width - 32, (height - 32 - 24) / 3 - (height > 300 ? 20 : 0)) : Math.min((width - 32 - 24) / 3, height - (height > 112 ? 52 : 26))
            Grid {
                anchors.centerIn: parent
                columns: eq.alto ? 1 : 3
                spacing: 12
                Repeater {
                    model: [{ i: "memory", n: "CPU" + (SysInfo.temp > 0 ? " " + Math.round(SysInfo.temp) + "°" : "") }, { i: "memory_alt", n: SysInfo.ramUsedGb.toFixed(1) + " GB" }, { i: "hard_drive", n: SysInfo.disk > 0.9 ? I18n.t("Casi lleno") : I18n.t("Disco") }]
                    Column {
                        id: g
                        required property var modelData
                        required property int index
                        readonly property real v: [SysInfo.cpu, SysInfo.ram, SysInfo.disk][index]
                        spacing: 6
                        ClippingRectangle {
                            width: eq.d; height: eq.d; radius: eq.d / 2
                            color: Theme.alpha(Theme.fg, 0.08)
                            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: parent.height * Math.min(1, g.v); color: g.v > 0.9 && g.index > 0 ? Theme.alpha(Theme.error, 0.62) : Theme.alpha(Theme.fg, 0.26) }
                            Rectangle { anchors.fill: parent; radius: width / 2; color: "transparent"; border.width: 1; border.color: Theme.alpha(Theme.fg, 0.16) }
                            Column {
                                anchors.centerIn: parent
                                Icon { anchors.horizontalCenter: parent.horizontalCenter; visible: eq.d > 58; text: g.modelData.i; size: eq.d * 0.2; color: w.tinta }
                                Txt { anchors.horizontalCenter: parent.horizontalCenter; text: Math.round(g.v * 100) + "%"; color: w.tinta; font.weight: Font.Bold; font.pixelSize: Math.max(12, eq.d * 0.21) }
                            }
                        }
                        Txt { anchors.horizontalCenter: parent.horizontalCenter; visible: eq.alto ? eq.height > 300 : eq.height > 112; text: g.modelData.n; color: w.fino; font.pixelSize: Theme.textSmall }
                    }
                }
            }
        }
    }
    readonly property var player: Mpris.players.values.find(p => p.isPlaying) ?? Mpris.players.values[0] ?? null
    Component {
        id: musica
        Item {
            id: mu
            readonly property bool alto: height >= 128
            readonly property var p: w.player
            Timer { interval: 1000; repeat: true; running: mu.alto && !Orbita.quieto && (mu.p?.isPlaying ?? false); onTriggered: mu.p.positionChanged() }
            ColumnLayout {
                anchors.fill: parent; anchors.margins: mu.alto ? 18 : 12
                spacing: 10
                RowLayout {
                    Layout.fillWidth: true; Layout.fillHeight: true
                    spacing: 14
                    ClippingRectangle {
                        readonly property real d: Math.min(mu.height - (mu.alto ? 96 : 24), mu.width * 0.4)
                        implicitWidth: d; implicitHeight: d; radius: Math.min(16, d * 0.24)
                        color: Theme.alpha(Theme.fg, 0.09)
                        Image { anchors.fill: parent; source: mu.p?.trackArtUrl ?? ""; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 256 }
                        Icon { anchors.centerIn: parent; visible: !(mu.p?.trackArtUrl); text: "music_note"; size: parent.width * 0.42; color: w.fino }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true; spacing: 2
                        Txt { Layout.fillWidth: true; text: mu.p?.trackTitle || I18n.t("Nada sonando"); color: w.tinta; font.weight: Font.Bold; font.pixelSize: 15; elide: Text.ElideRight }
                        Txt { Layout.fillWidth: true; text: mu.p?.trackArtist || (mu.p ? mu.p.identity : I18n.t("Pon música y aparecerá aquí")); color: w.fino; elide: Text.ElideRight }
                    }
                    Mando { visible: !mu.alto; i: mu.p?.isPlaying ? "pause" : "play_arrow"; lleno: true; onToca: mu.p?.togglePlaying() }
                }
                Rectangle {
                    id: pista
                    visible: mu.alto
                    Layout.fillWidth: true; implicitHeight: 6; radius: 3; color: Theme.alpha(Theme.fg, 0.14)
                    Rectangle { height: parent.height; radius: 3; color: w.tinta; width: parent.width * (mu.p && mu.p.length > 0 ? Math.max(0, Math.min(1, mu.p.position / mu.p.length)) : 0) }
                    MouseArea { anchors.fill: parent; anchors.margins: -8; enabled: mu.p?.canSeek ?? false; onClicked: e => mu.p.position = mu.p.length * Math.max(0, Math.min(1, (e.x - 8) / pista.width)) }
                }
                RowLayout {
                    visible: mu.alto; Layout.alignment: Qt.AlignHCenter; spacing: 12
                    Mando { i: "skip_previous"; onToca: mu.p?.previous() }
                    Mando { i: mu.p?.isPlaying ? "pause" : "play_arrow"; lleno: true; onToca: mu.p?.togglePlaying() }
                    Mando { i: "skip_next"; onToca: mu.p?.next() }
                }
            }
        }
    }
    Component {
        id: letra
        Item {
            id: lt
            Component.onCompleted: Letra.widgets++
            Component.onDestruction: Letra.widgets--
            readonly property bool viva: Letra.estado === "ok" && Letra.lineas.length > 0
            readonly property int caben: Math.max(1, Math.floor((height - 28) / 40))
            clip: true
            Column {
                visible: !lt.viva
                anchors.centerIn: parent; width: parent.width - 36; spacing: 6
                Txt { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WordWrap; color: w.tinta; font.weight: Font.DemiBold; font.pixelSize: 15
                      text: Letra.estado === "apagada" ? I18n.t("La letra, al ritmo de la canción") : Letra.estado === "busca" ? I18n.t("Buscando la letra…") : Letra.estado === "plana" ? I18n.t("Esta letra no trae tiempos") : Letra.estado === "red" ? I18n.t("No pude buscar la letra") : w.player ? I18n.t("Esta canción no tiene letra guardada") : I18n.t("Nada sonando") }
                Txt { visible: text !== "" && lt.height > 90; width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.WordWrap; color: w.fino; font.pixelSize: 12
                      text: Letra.estado === "apagada" ? I18n.t("Toca para activarla. Se busca en lrclib.net con el título y el artista.") : Letra.estado === "plana" ? I18n.t("Léela completa en el tablero, pestaña Música.") : "" }
            }
            TapHandler { enabled: Letra.estado === "apagada" && !w.edita; onTapped: Orbita.pon_({ letra: true }) }
            Column {
                id: cinta
                visible: lt.viva
                x: 20; width: parent.width - 40
                y: lt.height / 2 - 20 - Math.max(0, Letra.linea) * 40
                Behavior on y { NumberAnimation { duration: Orbita.quietas ? 0 : 340 * Theme.animMult; easing.type: Easing.OutCubic } }
                Repeater {
                    // solo las líneas cercanas: las demás ocupan su lugar sin texto
                    model: lt.viva ? Letra.lineas.length : 0
                    Item {
                        id: li
                        required property int index
                        readonly property int lejos: Math.abs(index - Math.max(0, Letra.linea))
                        readonly property bool on: index === Letra.linea
                        width: cinta.width; height: 40
                        Loader {
                            active: li.lejos <= lt.caben
                            anchors.fill: parent
                            sourceComponent: Txt {
                                verticalAlignment: Text.AlignVCenter; horizontalAlignment: w.o.vidrio === false ? Text.AlignHCenter : Text.AlignLeft
                                text: Letra.lineas[li.index]?.t || "♪"
                                elide: Text.ElideRight; color: w.tinta
                                font.pixelSize: li.on ? 21 : 16; font.weight: li.on ? Font.Bold : Font.Medium
                                opacity: li.on ? 1 : Math.max(0.12, 0.55 - 0.16 * li.lejos)
                                Behavior on opacity { NumberAnimation { duration: 240 * Theme.animMult } }
                            }
                        }
                    }
                }
            }
        }
    }
    component Mando: Rectangle {
        id: bt
        property string i: ""
        property bool lleno: false
        signal toca
        implicitWidth: 36; implicitHeight: 36; radius: 18
        color: lleno ? w.tinta : ma.containsMouse ? Theme.alpha(Theme.fg, 0.14) : "transparent"
        Icon { anchors.centerIn: parent; text: bt.i; size: 22; fill: 1; color: bt.lleno ? Theme.surface : w.tinta }
        MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bt.toca() }
    }
    Component {
        id: notas
        ColumnLayout {
            anchors.fill: parent; anchors.margins: 18
            spacing: 8
            RowLayout {
                Icon { text: "sticky_note_2"; size: 20; fill: 1; color: Theme.primary }
                Txt { text: I18n.t("Notas"); color: w.tinta; font.weight: Font.Bold }
            }
            Flickable {
                Layout.fillWidth: true; Layout.fillHeight: true
                contentHeight: note.implicitHeight
                clip: true
                TextEdit {
                    id: note
                    width: parent.width
                    text: w.data_.text ?? ""
                    wrapMode: TextEdit.Wrap
                    color: w.tinta
                    font.family: Theme.font; font.pixelSize: Theme.textNormal + 1
                    selectionColor: Theme.alpha(Theme.primary, 0.4)
                    onTextEdited: guarda.restart()
                    onActiveFocusChanged: if (!activeFocus && guarda.running) guarda.ya()
                    Txt { visible: !note.text && !note.activeFocus; text: I18n.t("Escribe algo para no olvidarlo…"); color: w.fino; font.pixelSize: Theme.textNormal + 1 }
                }
                TapHandler { onTapped: note.forceActiveFocus() }
            }
            Timer {
                id: guarda
                interval: 800
                function ya(): void { stop(); if (note.text !== (w.data_.text ?? "")) Orbita.pon(Orbita.lista.map(a => a.id === w.data_.id ? Object.assign({}, a, { text: note.text }) : a), true); }
                onTriggered: ya()
            }
        }
    }
}
