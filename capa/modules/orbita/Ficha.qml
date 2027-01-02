import QtQuick
import qs.services

// Tarjeta de las páginas de la capa: un velo de luz y su filo
Rectangle {
    property bool on: false
    property bool hover: false
    radius: 24
    color: Theme.dark ? Qt.rgba(1, 1, 1, on ? 0.17 : hover ? 0.12 : 0.065) : Theme.alpha(Theme.fg, on ? 0.14 : hover ? 0.10 : 0.05)
    border.width: 1
    border.color: on ? Theme.alpha(Theme.fg, 0.42) : Theme.alpha(Theme.fg, 0.10)
    Behavior on color { ColorAnimation { duration: 140 * Theme.animMult } }
}
