import QtQuick
import QtQuick.Effects
import Quickshell
import Quickshell.Wayland
import Quickshell.Widgets
import Quickshell.Services.Mpris
import qs.services
import qs.components

// Un visualizador en su propia ventana, del tamaño justo: mover 32 barras no obliga a redibujar el escritorio entero.
// El mouse lo atraviesa; moverlo y estirarlo lo hace su marco en el escritorio (DesktopWidget).
PanelWindow {
    id: win
    required property string wid
    readonly property var dato: Orbita.lista.find(o => o.id === wid) ?? ({})
    readonly property var o: Object.assign({}, Orbita.ondaBase, dato.opts ?? {})
    readonly property var g: Orbita.geo[wid] ?? null
    readonly property bool franja: o.estilo === "franja"
    readonly property bool movido: Orbita.mueve === wid

    screen: Wm.firstScreen
    visible: g !== null && !movido && !Orbita.quieto && !Cava.falta && (amp > 0.001 || Orbita.edita || o.estilo === "anillo" || o.estilo === "orbita" || o.reposo !== false)
    WlrLayershell.layer: WlrLayer.Bottom
    WlrLayershell.namespace: "quantum-visualizador"
    exclusionMode: franja ? ExclusionMode.Ignore : ExclusionMode.Normal
    anchors { left: true; top: !win.franja; bottom: win.franja; right: win.franja }
    margins { left: franja ? 0 : g?.x ?? 0; top: franja ? 0 : g?.y ?? 0 }
    implicitWidth: g?.w ?? 100
    implicitHeight: g?.h ?? 100
    color: "transparent"
    mask: Region {}

    // -------------------------------------------------- pedir el audio solo cuando hace falta
    readonly property bool pide: g !== null && !movido
    function pedido(): void { if (pide) Cava.pide(wid, Math.max(8, Math.min(96, o.n)), o.fps, o.calma); else Cava.deja(wid); }
    onPideChanged: pedido()
    onOChanged: pedido()
    Component.onCompleted: pedido()
    Component.onDestruction: Cava.deja(wid)

    // al callarse baja en 400 ms y deja de dibujar
    property real amp: Cava.suena ? 1 : 0
    Behavior on amp { NumberAnimation { duration: Cava.suena ? 160 : 400; easing.type: Easing.OutCubic } }

    property var m: [id4, id4, id4, id4, id4, id4]
    readonly property matrix4x4 id4: Qt.matrix4x4(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    property real fase: 0
    property double saltado: 0
    Connections {
        target: Cava
        enabled: win.visible
        function onCuadro() {
            // si otro visualizador pidió más cuadros, este respeta los suyos
            const ya = Date.now(); if (ya - win.saltado < 1000 / win.o.fps - 6) return; win.saltado = ya;
            const v = Cava.valores, n = Math.min(96, win.o.n), k = v.length / n, a = [];
            for (let i = 0; i < 96; i++) a.push(i < n ? (v[Math.min(v.length - 1, Math.floor(i * k))] ?? 0) : 0);
            const r = [];
            for (let j = 0; j < 96; j += 16) r.push(Qt.matrix4x4(a[j], a[j + 1], a[j + 2], a[j + 3], a[j + 4], a[j + 5], a[j + 6], a[j + 7], a[j + 8], a[j + 9], a[j + 10], a[j + 11], a[j + 12], a[j + 13], a[j + 14], a[j + 15]));
            win.m = r;
            if (win.o.estilo === "orbita") win.fase = (win.fase + 0.02 + 0.16 * (a[0] + a[1] + a[2]) / 3) % 628.3;
        }
    }

    readonly property var player: Mpris.players.values.find(p => p.isPlaying) ?? Mpris.players.values[0] ?? null
    readonly property string arte: player?.trackArtUrl ?? ""
    ColorQuantizer { id: tonos; source: (win.o.color === "caratula" || win.o.color2 === "caratula") ? win.arte : ""; depth: 2; rescaleSize: 48 }
    function claro(c: color): color { return c.hslLightness < 0.55 ? Qt.hsla(Math.max(0, c.hslHue), c.hslSaturation, 0.66, 1) : c; }
    function tono(c: string, otro: color): color { return c === "igual" ? otro : c === "acento" ? Theme.primary : c === "auto" ? Orbita.contraste : c === "blanco" ? "#ffffff" : c === "caratula" ? (tonos.colors.length ? claro(tonos.colors[otro === c1 ? Math.min(1, tonos.colors.length - 1) : 0]) : Theme.primary) : c; }
    readonly property color c1: tono(o.color, Orbita.contraste)
    readonly property color c2: o.color2 === "igual" ? c1 : tono(o.color2, c1)

    Item {
        anchors.fill: parent
        opacity: win.o.opaco
        rotation: win.franja ? 0 : (win.o.giro ?? 0)
        ClippingRectangle {
            visible: win.o.estilo === "anillo"
            anchors.centerIn: parent
            width: Math.min(parent.width, parent.height) * 0.54; height: width; radius: width / 2
            color: Qt.rgba(1, 1, 1, 0.08)
            Image { anchors.fill: parent; source: parent.visible ? win.arte : ""; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 256 }
            Icon { anchors.centerIn: parent; visible: !win.arte; text: "music_note"; size: parent.width * 0.34; color: win.c1 }
        }
        ShaderEffect {
            id: sh
            anchors.fill: parent
            fragmentShader: "onda.frag.qsb"
            property matrix4x4 b0: win.m[0]
            property matrix4x4 b1: win.m[1]
            property matrix4x4 b2: win.m[2]
            property matrix4x4 b3: win.m[3]
            property matrix4x4 b4: win.m[4]
            property matrix4x4 b5: win.m[5]
            property color c1: win.c1
            property color c2: win.c2
            property vector2d tam: Qt.vector2d(width, height)
            property real n: Math.max(8, Math.min(96, win.o.n))
            property real estilo: ["barras", "espejo", "puntos", "linea", "onda", "anillo", "orbita", "franja"].indexOf(win.o.estilo)
            property real hueco: win.o.hueco
            property real redondo: win.o.redondo
            property real piso: win.o.piso
            property real origen: ["abajo", "arriba", "centro"].indexOf(win.o.origen)
            property real gana: win.o.gana
            property real realce: ["parejo", "graves", "voces", "agudos"].indexOf(win.o.realce)
            property real fase: win.fase
            property real grueso: win.o.grueso
            property real amp: win.amp
            onStatusChanged: if (status === ShaderEffect.Error) { console.warn("orbita: el visualizador no es compatible con esta gráfica"); visible = false; }
        }
    }
}
