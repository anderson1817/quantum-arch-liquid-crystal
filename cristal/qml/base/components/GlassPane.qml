import QtQuick
import QtQuick.Effects
import qs.services

// Una lámina de vidrio: el trozo del fondo (ya desenfocado) que queda detrás, el tinte y los
// filos. offX/offY = posición de la lámina en la pantalla. kind: bar | panel | deck.
Item {
    id: root

    property string kind: "bar"
    property real radius: 14
    property real offX: 0
    property real offY: 0
    property real screenW: Glass.screenW
    property real screenH: Glass.screenH
    readonly property bool ready: img.status === Image.Ready
    readonly property color tint: kind === "deck" ? Glass.deckTint : kind === "panel" ? Glass.panelTint : Glass.tint

    // sin fondo (en vivo o cargando): el mismo color, casi opaco
    Rectangle {
        anchors.fill: parent
        visible: !root.ready
        radius: root.radius
        color: Theme.alpha(root.tint, 0.92)
    }
    Item {
        anchors.fill: parent
        visible: root.ready
        clip: true
        layer.enabled: root.ready && root.radius > 0
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: shape
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }
        Image {
            id: img
            x: -root.offX
            y: -root.offY
            width: root.screenW
            height: root.screenH
            source: root.visible ? Glass.wall : ""
            sourceSize: Glass.raw ? Qt.size(48, 27) : undefined
            asynchronous: true
            retainWhileLoading: true
            smooth: true
        }
        Rectangle { anchors.fill: parent; color: root.tint; Behavior on color { ColorAnimation { duration: 180 } } }
        // luz que entra por arriba
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                GradientStop { position: 0; color: root.kind === "deck" ? Glass.deckShine : Glass.shine }
                GradientStop { position: 0.5; color: "transparent" }
            }
        }
    }
    Rectangle { id: shape; anchors.fill: parent; radius: root.radius; visible: false; layer.enabled: root.ready && root.radius > 0; layer.smooth: true }

    // filo exterior oscuro (separa del fondo claro) e interior claro
    Rectangle {
        visible: root.radius > 0
        anchors.fill: parent
        radius: root.radius
        color: "transparent"
        border.width: 1
        border.color: Qt.rgba(0, 0, 0, 0.30)
    }
    Rectangle {
        visible: root.radius > 0
        anchors.fill: parent
        anchors.margins: 1
        radius: Math.max(0, root.radius - 1)
        color: "transparent"
        border.width: 1
        border.color: root.kind === "deck" ? Glass.deckRim : Glass.rim
    }
}
