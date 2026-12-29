import QtQuick
import qs.services

// El fondo de una ventana de Cristal: tu fondo ya desenfocado, el mismo tinte de los paneles y su filo
Item {
    id: root
    Image { anchors.fill: parent; source: Cristal.asp.suave ? "file://" + Cristal.asp.suave + "?" + Cristal.aspRev : ""; fillMode: Image.PreserveAspectCrop; asynchronous: true; retainWhileLoading: true; smooth: true; cache: false }
    Rectangle { anchors.fill: parent; color: Cristal.asp.panel ?? Theme.alpha(Theme.surface, 0.7) }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: Qt.rgba(1, 1, 1, Theme.dark ? 0.10 : 0.2) }
            GradientStop { position: 0.45; color: Qt.rgba(1, 1, 1, Theme.dark ? 0.02 : 0.05) }
            GradientStop { position: 1; color: Qt.rgba(1, 1, 1, Theme.dark ? 0.05 : 0.1) }
        }
    }
}
