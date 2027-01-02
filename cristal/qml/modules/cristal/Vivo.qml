import QtQuick
import QtQuick.Layouts
import qs.services
import qs.components

// Los controles del vidrio, para todo o para un solo menú: cambia en vivo
GridLayout {
    id: root
    property string zona: "todo"
    property bool todos: false        // también la refracción
    Layout.fillWidth: true
    columns: width > 560 && !todos ? 3 : 2
    columnSpacing: 28; rowSpacing: 10
    Deslizador { title: I18n.t("Desenfoque"); from: 2; to: 40; value: Cristal.val(root.zona, "px"); valor: Math.round(value) + " px"; onMoved: v => Cristal.pon(root.zona, "px", v) }
    Deslizador {
        readonly property real real_: Cristal.val(root.zona, "tinte")
        title: I18n.t("Tinte"); from: 0; to: 0.9; step: 0.01
        value: real_ < 0 ? Cristal.tinteAuto : real_
        valor: (real_ < 0 ? I18n.t("Automático, ") : "") + Math.round(value * 100) + " %"
        onMoved: v => Cristal.pon(root.zona, "tinte", v)
    }
    Deslizador { title: I18n.t("Brillo del borde"); from: 0; to: 1; step: 0.01; value: Cristal.val(root.zona, "borde"); valor: Math.round(value * 100) + " %"; onMoved: v => Cristal.pon(root.zona, "borde", v) }
    Deslizador { visible: root.todos; title: I18n.t("Refracción del filo"); from: 0; to: 2; step: 0.05; value: Cristal.val(root.zona, "lente"); valor: Math.round(value * 100) + " %"; onMoved: v => Cristal.pon(root.zona, "lente", v) }
    RowLayout {
        visible: root.todos
        Layout.columnSpan: 2
        Layout.fillWidth: true
        spacing: 8
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 1
            Txt { text: I18n.t("Lente"); font.weight: Font.DemiBold }
            Txt { Layout.fillWidth: true; color: Theme.fgMuted; font.pixelSize: Theme.textSmall; wrapMode: Text.WordWrap; text: I18n.t("La de Soluz es más ancha, separa los colores en el filo y convierte los botones en gotas.") }
        }
        Repeater {
            model: [{ v: false, t: I18n.t("Cristal") }, { v: true, t: I18n.t("Soluz") }]
            Pastilla { required property var modelData; text: modelData.t; on: Cristal.val(root.zona, "soluz") === modelData.v; onClicked: Cristal.pon(root.zona, "soluz", modelData.v) }
        }
    }
}
