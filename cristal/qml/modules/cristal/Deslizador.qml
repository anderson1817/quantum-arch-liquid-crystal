import QtQuick
import QtQuick.Layouts
import qs.services
import qs.components

// Un control deslizante con su nombre y su valor. Avisa mientras se mueve.
ColumnLayout {
    id: root
    property string title: ""
    property string valor: ""
    property real from: 0
    property real to: 1
    property real step: 1
    property real value: 0
    signal moved(real v)
    Layout.fillWidth: true
    Layout.preferredWidth: 1        // todas del mismo ancho
    spacing: 0

    RowLayout {
        Layout.fillWidth: true
        Txt { Layout.fillWidth: true; text: root.title; font.weight: Font.DemiBold }
        Txt { text: root.valor; color: Theme.fgMuted; font.pixelSize: Theme.textSmall + 1 }
    }
    Item {
        id: riel
        Layout.fillWidth: true
        implicitHeight: 30
        property real k: Math.max(0, Math.min(1, (root.value - root.from) / (root.to - root.from)))
        function pon(x: real): void {
            const r = root.from + Math.max(0, Math.min(1, (x - 14) / Math.max(1, width - 28))) * (root.to - root.from);
            const v = Math.round(r / root.step) * root.step;
            if (Math.abs(v - root.value) > root.step * 0.4) root.moved(v);
        }
        Rectangle { y: 12; width: parent.width; height: 6; radius: 3; color: Theme.alpha(Theme.fg, 0.24) }
        Rectangle { y: 12; width: perilla.x + 14; height: 6; radius: 3; color: Theme.alpha(Theme.fg, 0.34) }
        Rectangle {
            id: perilla
            x: riel.k * (riel.width - 28)
            y: 6; width: 28; height: 18; radius: 9
            color: "#F5F8FA"
            border.width: 1; border.color: Qt.rgba(0, 0, 0, 0.18)
            scale: toca.pressed ? 1.14 : toca.containsMouse ? 1.06 : 1
            Behavior on scale { NumberAnimation { duration: 120 * Theme.animMult } }
        }
        MouseArea {
            id: toca
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            preventStealing: true
            onPressed: e => riel.pon(e.x)
            onPositionChanged: e => { if (pressed) riel.pon(e.x); }
        }
    }
}
