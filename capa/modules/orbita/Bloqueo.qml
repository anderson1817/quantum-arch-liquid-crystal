import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import Quickshell
import Quickshell.Widgets
import qs.services
import qs.components

// La pantalla de bloqueo de la capa: solo el dibujo. Quién entra lo decide la de Quantum (Lock.qml y PAM):
// aquí se escribe en lock.password y se llama a lock.tryUnlock(), igual que la original.
// Si este archivo no cargara, LockSurface muestra la de siempre.
Item {
    id: root
    property var lock: null
    property bool preview: false
    signal closePreview
    readonly property var md: typeof Media !== "undefined" ? Media : nadie
    QtObject { id: nadie; readonly property var player: null; readonly property string title: ""; readonly property string artist: ""; readonly property string app: ""; readonly property string art: ""; readonly property bool playing: false; function toggle(): void {} }
    readonly property bool still: Settings.windows.animations === "none" || Orbita.quietas
    readonly property real k: Theme.animMult > 0 ? Theme.animMult : 0.001
    readonly property bool sale: lock?.leaving ?? false
    readonly property bool mal: !!(lock?.error)
    readonly property bool bien: lock?.success ?? false
    readonly property bool ocupada: lock?.busy ?? false
    // en pantallas bajas todo se achica parejo
    readonly property real e: Math.max(0.6, Math.min(1.35, height / 768))

    property real entra: 0
    NumberAnimation on entra { from: 0; to: 1; duration: 620 * root.k; easing.type: Easing.OutCubic }
    property real ida: sale ? 1 : 0
    Behavior on ida { NumberAnimation { duration: 480 * root.k; easing.type: Easing.InOutCubic } }

    SystemClock { id: reloj; precision: SystemClock.Minutes }
    FontLoader { id: letra; source: "puntos.ttf" }

    // ---------------------------------------------------- tu fondo, desenfocado una sola vez y en pequeño
    Rectangle { anchors.fill: parent; color: "#08080a" }
    Item {
        width: 340; height: Math.max(1, Math.round(340 * root.height / Math.max(1, root.width)))
        transformOrigin: Item.TopLeft; scale: root.width / width
        opacity: pared.status === Image.Ready ? root.entra : 0
        layer.enabled: true; layer.smooth: true
        Image {
            id: pared
            anchors.fill: parent; anchors.margins: -12
            source: Settings.appearance.wallpaper && Settings.appearance.wallpaper !== "quantum:live" ? Settings.stillUrl(Settings.appearance.wallpaper) : ""
            fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 364
            layer.enabled: true
            layer.effect: MultiEffect { blurEnabled: true; blur: 1; blurMax: 20; autoPaddingEnabled: false }
        }
    }
    Rectangle { anchors.fill: parent
        gradient: Gradient { GradientStop { position: 0; color: Qt.rgba(0, 0, 0, 0.50) } GradientStop { position: 0.5; color: Qt.rgba(0, 0, 0, 0.36) } GradientStop { position: 1; color: Qt.rgba(0, 0, 0, 0.62) } } }

    Item {
        id: todo
        anchors.fill: parent
        opacity: root.entra * (1 - root.ida)
        scale: 1 + 0.04 * root.ida
        // ------------------------------------------------ hora
        Column {
            id: horas
            anchors.horizontalCenter: parent.horizontalCenter
            y: Math.round(parent.height * 0.065) - (1 - root.entra) * 22
            spacing: 4 * root.e
            Row {
                id: hh
                anchors.horizontalCenter: parent.horizontalCenter
                readonly property real t: 116 * root.e
                readonly property int h: reloj.hours
                component Num: Text { font.family: letra.name; font.weight: Font.Black; font.pixelSize: hh.t; lineHeight: 0.8; color: "white" }
                Num { id: nh; text: Settings.clock.format24h ? String(hh.h).padStart(2, "0") : String(hh.h % 12 || 12) }
                Item { width: hh.t * 0.34; height: nh.height
                    Repeater { model: [0.36, 0.64]; Rectangle { required property real modelData; width: hh.t * 0.11; height: width; x: (parent.width - width) / 2; y: parent.height * modelData - height / 2; color: "white" } } }
                Num { text: String(reloj.minutes).padStart(2, "0") }
            }
            Text { anchors.horizontalCenter: parent.horizontalCenter; color: "white"; font.family: Theme.font; font.pixelSize: 19 * root.e; font.weight: Font.DemiBold
                text: { const s = I18n.qlocale.toString(reloj.date, I18n.t("dddd, d 'de' MMMM")); return s.charAt(0).toUpperCase() + s.slice(1); } }
        }

        // ------------------------------------------------ tu foto y sus órbitas
        Item {
            id: foto
            readonly property real d: 132 * root.e
            anchors.horizontalCenter: parent.horizontalCenter
            width: d * 2; height: d * 1.78
            y: Math.round(parent.height * 0.325)
            // giran solo mientras la pantalla está despierta
            property real vuelta: 0
            NumberAnimation on vuelta { from: 0; to: 1; duration: 24000; loops: Animation.Infinite; running: !root.still && !(root.lock?.asleep ?? false) && !root.sale }
            Repeater {
                model: 3
                Item {
                    id: orb
                    required property int index
                    anchors.centerIn: parent
                    width: foto.d * 1.96; height: foto.d * 1.36
                    rotation: index * 60
                    Shape { anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
                        ShapePath { strokeColor: root.mal ? Theme.alpha(Theme.error, 0.75) : root.bien ? "#aa3ddc84" : Qt.rgba(1, 1, 1, 0.30); strokeWidth: 1; fillColor: "transparent"
                            PathAngleArc { centerX: orb.width / 2; centerY: orb.height / 2; radiusX: orb.width / 2 - 1; radiusY: orb.height / 2 - 1; startAngle: 0; sweepAngle: 360 } } }
                    readonly property real a: (foto.vuelta * [1, -2, 3][index] + index * 0.37) * 2 * Math.PI
                    Rectangle { readonly property real t: [11, 9, 7][orb.index] * root.e; width: t; height: t; radius: t / 2; color: orb.index === 2 ? Theme.primary : "white"
                        x: orb.width / 2 + (orb.width / 2 - 1) * Math.cos(orb.a) - t / 2; y: orb.height / 2 + (orb.height / 2 - 1) * Math.sin(orb.a) - t / 2 }
                }
            }
            UserAvatar { anchors.centerIn: parent; size: foto.d; width: size; height: size; border.width: 2; border.color: root.mal ? Theme.error : Qt.rgba(1, 1, 1, 0.55) }
            Rectangle { anchors.centerIn: parent; width: foto.d * 0.42; height: width; radius: width / 2; color: "#22B573"; scale: root.bien ? 1 : 0
                Behavior on scale { NumberAnimation { duration: 300 * root.k; easing.type: Easing.OutBack } }
                Icon { anchors.centerIn: parent; text: "check"; size: parent.width * 0.6; color: "white" } }
        }

        // ------------------------------------------------ contraseña
        Column {
            anchors.horizontalCenter: parent.horizontalCenter
            y: foto.y + foto.height + 12 * root.e + (1 - root.entra) * 22
            spacing: 14 * root.e
            Text { anchors.horizontalCenter: parent.horizontalCenter; text: Quickshell.env("USER") ?? ""; color: "white"; font.family: Theme.font; font.pixelSize: 17 * root.e; font.weight: Font.DemiBold }
            Item {
                width: 300; height: 48
                Rectangle {
                    id: campo
                    width: parent.width; height: parent.height; radius: 24
                    color: Qt.rgba(1, 1, 1, entrada.activeFocus ? 0.13 : 0.08)
                    border.width: root.mal ? 2 : 1; border.color: root.mal ? Theme.error : Qt.rgba(1, 1, 1, entrada.text ? 0.55 : 0.24)
                    Behavior on border.color { ColorAnimation { duration: 180 } }
                    Icon { x: 18; anchors.verticalCenter: parent.verticalCenter; text: root.bien ? "lock_open" : "lock"; size: 19; color: root.bien ? "#3DDC84" : Qt.rgba(1, 1, 1, 0.85) }
                    TextInput {
                        id: entrada
                        objectName: "orbitaEntrada"
                        anchors { fill: parent; leftMargin: 48; rightMargin: 50 }
                        verticalAlignment: TextInput.AlignVCenter
                        echoMode: TextInput.Password
                        color: "transparent"; selectionColor: "transparent"; selectedTextColor: "transparent"
                        cursorDelegate: Item {}
                        focus: true
                        enabled: !root.ocupada && !root.sale
                        onEnabledChanged: if (enabled) forceActiveFocus()
                        text: root.lock?.password ?? ""
                        onTextChanged: if (root.lock && root.lock.password !== text) root.lock.password = text
                        // al vaciarse desde afuera (error, dormida) se vacía también aquí, aunque ya se haya escrito a mano
                        Connections { target: root.lock; function onPasswordChanged() { if (entrada.text !== root.lock.password) entrada.text = root.lock.password; } }
                        onAccepted: root.envia()
                        Keys.onEscapePressed: if (root.preview) root.closePreview()
                        Keys.onPressed: ev => {
                            if (root.preview || !root.lock) return;
                            const desperto = root.lock.wake();
                            if (desperto && (ev.key === Qt.Key_Return || ev.key === Qt.Key_Enter || ev.key === Qt.Key_Escape)) ev.accepted = true;
                        }
                        Component.onCompleted: forceActiveFocus()
                        TapHandler { onTapped: { root.lock?.wake(); entrada.forceActiveFocus(); } }
                    }
                    Text {
                        x: 48; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 100; elide: Text.ElideRight
                        visible: !entrada.text; color: Qt.rgba(1, 1, 1, 0.68); font.family: Theme.font; font.pixelSize: 14
                        text: root.ocupada ? I18n.t("Verificando…") : (root.lock?.asleep && !root.preview) ? I18n.t("Presiona una tecla") : I18n.t("Escribe tu contraseña")
                    }
                    Row {
                        x: 48; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 100; height: 20; clip: true; spacing: 6
                        layoutDirection: entrada.text.length * 15 > width ? Qt.RightToLeft : Qt.LeftToRight
                        Repeater { model: entrada.text.length; Rectangle { anchors.verticalCenter: parent.verticalCenter; width: 9; height: 9; radius: 4.5; color: "white"; scale: 0; NumberAnimation on scale { to: 1; duration: 200 * root.k; easing.type: Easing.OutBack } } }
                    }
                    Rectangle {
                        anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
                        width: 36; height: 36; radius: 18; color: entrada.text ? "white" : Qt.rgba(1, 1, 1, 0.14)
                        Behavior on color { ColorAnimation { duration: 160 } }
                        Icon { anchors.centerIn: parent; text: root.ocupada ? "hourglass_top" : "arrow_forward"; size: 19; color: entrada.text ? "#101012" : "white" }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.envia() }
                    }
                }
                SequentialAnimation { id: sacude
                    NumberAnimation { target: campo; property: "x"; to: 12; duration: 45 } NumberAnimation { target: campo; property: "x"; to: -10; duration: 65 }
                    NumberAnimation { target: campo; property: "x"; to: 6; duration: 55 } NumberAnimation { target: campo; property: "x"; to: 0; duration: 45 } }
            }
            Text { anchors.horizontalCenter: parent.horizontalCenter; text: root.bien ? I18n.t("¡Hola de nuevo!") : root.lock?.error || " "; color: root.bien ? "#3DDC84" : "#FF9A94"; font.family: Theme.font; font.pixelSize: 13; font.weight: Font.DemiBold }
        }
        Connections { target: root.lock; function onErrorChanged() { if (root.lock.error) { sacude.restart(); entrada.forceActiveFocus(); } } }

        // ------------------------------------------------ tarjetas: las que tengas elegidas en Personalizar
        Row {
            id: fichas
            readonly property var elegidas: [].concat(Array.from(Settings.lock.left ?? []), Array.from(Settings.lock.right ?? []))
            readonly property var lista: ["weather", "media", "stats", "notifs", "calendar"].filter(c => elegidas.includes(c)).slice(0, 4)
            anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: Math.round(26 * root.e) - (1 - root.entra) * 26 }
            spacing: 12
            visible: root.height > 560 && lista.length > 0
            readonly property real an: Math.min(258, (root.width - 60 - 12 * (lista.length - 1)) / Math.max(1, lista.length))
            Repeater {
                model: fichas.lista
                Rectangle {
                    id: fi
                    required property string modelData
                    width: fichas.an; height: 72; radius: 22
                    color: Qt.rgba(1, 1, 1, 0.075); border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.16)
                    Component.onCompleted: if (modelData === "stats") SysInfo.users++; else if (modelData === "weather") Weather.refresh()
                    Component.onDestruction: if (modelData === "stats") SysInfo.users--
                    readonly property bool mus: modelData === "media"
                    readonly property var d: {
                        switch (modelData) {
                        case "weather": return { i: Weather.ready ? Weather.icon : "cloud_off", a: Weather.ready ? Math.round(Weather.temp) + "° " + Weather.text : I18n.t("Clima"), b: Weather.ready ? Math.round(Weather.high) + "° / " + Math.round(Weather.low) + "°" : I18n.t("Sin datos") };
                        case "media": return { i: "music_note", a: root.md.player ? root.md.title || I18n.t("Sin título") : I18n.t("Nada sonando"), b: root.md.player ? root.md.artist || root.md.app : I18n.t("Silencio") };
                        case "stats": return { i: SysInfo.disk > 0.9 ? "hard_drive" : "memory", a: SysInfo.disk > 0.9 ? I18n.t("Disco al ") + Math.round(SysInfo.disk * 100) + "%" : I18n.t("Procesador ") + Math.round(SysInfo.cpu * 100) + "%", b: (SysInfo.temp > 0 ? "CPU " + Math.round(SysInfo.temp) + "° · " : "") + "RAM " + Math.round(SysInfo.ram * 100) + "%" };
                        case "notifs": return { i: Notifs.count ? "notifications_unread" : "notifications", a: Notifs.count === 1 ? I18n.t("1 notificación") : Notifs.count ? Notifs.count + I18n.t(" notificaciones") : I18n.t("Todo al día"), b: Notifs.count ? (Settings.lock.showNotifContent ? String(Notifs.list[0]?.summary ?? "") : I18n.t("Las ves al entrar")) : I18n.t("Sin notificaciones") };
                        default: return { i: "calendar_month", a: I18n.qlocale.toString(reloj.date, "d MMMM"), b: I18n.qlocale.toString(reloj.date, "dddd") };
                        }
                    }
                    ClippingRectangle { visible: fi.mus && root.md.art !== ""; x: 15; anchors.verticalCenter: parent.verticalCenter; width: 42; height: 42; radius: 21; color: "transparent"
                        Image { anchors.fill: parent; source: fi.mus ? root.md.art : ""; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 96 } }
                    Icon { visible: !(fi.mus && root.md.art !== ""); x: 20; anchors.verticalCenter: parent.verticalCenter; text: fi.d.i; size: 28; color: "white" }
                    Column {
                        x: 66; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 66 - (fi.mus && root.md.player ? 58 : 14); spacing: 2
                        Text { width: parent.width; text: fi.d.a; elide: Text.ElideRight; color: "white"; font.family: Theme.font; font.pixelSize: 14; font.weight: Font.DemiBold }
                        Text { width: parent.width; text: fi.d.b; elide: Text.ElideRight; color: Qt.rgba(1, 1, 1, 0.70); font.family: Theme.font; font.pixelSize: 12 }
                    }
                    Rectangle { visible: fi.mus && !!root.md?.player; anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } width: 38; height: 38; radius: 19; color: "white"
                        Icon { anchors.centerIn: parent; text: root.md.playing ? "pause" : "play_arrow"; size: 21; fill: 1; color: "#101012" }
                        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: { root.md.toggle(); entrada.forceActiveFocus(); } } }
                }
            }
        }
    }
    function envia(): void { if (preview) closePreview(); else lock?.tryUnlock(); }
}
