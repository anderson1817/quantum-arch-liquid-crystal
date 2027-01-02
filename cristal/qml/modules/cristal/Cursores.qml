import QtQuick
import QtQuick.Layouts
import Quickshell.Widgets
import qs.services
import qs.components

// Los cursores como tarjetas, sobre tu fondo: se ve cómo quedan de verdad. Tocar uno lo pone en todo el sistema.
GridLayout {
    id: root
    property var themes: []
    signal borra(string id)
    Layout.fillWidth: true
    columns: width > 620 ? 3 : 2
    columnSpacing: 12; rowSpacing: 12
    readonly property var notas: ({ "Cristal": I18n.t("Vidrio claro"), "Cristal-Noche": I18n.t("Vidrio ahumado"), "Cristal-Aqua": I18n.t("Vidrio de agua"), "Cristal-Minimo": I18n.t("Solo el filo"),
        "Cristal-Gota": I18n.t("Una gota que apunta"), "Cristal-Lavanda": I18n.t("Vidrio violeta"), "Cristal-Brasa": I18n.t("Ámbar y coral") })
    readonly property var orden: Object.keys(notas)
    function puesto(id: string): int { const i = orden.indexOf(id); return i < 0 ? 99 : i; }

    Repeater {
        model: root.themes.slice().sort((a, b) => root.puesto(a.id) - root.puesto(b.id) || String(a.name).localeCompare(String(b.name)))
        Carta {
            id: t
            required property var modelData
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            implicitHeight: 172
            on: Settings.mouse.cursorTheme === modelData.id
            hover: a.containsMouse
            scale: a.pressed ? 0.98 : 1
            Behavior on scale { NumberAnimation { duration: 100 * Theme.animMult } }
            MouseArea { id: a; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: Settings.set("mouse", "cursorTheme", t.modelData.id) }
            ClippingRectangle {
                x: 8; y: 8; width: parent.width - 16; height: 106; radius: 18
                color: Theme.surfaceHigh
                // mitad tu fondo, mitad blanco: se nota si se pierde en alguno
                Image { width: parent.width; height: parent.height / 2; source: Settings.appearance.wallpaper && Settings.appearance.wallpaper !== "quantum:live" ? Settings.stillUrl(Settings.appearance.wallpaper) : ""; sourceSize: Qt.size(480, 270); fillMode: Image.PreserveAspectCrop; asynchronous: true }
                Rectangle { y: parent.height / 2; width: parent.width; height: parent.height / 2; color: "#EEF1F5" }
                Repeater {
                    model: 2
                    Image {
                        required property int index
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: index * parent.height / 2 + (parent.height / 2 - height) / 2
                        source: t.modelData.preview ? "file://" + t.modelData.preview : ""
                        fillMode: Image.PreserveAspectFit
                        width: parent.width - 30; height: 38
                        smooth: true; mipmap: true
                    }
                }
            }
            Txt { x: 16; y: 121; width: parent.width - 32; text: t.modelData.name; font.weight: Font.DemiBold }
            Txt { x: 16; y: 141; width: parent.width - 32; text: root.notas[t.modelData.id] ?? (t.modelData.user ? I18n.t("Lo agregaste tú") : I18n.t("Del sistema")); color: Theme.fgMuted; font.pixelSize: Theme.textSmall + 1 }
            Rectangle {
                visible: t.modelData.user && root.puesto(t.modelData.id) === 99 && (a.containsMouse || b.containsMouse)
                anchors { right: parent.right; rightMargin: 12; bottom: parent.bottom; bottomMargin: 14 }
                width: 30; height: 30; radius: 15
                color: b.containsMouse ? Theme.error : Theme.alpha(Theme.fg, 0.14)
                Icon { anchors.centerIn: parent; text: "delete"; size: 16; color: b.containsMouse ? "white" : Theme.fg }
                MouseArea { id: b; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.borra(t.modelData.id) }
            }
        }
    }
}
