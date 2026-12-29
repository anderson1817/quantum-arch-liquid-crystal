import QtQuick
import Quickshell.Widgets

// Imagen con esquinas redondas
ClippingRectangle {
    property alias source: img.source
    radius: 18
    color: "transparent"
    Image { id: img; anchors.fill: parent; fillMode: Image.PreserveAspectCrop; sourceSize: Qt.size(480, 270); asynchronous: true }
}
