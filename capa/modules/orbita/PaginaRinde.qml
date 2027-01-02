import QtQuick
import QtQuick.Layouts
import qs.services
import qs.components

// Personalizar › Rendimiento
ColumnLayout {
    id: page
    spacing: 14
    GridLayout {
        Layout.fillWidth: true
        columns: page.width > 620 ? 3 : 1; columnSpacing: 12; rowSpacing: 12
        Repeater {
            model: Orbita.rindes
            Ficha {
                id: r
                required property var modelData
                on: Orbita.vivo.rinde === modelData.v; hover: ra.containsMouse
                Layout.fillWidth: true; Layout.preferredWidth: 1; implicitHeight: page.width > 620 ? 168 : rc.implicitHeight + 36
                ColumnLayout {
                    id: rc
                    x: 18; y: 18; width: parent.width - 36; spacing: 8
                    RowLayout { Layout.fillWidth: true
                        Icon { text: r.modelData.i; size: 28; fill: 1; color: Theme.fg }
                        Item { Layout.fillWidth: true }
                        Icon { visible: r.on; text: "check_circle"; size: 20; fill: 1; color: Theme.fg } }
                    Txt { text: r.modelData.t; font.weight: Font.Bold; font.pixelSize: 18 }
                    Txt { Layout.fillWidth: true; text: r.modelData.s; color: Theme.fgMuted; font.pixelSize: 13; wrapMode: Text.WordWrap }
                }
                MouseArea { id: ra; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: Orbita.usaRinde(r.modelData.v) }
            }
        }
    }
    Ficha {
        Layout.fillWidth: true; implicitHeight: q.implicitHeight + 36
        ColumnLayout {
            id: q
            x: 20; y: 18; width: parent.width - 40; spacing: 10
            Txt { text: I18n.t("Lo que ya se cuida solo"); font.weight: Font.DemiBold; font.pixelSize: 15 }
            Repeater {
                model: [I18n.t("Con una ventana maximizada, en pantalla completa o jugando, el visualizador se cierra y los relojes paran."),
                        I18n.t("Con batería, el visualizador baja a 15 cuadros por segundo."), I18n.t("Dos segundos de silencio bastan para que el visualizador se duerma.")]
                RowLayout { required property var modelData; Layout.fillWidth: true; spacing: 10
                    Icon { Layout.alignment: Qt.AlignTop; text: "check"; size: 17; color: Theme.fg }
                    Txt { Layout.fillWidth: true; text: modelData; color: Theme.fgMuted; wrapMode: Text.WordWrap } }
            }
        }
    }
    Ficha {
        Layout.fillWidth: true; implicitHeight: nv.implicitHeight + 36
        visible: (Settings.appearance.snow ?? "off") !== "off"
        ColumnLayout { id: nv; x: 20; y: 18; width: parent.width - 40
            Interruptor { t: I18n.t("Nieve"); s: I18n.t("Vuelve a dibujar toda la pantalla mientras cae. Apagarla es lo que más alivia a un equipo modesto."); on: true; onCambia: Settings.set("appearance", "snow", "off") } }
    }
}
