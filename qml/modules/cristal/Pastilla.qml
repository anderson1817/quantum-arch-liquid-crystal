import QtQuick
import qs.services
import qs.components

// Botón de vidrio para elegir entre pocos
Carta {
    id: root
    property string text: ""
    property bool mark: false      // tiene ajustes propios
    property bool accent: false
    signal clicked
    implicitWidth: t.implicitWidth + 32
    implicitHeight: 36
    radius: height / 2
    hover: a.containsMouse
    color: accent ? (hover ? Qt.lighter(Glass.accent, 1.06) : Glass.accent) : osc ? Qt.rgba(1, 1, 1, on ? 0.20 : hover ? 0.16 : 0.075) : Theme.alpha(Theme.fg, on ? 0.15 : hover ? 0.12 : 0.055)
    scale: a.pressed ? 0.96 : 1
    Behavior on scale { NumberAnimation { duration: 100 * Theme.animMult } }
    Txt { id: t; anchors.centerIn: parent; text: root.text; font.weight: Font.DemiBold; font.pixelSize: Theme.textSmall + 1; color: root.accent ? Glass.accentInk : Theme.fg }
    Rectangle { visible: root.mark; width: 6; height: 6; radius: 3; color: Glass.accent; anchors { right: parent.right; top: parent.top; margins: 7 } }
    MouseArea { id: a; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.clicked() }
}
