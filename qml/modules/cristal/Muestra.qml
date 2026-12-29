import QtQuick
import qs.services

// Un panel de vidrio en miniatura que entra con la misma curva y el mismo tiempo que los de verdad
Item {
    id: root
    property string estilo: "rebote"
    property real vel: 1
    function otra(): void { anim.stop(); u = 0; if (estilo === "nada") { u = 1; return; } anim.start(); }
    property real u: 1
    Component.onCompleted: otra()
    NumberAnimation {
        id: anim
        target: root; property: "u"; from: 0; to: 1
        duration: 240 / Math.max(0.25, root.vel)
        easing.type: Easing.BezierSpline
        easing.bezierCurve: root.estilo === "suave" ? [0.2, 0.8, 0.2, 1, 1, 1] : root.estilo === "deslizar" ? [0.16, 1, 0.3, 1, 1, 1] : root.estilo === "fundido" ? [0.3, 0, 0.3, 1, 1, 1] : [0.2, 0.9, 0.3, 1.1, 1, 1]
    }
    Carta {
        id: caja
        width: parent.width * 0.62; height: parent.height * 0.62
        x: (parent.width - width) / 2
        y: (parent.height - height) / 2 + (root.estilo === "fundido" ? 0 : root.estilo === "deslizar" ? (1 - root.u) * 34 : (1 - root.u) * 14)
        scale: ["fundido", "deslizar"].includes(root.estilo) ? 1 : 0.97 + 0.03 * root.u
        opacity: Math.min(1, root.u * (root.estilo === "deslizar" ? 1.4 : 1))
        radius: 16
        on: true
        Column {
            x: 12; y: 12; spacing: 7
            Repeater { model: [70, 96, 52]; Rectangle { required property int modelData; width: modelData; height: 7; radius: 4; color: Qt.rgba(1, 1, 1, 0.5) } }
        }
    }
}
