import QtQuick
import QtQuick.Layouts
import qs.services
import qs.components

// La portada de Personalizar: tu escritorio en vivo, lo que más se cambia a un toque, y el resto por tarjetas
ColumnLayout {
    id: root
    signal go(string id)
    spacing: 14
    readonly property bool ancho: width > 660
    component Cara: Loader { property string que: ""; source: "../orbita/" + que + ".qml" }
    component Opcion: Pastilla { implicitHeight: 34 }

    Carta {
        Layout.fillWidth: true
        implicitHeight: hero.implicitHeight + 28
        RowLayout {
            id: hero
            x: 14; y: 14; width: parent.width - 28; spacing: 22
            Cara {
                que: "Mini"
                Layout.preferredWidth: root.ancho ? Math.min(430, root.width * 0.5) : root.width * 0.42
                Layout.preferredHeight: Layout.preferredWidth * 768 / 1360
                onLoaded: { item.barras = true; item.l = Qt.binding(() => Orbita.lista); }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.go("disposiciones") }
            }
            ColumnLayout {
                Layout.fillWidth: true; Layout.alignment: Qt.AlignVCenter
                spacing: 11
                Txt { text: I18n.t("Modo"); color: Theme.fgMuted; font.pixelSize: 12; font.weight: Font.DemiBold }
                Row { spacing: 8
                    Opcion { text: I18n.t("Oscuro"); on: Settings.appearance.mode === "dark"; onClicked: Settings.set("appearance", "mode", "dark") }
                    Opcion { text: I18n.t("Claro"); on: Settings.appearance.mode === "light"; onClicked: Settings.set("appearance", "mode", "light") } }
                Txt { text: I18n.t("Color de acento"); color: Theme.fgMuted; font.pixelSize: 12; font.weight: Font.DemiBold }
                Flow { Layout.fillWidth: true; spacing: 8
                    Opcion { text: I18n.t("Del fondo"); on: Settings.appearance.dynamicColors; onClicked: Settings.set("appearance", "dynamicColors", true) }
                    Repeater {
                        model: ["#E8EAED", "#4FD8FF", "#3B82F6", "#22C58B", "#FFB547", "#FF4F7B", "#B14DFF"]
                        Rectangle {
                            id: pt
                            required property string modelData
                            readonly property bool on: !Settings.appearance.dynamicColors && String(Settings.appearance.accent).toUpperCase() === modelData
                            width: 34; height: 34; radius: 17; color: "transparent"; border.width: on ? 2 : 0; border.color: Theme.fg
                            Rectangle { anchors.centerIn: parent; width: 24; height: 24; radius: 12; color: pt.modelData; border.width: 1; border.color: Theme.alpha(Theme.fg, 0.22); scale: pa.containsMouse ? 1.1 : 1; Behavior on scale { NumberAnimation { duration: 110 * Theme.animMult } } }
                            MouseArea { id: pa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: Settings.setMany({ appearance: { dynamicColors: false, accent: pt.modelData } }) }
                        }
                    }
                }
                Txt { text: I18n.t("Rendimiento"); color: Theme.fgMuted; font.pixelSize: 12; font.weight: Font.DemiBold }
                Row { spacing: 8; Repeater { model: Orbita.rindes; Opcion { required property var modelData; text: modelData.t; on: Orbita.vivo.rinde === modelData.v; onClicked: Orbita.usaRinde(modelData.v) } } }
            }
        }
    }

    GridLayout {
        Layout.fillWidth: true
        columns: root.ancho ? 3 : 2; columnSpacing: 12; rowSpacing: 12
        Repeater {
            model: [
                { id: "cristal", i: "water_drop", t: I18n.t("Cristal"), s: I18n.t("Vidrio, animación y fluidez") },
                { id: "colors", i: "wallpaper", t: I18n.t("Fondo y colores"), s: Settings.appearance.dynamicColors ? I18n.t("Colores del fondo") : I18n.t("Acento propio") },
                { id: "vivo", i: "motion_photos_on", t: I18n.t("Fondo vivo y letra"), s: [Orbita.vivo.borroso ? I18n.t("Desenfoque") : "", Orbita.vivo.hora ? I18n.t("Según la hora") : "", Orbita.vivo.letra ? I18n.t("Letra") : ""].filter(x => x).join(" · ") || I18n.t("Apagado") },
                { id: "disposiciones", i: "dashboard_customize", t: I18n.t("Widgets"), s: Orbita.lista.length + I18n.t(" en el escritorio") },
                { id: "launcher", i: "apps", t: I18n.t("Menú Inicio"), s: Cristal.estilos.find(e => e.v === Cristal.val("menu", "estilo"))?.t ?? "" },
                { id: "bar", i: "dock_to_bottom", t: I18n.t("Barra de tareas"), s: I18n.t("Dock abajo") },
                { id: "isla", i: "toggle_on", t: I18n.t("Isla"), s: I18n.t("Música y avisos") },
                { id: "lock", i: "lock", t: I18n.t("Pantalla de bloqueo"), s: I18n.t("Hora y tarjetas") },
                { id: "cursors", i: "arrow_selector_tool", t: I18n.t("Cursores"), s: String(Settings.mouse.cursorTheme).replace(/[-_]/g, " ") },
                { id: "styles", i: "auto_awesome", t: I18n.t("Estilos"), s: I18n.t("Todo de una vez") },
                { id: "windows", i: "web_asset", t: I18n.t("Ventanas"), s: I18n.t("Esquinas, botones y bordes") },
                { id: "display", i: "brightness_6", t: I18n.t("Pantalla"), s: Settings.display.nightLight ? I18n.t("Luz nocturna encendida") : I18n.t("Brillo y luz nocturna") }
            ]
            Carta {
                id: t
                required property var modelData
                Layout.fillWidth: true; Layout.preferredWidth: 1
                implicitHeight: 72; radius: 22
                hover: a.containsMouse
                scale: a.pressed ? 0.98 : 1
                Behavior on scale { NumberAnimation { duration: 100 * Theme.animMult } }
                Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 44; height: 44; radius: 22; color: Theme.alpha(Theme.fg, 0.10); Icon { anchors.centerIn: parent; text: t.modelData.i; size: 22; color: Theme.fg } }
                Column {
                    x: 70; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 84; spacing: 2
                    Txt { width: parent.width; text: t.modelData.t; font.weight: Font.DemiBold; elide: Text.ElideRight }
                    Txt { width: parent.width; text: t.modelData.s; color: Theme.fgMuted; font.pixelSize: 12; elide: Text.ElideRight }
                }
                MouseArea { id: a; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                            onClicked: { if (t.modelData.id === "isla") { Cristal.zona = "isla"; root.go("cristal"); } else root.go(t.modelData.id); } }
            }
        }
    }
}
