import QtQuick
import QtQuick.Layouts
import qs.services
import qs.components

// El menú lateral de Personalizar, por grupos
ColumnLayout {
    id: n
    required property var win
    spacing: 2
    readonly property var grupos: [
        { t: "", l: ["home"] },
        { t: I18n.t("Apariencia"), l: ["cristal", "styles", "colors", "vivo", "cursors"] },
        { t: I18n.t("Escritorio"), l: ["disposiciones", "desktop", "bar", "launcher", "windows", "lock"] },
        { t: I18n.t("Sistema"), l: ["rinde", "profile", "modes", "display", "sounds", "input", "printers"] }]
    readonly property var todas: [{ id: "home", t: I18n.t("Inicio"), i: "home" }].concat(win.pages)
    // una página que agregue una versión futura de Quantum no se pierde: va al último grupo
    readonly property var lista: {
        const v = [], ya = {};
        for (const g of grupos) { const p = g.l.map(id => todas.find(o => o.id === id)).filter(o => o); if (!p.length) continue; if (g.t) v.push({ cab: g.t }); for (const o of p) { ya[o.id] = true; v.push(o); } }
        return v.concat(todas.filter(o => !ya[o.id]));
    }
    Repeater {
        model: n.lista
        Item {
            id: f
            required property var modelData
            readonly property bool cab: !!modelData.cab
            readonly property bool on: !cab && n.win.current === modelData.id
            Layout.fillWidth: true
            implicitHeight: cab ? 32 : 36
            Txt { visible: f.cab; x: 14; y: 12; text: f.modelData.cab ?? ""; color: Theme.fgMuted; font.pixelSize: 11; font.weight: Font.DemiBold; opacity: 0.8 }
            Rectangle {
                visible: !f.cab
                anchors.fill: parent; radius: 18
                color: Theme.alpha(Theme.fg, f.on ? 0.94 : a.containsMouse ? 0.10 : 0)
                Behavior on color { ColorAnimation { duration: 130 * Theme.animMult } }
            }
            readonly property color tinta: on ? (Theme.dark ? "#101012" : "#ffffff") : Theme.fg
            Icon { visible: !f.cab; x: 14; anchors.verticalCenter: parent.verticalCenter; text: f.modelData.i ?? ""; size: 18; fill: f.on ? 1 : 0; color: f.tinta }
            Txt { visible: !f.cab; x: 42; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 50; elide: Text.ElideRight; text: f.modelData.t ?? ""; font.pixelSize: 13; font.weight: f.on ? Font.DemiBold : Font.Medium; color: f.tinta }
            MouseArea { id: a; anchors.fill: parent; enabled: !f.cab; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: n.win.go(f.modelData.id) }
        }
    }
}
