import QtQuick
import QtQuick.Effects
import qs.services

// El mismo fondo, ya desenfocado, encima del de siempre: aparece cuando hay una ventana a la vista y se va al
// quedar el escritorio solo. El desenfoque se calcula una vez, en pequeño: aparecer solo cambia la opacidad.
Item {
    id: root
    property var pantalla: null
    readonly property var v: Wm.active
    readonly property bool hay: !!v && !v.minimized && (v.appId ?? "") !== "" && (!pantalla || (v.screens?.includes(pantalla) ?? true))
    property bool pon: false
    // un respiro: pasar de una ventana a otra no hace parpadear el fondo
    onHayChanged: cambio.restart()
    Component.onCompleted: pon = hay
    Timer { id: cambio; interval: root.hay ? 60 : 260; onTriggered: root.pon = root.hay }

    visible: opacity > 0.001
    opacity: pon && foto.status === Image.Ready ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Orbita.quietas || Theme.animMult === 0 ? 0 : 420; easing.type: Easing.InOutQuad } }

    Item {
        width: 340; height: Math.max(1, Math.round(340 * root.height / Math.max(1, root.width)))
        transformOrigin: Item.TopLeft
        scale: root.width / width
        layer.enabled: true; layer.smooth: true
        Image {
            id: foto
            anchors.fill: parent; anchors.margins: -12       // el borde del desenfoque queda fuera
            source: Settings.appearance.wallpaper && Settings.appearance.wallpaper !== "quantum:live" ? Settings.stillUrl(Settings.appearance.wallpaper) : ""
            fillMode: Image.PreserveAspectCrop; asynchronous: true; retainWhileLoading: true
            sourceSize.width: 364
            layer.enabled: true
            layer.effect: MultiEffect { blurEnabled: true; blur: 1; blurMax: 24; autoPaddingEnabled: false }
        }
    }
    Rectangle { anchors.fill: parent; color: Theme.dark ? Qt.rgba(0, 0, 0, Orbita.vivo.velo) : Qt.rgba(1, 1, 1, Orbita.vivo.velo) }
}
