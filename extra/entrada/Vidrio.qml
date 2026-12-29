import QtQuick
import QtQuick.Effects

// Una pieza de vidrio: el fondo ya desenfocado, recortado a su forma, con tinte, luz de arriba y filo.
Item {
    id: v
    property real radius: 34
    property color tint: "#A0101820"
    property url backdrop
    property Item stage                 // la escena completa

    RectangularShadow { anchors.fill: parent; anchors.topMargin: 6; radius: v.radius; blur: 26; color: "#50000000" }
    Item {
        id: back
        anchors.fill: parent
        clip: true
        visible: false
        layer.enabled: true
        Image {
            x: -v.offX; y: -v.offY
            width: v.stage ? v.stage.width : 1
            height: v.stage ? v.stage.height : 1
            source: v.backdrop
            fillMode: Image.PreserveAspectCrop
            smooth: true
        }
        Rectangle { anchors.fill: parent; color: v.tint }
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                GradientStop { position: 0; color: "#26FFFFFF" }
                GradientStop { position: .5; color: "#05FFFFFF" }
                GradientStop { position: 1; color: "#00FFFFFF" }
            }
        }
    }
    property real offX: 0
    property real offY: 0
    Rectangle { id: shape; anchors.fill: parent; radius: v.radius; visible: false; layer.enabled: true; layer.smooth: true }
    MultiEffect { anchors.fill: parent; source: back; maskEnabled: true; maskSource: shape; maskThresholdMin: .5; maskSpreadAtMin: 1 }
    Rectangle { anchors.fill: parent; radius: v.radius; color: "transparent"; border.width: 1; border.color: "#5CFFFFFF"; antialiasing: true }
    Rectangle { anchors.fill: parent; anchors.margins: 1; radius: v.radius - 1; color: "transparent"; border.width: 1; border.color: "#17FFFFFF"; antialiasing: true }
}
