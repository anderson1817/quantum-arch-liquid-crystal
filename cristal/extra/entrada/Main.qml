import QtQuick
import QtQuick.Window
import QtQuick.Controls as Controls

// La pantalla de entrada de Quantum con vidrio. La forma de iniciar sesión es la misma del tema original.
Rectangle {
    id: root
    width: 1360
    height: 768
    color: "#000000"
    clip: true

    readonly property color accent: config.accent || "#A9CCF7"
    readonly property color accentInk: config.accentText || "#0B1116"
    readonly property color tint: config.tint || "#A00E1318"
    readonly property color pink: "#FFB8C6"
    readonly property bool h24: String(config.h24) !== "false"
    readonly property real unit: Math.min(width / 1360, height / 768)
    property bool ready: false
    property bool busy: false
    property bool success: false
    property bool closePending: false
    property bool allowClose: false
    property bool failed: false
    property string menu: ""
    property int userIndex: Math.max(0, userModel.lastIndex)
    property int sessionIndex: Math.max(0, sessionModel.lastIndex)
    readonly property var current: users.count ? users.itemAt(Math.min(userIndex, users.count - 1)) : null
    readonly property var session: sessions.count ? sessions.itemAt(Math.min(sessionIndex, sessions.count - 1)) : null
    readonly property string loginName: current?.login || userModel.lastUser || ""
    readonly property string displayName: current?.realName || loginName

    function submit(): void {
        if (!ready || busy || success || !loginName || !session)
            return;
        dismissMenu();
        failed = false;
        busy = true;
        sddm.login(loginName, password.text, session.index);
    }
    function selectUser(index: int): void {
        userIndex = index;
        failed = false;
        password.clear();
        dismissMenu();
    }
    function dismissMenu(): void {
        menu = "";
        password.forceActiveFocus();
    }
    function toggleMenu(name: string): void {
        if (menu === name)
            dismissMenu();
        else
            menu = name;
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            if (!root.busy || root.success)
                return;
            password.clear();
            root.failed = true;
            root.busy = false;
            password.forceActiveFocus();
            shake.restart();
        }
        function onLoginSucceeded() {
            root.success = true;
            root.busy = false;
            root.menu = "";
            password.clear();
            leave.start();
        }
    }
    Connections {
        target: root.Window.window
        function onClosing(event) {
            // SDDM pide cerrar la ventana en la misma emisión de loginSucceeded.
            if (!root.allowClose && (root.busy || root.success)) {
                event.accepted = false;
                root.closePending = true;
                Qt.callLater(() => {
                    if (!root.success && root.closePending) {
                        root.closePending = false;
                        root.allowClose = true;
                        root.Window.window?.close();
                    }
                });
            }
        }
    }
    onReadyChanged: if (ready) password.forceActiveFocus()

    Item {
        id: scene
        width: root.width / root.unit
        height: root.height / root.unit
        scale: root.unit
        transformOrigin: Item.TopLeft
        opacity: 0

        Image {
            anchors.fill: parent
            source: config.background || ""
            fillMode: Image.PreserveAspectCrop
            sourceSize: Qt.size(root.width, root.height)
        }
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                GradientStop { position: 0; color: Qt.rgba(0, 0, 0, Number(config.veil) || .35) }
                GradientStop { position: .5; color: Qt.rgba(0, 0, 0, (Number(config.veil) || .35) * .25) }
                GradientStop { position: 1; color: "#40000000" }
            }
        }

        // ---------------------------------------------------- hora
        Column {
            id: clock
            property date now: new Date()
            anchors.horizontalCenter: parent.horizontalCenter
            y: scene.height * .085
            Timer { interval: 1000; repeat: true; running: !root.success; onTriggered: clock.now = new Date() }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.h24 ? Qt.formatTime(clock.now, "HH:mm") : Qt.formatTime(clock.now, "h:mm ap").replace(/[^\d:]/g, "")
                font.pixelSize: 104
                font.weight: Font.DemiBold
                font.letterSpacing: -4
            }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                text: clock.now.toLocaleDateString(Qt.locale("es_CO"), "dddd, d 'de' MMMM")
                font.pixelSize: 19
                font.weight: Font.Medium
                color: "#E6FFFFFF"
            }
        }

        // ---------------------------------------------------- tarjeta
        Item {
            id: card
            width: 400
            height: 322
            x: Math.round((scene.width - width) / 2)
            y: Math.round(scene.height * .345)
            enabled: root.ready && !root.success
            transform: Translate { y: (1 - scene.opacity) * 26 }
            Keys.onEscapePressed: root.dismissMenu()

            Vidrio { anchors.fill: parent; radius: 38; tint: root.tint; backdrop: config.blurred || ""; stage: scene; offX: card.x; offY: card.y }

            FaceAvatar {
                x: (card.width - width) / 2
                y: 24 - (height - 96) / 2
                scale: 96 / 160
                initials: root.displayName.charAt(0).toUpperCase()
                readonly property string iconPath: root.current?.icon || ""
                readonly property string localPath: iconPath.replace(/^file:\/\//, "")
                readonly property bool sddmPlaceholder: /\/default\.face\.icon(?:\.png)?$/.test(iconPath)
                    || (localPath.startsWith("/usr/share/sddm/faces/") && localPath.endsWith("/.face.icon"))
                photo: sddmPlaceholder ? "" : iconPath.startsWith("/") ? "file://" + iconPath : iconPath
                ink: root.accentInk
                busy: root.busy
            }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 140
                width: parent.width - 48
                horizontalAlignment: Text.AlignHCenter
                text: root.displayName ? "Hola, " + root.displayName : "Inicia sesión"
                font.pixelSize: 25
                font.weight: Font.DemiBold
                elide: Text.ElideRight
            }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 174
                text: root.failed ? "Esa no es. Inténtalo de nuevo." : root.busy ? "Verificando…" : keyboard.capsLock ? "Bloq Mayús está activado" : "Escribe tu contraseña para entrar"
                font.pixelSize: 14
                font.weight: Font.Medium
                color: root.failed ? root.pink : "#C9FFFFFF"
            }

            Rectangle {
                id: field
                x: 28
                y: 214
                width: parent.width - 56
                height: 52
                radius: 26
                color: "#1FFFFFFF"
                border.width: password.activeFocus || root.failed ? 2 : 1
                border.color: root.failed ? root.pink : password.activeFocus ? root.accent : "#33FFFFFF"
                Behavior on border.color { ColorAnimation { duration: 130 } }
                transform: Translate { id: tremor }

                TextInput {
                    id: password
                    objectName: "password"
                    x: 22
                    width: parent.width - 84
                    height: parent.height
                    verticalAlignment: TextInput.AlignVCenter
                    echoMode: TextInput.Password
                    color: "transparent"
                    selectionColor: "transparent"
                    selectedTextColor: "transparent"
                    cursorDelegate: Item {}
                    readOnly: root.busy || root.success
                    activeFocusOnTab: true
                    Accessible.name: "Contraseña"
                    onAccepted: root.submit()
                    onTextEdited: root.failed = false
                    Keys.onUpPressed: if (!root.busy && users.count > 1) root.selectUser((root.userIndex + users.count - 1) % users.count)
                    Keys.onDownPressed: if (!root.busy && users.count > 1) root.selectUser((root.userIndex + 1) % users.count)
                }
                Label {
                    x: 22
                    anchors.verticalCenter: parent.verticalCenter
                    text: "Contraseña"
                    visible: !password.length
                    color: "#A6FFFFFF"
                    font.pixelSize: 16
                }
                Row {
                    x: 24
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 10
                    Repeater {
                        model: Math.min(password.length, 13)
                        Rectangle {
                            width: 10; height: 10; radius: 5; color: "white"
                            NumberAnimation on scale { from: 0; to: 1; duration: 160; easing.type: Easing.OutBack }
                        }
                    }
                }
                Tap {
                    objectName: "submit"
                    x: parent.width - width - 6
                    anchors.verticalCenter: parent.verticalCenter
                    width: 40
                    height: 40
                    solid: true
                    enabled: !root.busy && !root.success && root.loginName !== "" && root.session !== null
                    iconName: root.busy ? "progress_activity" : root.success ? "check" : "arrow_forward"
                    description: root.busy ? "Verificando…" : "Entrar"
                    onClicked: root.submit()
                }
                SequentialAnimation {
                    id: shake
                    NumberAnimation { target: tremor; property: "x"; to: 12; duration: 45 }
                    NumberAnimation { target: tremor; property: "x"; to: -9; duration: 75 }
                    NumberAnimation { target: tremor; property: "x"; to: 6; duration: 75 }
                    NumberAnimation { target: tremor; property: "x"; to: -3; duration: 70 }
                    NumberAnimation { target: tremor; property: "x"; to: 0; duration: 70 }
                }
            }
            Tap {
                objectName: "usersButton"
                anchors.horizontalCenter: parent.horizontalCenter
                y: 275
                height: 34
                visible: users.count > 1
                flat: true
                label: "Otro usuario"
                description: label
                onClicked: root.toggleMenu("users")
            }
        }

        // ---------------------------------------------------- abajo
        Item {
            id: foot
            width: tools.width + 20
            height: 58
            x: Math.round((scene.width - width) / 2)
            y: Math.round(scene.height - height - 26)
            enabled: root.ready && !root.busy && !root.success
            Vidrio { anchors.fill: parent; radius: 29; tint: root.tint; backdrop: config.blurred || ""; stage: scene; offX: foot.x; offY: foot.y }
            Row {
                id: tools
                x: 10
                anchors.verticalCenter: parent.verticalCenter
                spacing: 6
                Tap {
                    objectName: "sessionsButton"
                    visible: sessions.count > 0
                    iconName: "desktop_windows"
                    label: root.session?.name || "Quantum"
                    description: "Sesión: " + label
                    onClicked: root.toggleMenu("sessions")
                }
                Tap {
                    objectName: "layoutButton"
                    iconName: "keyboard"
                    readonly property var layout: keyboard.layouts[keyboard.currentLayout]
                    label: (layout?.shortName || "").toUpperCase()
                    description: layout?.longName || "Distribución del teclado"
                    // con una sola distribución SDDM informa «us» aunque se use otra: solo confundía
                    visible: label !== "" && keyboard.layouts.length > 1
                    onClicked: {
                        keyboard.currentLayout = (keyboard.currentLayout + 1) % keyboard.layouts.length;
                        root.dismissMenu();
                    }
                }
                Tap { iconName: "bedtime"; description: "Suspender"; visible: sddm.canSuspend; onClicked: sddm.suspend() }
                Tap { iconName: "restart_alt"; description: "Reiniciar"; visible: sddm.canReboot; onClicked: sddm.reboot() }
                Tap { iconName: "power_settings_new"; description: "Apagar"; red: true; visible: sddm.canPowerOff; onClicked: sddm.powerOff() }
            }
        }

        MouseArea { anchors.fill: parent; visible: root.menu !== ""; onClicked: root.dismissMenu() }
        Item {
            id: chooser
            readonly property bool userMenu: root.menu === "users"
            width: 260
            height: options.height + 16
            x: Math.round((scene.width - width) / 2)
            y: Math.round(userMenu ? Math.min(card.y + card.height + 10, foot.y - height - 10) : foot.y - height - 10)
            visible: root.menu !== ""
            onVisibleChanged: if (visible) {
                options.currentIndex = userMenu ? root.userIndex : root.sessionIndex;
                options.forceActiveFocus();
            }
            Vidrio { anchors.fill: parent; radius: 26; tint: Qt.alpha(root.tint, Math.min(1, root.tint.a + .2)); backdrop: config.blurred || ""; stage: scene; offX: chooser.x; offY: chooser.y }
            ListView {
                id: options
                x: 8
                y: 8
                width: parent.width - 16
                height: Math.min(count, 4) * 42
                clip: true
                model: chooser.visible ? (chooser.userMenu ? userModel : sessionModel) : 0
                keyNavigationEnabled: true
                Keys.onEscapePressed: root.dismissMenu()
                Keys.onReturnPressed: choose(currentIndex)
                Keys.onEnterPressed: choose(currentIndex)
                function choose(index: int): void {
                    if (index < 0 || index >= count)
                        return;
                    if (chooser.userMenu) {
                        root.selectUser(index);
                    } else {
                        root.sessionIndex = index;
                        root.dismissMenu();
                    }
                }
                delegate: Tap {
                    required property int index
                    required property var model
                    width: options.width
                    height: 40
                    flat: !ListView.isCurrentItem
                    label: chooser.userMenu ? (model.realName || model.name) : model.name
                    description: label
                    onClicked: options.choose(index)
                }
            }
        }
        NumberAnimation on opacity { from: 0; to: 1; duration: 520; easing.type: Easing.OutCubic; onFinished: root.ready = true }
    }
    // si el aviso de arriba no llegara, igual se puede escribir
    Timer { interval: 900; running: true; onTriggered: root.ready = true }

    Rectangle {
        id: dark
        anchors.fill: parent
        color: "#000000"
        opacity: 0
        visible: opacity > 0
        SequentialAnimation {
            id: leave
            NumberAnimation { target: dark; property: "opacity"; to: 1; duration: 420; easing.type: Easing.InOutQuad }
            ScriptAction { script: { root.allowClose = true; if (root.closePending) root.Window.window.close(); } }
        }
    }

    Repeater {
        id: users
        model: userModel
        Item {
            required property string name
            required property string realName
            required property string icon
            readonly property string login: name
        }
    }
    Repeater {
        id: sessions
        model: sessionModel
        Item {
            required property int index
            required property string name
        }
    }

    component Label: Text {
        textFormat: Text.PlainText
        font.family: "Inter"
        color: "white"
    }
    component Tap: Controls.AbstractButton {
        id: tap
        property string iconName: ""
        property string label: ""
        property string description: ""
        property bool solid: false
        property bool flat: false
        property bool red: false
        readonly property bool spinning: iconName === "progress_activity"
        width: label ? Math.min(240, line.implicitWidth + 30) : 40
        height: 40
        padding: 0
        hoverEnabled: true
        Accessible.name: description
        scale: down ? .94 : 1
        Behavior on scale { NumberAnimation { duration: 110 } }
        background: Rectangle {
            radius: height / 2
            color: tap.solid ? (tap.enabled || tap.spinning || root.success ? root.accent : "#33FFFFFF")
                : tap.hovered || tap.activeFocus ? "#33FFFFFF" : tap.flat ? "transparent" : "#17FFFFFF"
            Behavior on color { ColorAnimation { duration: 100 } }
        }
        contentItem: Item {
            Row {
                id: line
                anchors.centerIn: parent
                spacing: 8
                Label {
                    id: glyph
                    visible: tap.iconName !== ""
                    anchors.verticalCenter: parent.verticalCenter
                    text: tap.iconName
                    font.family: "Material Symbols Rounded"
                    font.pixelSize: 21
                    color: tap.solid ? root.accentInk : tap.red ? "#FF8A80" : "white"
                    RotationAnimation on rotation { from: 0; to: 360; duration: 850; loops: Animation.Infinite; running: tap.spinning; onStopped: glyph.rotation = 0 }
                }
                Label {
                    visible: tap.label !== ""
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, 180)
                    text: tap.label
                    elide: Text.ElideRight
                    font.pixelSize: 14
                    font.weight: Font.DemiBold
                }
            }
        }
        Controls.ToolTip.visible: hovered && description !== "" && !solid && label === ""
        Controls.ToolTip.delay: 500
        Controls.ToolTip.text: description
    }
}
