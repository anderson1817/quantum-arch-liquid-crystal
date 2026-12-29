import QtQuick
import QtQuick.Layouts
import qs.services
import qs.components

// La portada de Personalizar con Cristal: una tarjeta por sección, con tu fondo y un dibujo de lo que cambia
GridLayout {
    id: root
    signal go(string id)
    columns: width > 640 ? 3 : 2
    columnSpacing: 12; rowSpacing: 12
    readonly property string wall: Settings.appearance.wallpaper && Settings.appearance.wallpaper !== "quantum:live" ? Settings.stillUrl(Settings.appearance.wallpaper) : ""

    Repeater {
        model: [
            { id: "cristal", t: I18n.t("Cristal"), s: I18n.t("Vidrio, animación y fluidez"), d: "vidrio" },
            { id: "styles", t: I18n.t("Estilos"), s: I18n.t("Cristal activo"), d: "ventana" },
            { id: "colors", t: I18n.t("Fondo y colores"), s: Settings.appearance.dynamicColors ? I18n.t("Colores del fondo") : I18n.t("Acento propio"), d: "" },
            { id: "bar", t: I18n.t("Barra de tareas"), s: I18n.t("Dock abajo"), d: "dock" },
            { id: "launcher", t: I18n.t("Menú Inicio"), s: Cristal.estilos.find(e => e.v === Cristal.val("menu", "estilo"))?.t ?? "", d: "menu" },
            { id: "isla", t: I18n.t("Isla"), s: I18n.t("Música y avisos"), d: "isla" },
            { id: "cursors", t: I18n.t("Cursores"), s: String(Settings.mouse.cursorTheme).replace(/[-_]/g, " "), d: "cursor" },
            { id: "windows", t: I18n.t("Ventanas"), s: I18n.t("Esquinas, botones y bordes"), d: "ventana" },
            { id: "lock", t: I18n.t("Pantalla de bloqueo"), s: I18n.t("Hora y tarjetas"), d: "hora" }
        ]
        Carta {
            id: t
            required property var modelData
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            implicitHeight: 146 + 8 + 56
            hover: a.containsMouse
            scale: a.pressed ? 0.98 : 1
            Behavior on scale { NumberAnimation { duration: 100 * Theme.animMult } }
            Rectangle {
                id: arte
                x: 8; y: 8; width: parent.width - 16; height: 146; radius: 18
                color: Qt.rgba(0, 0, 0, 0.25)
                Fotito { anchors.fill: parent; visible: t.modelData.d !== "cursor"; source: root.wall }
                component Pieza: Rectangle { color: Qt.rgba(1, 1, 1, 0.30); border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.55); radius: 9 }
                Pieza { visible: t.modelData.d === "dock"; anchors.horizontalCenter: parent.horizontalCenter; y: parent.height - 24; width: parent.width * 0.44; height: 15 }
                Pieza { visible: ["ventana", "menu"].includes(t.modelData.d); x: parent.width * (t.modelData.d === "menu" ? 0.30 : 0.24); y: parent.height * 0.18; width: parent.width - 2 * x; height: parent.height * (t.modelData.d === "menu" ? 0.62 : 0.56); radius: 12 }
                Pieza { visible: t.modelData.d === "isla"; anchors.horizontalCenter: parent.horizontalCenter; y: 8; width: parent.width * 0.28; height: 14 }
                Pieza { visible: t.modelData.d === "vidrio"; x: 14; y: 14; width: 64; height: 64; radius: 18 }
                Pieza { visible: t.modelData.d === "vidrio"; x: parent.width - 110; y: 40; width: 96; height: 44; radius: 22 }
                Pieza { visible: t.modelData.d === "vidrio"; anchors.horizontalCenter: parent.horizontalCenter; y: parent.height - 40; width: parent.width * 0.7; height: 26; radius: 13 }
                Txt { visible: t.modelData.d === "hora"; anchors.centerIn: parent; text: Qt.formatTime(new Date(), Settings.clock.format24h ? "HH:mm" : "h:mm"); font.pixelSize: 38; font.weight: Font.DemiBold; color: "white" }
                Row {
                    visible: t.modelData.d === "cursor"
                    anchors.centerIn: parent
                    spacing: 22
                    Icon { text: "arrow_selector_tool"; size: 28; fill: 1; color: Theme.fg }
                    Icon { text: "drag_pan"; size: 28; color: Theme.fg }
                    Icon { text: "progress_activity"; size: 28; color: Theme.fg }
                }
            }
            Column {
                x: 16; y: 162; width: parent.width - 32
                spacing: 1
                Txt { width: parent.width; text: t.modelData.t; font.weight: Font.DemiBold }
                Txt { width: parent.width; text: t.modelData.s; color: Theme.fgMuted; font.pixelSize: Theme.textSmall + 1 }
            }
            MouseArea { id: a; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: { if (t.modelData.id === "isla") { Cristal.zona = "isla"; root.go("cristal"); } else root.go(t.modelData.id); } }
        }
    }
}
