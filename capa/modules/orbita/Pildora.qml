import QtQuick
import qs.services
import qs.components

Rectangle {
    id: p
    property string text: ""
    property string icon: ""
    property bool on: false
    property bool fuerte: false
    property bool vale: true
    signal clicked
    implicitWidth: fila.implicitWidth + 28; implicitHeight: 36; radius: 18
    opacity: vale ? 1 : 0.4
    readonly property color tinta: on || fuerte ? (Theme.dark ? "#101012" : "#ffffff") : Theme.fg
    color: on || fuerte ? Theme.alpha(Theme.fg, a.containsMouse ? 0.86 : 0.95) : Theme.alpha(Theme.fg, a.containsMouse ? 0.17 : 0.08)
    scale: a.pressed ? 0.96 : 1
    Behavior on color { ColorAnimation { duration: 130 * Theme.animMult } }
    Behavior on scale { NumberAnimation { duration: 90 * Theme.animMult } }
    Row {
        id: fila
        anchors.centerIn: parent; spacing: 7
        Icon { visible: p.icon !== ""; anchors.verticalCenter: parent.verticalCenter; text: p.icon; size: 17; color: p.tinta }
        Txt { visible: p.text !== ""; anchors.verticalCenter: parent.verticalCenter; text: p.text; color: p.tinta; font.weight: Font.DemiBold; font.pixelSize: 13 }
    }
    MouseArea { id: a; anchors.fill: parent; enabled: p.vale; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: p.clicked() }
}
