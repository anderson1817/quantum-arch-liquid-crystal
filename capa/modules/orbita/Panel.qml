import QtQuick
import QtQuick.Effects
import Quickshell.Widgets
import qs.services

// Vidrio de la capa: tu fondo ya desenfocado (una sola vez), neutro, con el filo de luz arriba a la izquierda.
Item {
    id: p
    property real radio: 24
    property real px: 0                          // dónde está en la pantalla, para que el fondo calce
    property real py: 0
    property real pw: 1360
    property real ph: 768
    property real oscuro: 0.56
    property bool vivo: true
    ClippingRectangle {
        anchors.fill: parent; radius: p.radio
        color: Theme.dark ? "#0c0c0d" : "#f2f2f3"
        Image {
            x: -p.px; y: -p.py; width: p.pw; height: p.ph
            source: p.vivo ? Settings.stillUrl(Settings.appearance.wallpaper) : ""
            fillMode: Image.PreserveAspectCrop
            sourceSize.width: 320
            asynchronous: true
            layer.enabled: true
            layer.effect: MultiEffect { blurEnabled: true; blur: 1.0; blurMax: 48; saturation: 0.15 }
        }
        Rectangle { anchors.fill: parent; color: Theme.dark ? Qt.rgba(0.045, 0.045, 0.05, p.oscuro) : Qt.rgba(1, 1, 1, p.oscuro) }
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                GradientStop { position: 0; color: Qt.rgba(1, 1, 1, 0.09) }
                GradientStop { position: 0.45; color: Qt.rgba(1, 1, 1, 0.015) }
                GradientStop { position: 1; color: Qt.rgba(1, 1, 1, 0.045) }
            }
        }
    }
    Rectangle { anchors.fill: parent; radius: p.radio; color: "transparent"; border.width: 1; border.color: Theme.dark ? Qt.rgba(1, 1, 1, 0.17) : Qt.rgba(0, 0, 0, 0.12) }
}
