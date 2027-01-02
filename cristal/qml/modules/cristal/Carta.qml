import QtQuick
import qs.services

// La tarjeta del diseño: un velo claro, una línea de luz arriba y un anillo casi invisible
Rectangle {
    id: root
    property bool on: false
    property bool hover: false
    readonly property bool osc: Theme.dark
    radius: 24
    color: osc ? Qt.rgba(1, 1, 1, on ? 0.20 : hover ? 0.16 : 0.075) : Theme.alpha(Theme.fg, on ? 0.15 : hover ? 0.12 : 0.055)
    border.width: 1
    border.color: osc ? Qt.rgba(1, 1, 1, on ? 0.24 : 0.10) : Theme.alpha(Theme.fg, on ? 0.20 : 0.08)
    Behavior on color { ColorAnimation { duration: 160 * Theme.animMult } }
    Rectangle {
        x: root.radius * 0.7; width: parent.width - 2 * x; height: 1
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: "transparent" }
            GradientStop { position: 0.18; color: Qt.rgba(1, 1, 1, root.on ? 0.42 : root.osc ? 0.18 : 0.6) }
            GradientStop { position: 0.82; color: Qt.rgba(1, 1, 1, root.on ? 0.42 : root.osc ? 0.18 : 0.6) }
            GradientStop { position: 1; color: "transparent" }
        }
    }
}
