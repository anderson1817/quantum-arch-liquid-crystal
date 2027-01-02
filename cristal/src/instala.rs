//! Instalar, quitar y reiniciar la shell sin dejar el escritorio en negro.
use std::{env, fs, io::Write, os::unix::{fs::PermissionsExt, process::CommandExt}, path::{Path, PathBuf}, process::{Command, Stdio}, thread::sleep, time::{Duration, Instant}};
type Rs<T> = Result<T, String>;

macro_rules! mio { ($($n:literal),*) => { &[("services/Cristal.qml", include_str!("../qml/services/Cristal.qml")) $(, (concat!("modules/cristal/", $n), include_str!(concat!("../qml/modules/cristal/", $n))))*] } }
const NUEVOS: &[(&str, &str)] = mio!("Bandeja.qml", "Ajustes.qml", "Vivo.qml", "Deslizador.qml", "Pastilla.qml", "Carta.qml", "Muestra.qml", "Portada.qml", "Fotito.qml", "Lamina.qml", "Cursores.qml");
/// Lo que se cambia de tu shell: línea por línea, y se deshace igual. Lo de shell.qml es imprescindible; lo demás es adorno.
const CAMBIOS: &[(&str, &str, &str)] = &[
    ("shell.qml", "import \"modules/bar\"\n", "import \"modules/bar\"\nimport \"modules/cristal\"\n"),
    ("shell.qml", "LazyLoader { active: Parts.top === \"caelestial\"; Scope { Bar {} DashboardZone {} } }",
     "LazyLoader { active: Parts.top === \"caelestial\" && !Cristal.on; Bar {} }\n                LazyLoader { active: Parts.top === \"caelestial\"; DashboardZone {} }\n                // Cristal (Rust) dibuja la barra, la isla y el dock; si falla, vuelven estos (services/Cristal.qml)\n                LazyLoader { active: Cristal.on && Cristal.trayOpen; Bandeja {} }"),
    ("shell.qml", "LazyLoader { active: Parts.dock === \"quantum\"; Dock {} }", "LazyLoader { active: Parts.dock === \"quantum\" && !Cristal.on; Dock {} }"),
    ("shell.qml", "LazyLoader { active: !Aurora.bar; Island {} }", "LazyLoader { active: !Aurora.bar && !Cristal.on; Island {} }"),
    ("shell.qml", "                StartPulsar {}\n", "                LazyLoader { active: !Cristal.on; StartPulsar {} }\n"),
    ("shell.qml", "                ControlCenter {}\n", "                LazyLoader { active: !Cristal.on; ControlCenter {} }\n"),
    ("shell.qml", "                Dashboard {}\n", "                LazyLoader { active: !Cristal.on; Dashboard {} }\n"),
    ("shell.qml", "                WallpaperPicker {}\n", "                LazyLoader { active: !Cristal.on; WallpaperPicker {} }\n"),
    ("shell.qml", "                SessionMenu {}\n", "                LazyLoader { active: !Cristal.on; SessionMenu {} }\n"),
    ("shell.qml", "Quickshell.execDetached([\"quantum-center\", \"--autostart\"]);", "Quickshell.execDetached(Cristal.centro.concat([\"--autostart\"]));"),
    ("modules/bar/SysmonItem.qml", "Quickshell.execDetached([\"quantum-center\", \"--page\", \"sistema\"])", "Quickshell.execDetached(Cristal.on ? Cristal.centro.concat([\"--page\", \"sistema\"]) : [\"quantum-center\", \"--page\", \"sistema\"])"),
    ("modules/personalize/DisplayPage.qml", "Quickshell.execDetached([\"quantum-center\", \"--displays\"])", "Quickshell.execDetached(Cristal.on ? Cristal.centro.concat([\"--displays\"]) : [\"quantum-center\", \"--displays\"])"),
    ("services/Wm.qml", "if (!namelessId(w.appId)) return DesktopEntries.heuristicLookup(w.appId);", "if (!namelessId(w.appId)) return DesktopEntries.heuristicLookup(w.appId) ?? tailEntry(w.appId);"),
    ("services/Wm.qml", "    function entryOf(w: Toplevel): var {\n", "    // «io.github.yapfast.Yapfast» es «Yapfast»: sin esto salía dos veces\n    function tailEntry(id: string): var {\n        const c = s => String(s).toLowerCase().replace(/[^a-z0-9]/g, \"\"), t = c(id.split(\".\").pop());\n        return t.length > 3 ? DesktopEntries.applications.values.find(a => !a.noDisplay && c(a.name) === t) ?? null : null;\n    }\n    function entryOf(w: Toplevel): var {\n"),
    ("modules/personalize/Personalize.qml", "            // ======================================================== menú lateral\n", "            // cristal: el mismo vidrio de los paneles detrás de toda la ventana\n            Lamina { anchors.fill: parent; z: -1; visible: Cristal.on }\n            // ======================================================== menú lateral\n"),
    ("modules/personalize/Personalize.qml", "                width: 290\n                height: parent.height\n                color: Theme.dark ? Qt.darker(Theme.surface, 1.18) : Qt.darker(Theme.surface, 1.04)\n", "                x: Cristal.on ? 12 : 0; y: Cristal.on ? 12 : 0\n                width: Cristal.on ? 228 : 290\n                height: parent.height - 2 * y\n                Carta { anchors.fill: parent; visible: Cristal.on }\n                color: Cristal.on ? \"transparent\" : Theme.dark ? Qt.darker(Theme.surface, 1.18) : Qt.darker(Theme.surface, 1.04)\n"),
    ("modules/personalize/Personalize.qml", "                                    implicitHeight: 44; radius: 12\n                                    color: on ? Theme.alpha(Theme.primary, 0.18) : navArea.containsMouse ? Theme.alpha(Theme.fg, 0.05) : \"transparent\"\n", "                                    implicitHeight: Cristal.on ? 38 : 44; radius: Cristal.on ? 19 : 12\n                                    Carta { anchors.fill: parent; radius: 19; on: true; visible: Cristal.on && nav.on }\n                                    color: Cristal.on ? (navArea.containsMouse && !on ? Theme.alpha(Theme.fg, 0.13) : \"transparent\") : on ? Theme.alpha(Theme.primary, 0.18) : navArea.containsMouse ? Theme.alpha(Theme.fg, 0.05) : \"transparent\"\n"),
    ("modules/personalize/Group.qml", "        color: Theme.surfaceContainer\n", "        color: Cristal.on ? Theme.alpha(Theme.fg, 0.065) : Theme.surfaceContainer\n"),
    ("modules/personalize/ChoiceCard.qml", "    radius: Theme.radiusLarge\n    color: area.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh\n", "    radius: Cristal.on ? 24 : Theme.radiusLarge\n    color: Cristal.on ? Theme.alpha(Theme.fg, selected ? 0.20 : area.containsMouse ? 0.15 : 0.075) : area.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh\n"),
    ("modules/personalize/Home.qml", "        color: area.containsMouse ? Theme.surfaceHigh : Theme.surfaceContainer\n", "        color: Cristal.on ? Theme.alpha(Theme.fg, area.containsMouse ? 0.14 : 0.07) : area.containsMouse ? Theme.surfaceHigh : Theme.surfaceContainer\n"),
    ("modules/personalize/Home.qml", "        color: Theme.surfaceContainer\n", "        color: Cristal.on ? Theme.alpha(Theme.fg, 0.07) : Theme.surfaceContainer\n"),
    ("modules/launcher/Launcher.qml", "!== \"pulsar\") || Shell.clipboardMode)\n", "!== \"pulsar\" && (!Cristal.on || Parts.launcher === \"aurora\")) || (Shell.clipboardMode && !Cristal.on))\n"),
    ("modules/personalize/StylesPage.qml", "description: j.description || \"\",", "description: !Cristal.bin || j.description === \"undefined\" ? \"\" : j.description || \"\", // cristal:"),
    ("services/Glass.qml", "return p.base === \"\" ? Theme.dark : p.dark; }", "return p.base === \"\" || p.v === \"cristal\" ? Theme.dark : p.dark; } // cristal: sigue al modo claro"),
    ("services/Glass.qml", "return p.base === \"\" ? Theme.panelBase : Qt.color(p.base); }", "return p.base === \"\" ? Theme.panelBase : p.v !== \"cristal\" ? Qt.color(p.base) : !Theme.dark ? Qt.color(\"#F3F6FA\") : Qt.color(p.base); } // cristal: claro en modo claro"),
    ("services/Glass.qml", "return p.base === \"\" ? Theme.fg : p.dark ?", "return p.base === \"\" ? Theme.fg : darkOf(p) ? /* // cristal: */"),
    ("modules/Background.qml", "            id: over\n            visible: false\n            onStatusChanged: {\n", "            id: over\n            visible: false\n            // cristal: si solo se afinó la imagen del mismo fondo, el círculo sigue; antes se vaciaba y empezaba otra vez\n            retainWhileLoading: true\n            property string wallOf: \"\"\n            onStatusChanged: {\n                if (status === Image.Ready && wallOf === win.wall && source.toString() === win.source) { if (!win.revealing) under.source = source; return; }\n                if (status === Image.Ready) wallOf = win.wall;\n"),
    ("modules/personalize/ColorsPage.qml", "                        source: page.thumb(tile.modelData)\n", "                        property bool plain: false\n                        source: Cristal.on && !plain ? Cristal.mini(tile.modelData) : page.thumb(tile.modelData)\n"),
    ("modules/personalize/ColorsPage.qml", "onStatusChanged: if (status === Image.Error) source = Settings.wallThumbFallback(tile.modelData)", "onStatusChanged: if (status === Image.Error) { if (Cristal.on && !plain) plain = true; else source = Settings.wallThumbFallback(tile.modelData); }"),
    ("modules/lock/LockSurface.qml", "        color: Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, 0.78)\n        border.width: 1\n        border.color: Qt.rgba(1, 1, 1, 0.07)\n", "        color: Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, !Cristal.on ? 0.78 : Theme.dark ? 0.42 : 0.62)\n        border.width: Cristal.on ? 2 : 1\n        border.color: Qt.rgba(1, 1, 1, Cristal.on ? 0.30 : 0.07)\n"),
    ("modules/lock/LockSurface.qml", "            anchors.fill: parent\n            opacity: 0.6\n            layer.enabled: true\n", "            anchors.fill: parent\n            visible: !Cristal.on\n            opacity: 0.6\n            layer.enabled: true\n"),
    ("modules/lock/LockSurface.qml", "                            radius: 27\n                            color: Theme.surfaceHigh\n", "                            radius: 27\n                            color: Cristal.on ? Theme.alpha(Theme.fg, 0.10) : Theme.surfaceHigh\n"),
    ("modules/lock/cards/LockCard.qml", "    color: Qt.rgba(Theme.surfaceContainer.r, Theme.surfaceContainer.g, Theme.surfaceContainer.b, 0.72)\n", "    color: Cristal.on ? Theme.alpha(Theme.fg, 0.08) : Qt.rgba(Theme.surfaceContainer.r, Theme.surfaceContainer.g, Theme.surfaceContainer.b, 0.72)\n"),
    ("modules/lock/cards/LockCard.qml", ": Qt.rgba(1, 1, 1, 0.06)\n", ": Qt.rgba(1, 1, 1, Cristal.on ? 0.14 : 0.06)\n"),
    ("components/GlassPane.qml", "        border.color: root.kind === \"deck\" ? Glass.deckRim : Glass.rim\n", "        border.color: root.kind === \"deck\" ? Glass.deckRim : Cristal.on ? Qt.rgba(1, 1, 1, Glass.dark ? 0.36 : 0.75) : Glass.rim\n"),
    ("modules/snap/SnapLayouts.qml", "                        color: Theme.alpha(Theme.surface, 0.94)\n", "                        color: Theme.alpha(Theme.surface, Cristal.on ? 0.80 : 0.94)\n"),
    ("modules/desktop/DesktopIcons.qml", "        radius: Theme.radius\n        color: Theme.alpha(Theme.surface, 0.98)\n", "        radius: Cristal.on ? 22 : Theme.radius\n        color: Cristal.on ? \"transparent\" : Theme.alpha(Theme.surface, 0.98)\n        GlassPane { anchors.fill: parent; visible: Cristal.on; kind: \"panel\"; radius: parent.radius; offX: parent.x; offY: parent.y; screenW: win.width; screenH: win.height }\n"),
    ("modules/personalize/Personalize.qml", "import qs.components\n", "import qs.components\nimport \"../cristal\"\n"),
    ("modules/personalize/Personalize.qml", "            implicitWidth: 1440\n            implicitHeight: 880\n", "            implicitWidth: Cristal.on ? 1100 : 1440\n            implicitHeight: Cristal.on ? 640 : 880\n"),
    ("modules/personalize/Personalize.qml", "            readonly property var pages: [\n", "            readonly property var pages: (Cristal.on ? [{ id: \"cristal\", i: \"water_drop\", t: I18n.t(\"Cristal\"), h: I18n.t(\"El vidrio, la animación y la fluidez de cada menú. Todo cambia en vivo.\"), c: cristalPage }] : []).concat([\n"),
    ("modules/personalize/Personalize.qml", "c: cursorsPage },\n            ]\n", "c: cursorsPage },\n            ])\n"),
    ("modules/personalize/Personalize.qml", "            readonly property var index: [\n", "            readonly property var index: [\n                [I18n.t(\"cristal vidrio desenfoque tinte borde refracción liquid glass blur\"), \"cristal\", I18n.t(\"Vidrio de cada menú\")], [I18n.t(\"animación animaciones velocidad rápido lento fluidez fps rebote\"), \"cristal\", I18n.t(\"Animación y fluidez\")],\n"),
    ("modules/personalize/Personalize.qml", "            Component { id: colorsPage; ColorsPage {} }\n", "            Component { id: colorsPage; ColumnLayout { spacing: 16; Carta { visible: Cristal.on; Layout.fillWidth: true; implicitHeight: vivo.implicitHeight + 28; Vivo { id: vivo; x: 20; y: 14; width: parent.width - 40 } } ColorsPage { Layout.fillWidth: true } } }\n            Component { id: cristalPage; Ajustes {} }\n            Component { id: portada; Portada { onGo: id => win.go(id) } }\n"),
    ("modules/personalize/Personalize.qml", "                    anchors.margins: 18\n                    spacing: 3\n", "                    anchors.margins: Cristal.on ? 10 : 18\n                    spacing: Cristal.on ? 2 : 3\n"),
    ("modules/personalize/Personalize.qml", "                            Layout.preferredWidth: 40; Layout.preferredHeight: 40\n", "                            Layout.preferredWidth: Cristal.on ? 34 : 40; Layout.preferredHeight: Cristal.on ? 34 : 40\n"),
    ("modules/personalize/Personalize.qml", "                        Txt { text: I18n.t(\"Personalizar\"); font.pixelSize: Theme.textTitle; font.weight: Font.Bold }\n", "                        Column { Txt { text: I18n.t(\"Personalizar\"); font.pixelSize: Cristal.on ? 16 : Theme.textTitle; font.weight: Cristal.on ? Font.DemiBold : Font.Bold } Txt { visible: Cristal.on; text: \"Quantum Glass · by Root\"; color: Theme.fgMuted; font.pixelSize: 12 } }\n"),
    ("modules/personalize/Personalize.qml", "                        implicitHeight: 42; radius: 21\n                        color: Theme.surfaceContainer\n", "                        implicitHeight: Cristal.on ? 38 : 42; radius: height / 2\n                        color: Cristal.on ? Theme.alpha(Theme.fg, 0.07) : Theme.surfaceContainer\n"),
    ("modules/personalize/Personalize.qml", "                                        visible: nav.on\n", "                                        visible: nav.on && !Cristal.on\n"),
    ("modules/personalize/Personalize.qml", "size: 21\n                                           fill: nav.on ? 1 : 0; color: nav.on ? Theme.primary : Theme.fgMuted }\n", "size: Cristal.on ? 18 : 21\n                                           fill: nav.on && !Cristal.on ? 1 : 0; color: Cristal.on ? Theme.fg : nav.on ? Theme.primary : Theme.fgMuted }\n"),
    ("modules/personalize/Personalize.qml", "                                    Txt { x: 52; anchors", "                                    Txt { x: Cristal.on ? 46 : 52; anchors"),
    ("modules/personalize/Personalize.qml", "font.weight: nav.on ? Font.DemiBold : Font.Normal\n                                          color: nav.on ? Theme.fg : Theme.fgMuted }\n", "font.weight: Cristal.on ? Font.Medium : nav.on ? Font.DemiBold : Font.Normal\n                                          color: nav.on || Cristal.on ? Theme.fg : Theme.fgMuted }\n"),
    ("modules/personalize/Personalize.qml", "                readonly property bool shown: win.width >= 1250\n", "                readonly property bool shown: win.width >= 1250 && !Cristal.on\n"),
    ("modules/personalize/Personalize.qml", "                    x: 40; y: 34\n                    width: flick.width - 80\n                    spacing: 24\n", "                    x: Cristal.on ? 20 : 40; y: Cristal.on ? 20 : 34\n                    width: flick.width - 2 * x\n                    spacing: Cristal.on ? 16 : 24\n"),
    ("modules/personalize/Personalize.qml", "font.pixelSize: Theme.textTitle + 10; font.weight: Font.Black }\n", "font.pixelSize: Cristal.on ? 32 : Theme.textTitle + 10; font.letterSpacing: Cristal.on ? -0.8 : 0; font.weight: Cristal.on ? Font.DemiBold : Font.Black }\n"),
    ("modules/personalize/Personalize.qml", "                            visible: !previewCol.shown\n                            Layout.topMargin: 6\n", "                            // cristal: arriba a la derecha y sin ocupar lugar. Antes empujaba la página al primer cambio y el siguiente clic caía en otro botón\n                            visible: !previewCol.shown\n                            opacity: !Cristal.on || Settings.changed ? 1 : 0\n                            Layout.alignment: Cristal.on ? Qt.AlignRight : Qt.AlignLeft\n                            Layout.topMargin: Cristal.on ? -implicitHeight - 32 : 6\n                            Layout.bottomMargin: Cristal.on ? 32 : 0\n"),
    ("modules/personalize/Personalize.qml", "sourceComponent: win.page ? win.page.c : homePage\n", "sourceComponent: win.page ? win.page.c : Cristal.on ? portada : homePage\n"),
    ("modules/personalize/Segmented.qml", "    color: Theme.surfaceHigh\n", "    color: Cristal.on ? Theme.alpha(Theme.fg, 0.075) : Theme.surfaceHigh\n"),
    ("modules/personalize/Segmented.qml", "        color: Theme.primaryContainer\n", "        color: Cristal.on ? Theme.alpha(Theme.fg, 0.20) : Theme.primaryContainer\n"),
    ("modules/personalize/Segmented.qml", "                        color: opt.on ? Theme.primaryContainerFg : Theme.fg\n                    }\n                    Txt {\n", "                        color: opt.on && !Cristal.on ? Theme.primaryContainerFg : Theme.fg\n                    }\n                    Txt {\n"),
    ("modules/personalize/Segmented.qml", "                        font.weight: Font.DemiBold\n                        color: opt.on ? Theme.primaryContainerFg : Theme.fg\n", "                        font.weight: Font.DemiBold\n                        color: opt.on && !Cristal.on ? Theme.primaryContainerFg : Theme.fg\n"),
    ("modules/personalize/Slider.qml", "        height: 8\n        radius: 4\n        color: Theme.surfaceHighest\n", "        height: Cristal.on ? 6 : 8\n        radius: height / 2\n        color: Cristal.on ? Theme.alpha(Theme.fg, 0.24) : Theme.surfaceHighest\n"),
    ("modules/personalize/Slider.qml", "            height: parent.height\n            radius: 4\n            color: Theme.primary\n", "            height: parent.height\n            radius: height / 2\n            color: Cristal.on ? Theme.alpha(Theme.fg, 0.34) : Theme.primary\n"),
    ("modules/personalize/Slider.qml", "            width: drag.pressed ? 24 : 20\n            height: width\n            radius: width / 2\n            color: Theme.primary\n            border.width: 4\n            border.color: Theme.surfaceContainer\n", "            width: Cristal.on ? 28 : drag.pressed ? 24 : 20\n            height: Cristal.on ? 18 : width\n            radius: height / 2\n            color: Cristal.on ? \"#F5F8FA\" : Theme.primary\n            border.width: Cristal.on ? 1 : 4\n            border.color: Cristal.on ? Qt.rgba(0, 0, 0, 0.18) : Theme.surfaceContainer\n"),
    ("modules/personalize/Group.qml", "        radius: Theme.radiusLarge - 6\n", "        radius: Cristal.on ? 24 : Theme.radiusLarge - 6\n"),
    ("modules/personalize/ChoiceCard.qml", "        visible: root.selected\n", "        visible: root.selected && !Cristal.on\n"),
    ("modules/personalize/ChoiceCard.qml", "    border.color: selected ? Theme.primary : Theme.alpha(Theme.fg, 0.06)\n", "    border.color: Cristal.on ? Theme.alpha(Theme.fg, selected ? 0.42 : 0.10) : selected ? Theme.primary : Theme.alpha(Theme.fg, 0.06)\n"),
    ("modules/personalize/CursorsPage.qml", "options: [{ v: 24,", "options: (Cristal.on ? [{ v: 16, t: I18n.t(\"Pequeño\") }] : []).concat([{ v: 24,"),
    ("modules/personalize/CursorsPage.qml", "t: I18n.t(\"Muy grande\") }]\n", "t: I18n.t(\"Muy grande\") }])\n"),
    ("services/Theme.qml", "    readonly property real animMult: animations === \"none\" ? 0 : ", "    // cristal: un solo ritmo para todo el escritorio, el de Personalizar › Cristal\n    readonly property real animMult: animations === \"none\" ? 0 : Cristal.on ? (Cristal.vel > 0 ? 1 / Cristal.vel : 0) : "),
    ("modules/personalize/Personalize.qml", "text: win.page ? win.page.t : I18n.t(\"Personalizar\");", "text: win.page ? win.page.t : Cristal.on ? I18n.t(\"Inicio\") : I18n.t(\"Personalizar\");"),
    ("modules/personalize/Personalize.qml", "win.page.h : I18n.t(\"Elige qué quieres cambiar\")\n", "win.page.h : Cristal.on ? I18n.t(\"Elige qué quieres cambiar. Todo se aplica al instante.\") : I18n.t(\"Elige qué quieres cambiar\")\n"),
    ("modules/personalize/CursorsPage.qml", "import qs.components\n", "import qs.components\nimport \"../cristal\"\n"),
    ("modules/personalize/CursorsPage.qml", "        icon: \"arrow_selector_tool\"\n        GridLayout {\n", "        icon: \"arrow_selector_tool\"\n        Cursores { visible: Cristal.on; themes: Cristal.on ? page.themes : []; onBorra: id => { remover.tid = id; remover.running = true; } }\n        GridLayout {\n            visible: !Cristal.on\n"),
    ("modules/personalize/CursorsPage.qml", "                model: page.themes\n", "                model: Cristal.on ? [] : page.themes\n"),
    ("components/PillButton.qml", "         : area.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh\n", "         : Cristal.on ? Theme.alpha(Theme.fg, area.containsMouse ? 0.18 : 0.10) : area.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh\n"),
    // ---- 5.1: lo que en Personalizar seguía con las piezas y los colores de antes, los cursores y el cambio de fondo
    ("modules/personalize/Toggle.qml", r##"    color: checked ? Theme.primary : Theme.surfaceHighest
    border.width: checked ? 0 : 2
    border.color: Theme.outline
"##,
     r##"    // cristal: el mismo acento y el mismo botón que los paneles
    color: Cristal.on ? (checked ? Glass.accent : Theme.alpha(Theme.fg, 0.16)) : checked ? Theme.primary : Theme.surfaceHighest
    border.width: Cristal.on ? 1 : checked ? 0 : 2
    border.color: Cristal.on ? Theme.alpha(Theme.fg, checked ? 0.10 : 0.20) : Theme.outline
"##),
    ("modules/personalize/Toggle.qml", r##"        x: root.checked ? parent.width - width - 5 : 7
        width: root.checked ? parent.height - 8 : parent.height - 14
"##,
     r##"        x: Cristal.on ? (root.checked ? parent.width - width - 3 : 3) : root.checked ? parent.width - width - 5 : 7
        width: Cristal.on ? parent.height - 6 : root.checked ? parent.height - 8 : parent.height - 14
"##),
    ("modules/personalize/Toggle.qml", r##"        color: root.checked ? Theme.primaryFg : Theme.outline
"##,
     r##"        color: Cristal.on ? "#F5F8FA" : root.checked ? Theme.primaryFg : Theme.outline
"##),
    ("modules/personalize/Toggle.qml", r##"            visible: root.checked
"##,
     r##"            visible: root.checked && !Cristal.on
"##),
    ("modules/personalize/OptionRow.qml", r##"            color: Theme.alpha(Theme.primary, 0.12)
            Icon { anchors.centerIn: parent; text: root.icon; size: 20; color: Theme.primary }"##,
     r##"            color: Cristal.on ? Theme.alpha(Theme.fg, 0.09) : Theme.alpha(Theme.primary, 0.12)
            Icon { anchors.centerIn: parent; text: root.icon; size: 20; color: Cristal.on ? Theme.fg : Theme.primary }"##),
    ("modules/personalize/Group.qml", r##"                color: Theme.alpha(Theme.primary, 0.16)
"##,
     r##"                color: Cristal.on ? Theme.alpha(Theme.fg, 0.12) : Theme.alpha(Theme.primary, 0.16)
"##),
    ("modules/personalize/Group.qml", r##"font.weight: Font.Bold; color: Theme.primary }"##,
     r##"font.weight: Font.Bold; color: Cristal.on ? Theme.fg : Theme.primary }"##),
    ("modules/personalize/MoreOptions.qml", r##"    radius: Theme.radiusLarge
    color: area.containsMouse ? Theme.alpha(Theme.fg, 0.04) : "transparent"
"##,
     r##"    radius: Cristal.on ? 24 : Theme.radiusLarge
    color: Cristal.on ? Theme.alpha(Theme.fg, area.containsMouse ? 0.12 : 0.05) : area.containsMouse ? Theme.alpha(Theme.fg, 0.04) : "transparent"
"##),
    ("components/PillButton.qml", r##"    color: primary ? (area"##,
     r##"    color: primary && Cristal.on ? (area.containsMouse ? Qt.lighter(Glass.accent, 1.06) : Glass.accent)
         : primary ? (area"##),
    ("components/PillButton.qml", r##"            size: 18
            color: root.primary ? Theme.primaryContainerFg"##,
     r##"            size: 18
            color: root.primary && Cristal.on ? Glass.accentInk : root.primary ? Theme.primaryContainerFg"##),
    ("components/PillButton.qml", r##"            font.weight: Font.DemiBold
            color: root.primary ? Theme.primaryContainerFg"##,
     r##"            font.weight: Font.DemiBold
            color: root.primary && Cristal.on ? Glass.accentInk : root.primary ? Theme.primaryContainerFg"##),
    ("modules/personalize/TaskbarPage.qml", r##"                        radius: Theme.radius
                        gradient: Gradient {
                            GradientStop { position: 0; color: Theme.alpha(Theme.primary, 0.10) }
                            GradientStop { position: 1; color: Theme.alpha(Theme.primary, 0.24) }
"##,
     r##"                        radius: Cristal.on ? 16 : Theme.radius
                        gradient: Gradient {
                            GradientStop { position: 0; color: Cristal.on ? Theme.alpha(Theme.fg, 0.05) : Theme.alpha(Theme.primary, 0.10) }
                            GradientStop { position: 1; color: Cristal.on ? Theme.alpha(Theme.fg, 0.13) : Theme.alpha(Theme.primary, 0.24) }
"##),
    ("modules/personalize/TaskbarPage.qml", r##"                            color: sc.selected ? Theme.primary : Theme.alpha(Theme.primary, 0.55)
"##,
     r##"                            color: Cristal.on ? (sc.selected ? Glass.accent : Theme.alpha(Theme.fg, 0.34)) : sc.selected ? Theme.primary : Theme.alpha(Theme.primary, 0.55)
"##),
    ("modules/personalize/TaskbarPage.qml", r##"radius: 2; color: Theme.primaryFg; opacity: 0.8 }"##,
     r##"radius: 2; color: Cristal.on ? Glass.accentInk : Theme.primaryFg; opacity: Cristal.on ? 0.55 : 0.8 }"##),
    ("modules/personalize/OrderChips.qml", r##"            radius: Theme.radius
            color: on ? (dragging ? Theme.surfaceHighest : Theme.surfaceHigh) : "transparent"
            border.width: 1
            border.color: on ? "##,
     r##"            radius: Cristal.on ? 18 : Theme.radius
            color: Cristal.on ? Theme.alpha(Theme.fg, dragging ? 0.24 : on ? 0.12 : 0.03) : on ? (dragging ? Theme.surfaceHighest : Theme.surfaceHigh) : "transparent"
            border.width: 1
            border.color: Cristal.on ? Theme.alpha(Theme.fg, chip.modelData === "apps" ? 0.40 : on ? 0.18 : 0.12) : on ? "##),
    ("modules/personalize/OrderChips.qml", r##"size: 19; fill: chip.on ? 1 : 0; color: chip.on ? Theme.primary : Theme.fgMuted }"##,
     r##"size: 19; fill: chip.on ? 1 : 0; color: !chip.on ? Theme.fgMuted : Cristal.on ? Theme.fg : Theme.primary }"##),
    ("modules/personalize/OrderChips.qml", r##"                    size: 19; fill: chip.on ? 1 : 0
                    color: chip.on ? Theme.primary : Theme.fgMuted
"##,
     r##"                    size: 19; fill: chip.on ? 1 : 0
                    color: !chip.on ? Theme.fgMuted : Cristal.on ? Glass.accent : Theme.primary
"##),
    ("modules/personalize/StylesPage.qml", r##"«Tus estilos» para no perderlo.")
            color: Theme.primary
"##,
     r##"«Tus estilos» para no perderlo.")
            color: Cristal.on ? Theme.fg : Theme.primary
"##),
    ("modules/personalize/StylesPage.qml", r##"Icon { text: "info"; size: 18; color: Theme.primary }"##,
     r##"Icon { text: "info"; size: 18; color: Cristal.on ? Theme.fg : Theme.primary }"##),
    ("modules/personalize/StylesPage.qml", r##"                    color: rstA.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh
"##,
     r##"                    color: Cristal.on ? Theme.alpha(Theme.fg, rstA.containsMouse ? 0.18 : 0.10) : rstA.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh
"##),
    ("modules/personalize/StylesPage.qml", r##"                color: Theme.surfaceHigh
                border.width: 2
                border.color: nameInput.activeFocus ? Theme.primary : "transparent"
"##,
     r##"                color: Cristal.on ? Theme.alpha(Theme.fg, 0.09) : Theme.surfaceHigh
                border.width: Cristal.on ? 1 : 2
                border.color: Cristal.on ? Theme.alpha(Theme.fg, nameInput.activeFocus ? 0.42 : 0.14) : nameInput.activeFocus ? Theme.primary : "transparent"
"##),
    ("modules/personalize/StylesPage.qml", r##"            text: page.notice
            color: Theme.primary
"##,
     r##"            text: page.notice
            color: Cristal.on ? Theme.fg : Theme.primary
"##),
    ("modules/personalize/MiniDesktop.qml", r##"light ? Qt.rgba(1, 1, 1, 0.88) : Qt.rgba(0.07, 0.07, 0.11, 0.9)
"##,
     r##"light ? Qt.rgba(1, 1, 1, Cristal.on ? 0.55 : 0.88) : Cristal.on ? Qt.rgba(0.07, 0.07, 0.11, 0.5) : Qt.rgba(0.07, 0.07, 0.11, 0.9)
"##),
    ("modules/personalize/MiniDesktop.qml", r##"get("appearance", "dynamicColors") ? Theme.primaryContainer :"##,
     r##"get("appearance", "dynamicColors") ? (Cristal.on ? Glass.accent : Theme.primaryContainer) :"##),
    ("modules/personalize/MiniDesktop.qml", r##"    radius: 10 * k
"##,
     r##"    radius: Cristal.on ? 16 : 10 * k
"##),
    ("modules/personalize/Gallery.qml", r##"                radius: Theme.radius
                color: hov.hovered ? Theme.surfaceHighest : Theme.surfaceHigh
                border.width: current ? 2 : 0
                border.color: Theme.primary
"##,
     r##"                radius: Cristal.on ? 24 : Theme.radius
                color: Cristal.on ? Theme.alpha(Theme.fg, current ? 0.20 : hov.hovered ? 0.15 : 0.075) : hov.hovered ? Theme.surfaceHighest : Theme.surfaceHigh
                border.width: current ? 2 : Cristal.on ? 1 : 0
                border.color: Cristal.on ? Theme.alpha(Theme.fg, current ? 0.42 : 0.10) : Theme.primary
"##),
    ("modules/personalize/Gallery.qml", r##"                        radius: Theme.radiusSmall
                        color: Theme.surface
"##,
     r##"                        radius: Cristal.on ? 16 : Theme.radiusSmall
                        color: Cristal.on ? Theme.alpha(Theme.fg, 0.06) : Theme.surface
"##),
    ("modules/personalize/Gallery.qml", r##"color: lkA.containsMouse ? Theme.surfaceHighest : Theme"##,
     r##"color: Cristal.on ? Theme.alpha(Theme.fg, lkA.containsMouse ? 0.18 : 0.08) : lkA.containsMouse ? Theme.surfaceHighest : Theme"##),
    ("modules/personalize/Gallery.qml", r##"        color: Theme.surfaceHigh
        border.width: 2
        border.color: inp.activeFocus ? Theme.primary : "transparent"
"##,
     r##"        color: Cristal.on ? Theme.alpha(Theme.fg, 0.09) : Theme.surfaceHigh
        border.width: Cristal.on ? 1 : 2
        border.color: Cristal.on ? Theme.alpha(Theme.fg, inp.activeFocus ? 0.42 : 0.14) : inp.activeFocus ? Theme.primary : "transparent"
"##),
    ("modules/personalize/CursorsPage.qml", r##"    property var themes: []
"##,
     r##"    // cristal: la lista ya está leída cuando entras; se revisa por detrás y solo se redibuja si cambió
    property var themes: Cristal.cursores
"##),
    ("modules/personalize/CursorsPage.qml", r##"onStreamFinished: { try { page.themes = JSON.parse(text); } catch (e) { page.themes = []; } }"##,
     r##"onStreamFinished: Cristal.leeCursores(text)"##),
    ("modules/Background.qml", r##"            if (!under.source.toString() || Theme.animMult === 0)
                under.source = source;
            else
"##,
     r##"            if (!under.source.toString() || Theme.animMult === 0)
                under.source = source;
            // cristal: llegó otro fondo con el círculo a medias. Volver el círculo a cero dejaba ver el de dos cambios atrás:
            // ahora termina rápido ese y sigue con el último que pediste
            else if (revealing && over.wallOf !== Settings.appearance.wallpaper)
                apura();
            else
"##),
    ("modules/Background.qml", r##"        component Wall: Image {
"##,
     r##"        function apura(): void {
            if (under.source.toString() === over.source.toString()) asienta();
            else if (!apuro.running) { reveal.stop(); apuro.restart(); }
        }
        // el de abajo ya es el nuevo: se quita el círculo y, si pediste otro mientras tanto, empieza ese
        function asienta(): void {
            if (under.status === Image.Loading || under.source.toString() !== over.source.toString()) return;
            revealing = false;
            over.source = "";
            if (!live && source && source !== under.source.toString()) over.source = source;
        }
        NumberAnimation { id: apuro; target: win; property: "radius"; to: win.maxRadius; duration: 140; easing.type: Easing.OutCubic; onFinished: { under.source = over.source; win.asienta(); } }

        component Wall: Image {
"##),
    ("modules/Background.qml", r##"            // al terminar, el nuevo pasa a ser el de abajo
            onFinished: under.source = over.source
"##,
     r##"            // al terminar, el nuevo pasa a ser el de abajo
            onFinished: { under.source = over.source; win.asienta(); }
"##),
    ("modules/Background.qml", r##"                if (under.status === Image.Ready && under.source === over.source) {
                    win.revealing = false;
                    over.source = "";
                }
"##,
     r##"                if (win.revealing && under.status !== Image.Null) win.asienta();
"##),
    ("modules/Background.qml", r##"            cache: false
            sourceSize"##,
     r##"            cache: false
            retainWhileLoading: true // cristal: sin un cuadro vacío entre una imagen y otra
            sourceSize"##),
    ("modules/personalize/ColorsPage.qml", r##"                border.width: on ? 3 : 0
                border.color: Theme.primary
"##,
     r##"                border.width: on ? 3 : 0
                border.color: Cristal.acento
"##),
    ("modules/personalize/ColorsPage.qml", r##"                    width: 26; height: 26; radius: 13; color: Theme.primary
                    Icon { anchors.centerIn: parent; text: "check"; size: 18; color: Theme.primaryFg }
"##,
     r##"                    width: 26; height: 26; radius: 13; color: Cristal.acento
                    Icon { anchors.centerIn: parent; text: "check"; size: 18; color: Cristal.acentoTinta }
"##),
    ("modules/personalize/ColorsPage.qml", r##"                    color: Theme.surfaceHigh
"##,
     r##"                    color: Cristal.medio
"##),
    ("modules/personalize/ColorsPage.qml", r##"                    border.color: Theme.primary
"##,
     r##"                    border.color: Cristal.acento
"##),
    ("modules/personalize/ColorsPage.qml", r##"                        width: 26; height: 26; radius: 13; color: Theme.primary
                        Icon { anchors.centerIn: parent; text: "check"; size: 18; color: Theme.primaryFg }
"##,
     r##"                        width: 26; height: 26; radius: 13; color: Cristal.acento
                        Icon { anchors.centerIn: parent; text: "check"; size: 18; color: Cristal.acentoTinta }
"##),
    ("modules/personalize/ColorsPage.qml", r##"                color: on ? Theme.primaryContainer : dynArea.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh
"##,
     r##"                color: on ? Cristal.lleno : dynArea.containsMouse ? Cristal.alto : Cristal.medio
"##),
    ("modules/personalize/ColorsPage.qml", r##"                    Icon { anchors.verticalCenter: parent.verticalCenter; text: "wallpaper"; size: 18; fill: 1; color: dyn.on ? Theme.primaryContainerFg : Theme.primary }
                    Txt { anchors.verticalCenter: parent.verticalCenter; text: I18n.t("Del fondo de pantalla"); font.weight: Font.DemiBold; color: dyn.on ? Theme.primaryContainerFg : Theme.fg }
"##,
     r##"                    Icon { anchors.verticalCenter: parent.verticalCenter; text: "wallpaper"; size: 18; fill: 1; color: dyn.on ? Cristal.llenoTinta : Cristal.acento }
                    Txt { anchors.verticalCenter: parent.verticalCenter; text: I18n.t("Del fondo de pantalla"); font.weight: Font.DemiBold; color: dyn.on ? Cristal.llenoTinta : Theme.fg }
"##),
    ("modules/personalize/ColorsPage.qml", r##"                radius: 22
                color: Theme.surfaceHigh
"##,
     r##"                radius: 22
                color: Cristal.medio
"##),
    ("modules/personalize/ColorsPage.qml", r##"                border.color: hexIn.activeFocus || page.customAccent ? Theme.primary : Theme.alpha(Theme.fg, 0.1)
"##,
     r##"                border.color: hexIn.activeFocus || page.customAccent ? Cristal.acento : Theme.alpha(Theme.fg, 0.1)
"##),
    ("modules/personalize/ColorsPage.qml", r##"                        color: /^#[0-9a-fA-F]{6}$/.test(hexIn.text) ? hexIn.text : Theme.surfaceHighest
"##,
     r##"                        color: /^#[0-9a-fA-F]{6}$/.test(hexIn.text) ? hexIn.text : Cristal.alto
"##),
    ("modules/personalize/ColorsPage.qml", r##"            clip: true
            color: Theme.surfaceHigh
"##,
     r##"            clip: true
            color: Cristal.medio
"##),
    ("modules/personalize/ColorsPage.qml", r##"                    color: on ? Theme.primaryContainer : gpArea.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh
"##,
     r##"                    color: on ? Cristal.lleno : gpArea.containsMouse ? Cristal.alto : Cristal.medio
"##),
    ("modules/personalize/ColorsPage.qml", r##"                        Icon { anchors.verticalCenter: parent.verticalCenter; text: gp.on ? "check_circle" : gp.modelData.i; size: 18; fill: gp.on ? 1 : 0; color: gp.on ? Theme.primaryContainerFg : Theme.fg }
                        Txt { anchors.verticalCenter: parent.verticalCenter; text: gp.modelData.t; font.weight: Font.DemiBold; color: gp.on ? Theme.primaryContainerFg : Theme.fg }
"##,
     r##"                        Icon { anchors.verticalCenter: parent.verticalCenter; text: gp.on ? "check_circle" : gp.modelData.i; size: 18; fill: gp.on ? 1 : 0; color: gp.on ? Cristal.llenoTinta : Theme.fg }
                        Txt { anchors.verticalCenter: parent.verticalCenter; text: gp.modelData.t; font.weight: Font.DemiBold; color: gp.on ? Cristal.llenoTinta : Theme.fg }
"##),
    ("modules/personalize/ColorsPage.qml", r##"                        color: modelData.t ? (on ? Theme.primaryContainer : Theme.surfaceHigh) : modelData.v
"##,
     r##"                        color: modelData.t ? (on ? Cristal.lleno : Cristal.medio) : modelData.v
"##),
    ("modules/personalize/ColorsPage.qml", r##"                              font.pixelSize: Theme.textSmall; font.weight: Font.DemiBold; color: tint.on ? Theme.primaryContainerFg : Theme.fg }
"##,
     r##"                              font.pixelSize: Theme.textSmall; font.weight: Font.DemiBold; color: tint.on ? Cristal.llenoTinta : Theme.fg }
"##),
    ("modules/personalize/LockPage.qml", r##"                            color: Theme.surfaceHigh
"##,
     r##"                            color: Cristal.medio
"##),
    ("modules/personalize/LockPage.qml", r##"                                    color: Theme.alpha(Theme.primary, 0.14)
                                    Icon { anchors.centerIn: parent; text: row.it.i; size: 20; color: Theme.primary }
"##,
     r##"                                    color: Theme.alpha(Cristal.dibujo, 0.14)
                                    Icon { anchors.centerIn: parent; text: row.it.i; size: 20; color: Cristal.dibujo }
"##),
    ("modules/personalize/LockPage.qml", r##"                    width: chipRow.implicitWidth + 20; height: 44; radius: 22
                    color: Theme.surfaceHigh
"##,
     r##"                    width: chipRow.implicitWidth + 20; height: 44; radius: 22
                    color: Cristal.medio
"##),
    ("modules/personalize/LockPage.qml", r##"                        Icon { anchors.verticalCenter: parent.verticalCenter; text: chip.it.i; size: 18; color: Theme.primary }
"##,
     r##"                        Icon { anchors.verticalCenter: parent.verticalCenter; text: chip.it.i; size: 18; color: Cristal.dibujo }
"##),
    ("modules/personalize/LockPage.qml", r##"                implicitWidth: 240; implicitHeight: 40; radius: 20
                color: Theme.surfaceHigh
"##,
     r##"                implicitWidth: 240; implicitHeight: 40; radius: 20
                color: Cristal.medio
"##),
    ("modules/personalize/LockPage.qml", r##"                border.color: cityIn.activeFocus ? Theme.primary : Theme.alpha(Theme.fg, 0.1)
"##,
     r##"                border.color: cityIn.activeFocus ? Cristal.acento : Theme.alpha(Theme.fg, 0.1)
"##),
    ("modules/personalize/SoundsPage.qml", r##"                    color: on ? Theme.alpha(Theme.primary, 0.16) : spa.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh
                    border.width: on ? 2 : 0; border.color: Theme.primary
"##,
     r##"                    color: on ? Theme.alpha(Cristal.acento, 0.16) : spa.containsMouse ? Cristal.alto : Cristal.medio
                    border.width: on ? 2 : 0; border.color: Cristal.acento
"##),
    ("modules/personalize/SoundsPage.qml", r##"                    Icon { x: 14; anchors.verticalCenter: parent.verticalCenter; text: sp.modelData.icon; size: 22; fill: 1; color: Theme.primary }
"##,
     r##"                    Icon { x: 14; anchors.verticalCenter: parent.verticalCenter; text: sp.modelData.icon; size: 22; fill: 1; color: Cristal.dibujo }
"##),
    ("modules/personalize/SoundsPage.qml", r##"                        color: sp.playing ? Theme.primary : pa.containsMouse ? Theme.alpha(Theme.fg, 0.12) : Theme.alpha(Theme.fg, 0.06)
                        Icon { anchors.centerIn: parent; text: sp.playing ? "stop" : "play_arrow"; size: 22; fill: 1; color: sp.playing ? Theme.primaryFg : Theme.fg }
"##,
     r##"                        color: sp.playing ? Cristal.acento : pa.containsMouse ? Theme.alpha(Theme.fg, 0.12) : Theme.alpha(Theme.fg, 0.06)
                        Icon { anchors.centerIn: parent; text: sp.playing ? "stop" : "play_arrow"; size: 22; fill: 1; color: sp.playing ? Cristal.acentoTinta : Theme.fg }
"##),
    ("modules/personalize/InputPage.qml", r##"            color: Theme.surfaceHighest
"##,
     r##"            color: Cristal.alto
"##),
    ("modules/personalize/InputPage.qml", r##"            Rectangle { visible: !art.pad; anchors.horizontalCenter: parent.horizontalCenter; y: 16; width: 8; height: 18; radius: 4; color: Theme.primary }
"##,
     r##"            Rectangle { visible: !art.pad; anchors.horizontalCenter: parent.horizontalCenter; y: 16; width: 8; height: 18; radius: 4; color: Cristal.acento }
"##),
    ("modules/personalize/InputPage.qml", r##"                Repeater { model: 2; Rectangle { width: 16; height: 16; radius: 8; color: Theme.primary } }
"##,
     r##"                Repeater { model: 2; Rectangle { width: 16; height: 16; radius: 8; color: Cristal.acento } }
"##),
    ("modules/personalize/InputPage.qml", r##"            Icon { anchors.horizontalCenter: parent.horizontalCenter; text: art.natural ? "north" : "south"; size: 18; color: Theme.primary }
"##,
     r##"            Icon { anchors.horizontalCenter: parent.horizontalCenter; text: art.natural ? "north" : "south"; size: 18; color: Cristal.acento }
"##),
    ("modules/personalize/InputPage.qml", r##"        radius: 14; color: Theme.surfaceHigh; clip: true
"##,
     r##"        radius: 14; color: Cristal.medio; clip: true
"##),
    ("modules/personalize/InputPage.qml", r##"                color: index % 2 ? Theme.alpha(Theme.primary, 0.1) : "transparent"
"##,
     r##"                color: index % 2 ? Theme.alpha(Cristal.acento, 0.1) : "transparent"
"##),
    ("modules/personalize/ProfilePage.qml", r##"                color: on ? Theme.alpha(Theme.primary, 0.1) : Theme.surfaceHigh
"##,
     r##"                color: on ? Theme.alpha(Cristal.acento, 0.1) : Cristal.medio
"##),
    ("modules/personalize/ProfilePage.qml", r##"                border.color: on ? Theme.primary : Theme.alpha(Theme.fg, 0.06)
"##,
     r##"                border.color: on ? Cristal.acento : Theme.alpha(Theme.fg, 0.06)
"##),
    ("modules/personalize/ProfilePage.qml", r##"                        color: card.on ? Theme.primary : Theme.alpha(Theme.primary, 0.12)
                        Icon { anchors.centerIn: parent; text: card.modelData.icon; size: 28; fill: card.on ? 1 : 0; color: card.on ? Theme.primaryFg : Theme.primary }
"##,
     r##"                        color: card.on ? Cristal.acento : Theme.alpha(Cristal.acento, 0.12)
                        Icon { anchors.centerIn: parent; text: card.modelData.icon; size: 28; fill: card.on ? 1 : 0; color: card.on ? Cristal.acentoTinta : Cristal.acento }
"##),
    ("modules/personalize/ProfilePage.qml", r##"                                color: card.on ? Theme.primary : Theme.alpha(Theme.fg, 0.08)
                                Txt { id: tg; anchors.centerIn: parent; text: card.on ? I18n.t("Tu perfil") : card.modelData.tag; font.pixelSize: Theme.textSmall; font.weight: Font.DemiBold; color: card.on ? Theme.primaryFg : Theme.fgMuted }
"##,
     r##"                                color: card.on ? Cristal.acento : Theme.alpha(Theme.fg, 0.08)
                                Txt { id: tg; anchors.centerIn: parent; text: card.on ? I18n.t("Tu perfil") : card.modelData.tag; font.pixelSize: Theme.textSmall; font.weight: Font.DemiBold; color: card.on ? Cristal.acentoTinta : Theme.fgMuted }
"##),
    ("modules/personalize/ProfilePage.qml", r##"                                    Icon { text: "check_circle"; size: 17; color: Theme.primary; anchors.verticalCenter: parent.verticalCenter }
"##,
     r##"                                    Icon { text: "check_circle"; size: 17; color: Cristal.acento; anchors.verticalCenter: parent.verticalCenter }
"##),
    ("modules/personalize/ProfilePage.qml", r##"                            Icon { text: "info"; size: 18; color: Theme.primary }
"##,
     r##"                            Icon { text: "info"; size: 18; color: Cristal.acento }
"##),
    ("modules/personalize/ModesPage.qml", r##"                        color: row.on ? Theme.primary : Theme.alpha(Theme.primary, 0.12)
                        Icon { anchors.centerIn: parent; text: row.modelData.icon; size: 22; fill: row.on ? 1 : 0; color: row.on ? Theme.primaryFg : Theme.primary }
"##,
     r##"                        color: row.on ? Cristal.acento : Theme.alpha(Cristal.acento, 0.12)
                        Icon { anchors.centerIn: parent; text: row.modelData.icon; size: 22; fill: row.on ? 1 : 0; color: row.on ? Cristal.acentoTinta : Cristal.acento }
"##),
    ("modules/personalize/ModesPage.qml", r##"                color: Theme.surfaceHigh
"##,
     r##"                color: Cristal.medio
"##),
    ("modules/personalize/CursorsPage.qml", r##"                color: addA.containsMouse ? Qt.lighter(Theme.primary, 1.1) : Theme.primary
"##,
     r##"                color: addA.containsMouse ? Qt.lighter(Cristal.acento, 1.1) : Cristal.acento
"##),
    ("modules/personalize/CursorsPage.qml", r##"                    Icon { text: installer.running ? "hourglass_top" : "upload_file"; size: 18; color: Theme.primaryFg }
                    Txt { text: installer.running ? I18n.t("Agregando…") : I18n.t("Agregar cursor…"); color: Theme.primaryFg; font.weight: Font.DemiBold }
"##,
     r##"                    Icon { text: installer.running ? "hourglass_top" : "upload_file"; size: 18; color: Cristal.acentoTinta }
                    Txt { text: installer.running ? I18n.t("Agregando…") : I18n.t("Agregar cursor…"); color: Cristal.acentoTinta; font.weight: Font.DemiBold }
"##),
    ("modules/personalize/CursorsPage.qml", r##"                color: page.msgError ? Theme.error : Theme.primary
"##,
     r##"                color: page.msgError ? Theme.error : Cristal.acento
"##),
    ("modules/personalize/DisplayPage.qml", r##"                        border.color: modelData.w && page.d.nightLight ? Theme.primary : Theme.alpha(Theme.fg, 0.1)
"##,
     r##"                        border.color: modelData.w && page.d.nightLight ? Cristal.acento : Theme.alpha(Theme.fg, 0.1)
"##),
    ("modules/personalize/DisplayPage.qml", r##"                        width: 150; height: 44; radius: 22; color: Theme.surfaceHigh
"##,
     r##"                        width: 150; height: 44; radius: 22; color: Cristal.medio
"##),
    ("modules/personalize/LauncherPage.qml", r##"                            GradientStop { position: 0; color: Theme.alpha(Theme.primary, 0.10) }
                            GradientStop { position: 1; color: Theme.alpha(Theme.primary, 0.24) }
"##,
     r##"                            GradientStop { position: 0; color: Theme.alpha(Cristal.acento, 0.10) }
                            GradientStop { position: 1; color: Theme.alpha(Cristal.acento, 0.24) }
"##),
    ("modules/personalize/LauncherPage.qml", r##"                        readonly property color ink: lc.selected ? Theme.primary : Theme.alpha(Theme.primary, 0.6)
"##,
     r##"                        readonly property color ink: lc.selected ? Cristal.acento : Theme.alpha(Cristal.acento, 0.6)
"##),
    ("modules/personalize/LauncherPage.qml", r##"                                Repeater { model: 4; Rectangle { width: 9; height: 9; radius: 2; color: Theme.alpha(Theme.primary, 0.6) } }
"##,
     r##"                                Repeater { model: 4; Rectangle { width: 9; height: 9; radius: 2; color: Theme.alpha(Cristal.acento, 0.6) } }
"##),
    ("modules/personalize/WindowsPage.qml", r##"                Rectangle { width: 70; height: 7; radius: 3.5; color: Theme.primary }
"##,
     r##"                Rectangle { width: 70; height: 7; radius: 3.5; color: Cristal.acento }
"##),
    ("modules/personalize/ColorsPage.qml", r##"                color: Theme.alpha(Theme.panelBase, Settings.appearance.panelOpacity)
"##,
     r##"                color: Cristal.on && Cristal.asp.panel ? Cristal.asp.panel : Theme.alpha(Theme.panelBase, Settings.appearance.panelOpacity)
"##),
    ("modules/lock/cards/StatsCard.qml", r##"                required property int index
                width: Math.min(118"##,
     r##"                required property int index
                // la cifra se lee sobre el líquido o sobre el vidrio, según hasta dónde llegue
                readonly property color tinta: !Cristal.on ? "white" : modelData.v > 0.5 ? (Glass.lum(modelData.c) > 0.3 ? "#16141F" : "white") : Theme.dark ? "white" : Theme.fg
                width: Math.min(118"##),
    ("modules/lock/cards/StatsCard.qml", r##"text: blob.modelData.i; size: 22; color: "white" }"##,
     r##"text: blob.modelData.i; size: 22; color: blob.tinta }"##),
    ("modules/lock/cards/StatsCard.qml", r##"font.weight: Font.Black; color: "white" }"##,
     r##"font.weight: Font.Black; color: blob.tinta }"##),
];
/// Lo que ponían versiones anteriores y ahora es distinto: solo sirve para quitarlo limpio al actualizar
const VIEJOS: &[(&str, &str, &str)] = &[
    ("modules/personalize/Personalize.qml", "                            visible: !previewCol.shown\n", "                            visible: !previewCol.shown && (!Cristal.on || Settings.changed)\n"),
    ("shell.qml", "import \"modules/cryogenic\"\n", "import \"modules/cryogenic\"\nimport \"modules/cristal\"\n"),
    ("modules/lock/LockSurface.qml", "        color: Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, 0.78)\n        border.width: 1\n        border.color: Qt.rgba(1, 1, 1, 0.07)\n", "        color: Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, Cristal.on ? 0.42 : 0.78)\n        border.width: Cristal.on ? 2 : 1\n        border.color: Qt.rgba(1, 1, 1, Cristal.on ? 0.30 : 0.07)\n"),
    ("modules/personalize/Personalize.qml", "            // ======================================================== menú lateral\n", "            // cristal: tu fondo desenfocado detrás de toda la ventana\n            Item {\n                anchors.fill: parent; z: -1; visible: Cristal.on\n                Image { anchors.fill: parent; source: Cristal.on ? Glass.wall : \"\"; sourceSize: Glass.raw ? Qt.size(48, 27) : undefined; fillMode: Image.PreserveAspectCrop; asynchronous: true; retainWhileLoading: true; smooth: true }\n                Rectangle { anchors.fill: parent; color: Theme.alpha(Theme.surface, 0.70) }\n            }\n            // ======================================================== menú lateral\n"),
    ("modules/personalize/Personalize.qml", "                width: 290\n                height: parent.height\n                color: Theme.dark ? Qt.darker(Theme.surface, 1.18) : Qt.darker(Theme.surface, 1.04)\n", "                x: Cristal.on ? 12 : 0; y: Cristal.on ? 12 : 0\n                width: Cristal.on ? 272 : 290\n                height: parent.height - 2 * y\n                radius: Cristal.on ? 26 : 0\n                border.width: Cristal.on ? 1 : 0\n                border.color: Theme.alpha(Theme.fg, 0.16)\n                color: Cristal.on ? Theme.alpha(Theme.fg, 0.07) : Theme.dark ? Qt.darker(Theme.surface, 1.18) : Qt.darker(Theme.surface, 1.04)\n"),
    ("modules/personalize/Personalize.qml", "                                    implicitHeight: 44; radius: 12\n", "                                    implicitHeight: 44; radius: Cristal.on ? 22 : 12\n"),
    ("modules/personalize/ChoiceCard.qml", "    color: area.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh\n", "    color: Cristal.on ? Theme.alpha(Theme.fg, area.containsMouse ? 0.15 : 0.08) : area.containsMouse ? Theme.surfaceHighest : Theme.surfaceHigh\n"),
];

/// Lo que un Quantum recién instalado no trae y Cristal usa. Solo se pone si falta: si ya tienes uno propio, se respeta.
const BASE: [(&str, &str); 4] = [("services/Media.qml", include_str!("../qml/base/services/Media.qml")), ("services/Glass.qml", include_str!("../qml/base/services/Glass.qml")),
    ("services/Secciones.qml", include_str!("../qml/base/services/Secciones.qml")), ("components/GlassPane.qml", include_str!("../qml/base/components/GlassPane.qml"))];
const SELLO: &str = "// cristal-base: lo puso quantum-cristal\n";
/// Los mismos cambios, escritos para la shell oficial sin modificar (quantum-shell 1.0.0-108).
const OFICIAL: &[(&str, &str, &str)] = &[
    ("modules/launcher/Launcher.qml", "Shell.launcherOpen && (!Serp.on || Shell.clipboardMode)\n", "Shell.launcherOpen && ((!Serp.on && (!Cristal.on || Parts.launcher === \"aurora\")) || (Shell.clipboardMode && !Cristal.on))\n"),
    ("services/Wm.qml", "    function fullscreenOn(screen: ShellScreen): bool { return fullscreen.covers(screen); }\n", concat!("    function fullscreenOn(screen: ShellScreen): bool { return fullscreen.covers(screen); }\n",
        "    // cristal: la app que está en pantalla completa, aunque un panel tenga el teclado\n",
        "    function fsReal(screen: ShellScreen): bool {\n        const a = active;\n        if (a && !a.minimized) return (a.fullscreen ?? false) && (a.screens?.includes(screen) ?? true);\n",
        "        return windows.some(w => w && !w.minimized && (w.fullscreen ?? false) && (w.screens?.includes(screen) ?? true));\n    }\n",
        "    function fsQuiet(screen: ShellScreen): bool { return fsReal(screen) || (fullscreen.outputs !== null && fullscreen.covers(screen)); }\n",
        "    // Algunas apps no dicen quiénes son: se buscan por el título\n",
        "    function namelessId(id: string): bool { return !id || [\"nil\", \"null\", \"unknown\", \"undefined\"].includes(id.toLowerCase()); }\n",
        "    function tailEntry(id: string): var {\n        const c = s => String(s).toLowerCase().replace(/[^a-z0-9]/g, \"\"), t = c(id.split(\".\").pop());\n",
        "        return t.length > 3 ? DesktopEntries.applications.values.find(a => !a.noDisplay && c(a.name) === t) ?? null : null;\n    }\n",
        "    function entryOf(w: Toplevel): var {\n        if (w.appId === \"org.quickshell\") return null;\n        if (!namelessId(w.appId)) return DesktopEntries.heuristicLookup(w.appId) ?? tailEntry(w.appId);\n",
        "        const t = (w.title ?? \"\").toLowerCase();\n        if (!t) return null;\n        return DesktopEntries.applications.values.filter(a => !a.noDisplay && a.name && a.name.length > 2)\n            .sort((a, b) => b.name.length - a.name.length)\n",
        "            .find(a => t === a.name.toLowerCase() || t.startsWith(a.name.toLowerCase() + \" \") || t.endsWith(\" \" + a.name.toLowerCase())) ?? null;\n    }\n")),
    ("services/Wm.qml", "            const e = DesktopEntries.heuristicLookup(w.appId);\n            const id = e?.id ?? w.appId;\n", "            const e = root.entryOf(w);\n            const id = e?.id ?? (root.namelessId(w.appId) && w.title ? w.title : w.appId); // cristal: apps sin nombre\n"),
];
type Cambio = (&'static str, &'static str, &'static str);
/// Qué cambios le tocan a este archivo tal como está, o lo que no se encontró
fn para(f: &str, s: &str) -> Result<Vec<&'static Cambio>, Vec<&'static str>> {
    let v: Vec<&Cambio> = CAMBIOS.iter().filter(|c| c.0 == f && !(c.1.contains("StartPulsar") && !s.contains("StartPulsar"))).collect();
    let falta: Vec<_> = v.iter().filter(|c| s.matches(c.1).count() != 1).map(|c| c.1.trim()).collect();
    if falta.is_empty() { return Ok(v); }
    let o: Vec<&Cambio> = OFICIAL.iter().filter(|c| c.0 == f).collect();
    if !o.is_empty() && o.iter().all(|c| s.matches(c.1).count() == 1) { Ok(o) } else { Err(falta) }
}

/// La shell que trae el sistema. Si no tienes una copia propia, Cristal trabaja sobre una copia: la del sistema no se toca.
const COPIA: &str = ".cristal-copia";
fn sistema() -> PathBuf { env::var("CRISTAL_SISTEMA").map(PathBuf::from).unwrap_or("/etc/xdg/quickshell/quantum".into()) }
fn copia_todo(de: &Path, a: &Path) -> std::io::Result<()> {
    fs::create_dir_all(a)?;
    for e in fs::read_dir(de)? {
        let (p, d) = { let e = e?; (e.path(), a.join(e.file_name())) };
        if p.is_dir() { copia_todo(&p, &d)?; } else { fs::copy(&p, &d)?; }
    }
    Ok(())
}
/// Deja lista la carpeta sobre la que se trabaja. Con una copia mía de antes, se renueva: así llega lo nuevo de Quantum.
fn prepara(r: &Rutas) -> Rs<()> {
    let mia = r.q.join(COPIA).is_file();
    if r.q.join("shell.qml").is_file() && !mia { return Ok(()); }
    let s = sistema();
    if !s.join("shell.qml").is_file() { return Err(format!("no encuentro la shell de Quantum en {}. Cristal solo funciona en Quantum Linux; no toqué nada.", s.display())); }
    if r.q.exists() && !mia && fs::read_dir(&r.q).is_ok_and(|mut d| d.next().is_some()) { return Err(format!("{} existe pero no tiene shell.qml; no toqué nada.", r.q.display())); }
    let t = r.q.with_file_name(".quantum.nuevo");
    let _ = fs::remove_dir_all(&t);
    copia_todo(&s, &t).and_then(|_| fs::write(t.join(COPIA), "copia de /etc/xdg/quickshell/quantum hecha por quantum-cristal\n")).map_err(|e| { let _ = fs::remove_dir_all(&t); format!("no pude copiar la shell: {e}") })?;
    if r.q.exists() { fs::remove_dir_all(&r.q).map_err(|e| e.to_string())?; }
    fs::rename(&t, &r.q).map_err(|e| e.to_string())
}
/// Quita lo mío. Si la carpeta era una copia, se va entera y vuelve a mandar la del sistema.
fn deshace(r: &Rutas) -> Rs<()> {
    quita(r)?;
    if r.q.join(COPIA).is_file() { fs::remove_dir_all(&r.q).map_err(|e| e.to_string())?; }
    Ok(())
}
/// El fondo desenfocado para las piezas QML: guarda la imagen una vez y contesta su color promedio
pub fn fondo(a: Vec<String>) -> Rs<()> {
    let [de, w, h, b, dir] = a.as_slice() else { return Err("uso: fondo imagen ancho alto 0|1|2 carpeta".into()) };
    let n = |s: &str| s.parse::<u32>().map_err(|_| "número no válido".to_string()).map(|x| x.clamp(16, 4096));
    let (w, h, px) = (n(w)?, n(h)?, match b.as_str() { "0" => 8u8, "2" => 30, _ => 18 });
    let f = crate::pinta::Fondo::carga(de, w * 4, h * 4, px).ok_or("no pude leer el fondo")?;
    let fecha = fs::metadata(de).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let img = format!("cristal-{:x}.png", md5::compute(format!("{de}|{w}|{h}|{px}|{fecha}")));
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // solo queda la última: no se acumulan
    for e in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() { let x = e.file_name(); let x = x.to_string_lossy(); if x.starts_with("cristal-") && x != img { let _ = fs::remove_file(e.path()); } }
    if !f.guarda(&Path::new(dir).join(&img), px, 1.0) { return Err("no pude guardar el fondo".into()); }
    println!("{{\"r\":{:.4},\"g\":{:.4},\"b\":{:.4},\"img\":\"{img}\"}}", f.prom[0], f.prom[1], f.prom[2]);
    Ok(())
}

struct Rutas { q: PathBuf, bin: PathBuf, resp: PathBuf }
fn rutas() -> Rs<Rutas> {
    let c = PathBuf::from(env::var("HOME").map_err(|_| "no sé cuál es tu carpeta personal")?);
    Ok(Rutas { q: env::var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or(c.join(".config")).join("quickshell/quantum"), bin: c.join(".local/bin/quantum-cristal"), resp: c.join("respaldos-quantum/cristal") })
}
fn escribe(p: &Path, d: &[u8]) -> Rs<()> {
    let e = |x: std::io::Error| format!("{}: {x}", p.display());
    if let Some(d) = p.parent() { fs::create_dir_all(d).map_err(e)?; }
    let mut t = p.as_os_str().to_owned(); t.push(".nuevo");
    fs::write(&t, d).map_err(e)?;
    fs::rename(&t, p).map_err(e)
}
fn puesto(s: &str) -> bool { s.contains("Cristal.") || s.contains("tailEntry") || s.contains("// cristal:") }
fn archivos() -> Vec<&'static str> { let mut v: Vec<&str> = vec![]; for c in CAMBIOS { if !v.contains(&c.0) { v.push(c.0); } } v }

fn quita(r: &Rutas) -> Rs<()> {
    teclas(r, false);
    quita_apps(r);
    for f in archivos() {
        let p = r.q.join(f);
        let Ok(mut s) = fs::read_to_string(&p) else { continue };
        if !puesto(&s) { continue; }
        // se deshacen solo mis líneas: lo que hayas cambiado después en ese archivo se queda
        for c in CAMBIOS.iter().chain(OFICIAL).filter(|c| c.0 == f).rev() { s = s.replacen(c.2, c.1, 1); }
        if puesto(&s) || s.contains("modules/cristal") { for c in VIEJOS.iter().filter(|c| c.0 == f).rev() { s = s.replacen(c.2, c.1, 1); } }
        if puesto(&s) || s.contains("modules/cristal") || s.contains("../cristal") { s = fs::read_to_string(r.resp.join(f)).map_err(|_| format!("{f} cambió y no encuentro el respaldo"))?; }
        escribe(&p, s.as_bytes())?;
    }
    for (f, _) in NUEVOS { let _ = fs::remove_file(r.q.join(f)); }
    let _ = fs::remove_dir(r.q.join("modules/cristal"));
    for (f, _) in BASE { let p = r.q.join(f); if fs::read_to_string(&p).is_ok_and(|s| s.starts_with(SELLO)) { let _ = fs::remove_file(p); } }
    Ok(())
}

// ------------------------------------------------------------------ las teclas y las barras de título
/// Super, Alt+Tab y compañía llaman a Cristal en vez de abrir otro programa cada vez. Los atajos no cambian, solo a quién avisan.
const TECLAS: [&str; 6] = ["launcher", "clipboard", "controlCenter", "dashboard", "wallpapers", "session"];
const INI: &str = "# cristal: las teclas avisan directo (quantum-cristal restaurar lo quita)";
const FIN: &str = "# fin de cristal";
const MIA: &str = "#cristal# "; // una línea tuya que Cristal reemplaza: queda guardada con esta marca
pub fn cache() -> PathBuf { env::var("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or(PathBuf::from(env::var("HOME").unwrap_or_default()).join(".cache")).join("quantum") }
fn inis() -> (PathBuf, PathBuf) {
    let casa = PathBuf::from(env::var("HOME").unwrap_or_default());
    (env::var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or(casa.join(".config")).join("quantum/wayfire-user.ini"), env::var("XDG_STATE_HOME").map(PathBuf::from).unwrap_or(casa.join(".local/state")).join("quantum/wayfire.ini"))
}
type Linea = (&'static str, &'static str, String); // sección, opción, valor
/// Las barras de las ventanas llevan el mismo color que se ve en los paneles (sin transparencia: si no, se lee encima el título
/// de la ventana de atrás) y las ventanas se abren y cierran al mismo ritmo que los menús.
fn deco() -> Vec<Linea> {
    let j: serde_json::Value = fs::read_to_string(cache().join("cristal-look.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let k = |n: &str, d: &str| { let c = j[n].as_str().unwrap_or(d); let c = c.trim_start_matches('#'); if c.len() == 6 && c.chars().all(|c| c.is_ascii_hexdigit()) { c.to_uppercase() } else { d.trim_start_matches('#').to_string() } };
    let osc = j["dark"].as_bool().unwrap_or(true);
    let tinta = k("ink", if osc { "#F1F4F8" } else { "#121A26" });
    let ms = j["ms"].as_f64().unwrap_or(240.0);
    let t = |x: f64| format!("{}ms circle", (ms * x).round().max(10.0));
    vec![("[quantum-decor]", "active_color", format!("\\#{}FF", k("barra", "#151D21"))), ("[quantum-decor]", "inactive_color", format!("\\#{}FF", k("barra2", "#1C2529"))), ("[quantum-decor]", "font_color", format!("\\#{tinta}FF")), ("[quantum-decor]", "button_icon_color", format!("\\#{tinta}FF")), ("[quantum-decor]", "button_hover_color", format!("\\#{}", if osc { "FFFFFF30" } else { "00000020" })),
        ("[animate]", "duration", t(1.0)), ("[animate]", "zoom_duration", t(1.0)), ("[animate]", "fade_duration", t(0.7)), ("[animate]", "squeezimize_duration", t(1.1)),
        ("[grid]", "duration", t(1.0)), ("[expo]", "duration", t(1.2)), ("[vswitch]", "duration", t(1.2))]
}
/// Dónde empieza mi bloque de aspecto en tu archivo
fn mi_bloque(m: &str) -> Option<usize> { ["[quantum-decor]", "[animate]", "[grid]", "[expo]", "[vswitch]"].iter().find_map(|s| m.find(&format!("{INI}\n{s}\n"))) }
/// Wayfire vigila su archivo: se reescribe encima, sin dejarlo vacío ni un instante
fn encima(viva: &Path, nueva: &str) {
    use std::os::unix::fs::FileExt;
    if let Ok(f) = fs::OpenOptions::new().write(true).open(viva) { if f.write_all_at(nueva.as_bytes(), 0).is_ok() { let _ = f.set_len(nueva.len() as u64); } }
}
fn con_deco(s: &str, d: &[Linea]) -> String {
    let mut sec = String::new();
    s.split_inclusive('\n').map(|l| {
        if l.trim_start().starts_with('[') { sec = l.trim().to_string(); }
        match l.split_once('=').and_then(|(n, _)| d.iter().find(|d| d.0 == sec && d.1 == n.trim())) { Some(d) => format!("{} = {}\n", d.1, d.2), None => l.to_string() }
    }).collect()
}
/// Cambió el fondo: las barras de título lo siguen (solo si ya las llevaba Cristal)
pub fn titulos() {
    let (mia, viva) = inis();
    let (Ok(m), Ok(v)) = (fs::read_to_string(&mia), fs::read_to_string(&viva)) else { return };
    let Some(i) = mi_bloque(&m) else { return };
    // solo lo que está en mi bloque: si una sección es tuya, manda la tuya
    let d: Vec<Linea> = deco().into_iter().filter(|d| m[i..].contains(&format!("{}\n", d.0))).collect();
    let nm = format!("{}{}", &m[..i], con_deco(&m[i..], &d));
    if nm != m { let _ = escribe(&mia, nm.as_bytes()); }
    // si el tema lo está escribiendo en este momento, no se toca: el archivo tuyo ya lleva los colores nuevos
    let quieto = fs::metadata(&viva).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t.as_millis() > 900);
    let nv = con_deco(&v, &d);
    if nv != v && quieto && v.contains("[core]") && fs::read_to_string(&viva).is_ok_and(|x| x == v) { encima(&viva, &nv); }
}
fn sin_bloques(m: &str) -> String {
    let (mut l, mut dentro) = (String::new(), false);
    for x in m.split_inclusive('\n') { if x.trim() == INI { dentro = true; } if !dentro { l.push_str(x.strip_prefix(MIA).unwrap_or(x)); } if x.trim() == FIN { dentro = false; } }
    l
}
/// El tamaño y el tema del cursor los elige Personalizar. Una línea vieja en tu archivo (de un arreglo a mano o del editor de Wayfire)
/// le gana siempre: por eso «Pequeño» se quedaba para siempre. Se guarda apagada, y vuelve igual al restaurar.
const PUNTERO: [&str; 2] = ["cursor_size", "cursor_theme"];
fn en_input(m: &str, mut f: impl FnMut(&str, &str, &str) -> Option<String>) -> String {
    let mut sec = String::new();
    m.split_inclusive('\n').map(|l| {
        if l.trim_start().starts_with('[') { sec = l.trim().to_string(); }
        match l.split_once('=') { Some((n, v)) if sec == "[input]" && PUNTERO.contains(&n.trim()) => f(l, n.trim(), v.trim()).unwrap_or(l.to_string()), _ => l.to_string() }
    }).collect()
}
fn suelta_puntero(m: &str) -> String { en_input(m, |l, _, _| Some(format!("{MIA}{l}"))) }
/// Elegiste otro cursor: si algo volvió a dejar esa línea, se aparta otra vez. Quantum ve el cambio del archivo y aplica lo tuyo.
pub fn puntero_libre() {
    let (mia, _) = inis();
    let Ok(m) = fs::read_to_string(&mia) else { return };
    let n = suelta_puntero(&m);
    if n != m { let _ = escribe(&mia, n.as_bytes()); }
}
/// En el archivo que Wayfire está usando: lo de tu archivo si lo tienes, o lo que dice Personalizar
fn puntero_vivo(v: &str, mia: &str) -> String {
    let j = fs::read_to_string(inis().0.with_file_name("settings.json")).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).unwrap_or_default();
    let mut tuyo: Vec<(String, String)> = vec![];
    en_input(mia, |_, n, x| { tuyo.retain(|t| t.0 != n); tuyo.push((n.into(), x.into())); None });
    en_input(v, |_, n, _| {
        let x = tuyo.iter().find(|t| t.0 == n).map(|t| t.1.clone()).or_else(|| if n == "cursor_size" { Some((j["mouse"]["cursorSize"].as_f64().unwrap_or(24.0) as i64).clamp(16, 64).to_string()) } else { None })?;
        Some(format!("{n} = {x}\n"))
    })
}
fn teclas(r: &Rutas, pone: bool) {
    let casa = PathBuf::from(env::var("HOME").unwrap_or_default());
    let (mia, viva) = inis();
    let (Ok(m), Ok(v)) = (fs::read_to_string(&mia), fs::read_to_string(&viva)) else { return };
    let mut pares: Vec<(String, String)> = TECLAS.iter().map(|k| (format!("qs -c quantum ipc call shell {k}"), format!("{} tecla {k}", r.bin.display()))).collect();
    for (a, b) in [("next", "alttab"), ("prev", "alttabr")] { pares.push((format!("{} {a}", casa.join(".local/bin/alttab").display()), format!("{} tecla {b}", r.bin.display()))); }
    let mut limpia = sin_bloques(&m);
    let mut bloque = String::new();
    // primero la que está en uso: dice qué atajos hay de verdad
    let deco_vieja = r.resp.join("decoracion.ini");
    let guardada = fs::read_to_string(&deco_vieja).unwrap_or_default();
    let (mut sec, mut antes) = (String::new(), String::new());
    let colores = deco();
    let habia = mi_bloque(&m).is_some();
    // las secciones que ya escribiste tú no se tocan
    let colores: Vec<Linea> = colores.into_iter().filter(|d| !limpia.lines().any(|l| l.trim() == d.0)).collect();
    let deco = pone && !colores.is_empty();
    let nueva: String = v.split_inclusive('\n').map(|l| {
        if l.trim_start().starts_with('[') { sec = l.trim().to_string(); }
        let Some((n, x)) = l.split_once('=') else { return l.to_string() };
        let (n, x) = (n.trim(), x.trim());
        if let Some(d) = colores.iter().find(|d| d.0 == sec && d.1 == n) {
            if deco { if x != d.2 { antes.push_str(&format!("{sec} {l}")); } return format!("{n} = {}\n", d.2); }
            // Cristal 4 guardaba solo las de la barra de título, sin decir la sección
            if !pone && habia && let Some(g) = guardada.lines().find_map(|g| { let (s, g) = if g.starts_with('[') { g.split_once(' ')? } else { ("[quantum-decor]", g) }; (s == sec && g.split('=').next()?.trim() == n).then_some(g) }) { return format!("{g}\n"); }
            return l.to_string();
        }
        if !n.starts_with("command_") { return l.to_string(); }
        let Some((a, b)) = pares.iter().find(|p| x == p.0 || x == p.1) else { return l.to_string() };
        if !pone { return format!("{n} = {a}\n"); }
        // si la tienes escrita en tu archivo, tu línea se guarda apagada; si dice otra cosa, se respeta
        if let Some(t) = limpia.split_inclusive('\n').find(|q| q.split('=').next().unwrap_or("").trim() == n) {
            if t.split_once('=').is_none_or(|t| t.1.trim() != a) { return l.to_string(); }
            let t = t.to_string();
            limpia = limpia.replacen(&t, &format!("{MIA}{t}"), 1);
        }
        bloque.push_str(&format!("{n} = {b}\n"));
        format!("{n} = {b}\n")
    }).collect();
    if pone && !bloque.is_empty() {
        let b = format!("{INI}\n{bloque}{FIN}\n");
        let lineas: Vec<&str> = limpia.split_inclusive('\n').collect();
        limpia = match lineas.iter().position(|l| l.trim() == "[command]") {
            Some(i) => [lineas[..=i].concat(), b, lineas[i + 1..].concat()].concat(),
            // la sección también es mía: se va con el bloque
            None => format!("{}{INI}\n[command]\n{bloque}{FIN}\n", if limpia.is_empty() || limpia.ends_with('\n') { limpia.clone() } else { format!("{limpia}\n") }),
        };
    }
    if deco {
        // el bloque se lleva también el salto que agrega: al quitarlo tu archivo queda idéntico
        if !limpia.is_empty() && !limpia.ends_with('\n') { limpia.push('\n'); }
        let mut sec = "";
        let cuerpo: String = colores.iter().map(|d| { let c = if d.0 != sec { format!("{}\n", d.0) } else { String::new() }; sec = d.0; format!("{c}{} = {}\n", d.1, d.2) }).collect();
        limpia.push_str(&format!("{INI}\n{cuerpo}{FIN}\n"));
        if !antes.is_empty() { let _ = escribe(&deco_vieja, antes.as_bytes()); }
    }
    if pone { limpia = suelta_puntero(&limpia); }
    let nueva = if limpia.contains("cursor_") || m.contains("cursor_") { puntero_vivo(&nueva, &limpia) } else { nueva };
    if limpia != m { let _ = escribe(&mia, limpia.as_bytes()); }
    if nueva != v { encima(&viva, &nueva); }
}

// ------------------------------------------------------------------ Centro Quantum y Quantum Capture
const CENTRO: &str = include_str!("../extra/centro.py");
const ORIGINAL: &str = "/usr/bin/quantum-center";
fn compartido() -> PathBuf { env::var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or(PathBuf::from(env::var("HOME").unwrap_or_default()).join(".local/share")) }
fn guion() -> PathBuf { compartido().join("quantum-cristal/centro.py") }
fn huella(p: &Path) -> Option<String> { fs::read(p).ok().map(|d| format!("{:x}", md5::compute(d))) }
const CAPTURE: [&str; 2] = ["quantum-capture", "qcap"];

/// Abre el Centro con vidrio; si falta algo, el de siempre
pub fn centro(a: Vec<String>) -> String {
    if guion().is_file() { let e = Command::new("python3").arg(guion()).args(&a).exec(); eprintln!("{e}"); }
    Command::new(ORIGINAL).args(&a).exec().to_string()
}
fn pon_apps(r: &Rutas) {
    if Path::new(ORIGINAL).is_file() || env::var("CRISTAL_CENTRO").is_ok() {
        let lanza = compartido().join("applications/quantum-center.desktop");
        let bien = escribe(&guion(), CENTRO.as_bytes()).is_ok();
        // el del menú y el del dock abren el mismo; si ya tienes uno propio, se respeta
        if bien && !lanza.exists() && let Ok(d) = fs::read_to_string("/usr/share/applications/quantum-center.desktop") {
            let d: String = d.lines().map(|l| if l.trim() == "Exec=quantum-center" { format!("Exec={} centro\n", r.bin.display()) } else { format!("{l}\n") }).collect();
            let _ = escribe(&lanza, format!("{d}X-Cristal=true\n").as_bytes());
        }
    } else { println!("Aviso: no encuentro el Centro Quantum, lo salto."); }
    if env::current_exe().is_ok_and(|e| e.with_file_name("capture").is_dir()) && let Err(e) = pon_capture(r) { println!("Aviso: Quantum Capture queda como estaba ({e})."); }
}
fn pon_capture(r: &Rutas) -> Rs<()> {
    let de = env::current_exe().map_err(|e| e.to_string())?.parent().map(|d| d.join("capture")).unwrap_or_default();
    let bin = r.bin.parent().unwrap();
    if !de.join(CAPTURE[0]).is_file() { return Err("no vino en esta carpeta".into()); }
    if !bin.join(CAPTURE[0]).is_file() { return Err("no lo tienes instalado en ~/.local/bin".into()); }
    let v = |p: PathBuf| Command::new(p).arg("--version").output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let (mia, tuya) = (v(de.join(CAPTURE[0])).ok_or("el nuevo no arranca en tu equipo")?, v(bin.join(CAPTURE[0])).unwrap_or_default());
    if mia != tuya { return Err(format!("el tuyo es {tuya} y este es {mia}")); }
    let mut h = String::new();
    for n in CAPTURE { escribe(&r.resp.join("capture").join(n), &fs::read(bin.join(n)).map_err(|e| e.to_string())?)?; }
    for n in CAPTURE {
        let d = fs::read(de.join(n)).map_err(|e| e.to_string())?;
        // con permiso de ejecución antes de ponerlo: si estás grabando, el que está abierto sigue
        let t = bin.join(format!(".{n}.nuevo"));
        fs::write(&t, &d).and_then(|_| fs::set_permissions(&t, fs::Permissions::from_mode(0o755))).and_then(|_| fs::rename(&t, bin.join(n))).map_err(|e| e.to_string())?;
        h.push_str(&format!("{:x}\n", md5::compute(&d)));
    }
    escribe(&r.resp.join("capture/puesto"), h.as_bytes())
}
// ------------------------------------------------------------------ cursores
pub fn cursores() -> Rs<()> { let t = Instant::now(); crate::cursores::pon(&compartido().join("icons"))?; println!("Cursores listos en {:.1} s: Personalizar › Cursores.", t.elapsed().as_secs_f32()); Ok(()) }
fn cursor_puesto() -> String { fs::read_to_string(inis().0.with_file_name("settings.json")).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).and_then(|j| j["mouse"]["cursorTheme"].as_str().map(String::from)).unwrap_or_default() }
fn elige_cursor(n: &str) -> bool { qs(&["-c", "quantum", "ipc", "call", "cristal", "cursor", n]); hasta(3.0, || cursor_puesto() == n) }
/// La primera vez queda puesto el de vidrio; después se respeta el que tengas
fn pon_cursores(r: &Rutas) {
    if let Err(e) = cursores() { println!("Aviso: no pude crear los cursores ({e})."); return; }
    let antes = r.resp.join("cursor-antes");
    if antes.exists() { return; }
    let a = cursor_puesto();
    if escribe(&antes, a.as_bytes()).is_ok() && !elige_cursor("Cristal") { println!("Aviso: elige el cursor en Personalizar › Cursores."); }
}
/// Antes de quitar los míos, vuelve el que tenías
fn quita_cursores(r: &Rutas) {
    let antes = r.resp.join("cursor-antes");
    let hoy = cursor_puesto();
    if hoy.starts_with("Cristal") {
        let a = fs::read_to_string(&antes).ok().filter(|s| !s.trim().is_empty()).unwrap_or("Adwaita".into());
        if !elige_cursor(a.trim()) {
            let p = inis().0.with_file_name("settings.json");
            if let Ok(s) = fs::read_to_string(&p) { let _ = escribe(&p, s.replace(&format!("\"cursorTheme\": \"{hoy}\""), &format!("\"cursorTheme\": \"{}\"", a.trim())).as_bytes()); }
        }
    }
    crate::cursores::quita(&compartido().join("icons"));
    let _ = fs::remove_file(antes);
}
fn quita_apps(r: &Rutas) {
    let _ = fs::remove_dir_all(compartido().join("quantum-cristal"));
    let l = compartido().join("applications/quantum-center.desktop");
    if fs::read_to_string(&l).is_ok_and(|s| s.contains("X-Cristal=true")) { let _ = fs::remove_file(&l); }
    let (bin, resp) = (r.bin.parent().unwrap(), r.resp.join("capture"));
    let Ok(h) = fs::read_to_string(resp.join("puesto")) else { return };
    for (n, h) in CAPTURE.iter().zip(h.lines()) {
        // solo si sigue siendo el mío: si lo actualizaste después, el tuyo se queda
        if huella(&bin.join(n)).as_deref() != Some(h) { continue; }
        let t = bin.join(format!(".{n}.nuevo"));
        let _ = fs::copy(resp.join(n), &t).and_then(|_| fs::set_permissions(&t, fs::Permissions::from_mode(0o755))).and_then(|_| fs::rename(&t, bin.join(n)));
    }
    let _ = fs::remove_file(resp.join("puesto"));
}

pub fn aplicar() -> Rs<()> {
    if env::var("USER").is_ok_and(|u| u == "root") && env::var("CRISTAL_PRUEBA").is_err() { return Err("córrelo sin sudo.".into()); }
    let r = rutas()?;
    let quantum = fs::read_to_string("/etc/os-release").is_ok_and(|s| s.lines().any(|l| l.trim_matches('"') == "ID=quantum")) || Path::new("/usr/bin/quantum-shell-start").is_file();
    if !quantum && env::var("CRISTAL_PRUEBA").is_err() { return Err("esto solo funciona en Quantum Linux; no toqué nada.".into()); }
    if Command::new("qs").arg("--version").output().is_err() { return Err("no encuentro qs (Quickshell); no toqué nada.".into()); }
    if r.q.join("shell.qml").is_file() { quita(&r)?; } // si ya estaba, se pone la versión nueva
    prepara(&r)?;
    let deja = |e: String| -> Rs<()> { let _ = deshace(&r); Err(e) };
    // primero se comprueba todo; solo después se escribe
    let mut listos: Vec<(&str, String, String)> = vec![];
    for (f, d) in BASE { if !r.q.join(f).is_file() { if let Err(e) = escribe(&r.q.join(f), format!("{SELLO}{d}").as_bytes()) { return deja(e); } } }
    for f in archivos() {
        let Ok(antes) = fs::read_to_string(r.q.join(f)) else { println!("Aviso: no está {f}, lo salto."); continue };
        match para(f, &antes) {
            Ok(v) => { let s = v.iter().fold(antes.clone(), |s, c| s.replacen(c.1, c.2, 1)); listos.push((f, antes, s)); }
            // sin estos dos Cristal no puede funcionar
            Err(x) if f == "shell.qml" || f == "services/Wm.qml" => return deja(format!("esta versión de Quantum cambió {f} y todavía no es compatible. No cambié nada.\nNo encontré:\n  {}", x.join("\n  "))),
            Err(_) => println!("Aviso: {f} cambió, ese adorno no se pone."),
        }
    }
    for f in ["modules/bar/Dock.qml", "modules/bar/Bar.qml"] {
        if !r.q.join(f).is_file() { return deja(format!("falta {f} en tu shell; no cambié nada.")); }
    }
    for (f, antes, _) in &listos { escribe(&r.resp.join(f), antes.as_bytes())?; }
    println!("Respaldo: {}", r.resp.display());

    let yo = env::current_exe().map_err(|e| e.to_string())?;
    if yo.canonicalize().ok() != r.bin.canonicalize().ok() || !r.bin.exists() { escribe(&r.bin, &fs::read(&yo).map_err(|e| e.to_string())?)?; }
    fs::set_permissions(&r.bin, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    for (f, d) in NUEVOS { escribe(&r.q.join(f), d.as_bytes())?; }
    for (f, _, s) in &listos { escribe(&r.q.join(f), s.as_bytes())?; }

    let aj = inis().0.with_file_name("cristal.json");
    if !aj.exists() && let Ok(d) = fs::read(r.resp.join("ajustes.json")) { let _ = escribe(&aj, &d); }

    println!("Reiniciando la shell (la pantalla parpadea un momento)...");
    let bien = arranca().and_then(|_| {
        let mut e = String::new();
        hasta(60.0, || { e = estado(); e.contains("\"lista\":true") || e.contains("\"fallo\":true") || e.contains("\"encaja\":false") });
        if e.contains("\"lista\":true") { sleep(Duration::from_secs(3)); e = estado(); }
        if e.contains("\"lista\":true") || e.contains("\"encaja\":false") { Ok(e) } else { Err(format!("Cristal no llegó a dibujar. Estado: {}\n{}", if e.is_empty() { "no contesta" } else { &e }, avisos())) }
    });
    match bien {
        Ok(e) if e.contains("\"encaja\":false") => { println!("Instalado, pero con tu configuración actual sigue la barra de Quantum.\nCristal funciona con el estilo Caelestial y la barra de tareas abajo."); Ok(()) }
        Ok(e) => {
            teclas(&r, true);
            pon_apps(&r);
            pon_cursores(&r);
            println!("LISTO: Cristal 6.0 funcionando.\n{e}");
            let a = avisos();
            if !a.is_empty() { println!("Avisos (inclúyelos si reportas un fallo):\n{a}"); }
            if !Path::new(ACCESO).exists() { println!("Falta la pantalla donde pones tu contraseña al encender. Es del sistema, por eso va aparte:\n  sudo {} acceso", r.bin.display()); }
            println!("Para volver atrás: quantum-cristal restaurar");
            Ok(())
        }
        Err(e) => {
            println!("{e}\nLo dejo como estaba...");
            deshace(&r)?;
            match arranca() { Ok(_) => Err("no se instaló; tu shell quedó como antes. Si lo reportas, incluye lo de arriba.".into()), Err(x) => Err(format!("los archivos quedaron como antes, pero la shell no abrió ({x}). Cierra sesión y vuelve a entrar.")) }
        }
    }
}
/// Solo cierra y abre la shell, y espera a que Cristal dibuje
pub fn reinicia() -> Rs<()> {
    arranca()?;
    let mut e = String::new();
    if hasta(60.0, || { e = estado(); e.contains("\"lista\":true") || e.contains("\"encaja\":false") }) { println!("{e}"); Ok(()) } else { Err(format!("la shell abrió, pero Cristal no llegó a dibujar. Estado: {e}")) }
}
pub fn restaurar() -> Rs<()> { let r = rutas()?; if !r.q.join("services/Cristal.qml").is_file() { return Err("Cristal no está instalado; no toqué nada.".into()); }
    quita_cursores(&r); deshace(&r)?;
    // lo que ajustaste se guarda por si vuelves a instalarlo
    let aj = inis().0.with_file_name("cristal.json");
    if aj.exists() && fs::copy(&aj, r.resp.join("ajustes.json")).is_ok() { let _ = fs::remove_file(&aj); }
    for f in ["cristal-look.json", "cristal-fondo.png"] { let _ = fs::remove_file(cache().join(f)); } arranca()?; for f in ["cristal-look.json", "cristal-fondo.png"] { let _ = fs::remove_file(cache().join(f)); }
    if Path::new(ACCESO).exists() { println!("La pantalla de contraseña sigue con vidrio. Para quitarla: sudo {} acceso quitar", r.bin.display()); }
    println!("Restaurado: todo como antes de Cristal."); Ok(()) }
pub fn llama(f: &str) -> String { qs(&["-c", "quantum", "ipc", "call", "cristal", f]) }
pub fn estado() -> String { llama("estado").lines().find(|l| l.starts_with('{')).unwrap_or("").to_string() }
fn avisos() -> String {
    let Ok(c) = Command::new("timeout").args(["6", "qs", "-c", "quantum", "log", "--no-color"]).stdin(Stdio::null()).output() else { return String::new() };
    let t = String::from_utf8_lossy(&c.stdout).into_owned();
    let mut v: Vec<&str> = t.lines().filter(|l| ["cristal", "Cristal", "Bandeja"].iter().any(|k| l.contains(k)) && ["WARN", "ERROR", "Error"].iter().any(|k| l.contains(k))).collect();
    if v.len() > 12 { v = v.split_off(v.len() - 12); }
    v.join("\n")
}

// ------------------------------------------------------------------ la pantalla de contraseña (SDDM)
const ACCESO: &str = "/etc/sddm.conf.d/zz-cristal.conf";
const TEMA: [(&str, &str); 5] = [("Main.qml", include_str!("../extra/entrada/Main.qml")), ("Vidrio.qml", include_str!("../extra/entrada/Vidrio.qml")), ("FaceAvatar.qml", include_str!("../extra/entrada/FaceAvatar.qml")),
    ("aro-verificando.svg", include_str!("../extra/entrada/aro-verificando.svg")), ("metadata.desktop", include_str!("../extra/entrada/metadata.desktop"))];
/// Pone (o quita) un tema aparte. El de Quantum no se toca: quitarlo es borrar mi carpeta y mi línea.
pub fn acceso(quitar: bool) -> Rs<()> {
    let raiz = PathBuf::from(env::var("CRISTAL_RAIZ").unwrap_or("/".into()));
    let en = |p: &str| raiz.join(p.trim_start_matches('/'));
    if unsafe { libc::geteuid() } != 0 { return Err("esta parte es del sistema: córrela con sudo.".into()); }
    let (temas, conf, general) = (en("/usr/share/sddm/themes"), en(ACCESO), en("/etc/sddm.conf"));
    let tema = temas.join("quantum-cristal");
    // /etc/sddm.conf manda sobre lo demás: si ahí se elige tema, se aparta esa línea y se devuelve igual
    let marca = "#cristal# ";
    let mueve = |poner: bool| -> Rs<()> {
        let Ok(s) = fs::read_to_string(&general) else { return Ok(()) };
        let mut sec = String::new();
        let n: String = s.split_inclusive('\n').map(|l| {
            if l.trim_start().starts_with('[') { sec = l.trim().to_string(); }
            let l = if let (false, Some(x)) = (poner, l.strip_prefix(marca)) { x } else { l };
            if poner && sec == "[Theme]" && l.split('=').next().unwrap_or("").trim() == "Current" { format!("{marca}{l}") } else { l.to_string() }
        }).collect();
        if n != s { escribe(&general, n.as_bytes())?; }
        Ok(())
    };
    if quitar {
        let _ = fs::remove_file(&conf);
        mueve(false)?;
        let _ = fs::remove_dir_all(&tema);
        println!("Listo: vuelve la pantalla de contraseña de Quantum.");
        return Ok(());
    }
    if !temas.is_dir() { return Err("no encuentro los temas de SDDM; no toqué nada.".into()); }
    let uid = env::var("SUDO_UID").map_err(|_| "córrelo con sudo desde tu usuario.")?;
    let casa = fs::read_to_string("/etc/passwd").ok().and_then(|s| s.lines().map(|l| l.split(':').collect::<Vec<_>>()).find(|c| c.len() > 5 && c[2] == uid).map(|c| PathBuf::from(c[5]))).ok_or("no sé cuál es tu carpeta personal")?;
    let casa = env::var("CRISTAL_CASA").map(PathBuf::from).unwrap_or(casa);
    let lee = |p: &str| -> serde_json::Value { fs::read_to_string(casa.join(p)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default() };
    let l = lee(".cache/quantum/cristal-look.json");
    let s = |k: &str| l[k].as_str().unwrap_or("").to_string();
    if s("wall").is_empty() { return Err("primero instala Cristal (quantum-cristal aplicar) y espera a que se vea el vidrio.".into()); }
    let (w, h) = (l["w"].as_f64().unwrap_or(1366.0) as u32, l["h"].as_f64().unwrap_or(768.0) as u32);
    let f = crate::pinta::Fondo::carga(&s("wall"), w, h, 18).ok_or(format!("no pude leer tu fondo {}", s("wall")))?;
    let mut a = crate::pinta::color(&s("accent"));
    // aquí el vidrio siempre es oscuro: el acento del modo claro se aclara
    if !l["dark"].as_bool().unwrap_or(true) { for i in 0..3 { a[i] += (1.0 - a[i]) * 0.55; } }
    let br = crate::pinta::paso_de_luz(&f, true);
    let t = crate::pinta::afina(crate::pinta::tinte_propio(&f), [1.0, 1.0, 1.0, 1.0], &f, br, 5.0);
    let b = |v: f32| (v * 255.0 + 0.5) as u8;
    let ajustes = lee(".config/quantum/settings.json");
    let nuevo = temas.join(".quantum-cristal.nuevo");
    let _ = fs::remove_dir_all(&nuevo);
    let e = |x: std::io::Error| x.to_string();
    fs::create_dir_all(&nuevo).map_err(e)?;
    for (n, d) in TEMA { fs::write(nuevo.join(n), d).map_err(e)?; }
    let i = image::ImageReader::open(s("wall")).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok()).ok_or("no pude leer tu fondo")?;
    let i = if i.width() > 1920 || i.height() > 1920 { i.resize(1920, 1920, image::imageops::FilterType::Triangle) } else { i }.to_rgb8();
    let mut d = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut d, 92).encode_image(&i).map_err(|e| e.to_string())?;
    fs::write(nuevo.join("fondo.jpg"), d).map_err(e)?;
    if !f.guarda(&nuevo.join("suave.png"), 18, br) { return Err("no pude guardar el fondo".into()); }
    fs::write(nuevo.join("theme.conf"), format!("[General]\nbackground=fondo.jpg\nblurred=suave.png\naccent=#{:02X}{:02X}{:02X}\naccentText=#0B1116\ntint=#{:02X}{:02X}{:02X}{:02X}\nh24={}\nveil={:.2}\n", b(a[0]), b(a[1]), b(a[2]), b(t[3]), b(t[0]), b(t[1]), b(t[2]), ajustes["clock"]["format24h"].as_bool().unwrap_or(true), 0.28 + 0.44 * f.luz())).map_err(e)?;
    // SDDM entra con otro usuario: todo tiene que poder leerse
    fs::set_permissions(&nuevo, fs::Permissions::from_mode(0o755)).map_err(e)?;
    for x in fs::read_dir(&nuevo).map_err(e)?.flatten() { fs::set_permissions(x.path(), fs::Permissions::from_mode(0o644)).map_err(e)?; }
    let _ = fs::remove_dir_all(&tema);
    fs::rename(&nuevo, &tema).map_err(e)?;
    escribe(&conf, b"# cristal: para quitarlo, sudo ~/.local/bin/quantum-cristal acceso quitar\n[Theme]\nCurrent=quantum-cristal\n")?;
    fs::set_permissions(&conf, fs::Permissions::from_mode(0o644)).map_err(e)?;
    mueve(true)?;
    println!("Listo: se ve la próxima vez que enciendas o cierres sesión.\nPara mirarla ya, sin salir:  sddm-greeter-qt6 --test-mode --theme {}\nSi cambias de fondo, repite este comando.\nPara quitarla:  sudo ~/.local/bin/quantum-cristal acceso quitar", tema.display());
    Ok(())
}

// ------------------------------------------------------------------ la shell
fn qs(a: &[&str]) -> String { Command::new("qs").args(a).stdin(Stdio::null()).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default() }
fn vivo(pid: u32) -> bool { fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| !s.rsplit(')').next().unwrap_or("").trim_start().starts_with('Z')) }
/// Las shells «quantum» de esta sesión (nunca otras)
fn instancias() -> Vec<u32> {
    // se busca por el nombre de la carpeta: puede estar abierta la del sistema y pasar a la copia, o al revés
    // (línea por línea: Quickshell puede escribir avisos antes de la lista)
    let (mut v, mut mia) = (vec![], false);
    for l in qs(&["list", "--all", "-j"]).lines().map(str::trim) {
        if let Some(c) = l.strip_prefix("\"config_path\":") { mia = c.trim().trim_end_matches(',').trim_matches('"').ends_with("/quickshell/quantum/shell.qml"); }
        if let Some(p) = l.strip_prefix("\"pid\":").and_then(|p| p.trim().trim_end_matches(',').parse().ok()) { if mia && vivo(p) { v.push(p); } }
    }
    v
}
fn hasta(s: f32, mut f: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    loop { if f() { return true; } if t.elapsed().as_secs_f32() > s { return false; } sleep(Duration::from_millis(250)); }
}
/// Cierra la shell y la abre con el mismo entorno que tenía (tema de íconos incluido)
fn arranca() -> Rs<u32> {
    let viejas = instancias();
    let entorno = viejas.first().and_then(|p| fs::read(format!("/proc/{p}/environ")).ok());
    for p in &viejas { qs(&["kill", "--pid", &p.to_string()]); }
    if !hasta(8.0, || !viejas.iter().any(|p| vivo(*p))) {
        for p in viejas.iter().filter(|p| vivo(**p)) { let _ = Command::new("kill").arg(p.to_string()).status(); }
        if !hasta(4.0, || !viejas.iter().any(|p| vivo(*p))) { return Err("la shell anterior no se cerró".into()); }
    }
    // si algo de Quantum la vuelve a abrir solo, se usa esa y no se abre otra
    let mut nueva = None;
    if hasta(2.5, || { nueva = instancias().first().copied(); nueva.is_some() }) { return Ok(nueva.unwrap()); }
    let mut c = Command::new("qs");
    c.args(["-c", "quantum", "-d", "--no-color"]).stdin(Stdio::null()).process_group(0);
    if let Some(e) = entorno {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        c.env_clear();
        for kv in e.split(|b| *b == 0) { if let Some(i) = kv.iter().position(|b| *b == b'=').filter(|i| *i > 0) { c.env(OsStr::from_bytes(&kv[..i]), OsStr::from_bytes(&kv[i + 1..])); } }
    }
    // la salida va a un archivo: si la configuración falla, ahí está el error de verdad
    let log = env::temp_dir().join(format!("quantum-cristal-{}.log", std::process::id()));
    let f = fs::File::create(&log).map_err(|e| e.to_string())?;
    c.stdout(f.try_clone().map_err(|e| e.to_string())?).stderr(f);
    let mut h = c.spawn().map_err(|e| format!("no pude abrir qs: {e}"))?;
    let lee = || fs::read_to_string(&log).unwrap_or_default();
    let malo = || lee().lines().filter(|l| ["ERROR", "caused by", "Failed"].iter().any(|k| l.contains(k)) && !l.contains("quickshell.")).take(12).collect::<Vec<_>>().join("\n");
    let t = Instant::now();
    let r = loop {
        if lee().contains("Failed to load configuration") { break Err(malo()); }
        if let Some(p) = instancias().first() { break Ok(*p); }
        if t.elapsed().as_secs() > 90 { break Err(format!("qs no abrió la shell en 90 s.\n{}", malo())); }
        let _ = h.try_wait();
        sleep(Duration::from_millis(400));
    };
    let r = r.and_then(|p| {
        let fin = hasta(90.0, || { let s = lee(); s.contains("Configuration Loaded") || s.contains("Failed to load") || !vivo(p) });
        if fin && vivo(p) && !lee().contains("Failed to load") { Ok(p) } else { Err(malo()) }
    });
    let _ = fs::remove_file(&log);
    let _ = std::io::stdout().flush();
    r
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// SHELL=<carpeta de la shell con Cristal puesto>: se quita, se pone, se vuelve a quitar, y todo tiene que cuadrar
    #[test]
    fn ida_y_vuelta() {
        let q = PathBuf::from(env::var("CRISTAL_SHELL").expect("CRISTAL_SHELL"));
        for f in archivos() {
            let puesta = fs::read_to_string(q.join(f)).unwrap();
            let limpia = |mut s: String| { for c in CAMBIOS.iter().filter(|c| c.0 == f).rev() { s = s.replacen(c.2, c.1, 1); } if puesto(&s) { for c in VIEJOS.iter().filter(|c| c.0 == f).rev() { s = s.replacen(c.2, c.1, 1); } } s };
            let base = limpia(puesta);
            assert!(!puesto(&base) && !base.contains("../cristal"), "{f}: quedó algo de Cristal");
            let mut s = base.clone();
            for c in CAMBIOS.iter().filter(|c| c.0 == f) { assert_eq!(base.matches(c.1).count(), 1, "{f}: {}", c.1); assert_eq!(s.matches(c.1).count(), 1, "{f}: se pisa: {}", c.1); s = s.replacen(c.1, c.2, 1); }
            assert!(s != base);
            assert_eq!(limpia(s), base, "{f}: al quitar no queda igual");
        }
    }
}

#[test]
fn encaje() {
    let q = PathBuf::from(env::var("QSHELL").unwrap());
    let mut mal = 0;
    for f in archivos() {
        let Ok(a) = fs::read_to_string(q.join(f)) else { println!("no está: {f}"); mal += !BASE.iter().any(|b| b.0 == f) as u32; continue };
        match para(f, &a) {
            Ok(v) => {
                let mut s = v.iter().fold(a.clone(), |s, c| s.replacen(c.1, c.2, 1));
                for c in CAMBIOS.iter().chain(OFICIAL).filter(|c| c.0 == f).rev() { s = s.replacen(c.2, c.1, 1); }
                if s != a { println!("no se deshace igual: {f}"); mal += 1; }
            }
            Err(x) => { println!("no encaja: {f}: {x:?}"); mal += 1; }
        }
    }
    assert_eq!(mal, 0);
}
