import QtQuick
import QtQuick.Layouts
import QtQuick.Dialogs
import qs.services
import qs.components

// Personalizar › Widgets y disposiciones: elegir, guardar, compartir
ColumnLayout {
    id: page
    spacing: 14
    RowLayout {
        Layout.fillWidth: true; spacing: 18
        Mini { l: Orbita.lista; barras: true; Layout.preferredWidth: Math.min(360, page.width * 0.48); implicitHeight: Layout.preferredWidth * 768 / 1360 }
        ColumnLayout {
            Layout.fillWidth: true; spacing: 10
            Txt { text: I18n.t("Tu escritorio ahora"); font.weight: Font.Bold; font.pixelSize: 17 }
            Txt { Layout.fillWidth: true; text: Orbita.lista.length + (Orbita.lista.length === 1 ? I18n.t(" widget. ") : I18n.t(" widgets. ")) + I18n.t("En el editor los mueves, los estiras y cambias su estilo; todo se puede deshacer."); color: Theme.fgMuted; wrapMode: Text.WordWrap }
            Flow { Layout.fillWidth: true; spacing: 8
                Pildora { text: I18n.t("Editar widgets"); icon: "edit"; fuerte: true; onClicked: { Shell.personalizeOpen = false; abre.start(); } }
                Pildora { text: I18n.t("Guardar"); icon: "bookmark_add"; vale: Orbita.lista.length > 0; onClicked: Orbita.guardaMia() }
                Pildora { text: I18n.t("Exportar"); icon: "upload"; vale: Orbita.lista.length > 0; onClicked: Orbita.exporta(I18n.t("Mi escritorio"), Orbita.lista) }
                Pildora { text: I18n.t("Importar"); icon: "download"; onClicked: elige.open() }
                Pildora { text: I18n.t("Deshacer"); icon: "undo"; vale: Orbita.atras.length > 0; onClicked: Orbita.deshace() } }
            Txt { Layout.fillWidth: true; visible: Orbita.dicho !== ""; text: Orbita.dicho; color: Orbita.mal ? Theme.error : Theme.fg; font.weight: Font.Medium; wrapMode: Text.WordWrap }
        }
    }
    // el editor se abre cuando la ventana ya se fue
    Timer { id: abre; interval: 1; onTriggered: Orbita.abreEditor() }
    FileDialog { id: elige; title: I18n.t("Elige una disposición"); nameFilters: [I18n.t("Disposiciones (*.json)")]; onAccepted: Orbita.importa(decodeURIComponent(selectedFile.toString().replace(/^file:\/\//, ""))) }

    component Cuadro: Ficha {
        id: c
        property var d
        property int mia: -1
        Layout.fillWidth: true; Layout.preferredWidth: 1; implicitHeight: mi.height + 54
        hover: ca.containsMouse
        Mini { id: mi; x: 8; y: 8; width: parent.width - 16; height: width * 768 / 1360; l: c.d.l; radius: 17 }
        MouseArea { id: ca; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: Orbita.usa(c.d.l) }
        Txt { x: 16; anchors.bottom: parent.bottom; anchors.bottomMargin: 14; width: parent.width - (c.mia >= 0 ? 96 : 30); text: c.d.t; font.weight: Font.DemiBold; elide: Text.ElideRight }
        Row {
            visible: c.mia >= 0
            anchors { right: parent.right; bottom: parent.bottom; margins: 7 }
            Repeater { model: [["upload", () => Orbita.exporta(c.d.t, c.d.l)], ["delete", () => Orbita.borraMia(c.mia)]]
                Rectangle { required property var modelData; width: 32; height: 32; radius: 16; color: Theme.alpha(Theme.fg, ba.containsMouse ? 0.16 : 0); Icon { anchors.centerIn: parent; text: modelData[0]; size: 17; color: Theme.fg } MouseArea { id: ba; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: modelData[1]() } } }
        }
    }
    Txt { Layout.topMargin: 6; text: I18n.t("Disposiciones"); font.weight: Font.Bold; font.pixelSize: 17 }
    GridLayout {
        Layout.fillWidth: true; columns: page.width > 620 ? 4 : 2; columnSpacing: 12; rowSpacing: 12
        Repeater { model: Orbita.disposiciones; Cuadro { required property var modelData; d: modelData } }
    }
    Txt { visible: Orbita.mias.length > 0; Layout.topMargin: 6; text: I18n.t("Guardadas por ti"); font.weight: Font.Bold; font.pixelSize: 17 }
    GridLayout {
        visible: Orbita.mias.length > 0
        Layout.fillWidth: true; columns: page.width > 620 ? 4 : 2; columnSpacing: 12; rowSpacing: 12
        Repeater { model: Orbita.mias; Cuadro { required property var modelData; required property int index; d: modelData; mia: index } }
        Repeater { model: Math.max(0, (page.width > 620 ? 4 : 2) - Orbita.mias.length); Item { Layout.fillWidth: true; Layout.preferredWidth: 1 } }
    }
}
