import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.SystemTray
import Quickshell.Wayland
import Quickshell.Widgets
import qs.services
import qs.components

// Las apps en segundo plano, debajo del Tux de Cristal. El clic derecho muestra su menú aquí mismo, en vidrio.
PanelWindow {
    id: win
    function hidden(i): bool { return [i.id, i.title, i.icon].some(s => String(s ?? "").toLowerCase().includes("blueman")); }
    readonly property var items: SystemTray.items.values.filter(i => !hidden(i))
    // el menú abierto: [menú de la app, submenú, …]
    property var path: []
    property string who: ""
    function close(): void { Cristal.trayOpen = false; }

    screen: Wm.screen
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "quantum-bandeja"
    exclusionMode: ExclusionMode.Ignore
    anchors { top: true; left: true; right: true; bottom: true }
    color: "transparent"
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onPressed: win.close() }

    QsMenuOpener { id: opener; menu: win.path.length ? win.path[win.path.length - 1] : null }

    Item {
        id: card
        property string tip: ""
        x: win.width - width - 12
        y: 58
        width: Math.max(win.path.length ? 264 : 232, icons.implicitWidth + 28)
        height: col.implicitHeight + 24
        // lo que hay detrás de verdad (lo copia Cristal al tocar el Tux); si no llegó, tu fondo
        readonly property var ve: Cristal.trayVe
        GlassPane { visible: !card.ve; anchors.fill: parent; kind: "panel"; radius: 26; offX: card.x; offY: card.y; screenW: win.width; screenH: win.height }
        ClippingRectangle {
            visible: !!card.ve
            anchors.fill: parent
            radius: 26
            color: Theme.alpha(Theme.surface, 0.9)
            Image { x: (card.ve?.x ?? 0) - card.x; y: (card.ve?.y ?? 0) - card.y; width: card.ve?.w ?? 0; height: card.ve?.h ?? 0; source: card.ve?.f ?? ""; cache: false; smooth: true }
            Rectangle { anchors.fill: parent; color: card.ve?.tinte ?? "transparent" }
            Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: Qt.rgba(1, 1, 1, Glass.dark ? 0.10 : 0.2) } GradientStop { position: 0.5; color: "transparent" } } }
        }
        Rectangle { visible: !!card.ve; anchors.fill: parent; radius: 26; color: "transparent"; border.width: 1; border.color: Qt.rgba(1, 1, 1, Glass.dark ? 0.36 : 0.75) }
        MouseArea { anchors.fill: parent }
        opacity: 0
        Component.onCompleted: opacity = 1
        Behavior on opacity { NumberAnimation { duration: 90 * Theme.animMult } }

        ColumnLayout {
            id: col
            x: 12; y: 12
            width: card.width - 24
            spacing: 6
            RowLayout {
                id: icons
                Layout.alignment: Qt.AlignHCenter
                spacing: 6
                Repeater {
                    model: ScriptModel { values: win.items }
                    MouseArea {
                        id: item
                        required property SystemTrayItem modelData
                        implicitWidth: 40
                        implicitHeight: 40
                        acceptedButtons: Qt.LeftButton | Qt.RightButton
                        cursorShape: Qt.PointingHandCursor
                        hoverEnabled: true
                        readonly property string name: modelData.tooltipTitle || modelData.title || modelData.id
                        readonly property bool lit: win.path.length > 0 && win.path[0] === modelData.menu
                        onContainsMouseChanged: card.tip = containsMouse ? name : ""
                        onClicked: e => {
                            if (e.button === Qt.RightButton || modelData.onlyMenu) {
                                if (!modelData.hasMenu) return;
                                win.who = name;
                                win.path = lit ? [] : [modelData.menu];
                            } else {
                                modelData.activate();
                                win.close();
                            }
                        }
                        Rectangle { anchors.fill: parent; radius: 15; color: Theme.alpha(Glass.ink, item.lit ? 0.22 : item.containsMouse ? 0.16 : 0.07) }
                        IconImage { anchors.centerIn: parent; implicitSize: 22; source: Icons.src(item.modelData.icon, "") }
                    }
                }
            }
            Txt {
                Layout.fillWidth: true
                visible: win.path.length === 0
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                text: win.items.length === 0 ? I18n.t("Sin apps en segundo plano") : (card.tip || I18n.t("Segundo plano"))
                font.pixelSize: Theme.textSmall
                color: Glass.muted
            }
            // ---- el menú de la app
            component Row_: Rectangle {
                id: rw
                property string label: ""
                property string lead: ""
                property bool more: false
                property bool strong: false
                signal hit
                Layout.fillWidth: true
                implicitHeight: 34
                radius: 13
                color: rwm.containsMouse && enabled ? Theme.alpha(Glass.ink, 0.14) : "transparent"
                opacity: enabled ? 1 : 0.45
                Icon { x: 10; anchors.verticalCenter: parent.verticalCenter; visible: rw.lead !== ""; text: rw.lead; size: 17; color: rw.lead === "check" ? Glass.accent : Glass.ink }
                Txt { x: rw.lead !== "" ? 34 : 12; width: parent.width - x - (rw.more ? 30 : 10); anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; textFormat: Text.PlainText; text: rw.label; color: Glass.ink; font.pixelSize: 13; font.weight: rw.strong ? Font.DemiBold : Font.Normal }
                Icon { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; visible: rw.more; text: "chevron_right"; size: 17; color: Glass.muted }
                MouseArea { id: rwm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: rw.hit() }
            }
            Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: Theme.alpha(Glass.ink, 0.14); visible: win.path.length > 0 }
            Row_ { visible: win.path.length > 1; lead: "chevron_left"; label: I18n.t("Volver"); strong: true; onHit: win.path = win.path.slice(0, -1) }
            Flickable {
                Layout.fillWidth: true
                visible: win.path.length > 0
                implicitHeight: Math.min(entries.implicitHeight, win.height - 260)
                contentHeight: entries.implicitHeight
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ColumnLayout {
                    id: entries
                    width: parent.width
                    spacing: 1
                    Repeater {
                        model: opener.children
                        Loader {
                            id: en
                            required property var modelData
                            Layout.fillWidth: true
                            sourceComponent: modelData.isSeparator ? sep : line
                            Component { id: sep; Item { implicitHeight: 9; Rectangle { anchors.centerIn: parent; width: parent.width - 16; height: 1; color: Theme.alpha(Glass.ink, 0.14) } } }
                            Component {
                                id: line
                                Row_ {
                                    enabled: en.modelData.enabled
                                    label: String(en.modelData.text ?? "").replace(/_(?=\S)/, "")
                                    lead: en.modelData.buttonType !== QsMenuButtonType.None && en.modelData.checkState === Qt.Checked ? "check" : ""
                                    more: en.modelData.hasChildren
                                    onHit: if (en.modelData.hasChildren) win.path = win.path.concat([en.modelData]); else { en.modelData.triggered(); win.close(); }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
