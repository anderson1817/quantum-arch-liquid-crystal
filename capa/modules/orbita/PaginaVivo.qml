import QtQuick
import QtQuick.Layouts
import QtQuick.Dialogs
import Quickshell
import Quickshell.Widgets
import qs.services
import qs.components

// Personalizar › Fondo vivo: desenfoque con ventanas, fondo según la hora y letra de canciones
ColumnLayout {
    id: page
    spacing: 14
    Ficha {
        Layout.fillWidth: true; implicitHeight: b.implicitHeight + 36
        ColumnLayout {
            id: b
            x: 20; y: 18; width: parent.width - 40; spacing: 14
            Interruptor { t: I18n.t("Desenfocar el fondo con ventanas abiertas"); s: I18n.t("El fondo se suaviza al abrir una ventana y vuelve a verse nítido cuando queda el escritorio solo."); on: Orbita.vivo.borroso; onCambia: v => Orbita.pon_({ borroso: v }) }
            RowLayout {
                visible: Orbita.vivo.borroso
                Layout.fillWidth: true; spacing: 8
                Txt { Layout.fillWidth: true; text: I18n.t("Cuánto se oscurece"); color: Theme.fgMuted }
                Repeater { model: [{ v: 0, t: I18n.t("Nada") }, { v: 0.15, t: I18n.t("Poco") }, { v: 0.25, t: I18n.t("Medio") }, { v: 0.45, t: I18n.t("Mucho") }]
                    Pildora { required property var modelData; text: modelData.t; on: Math.abs(Orbita.vivo.velo - modelData.v) < 0.03; onClicked: Orbita.pon_({ velo: modelData.v }) } }
            }
        }
    }
    Ficha {
        Layout.fillWidth: true; implicitHeight: h.implicitHeight + 36
        ColumnLayout {
            id: h
            x: 20; y: 18; width: parent.width - 40; spacing: 14
            Interruptor { t: I18n.t("Cambiar el fondo según la hora"); s: I18n.t("Elige un fondo para cada parte del día. Si pones otro a mano, se respeta hasta la siguiente."); on: Orbita.vivo.hora; onCambia: v => Orbita.pon_({ hora: v }) }
            GridLayout {
                visible: Orbita.vivo.hora
                Layout.fillWidth: true
                columns: page.width > 620 ? 4 : 2; columnSpacing: 12; rowSpacing: 12
                Repeater {
                    model: [{ t: I18n.t("Madrugada"), s: "0:00 – 6:00", i: "bedtime" }, { t: I18n.t("Mañana"), s: "6:00 – 12:00", i: "wb_twilight" }, { t: I18n.t("Tarde"), s: "12:00 – 19:00", i: "sunny" }, { t: I18n.t("Noche"), s: "19:00 – 24:00", i: "dark_mode" }]
                    ColumnLayout {
                        id: fr
                        required property var modelData
                        required property int index
                        readonly property string p: Orbita.vivo.franjas[index]
                        Layout.fillWidth: true; Layout.preferredWidth: 1; spacing: 8
                        ClippingRectangle {
                            Layout.fillWidth: true; implicitHeight: width * 9 / 16; radius: 16
                            color: Theme.alpha(Theme.fg, 0.07)
                            Image { anchors.fill: parent; source: fr.p ? Settings.stillUrl(fr.p) : ""; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 420 }
                            Icon { visible: !fr.p; anchors.centerIn: parent; text: "add_photo_alternate"; size: 26; color: Theme.fgMuted }
                            Rectangle { visible: fr.index === Orbita.franja; anchors { right: parent.right; top: parent.top; margins: 8 } width: ah.implicitWidth + 16; height: 22; radius: 11; color: "#e6ffffff"; Txt { id: ah; anchors.centerIn: parent; text: I18n.t("Ahora"); color: "#101012"; font.pixelSize: 11; font.weight: Font.Bold } }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: { elige.i = fr.index; elige.open(); } }
                        }
                        RowLayout {
                            Layout.fillWidth: true; spacing: 8
                            Icon { text: fr.modelData.i; size: 18; color: Theme.fg }
                            ColumnLayout { Layout.fillWidth: true; spacing: 0
                                Txt { Layout.fillWidth: true; text: fr.modelData.t; font.weight: Font.DemiBold; elide: Text.ElideRight }
                                Txt { Layout.fillWidth: true; text: fr.modelData.s; color: Theme.fgMuted; font.pixelSize: 12; elide: Text.ElideRight } }
                        }
                        Pildora { Layout.fillWidth: true; text: fr.p === Settings.appearance.wallpaper && fr.p !== "" ? I18n.t("Quitar") : I18n.t("Usar el de ahora"); onClicked: Orbita.ponFranja(fr.index, Settings.appearance.wallpaper) }
                    }
                }
            }
        }
    }
    FileDialog { id: elige; property int i: 0; title: I18n.t("Elige un fondo"); nameFilters: [I18n.t("Imágenes (*.png *.jpg *.jpeg *.webp)")]
        onAccepted: { const p = decodeURIComponent(selectedFile.toString().replace(/^file:\/\//, "")); if (Orbita.vivo.franjas[i] !== p) Orbita.ponFranja(i, p); if (i === Orbita.franja) Settings.set("appearance", "wallpaper", p); } }
    Ficha {
        Layout.fillWidth: true; implicitHeight: le.implicitHeight + 36
        ColumnLayout {
            id: le
            x: 20; y: 18; width: parent.width - 40; spacing: 14
            Interruptor { t: I18n.t("Letra de canciones"); s: I18n.t("Busca la letra en lrclib.net enviando solo el título y el artista. Se pide únicamente mientras la estás mirando: en el widget Letra o en la pestaña Música del tablero."); on: Orbita.vivo.letra; onCambia: v => Orbita.pon_({ letra: v }) }
            Pildora { visible: Orbita.vivo.letra && !Orbita.lista.some(o => o.type === "letra"); text: I18n.t("Poner el widget Letra"); icon: "lyrics"; onClicked: Orbita.agrega("letra", -1, -1) }
        }
    }
}
