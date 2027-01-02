import QtQuick
import Quickshell.Widgets
import qs.services

// Un escritorio en miniatura: tu fondo con los widgets de una disposición en su lugar
ClippingRectangle {
    id: m
    property var l: []
    property bool barras: false
    property bool foto: true
    readonly property real k: width / 1360
    radius: 18
    color: "#0c0c0d"
    Image { anchors.fill: parent; source: m.foto && Settings.appearance.wallpaper && Settings.appearance.wallpaper !== "quantum:live" ? Settings.stillUrl(Settings.appearance.wallpaper) : ""; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 520; opacity: 0.85 }
    component Pieza: Rectangle { color: Qt.rgba(1, 1, 1, 0.22); border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.5) }
    Repeater {
        model: m.l
        Pieza {
            required property var modelData
            readonly property var t: Orbita.tipo(modelData.type)
            readonly property real aw: Math.min(m.width, (modelData.w ?? t.w) * m.k)
            readonly property real ah: Math.min(m.height, (modelData.h ?? t.h) * m.k)
            width: aw; height: ah; radius: Math.min(height, width) * 0.16
            x: (modelData.x ?? 0.5) * (m.width - aw)
            y: (m.barras ? m.height * 0.07 : 0) + (modelData.y ?? 0.5) * (m.height * (m.barras ? 0.81 : 1) - ah)
            Row {       // el visualizador se reconoce por sus barras
                visible: parent.modelData.type === "cava"
                anchors { bottom: parent.bottom; horizontalCenter: parent.horizontalCenter; margins: 2 }
                spacing: Math.max(1, parent.width * 0.03)
                Repeater { model: [0.4, 0.8, 0.55, 1, 0.65, 0.9, 0.35, 0.7]; Rectangle { required property real modelData; anchors.bottom: parent.bottom; width: Math.max(1, m.width * 0.011); height: Math.max(2, (parent.parent.height - 5) * modelData); radius: 1; color: "white" } }
            }
        }
    }
    Pieza { visible: m.barras; anchors.horizontalCenter: parent.horizontalCenter; y: m.height * 0.02; width: m.width * 0.13; height: m.height * 0.05; radius: height / 2 }
    Pieza { visible: m.barras; x: m.width * 0.73; y: m.height * 0.02; width: m.width * 0.26; height: m.height * 0.05; radius: height / 2 }
    Pieza { visible: m.barras; anchors.horizontalCenter: parent.horizontalCenter; y: m.height * 0.90; width: m.width * 0.34; height: m.height * 0.08; radius: height / 2 }
}
