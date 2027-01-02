import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import qs.services
import qs.components

// La barra para editar los widgets y el cuadro del que está elegido.
PanelWindow {
    id: win
    screen: Wm.firstScreen
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "quantum-editor-widgets"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive
    exclusionMode: ExclusionMode.Normal
    anchors { top: true; bottom: true; left: true; right: true }
    color: "transparent"
    property string abre: ""                     // agregar | orden
    readonly property var e: Orbita.elegido
    readonly property var g: e ? Orbita.geo[e.id] ?? null : null
    readonly property bool onda: e?.type === "cava"
    readonly property var o: e ? Object.assign({}, onda ? Orbita.ondaBase : {}, e.opts ?? {}) : ({})
    function op(c: var): void { Orbita.opcion(e.id, c); }
    mask: Region { item: barra; Region { item: lista.visible ? lista : null } Region { item: cuadro.visible ? cuadro : null } }

    Item {
        focus: true
        Component.onCompleted: forceActiveFocus()
        Keys.onPressed: k => {
            const c = k.modifiers & Qt.ControlModifier;
            if (k.key === Qt.Key_Escape) { if (win.abre) win.abre = ""; else if (Orbita.sel) Orbita.sel = ""; else Orbita.edita = false; }
            else if (c && k.key === Qt.Key_Z) { if (k.modifiers & Qt.ShiftModifier) Orbita.rehace(); else Orbita.deshace(); }
            else if (c && k.key === Qt.Key_Y) Orbita.rehace();
            else if (c && k.key === Qt.Key_D && win.e) Orbita.duplica(win.e.id);
            else if (k.key === Qt.Key_Delete && win.e) Orbita.borra(win.e.id);
            else return;
            k.accepted = true;
        }
    }

    component Boton: Rectangle {
        id: b
        property string i: ""
        property string t: ""
        property bool on: false
        property bool puede: true
        signal toca
        implicitWidth: t ? f.implicitWidth + 24 : 34; implicitHeight: 34; radius: 17
        opacity: puede ? 1 : 0.35
        color: on ? Theme.fg : ma.containsMouse && puede ? Theme.alpha(Theme.fg, 0.16) : Theme.alpha(Theme.fg, t ? 0.08 : 0)
        Row {
            id: f; anchors.centerIn: parent; spacing: 6
            Icon { anchors.verticalCenter: parent.verticalCenter; visible: !!b.i; text: b.i; size: 18; color: b.on ? Theme.surface : Theme.fg }
            Txt { anchors.verticalCenter: parent.verticalCenter; visible: !!b.t; text: b.t; color: b.on ? Theme.surface : Theme.fg; font.weight: Font.DemiBold; font.pixelSize: 13 }
        }
        MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; enabled: b.puede; cursorShape: Qt.PointingHandCursor; onClicked: b.toca() }
    }
    // barra para arrastrar: mientras la mueves se ve, y se guarda al soltar
    component Desliza: ColumnLayout {
        id: d
        property string t: ""
        property real v: 0
        property real a: 0
        property real hasta: 1
        property real paso: 0.05
        property string u: ""
        signal pon(real v)
        property real vivo: v
        onVChanged: if (!dm.pressed) vivo = v
        Layout.fillWidth: true; spacing: 3
        RowLayout { Txt { Layout.fillWidth: true; text: d.t; color: Theme.fgMuted; font.pixelSize: 12 } Txt { text: (d.paso < 1 ? Math.round(d.vivo * 100) + "%" : Math.round(d.vivo)) + d.u; font.pixelSize: 12; font.weight: Font.DemiBold } }
        Rectangle {
            id: via
            Layout.fillWidth: true; implicitHeight: 14; radius: 7; color: Theme.alpha(Theme.fg, 0.12)
            Rectangle { width: Math.max(14, parent.width * (d.vivo - d.a) / (d.hasta - d.a)); height: 14; radius: 7; color: Theme.fg }
            MouseArea {
                id: dm; anchors.fill: parent; anchors.margins: -5; cursorShape: Qt.PointingHandCursor; preventStealing: true
                function en(x: real): real { const k = Math.max(0, Math.min(1, (x - 5) / via.width)); return Math.round((d.a + k * (d.hasta - d.a)) / d.paso) * d.paso; }
                onPressed: e => d.vivo = en(e.x)
                onPositionChanged: e => { if (pressed) d.vivo = en(e.x); }
                onReleased: d.pon(d.vivo)
            }
        }
    }
    component Elige: Flow {
        id: el
        property var ops: []
        property string v: ""
        signal pon(string v)
        Layout.fillWidth: true; spacing: 5
        Repeater { model: el.ops; Boton { required property var modelData; i: modelData.i ?? ""; t: modelData.t; on: el.v === modelData.v; implicitHeight: 30; onToca: el.pon(modelData.v) } }
    }
    component Tonos: Flow {
        id: tn
        property string v: ""
        property bool igual: false
        signal pon(string v)
        Layout.fillWidth: true; spacing: 6
        Repeater {
            model: (tn.igual ? ["igual"] : []).concat(["auto", "blanco", "acento", "caratula", "#8fd3ff", "#a8ecd4", "#cfc0ff", "#ff9dc0", "#ffb27a", "#ff6b5e"])
            Rectangle {
                id: to
                required property string modelData
                readonly property var n: ({ auto: I18n.t("Auto"), igual: I18n.t("Igual"), acento: I18n.t("Del fondo"), caratula: I18n.t("Carátula") })[modelData] ?? ""
                width: n ? tt.implicitWidth + 20 : 26; height: 26; radius: 13
                color: n ? Theme.alpha(Theme.fg, 0.1) : modelData === "blanco" ? "white" : modelData
                border.width: tn.v === modelData ? 2 : 0; border.color: Theme.primary
                Txt { id: tt; anchors.centerIn: parent; text: to.n; font.pixelSize: 12; font.weight: Font.DemiBold }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: tn.pon(to.modelData) }
            }
        }
    }

    // ------------------------------------------------------------ barra
    Item {
        id: barra
        anchors.horizontalCenter: parent.horizontalCenter
        y: 10; width: fila.implicitWidth + 20; height: 50
        Panel { anchors.fill: parent; radio: 25; px: barra.x; py: barra.y; pw: win.width; ph: win.height; oscuro: 0.72 }
        Row {
            id: fila
            anchors.centerIn: parent; spacing: 6
            Boton { i: "add"; t: I18n.t("Agregar"); on: win.abre === "agregar"; onToca: win.abre = win.abre === "agregar" ? "" : "agregar" }
            Boton { i: "dashboard"; t: I18n.t("Disposiciones"); on: win.abre === "orden"; onToca: win.abre = win.abre === "orden" ? "" : "orden" }
            Boton { i: "undo"; puede: Orbita.atras.length > 0; onToca: Orbita.deshace() }
            Boton { i: "redo"; puede: Orbita.delante.length > 0; onToca: Orbita.rehace() }
            Boton { i: "check"; t: I18n.t("Listo"); on: true; onToca: Orbita.edita = false }
        }
    }
    Item {
        id: lista
        visible: win.abre !== ""
        anchors.horizontalCenter: parent.horizontalCenter
        y: 68; width: 430; height: cl.implicitHeight + 28
        Panel { anchors.fill: parent; radio: 24; px: lista.x; py: lista.y; pw: win.width; ph: win.height; oscuro: 0.72 }
        MouseArea { anchors.fill: parent }
        ColumnLayout {
            id: cl
            x: 14; y: 14; width: parent.width - 28; spacing: 8
            Flow {
                Layout.fillWidth: true; spacing: 6
                Repeater { model: win.abre === "agregar" ? Orbita.tipos : []; Boton { required property var modelData; i: modelData.i; t: modelData.t; onToca: { Orbita.agrega(modelData.type, 0.5, 0.45); win.abre = ""; } } }
                Repeater { model: win.abre === "orden" ? Orbita.disposiciones : []; Boton { required property var modelData; i: modelData.i; t: modelData.t; onToca: { Orbita.usa(modelData.l); win.abre = ""; } } }
            }
            Flow {
                visible: win.abre === "orden"
                Layout.fillWidth: true; spacing: 6
                Repeater {
                    model: win.abre === "orden" ? Orbita.mias : []
                    Row { id: mr; required property var modelData; required property int index
                          Boton { i: "bookmark"; t: mr.modelData.t; onToca: { Orbita.usa(mr.modelData.l); win.abre = ""; } } Boton { i: "close"; onToca: Orbita.borraMia(mr.index) } }
                }
                Boton { i: "bookmark_add"; t: I18n.t("Guardar la actual"); puede: Orbita.lista.length > 0; onToca: Orbita.guardaMia() }
            }
            Txt { visible: win.abre === "orden"; Layout.fillWidth: true; wrapMode: Text.Wrap; text: I18n.t("Una disposición cambia los widgets que tienes ahora. Puedes deshacerlo."); color: Theme.fgMuted; font.pixelSize: 12 }
        }
    }

    // ------------------------------------------------------------ el widget elegido
    Item {
        id: cuadro
        visible: win.e !== null && Orbita.mueve === ""
        width: 292; height: Math.min(win.height - 20, co.implicitHeight + 28)
        // del lado contrario al widget, para no taparlo
        x: win.g && win.g.x + win.g.w / 2 > win.width / 2 ? 10 : win.width - width - 10
        y: Math.max(10, Math.min(win.height - height - 10, (win.g?.y ?? 0)))
        Panel { anchors.fill: parent; radio: 24; px: cuadro.x; py: cuadro.y; pw: win.width; ph: win.height; oscuro: 0.74 }
        MouseArea { anchors.fill: parent }
        Flickable {
            anchors.fill: parent; anchors.margins: 14
            contentHeight: co.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds
            ColumnLayout {
                id: co
                width: parent.width; spacing: 9
                RowLayout {
                    spacing: 2
                    Txt { Layout.fillWidth: true; text: win.e ? Orbita.tipo(win.e.type).t : ""; font.weight: Font.Bold; font.pixelSize: 16 }
                    Boton { i: "content_copy"; onToca: Orbita.duplica(win.e.id) }
                    Boton { i: win.e?.locked ? "lock" : "lock_open"; onToca: Orbita.cambia(win.e.id, { locked: !(win.e.locked ?? false) }) }
                    Boton { i: "flip_to_front"; onToca: Orbita.frente(win.e.id) }
                    Boton { i: "flip_to_back"; onToca: Orbita.fondo(win.e.id) }
                    Boton { i: "delete"; onToca: Orbita.borra(win.e.id) }
                }
                Txt { text: win.g ? Math.round(win.g.w) + " × " + Math.round(win.g.h) : ""; color: Theme.fgMuted; font.pixelSize: 12 }

                // reloj
                Elige { visible: win.e?.type === "clock"; ops: [{ v: "orbital", t: I18n.t("Orbital") }, { v: "digital", t: I18n.t("Digital") }]; v: win.o.estilo ?? "orbital"; onPon: v => win.op({ estilo: v }) }
                // de todos menos el visualizador
                ColumnLayout {
                    visible: win.e !== null && !win.onda; Layout.fillWidth: true; spacing: 9
                    Elige { ops: [{ v: "si", t: I18n.t("Con vidrio") }, { v: "no", t: I18n.t("Sin fondo") }]; v: (win.o.vidrio ?? true) ? "si" : "no"; onPon: v => win.op({ vidrio: v === "si" }) }
                    Elige { ops: [{ v: "normal", t: I18n.t("Texto neutro") }, { v: "acento", t: I18n.t("Del fondo") }]; v: win.o.tono ?? "normal"; onPon: v => win.op({ tono: v }) }
                    Desliza { t: I18n.t("Oscuridad del vidrio"); v: win.o.oscuro ?? 0.56; a: 0.1; hasta: 0.95; onPon: v => win.op({ oscuro: v }) }
                    Desliza { t: I18n.t("Esquinas"); v: win.o.radio ?? 26; a: 0; hasta: 60; paso: 2; u: " px"; onPon: v => win.op({ radio: v }) }
                    Desliza { t: I18n.t("Opacidad"); v: win.o.opaco ?? 1; a: 0.2; hasta: 1; onPon: v => win.op({ opaco: v }) }
                }
                // visualizador
                ColumnLayout {
                    visible: win.onda; Layout.fillWidth: true; spacing: 9
                    Elige { ops: Orbita.ondas; v: win.o.estilo ?? ""; onPon: v => win.op({ estilo: v }) }
                    RowLayout {
                        spacing: 5
                        Repeater { model: 3; Boton { required property int index; t: I18n.t("Preset ") + (index + 1); implicitHeight: 30; onToca: win.op(Orbita.ondaPresets[win.o.estilo][index]) } }
                    }
                    Txt { text: I18n.t("Color"); color: Theme.fgMuted; font.pixelSize: 12 }
                    Tonos { v: win.o.color ?? ""; onPon: v => win.op({ color: v }) }
                    Txt { text: I18n.t("Degradado hacia"); color: Theme.fgMuted; font.pixelSize: 12 }
                    Tonos { igual: true; v: win.o.color2 ?? ""; onPon: v => win.op({ color2: v }) }
                    Desliza { t: I18n.t("Barras"); v: win.o.n ?? 32; a: 8; hasta: 96; paso: 2; onPon: v => win.op({ n: v }) }
                    Desliza { t: I18n.t("Sensibilidad"); v: win.o.gana ?? 1; a: 0.3; hasta: 2; onPon: v => win.op({ gana: v }) }
                    Desliza { t: I18n.t("Suavizado"); v: (win.o.calma ?? 70) / 100; a: 0.2; hasta: 0.95; onPon: v => win.op({ calma: Math.round(v * 100) }) }
                    Desliza { visible: !["linea", "onda", "orbita"].includes(win.o.estilo); t: I18n.t("Separación"); v: win.o.hueco ?? 0.35; a: 0; hasta: 0.85; onPon: v => win.op({ hueco: v }) }
                    Desliza { visible: ["barras", "espejo", "anillo", "franja"].includes(win.o.estilo); t: I18n.t("Puntas redondas"); v: win.o.redondo ?? 1; a: 0; hasta: 1; onPon: v => win.op({ redondo: v }) }
                    Desliza { visible: ["linea", "onda", "orbita"].includes(win.o.estilo); t: I18n.t("Grosor"); v: win.o.grueso ?? 3; a: 1; hasta: 10; paso: 1; u: " px"; onPon: v => win.op({ grueso: v }) }
                    Desliza { t: I18n.t("Altura mínima"); v: win.o.piso ?? 2; a: 0; hasta: 16; paso: 1; u: " px"; onPon: v => win.op({ piso: v }) }
                    Desliza { t: I18n.t("Opacidad"); v: win.o.opaco ?? 1; a: 0.1; hasta: 1; onPon: v => win.op({ opaco: v }) }
                    Desliza { visible: win.o.estilo !== "franja"; t: I18n.t("Giro"); v: win.o.giro ?? 0; a: 0; hasta: 345; paso: 15; u: "°"; onPon: v => win.op({ giro: v }) }
                    Elige { visible: ["barras", "franja"].includes(win.o.estilo); ops: [{ v: "abajo", t: I18n.t("Abajo") }, { v: "arriba", t: I18n.t("Arriba") }, { v: "centro", t: I18n.t("Centro") }]; v: win.o.origen ?? ""; onPon: v => win.op({ origen: v }) }
                    Elige { ops: [{ v: "parejo", t: I18n.t("Parejo") }, { v: "graves", t: I18n.t("Graves") }, { v: "voces", t: I18n.t("Voces") }, { v: "agudos", t: I18n.t("Agudos") }]; v: win.o.realce ?? ""; onPon: v => win.op({ realce: v }) }
                    Elige { ops: [{ v: "15", t: "15 FPS" }, { v: "30", t: "30 FPS" }, { v: "60", t: "60 FPS" }]; v: String(win.o.fps ?? 30); onPon: v => win.op({ fps: +v }) }
                }
            }
        }
    }
}
