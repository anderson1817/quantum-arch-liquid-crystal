import QtQuick
import QtQuick.Layouts
import Quickshell.Widgets
import qs.services
import qs.components

// Personalizar › Cristal: vidrio, animación y fluidez, para todo a la vez o menú por menú.
ColumnLayout {
    id: page
    spacing: 14
    readonly property string zona: Cristal.zona
    readonly property var zonas: Cristal.zonas
    readonly property var esta: zonas.find(z => z.v === zona) ?? zonas[0]
    readonly property bool panel: !["barra", "dock", "isla"].includes(zona)
    signal go(string id)

    Txt { visible: !Cristal.on; Layout.fillWidth: true; wrapMode: Text.WordWrap; color: Theme.fgMuted
          text: I18n.t("Cristal no está dibujando ahora mismo. Funciona con la forma Caelestial y la barra de tareas abajo.") }

    // ------------------------------------------------------------ de un toque
    GridLayout {
        Layout.fillWidth: true
        columns: page.width > 900 ? 5 : page.width > 520 ? 3 : 2
        columnSpacing: 12; rowSpacing: 12
        Repeater {
            model: Cristal.recetas
            Carta {
                id: rec
                required property var modelData
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                implicitHeight: 72
                on: Cristal.receta === modelData.v
                hover: ra.containsMouse
                scale: ra.pressed ? 0.97 : 1
                Behavior on scale { NumberAnimation { duration: 100 * Theme.animMult } }
                ColumnLayout {
                    anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: 18 }
                    spacing: 2
                    Txt { Layout.fillWidth: true; text: rec.modelData.t; font.weight: Font.DemiBold; font.pixelSize: Theme.textNormal + 1 }
                    Txt { Layout.fillWidth: true; text: rec.modelData.s; color: Theme.fgMuted; font.pixelSize: Theme.textSmall }
                }
                MouseArea { id: ra; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: Cristal.usa(rec.modelData.v) }
            }
        }
    }

    // ------------------------------------------------------------ qué se ajusta
    Txt { Layout.topMargin: 6; text: I18n.t("¿Qué quieres ajustar?"); font.weight: Font.DemiBold; font.pixelSize: Theme.textNormal + 2 }
    Flow {
        Layout.fillWidth: true
        spacing: 8
        Repeater {
            model: page.zonas
            Pastilla {
                required property var modelData
                text: modelData.t
                on: page.zona === modelData.v
                mark: !!Cristal.aj.por[modelData.v]
                onClicked: Cristal.zona = modelData.v
            }
        }
    }

    // ------------------------------------------------------------ vidrio
    Carta {
        Layout.fillWidth: true
        implicitHeight: vid.implicitHeight + 34
        ColumnLayout {
            id: vid
            x: 20; y: 17; width: parent.width - 40
            spacing: 12
            RowLayout {
                Layout.fillWidth: true
                spacing: 10
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 1
                    Txt { text: page.zona === "todo" ? I18n.t("Vidrio de todo") : I18n.t("Vidrio: ") + page.esta.t; font.weight: Font.DemiBold; font.pixelSize: Theme.textNormal + 1 }
                    Txt { Layout.fillWidth: true; color: Theme.fgMuted; font.pixelSize: Theme.textSmall; wrapMode: Text.WordWrap
                          text: page.zona === "todo" ? I18n.t("Vale para todos los menús, salvo los que tengan ajuste propio (llevan un punto).")
                              : Cristal.aj.por[page.zona] ? I18n.t("Este menú tiene su propio ajuste.") : I18n.t("Usa lo mismo que Todo. Al mover algo, pasa a tener lo suyo.") }
                }
                Pastilla { visible: Cristal.val(page.zona, "tinte") >= 0; text: I18n.t("Tinte automático"); onClicked: Cristal.pon(page.zona, "tinte", -1) }
                Pastilla { visible: page.zona !== "todo" && !!Cristal.aj.por[page.zona]; text: I18n.t("Igual que Todo"); onClicked: Cristal.suelta(page.zona) }
                Pastilla { visible: page.zona === "todo" && Object.keys(Cristal.aj.por).length > 0; text: I18n.t("Igualar todos"); onClicked: Cristal.iguala() }
            }
            Vivo { zona: page.zona; todos: true }
        }
    }

    // ------------------------------------------------------------ movimiento
    Carta {
        Layout.fillWidth: true
        implicitHeight: mov.implicitHeight + 34
        RowLayout {
            id: mov
            x: 20; y: 17; width: parent.width - 40
            spacing: 24
            ColumnLayout {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                spacing: 12
                Txt { text: I18n.t("Animación"); font.weight: Font.DemiBold; font.pixelSize: Theme.textNormal + 1 }
                Flow {
                    visible: page.panel
                    Layout.fillWidth: true
                    spacing: 8
                    Repeater {
                        model: Cristal.estilos
                        Pastilla { required property var modelData; text: modelData.t; on: Cristal.val(page.zona, "estilo") === modelData.v; onClicked: { Cristal.pon(page.zona, "estilo", modelData.v); muestra.otra(); } }
                    }
                }
                Txt { visible: !page.panel; Layout.fillWidth: true; wrapMode: Text.WordWrap; color: Theme.fgMuted; font.pixelSize: Theme.textSmall
                      text: page.zona === "isla" ? I18n.t("La isla se estira con un resorte. Aquí eliges qué tan rápido.") : I18n.t("Siempre está a la vista. Aquí eliges qué tan rápido responde al mouse.") }
                Deslizador {
                    title: I18n.t("Velocidad")
                    from: 0.5; to: 2; step: 0.05
                    value: Cristal.val(page.zona, "vel")
                    valor: value.toFixed(2).replace(".", ",").replace(/,?0+$/, "") + " ×, " + Math.round(240 / value) + " ms"
                    onMoved: v => { Cristal.pon(page.zona, "vel", v); espera.restart(); }
                }
                Timer { id: espera; interval: 180; onTriggered: muestra.otra() }
            }
            // la misma curva, en pequeño
            ColumnLayout {
                visible: page.width > 560
                spacing: 8
                ClippingRectangle {
                    implicitWidth: 210; implicitHeight: 118; radius: 18
                    color: Qt.rgba(0, 0, 0, 0.22)
                    Image { anchors.fill: parent; source: Cristal.asp.suave ? "file://" + Cristal.asp.suave : ""; fillMode: Image.PreserveAspectCrop; opacity: 0.8; asynchronous: true; cache: false }
                    Muestra { id: muestra; anchors.fill: parent; estilo: page.panel ? Cristal.val(page.zona, "estilo") : "rebote"; vel: Cristal.val(page.zona, "vel") }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: muestra.otra() }
                }
                Pastilla { Layout.alignment: Qt.AlignHCenter; visible: Cristal.on && page.panel && page.zona !== "cambia"; accent: true; text: I18n.t("Ver el menú de verdad"); onClicked: Cristal.prueba(page.zona === "todo" ? "menu" : page.zona) }
            }
        }
    }

    // ------------------------------------------------------------ fluidez y detalles
    Carta {
        Layout.fillWidth: true
        implicitHeight: det.implicitHeight + 34
        ColumnLayout {
            id: det
            x: 20; y: 17; width: parent.width - 40
            spacing: 14
            RowLayout {
                Layout.fillWidth: true
                spacing: 8
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 1
                    Txt { text: I18n.t("Fluidez"); font.weight: Font.DemiBold; font.pixelSize: Theme.textNormal + 1 }
                    Txt { Layout.fillWidth: true; color: Theme.fgMuted; font.pixelSize: Theme.textSmall; wrapMode: Text.WordWrap; text: I18n.t("Cuadros por segundo mientras algo se mueve. En reposo no se dibuja nada.") }
                }
                Repeater {
                    model: [{ v: 60, t: I18n.t("Máxima") }, { v: 45, t: I18n.t("Equilibrada") }, { v: 30, t: I18n.t("Ahorro") }]
                    Pastilla { required property var modelData; text: modelData.t; on: Cristal.aj.fps === modelData.v; onClicked: Cristal.general("fps", modelData.v) }
                }
            }
            Repeater {
                model: [{ k: "detras", t: I18n.t("Ver lo que hay detrás"), s: I18n.t("Los menús, la isla abierta y la bandeja dejan ver la ventana que tapan. Apagado, solo tu fondo.") },
                        { k: "fichas", t: I18n.t("Íconos con ficha de color"), s: I18n.t("Cada app sobre un vidrio de su propio color, en el dock y el menú.") },
                        { k: "cancion", t: I18n.t("La isla dice la canción"), s: I18n.t("Con música muestra el título. Apagado muestra la hora.") }]
                RowLayout {
                    id: fila
                    required property var modelData
                    Layout.fillWidth: true
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Txt { text: fila.modelData.t; font.weight: Font.DemiBold }
                        Txt { Layout.fillWidth: true; text: fila.modelData.s; color: Theme.fgMuted; font.pixelSize: Theme.textSmall; wrapMode: Text.WordWrap }
                    }
                    Pastilla { text: Cristal.aj[fila.modelData.k] ? I18n.t("Sí") : I18n.t("No"); on: Cristal.aj[fila.modelData.k]; onClicked: Cristal.general(fila.modelData.k, !Cristal.aj[fila.modelData.k]) }
                }
            }
        }
    }
}
