import QtQuick
import QtQuick.Layouts
import qs.services
import qs.components

// Una fila con su explicación y su interruptor
RowLayout {
    id: f
    property string t: ""
    property string s: ""
    property bool on: false
    signal cambia(bool v)
    Layout.fillWidth: true
    spacing: 16
    ColumnLayout {
        Layout.fillWidth: true; spacing: 2
        Txt { Layout.fillWidth: true; text: f.t; font.weight: Font.DemiBold; font.pixelSize: 15; wrapMode: Text.WordWrap }
        Txt { Layout.fillWidth: true; visible: f.s !== ""; text: f.s; color: Theme.fgMuted; font.pixelSize: 13; wrapMode: Text.WordWrap }
    }
    Rectangle {
        implicitWidth: 50; implicitHeight: 28; radius: 14
        color: Theme.alpha(Theme.fg, f.on ? 0.94 : 0.16)
        Behavior on color { ColorAnimation { duration: 150 * Theme.animMult } }
        Rectangle { y: 4; x: f.on ? 26 : 4; width: 20; height: 20; radius: 10; color: f.on ? (Theme.dark ? "#101012" : "#ffffff") : Theme.fg
            Behavior on x { NumberAnimation { duration: 180 * Theme.animMult; easing.type: Easing.OutCubic } } }
        MouseArea { anchors.fill: parent; anchors.margins: -6; cursorShape: Qt.PointingHandCursor; onClicked: f.cambia(!f.on) }
    }
}
