#!/usr/bin/env python3
"""Cambios de la capa sobre la shell oficial. Cada texto debe estar una sola vez; si uno no coincide, no se usa nada."""
import sys, os
d = sys.argv[1]
C = {
"services/Apps.qml": [
  # Copias de los datos, no los objetos vivos: cuando cambia un .desktop, Quickshell modifica y borra
  # esos objetos mientras los está avisando, y la shell se cerraba (visto con una app instalada dos veces)
  ("""    readonly property var all: DesktopEntries.applications.values
        .filter(a => !a.noDisplay && !hiddenAndroid(a.id)""", """    property var fichas: []
    property string huella: ""
    function relee(): void {
        const t = x => x ? Array.from(x, String) : [];
        const l = DesktopEntries.applications.values.filter(a => a).map(a => ({ id: a.id, name: a.name, genericName: a.genericName, comment: a.comment, icon: a.icon, startupClass: a.startupClass,
            noDisplay: a.noDisplay, runInTerminal: a.runInTerminal, execString: a.execString, categories: t(a.categories), keywords: t(a.keywords) })).sort((a, b) => a.id < b.id ? -1 : 1);
        const h = JSON.stringify(l);
        if (h === huella) return;       // nada cambió: nadie se recalcula
        huella = h; fichas = l;
    }
    // misma búsqueda que DesktopEntries.heuristicLookup, sobre las copias
    function ficha(n: string): var {
        if (!n) return null;
        const m = n.toLowerCase();
        return fichas.find(a => a.id === n) ?? fichas.find(a => a.id.toLowerCase() === m) ?? fichas.find(a => a.startupClass === n) ?? fichas.find(a => a.startupClass.toLowerCase() === m) ?? null;
    }
    Component.onCompleted: relee()
    Connections { target: DesktopEntries; function onApplicationsChanged(): void { Qt.callLater(root.relee); } }

    readonly property var all: fichas
        .filter(a => !a.noDisplay && !hiddenAndroid(a.id)"""),
  ("""    function launch(app: DesktopEntry): void {
        if (!app)
            return;""", """    function launch(pedida: var): void {
        const app = (pedida?.id ? DesktopEntries.byId(pedida.id) : null) ?? pedida;
        if (!app)
            return;"""),
],
"services/Wm.qml": [
  ("DesktopEntries.heuristicLookup(appId)?.icon ?? appId", "Apps.ficha(appId)?.icon ?? DesktopEntries.heuristicLookup(appId)?.icon ?? appId"),
  ("DesktopEntries.heuristicLookup(appId)?.name ?? appId", "Apps.ficha(appId)?.name ?? DesktopEntries.heuristicLookup(appId)?.name ?? appId"),
],
"modules/desktop/DesktopIcons.qml": [
  # los tipos y el alta salen de un solo lugar (services/Orbita.qml)
  ("""        { type: "clock", i: "schedule", t: I18n.t("Reloj") }, { type: "weather", i: "partly_cloudy_day", t: I18n.t("Clima") },
        { type: "notes", i: "sticky_note_2", t: I18n.t("Notas") }, { type: "sysmon", i: "monitoring", t: I18n.t("Uso del PC") }]""", "        ].concat(Orbita.tipos)"),
  ("""        const list = (Settings.appearance.desktopWidgets ?? []).slice();
        list.push({ id: type + Date.now(), type: type, x: Math.max(0, Math.min(1, x)), y: Math.max(0, Math.min(1, y)), text: "" });
        Settings.set("appearance", "desktopWidgets", list);""", "        Orbita.agrega(type, Math.max(0, Math.min(1, x)), Math.max(0, Math.min(1, y)));"),
  ("""        Settings.set("appearance", "desktopWidgets", (Settings.appearance.desktopWidgets ?? []).filter(o => o.id !== id));""", "        Orbita.borra(id);"),
  ("""                { i: "dashboard_customize", t: I18n.t("Editar escritorio"), f: () => Shell.editDesktop() },""", """                { i: "widgets", t: I18n.t("Editar widgets"), f: () => { Orbita.edita = true; } },
                { i: "dashboard_customize", t: I18n.t("Editar escritorio"), f: () => Shell.editDesktop() },"""),
  ("""return [{ i: "close", t: I18n.t("Quitar widget"),""", """return [{ i: "tune", t: I18n.t("Editar widget"), f: () => { Orbita.edita = true; Orbita.sel = it.id; } },
            { i: "content_copy", t: I18n.t("Duplicar"), f: () => Orbita.duplica(it.id) }, { sep: true },
            { i: "close", t: I18n.t("Quitar widget"),"""),
  # el menú en vidrio neutro: el negro se ve negro, no azul
  ("            color: Qt.rgba(0.07, 0.08, 0.13, 1)\n", "            color: Theme.dark ? \"#0c0c0d\" : \"#f2f2f3\"\n"),
  ("Qt.rgba(0.13, 0.15, 0.24, 0.64)", "(Theme.dark ? Qt.rgba(0.075, 0.075, 0.08, 0.60) : Qt.rgba(1, 1, 1, 0.66))"),
  ("position: 1; color: Qt.rgba(0.07, 0.08, 0.13, 0.76)", "position: 1; color: (Theme.dark ? Qt.rgba(0.035, 0.035, 0.04, 0.72) : Qt.rgba(1, 1, 1, 0.78))"),
  ("position: 0; color: Qt.rgba(0.47, 0.55, 1.0, 0.22)", "position: 0; color: Theme.alpha(Theme.fg, 0.16)"),
  ("""gradient: Gradient { GradientStop { position: 0; color: "#4FD8FF" } GradientStop { position: 1; color: "#B14DFF" } }""", "color: Theme.primary"),
  ('readonly property color fg: "#EEF0FF"', "readonly property color fg: Theme.fg"),
  ('readonly property color muted: "#B4BAE2"', "readonly property color muted: Theme.alpha(Theme.fg, 0.78)"),
  ('readonly property color faint: "#8A90B8"', "readonly property color faint: Theme.alpha(Theme.fg, 0.5)"),
  ('readonly property color accent: "#7FE3FF"', "readonly property color accent: Theme.primary"),
  ('ml.accent : "#DFE3FF"', "ml.accent : ml.fg"),
  ("Qt.rgba(0.06, 0.07, 0.12, 0.94)", "Qt.rgba(0.07, 0.07, 0.075, 0.94)"),
],
"modules/editmode/EditMode.qml": [
  ("""onClicked: win.part = win.part === "widgets" ? "" : "widgets" }""", """onClicked: { Shell.editMode = false; Orbita.edita = true; } }"""),
  ("I18n.t(\"Toca una parte para cambiarla · arrastra los widgets\")", "I18n.t(\"Toca una parte para cambiarla\")"),
],
"modules/personalize/DesktopPage.qml": [
  ("""            model: [{ type: "clock", i: "schedule", t: I18n.t("Reloj"), d: I18n.t("La hora grande sobre tu fondo.") },
                    { type: "weather", i: "partly_cloudy_day", t: I18n.t("Clima"), d: I18n.t("La temperatura de hoy.") },
                    { type: "notes", i: "sticky_note_2", t: I18n.t("Notas"), d: I18n.t("Una nota para no olvidar nada.") },
                    { type: "sysmon", i: "monitoring", t: I18n.t("Uso del PC"), d: I18n.t("Procesador, memoria y disco.") }]""",
   """            model: Orbita.tipos.map(o => ({ type: o.type, i: o.i, t: o.t, d: ({ clock: I18n.t("Con órbitas o digital."), calendar: I18n.t("El mes o solo el día."), weather: I18n.t("La temperatura de hoy."), sysmon: I18n.t("Procesador, memoria y disco."),
                music: I18n.t("Lo que suena, con sus controles."), cava: I18n.t("Se mueve con la música. Ocho estilos."), letra: I18n.t("La letra de la canción, a su ritmo."), notes: I18n.t("Una nota para no olvidar nada.") })[o.type] }))"""),
  ("""                        const list = (Settings.appearance.desktopWidgets ?? []).filter(o => o.type !== wr.modelData.type);""", """                        if (c) { Orbita.agrega(wr.modelData.type, -1, -1); return; }
                        const list = Orbita.lista.filter(o => o.type !== wr.modelData.type);"""),
  ("""                        // posición inicial: cada uno en su rincón
                        const at = { clock: [0.5, 0.06], weather: [0.97, 0.06], notes: [0.97, 0.45], sysmon: [0.97, 0.85] }[wr.modelData.type];
                        if (c) list.push({ id: wr.modelData.type + Date.now(), type: wr.modelData.type, x: at[0], y: at[1], text: "" });
                        Settings.set("appearance", "desktopWidgets", list);""", "                        Orbita.pon(list, false);"),
  ("I18n.t(\"Arrástralos para moverlos. También los agregas o quitas con clic derecho en el escritorio.\")", "I18n.t(\"Para moverlos, cambiar su tamaño o su estilo: clic derecho en el escritorio → Editar widgets.\")"),
],
"modules/Background.qml": [
  # el fondo desenfocado, en su propio cargador: si fallara, queda el de siempre
  ("""        Wall { id: under; visible: !win.live }
""", """        Wall { id: under; visible: !win.live }
        Loader { z: 4; anchors.fill: parent; active: Orbita.vivo.borroso && !win.live; source: "orbita/Borroso.qml"; onLoaded: item.pantalla = Qt.binding(() => win.screen) }
"""),
],
"modules/personalize/Personalize.qml": [
  ("""c: colorsPage },
""", """c: colorsPage },
                { id: "vivo", i: "motion_photos_on", t: I18n.t("Fondo vivo y letra"), h: I18n.t("Lo que tu escritorio hace solo: desenfocar, cambiar con la hora y mostrar la letra."), c: vivoPage },
                { id: "disposiciones", i: "dashboard_customize", t: I18n.t("Widgets"), h: I18n.t("Disposiciones listas, las tuyas, y cómo compartirlas."), c: dispoPage },
                { id: "rinde", i: "speed", t: I18n.t("Rendimiento"), h: I18n.t("Cuánto trabaja tu equipo para verse así."), c: rindePage },
"""),
  ("""            Component { id: taskbarPage; TaskbarPage {} }
""", """            Component { id: taskbarPage; TaskbarPage {} }
            Component { id: vivoPage; Loader { source: "../orbita/PaginaVivo.qml" } }
            Component { id: dispoPage; Loader { source: "../orbita/PaginaDisposiciones.qml" } }
            Component { id: rindePage; Loader { source: "../orbita/PaginaRinde.qml" } }
"""),
  ("""                        contentHeight: sections.implicitHeight
""", """                        contentHeight: navega.item ? navega.item.implicitHeight : sections.implicitHeight
                        Loader { id: navega; width: parent.width; Component.onCompleted: setSource("../orbita/Navega.qml", { win: win }) }
"""),
  ("""                                model: [{ id: "home", t: I18n.t("Inicio"), i: "home" }].concat(win.pages)
""", """                                model: navega.status === Loader.Error ? [{ id: "home", t: I18n.t("Inicio"), i: "home" }].concat(win.pages) : []
"""),
  ("""                [I18n.t("transparente transparencia barra"), "bar",""", """                [I18n.t("widgets widget reloj clima visualizador cava disposición exportar importar compartir"), "disposiciones", I18n.t("Widgets y disposiciones")],
                [I18n.t("fondo borroso desenfocar hora dinámico mañana tarde noche"), "vivo", I18n.t("Fondo vivo")], [I18n.t("letra lyrics canción música"), "vivo", I18n.t("Letra de canciones")],
                [I18n.t("rendimiento patata equilibrado completo lento fps nieve batería"), "rinde", I18n.t("Rendimiento")],
                [I18n.t("transparente transparencia barra"), "bar","""),
],
"modules/lock/LockSurface.qml": [
  # el dibujo nuevo va encima; si no cargara, queda el de Quantum. La contraseña la sigue comprobando Lock.qml
  ("""    signal closePreview
    anchors.fill: parent
""", """    signal closePreview
    anchors.fill: parent
    readonly property bool nueva: nuevo.status === Loader.Ready
    Loader {
        id: nuevo
        anchors.fill: parent; z: 50
        focus: true
        Component.onCompleted: setSource("../orbita/Bloqueo.qml", { lock: root.lock, preview: root.preview })
        onLoaded: item.closePreview.connect(root.closePreview)
    }
"""),
  ("        running: !root.still && !root.lowPower\n", "        running: !root.still && !root.lowPower && !root.nueva\n"),
  ("        running: !root.still && root.lowPower\n", "        running: !root.still && root.lowPower && !root.nueva\n"),
  ("""    Item {
        anchors.fill: parent
        opacity: 1 - 0.6 * root.out
""", """    Item {
        anchors.fill: parent
        visible: !root.nueva
        opacity: 1 - 0.6 * root.out
"""),
  ("""        id: panel
""", """        id: panel
        visible: !root.nueva
"""),
  ("                                enabled: !root.lock.busy && !root.lock.leaving\n", "                                enabled: !root.lock.busy && !root.lock.leaving && !root.nueva\n"),
  ("""    Row {
        anchors.bottom: parent.bottom
""", """    Row {
        visible: !root.nueva
        anchors.bottom: parent.bottom
"""),
  # «hh» sin AM/PM da la hora de 24: salía «20:36 PM»
  ("""Qt.formatDateTime(clock.date, root.h24 ? "HH" : "hh").charAt(index)""", """(root.h24 ? Qt.formatDateTime(clock.date, "HH") : String(clock.date.getHours() % 12 || 12).padStart(2, "0")).charAt(index)"""),
  ("{ c: Theme.brandViolet, x: 0.78", "{ c: Theme.alpha(Theme.primary, 0.55), x: 0.78"),
  ("{ c: Theme.brandCyan, x: 0.55", "{ c: Theme.alpha(Theme.fg, 0.4), x: 0.55"),
  ("color: [Theme.brandCyan, Theme.brandIndigo, Theme.brandViolet][orb.index]", "color: [Theme.fg, Theme.fg, Theme.primary][orb.index]"),
],
}
L = {}
for f, v in C.items():
    p = os.path.join(d, f); s = open(p, encoding="utf-8").read()
    for a, b in v:
        if s.count(a) != 1: sys.exit(f"  no coincide {f} ({s.count(a)} veces): {a.strip()[:80]}")
        s = s.replace(a, b)
    L[p] = s
for p, s in L.items(): open(p, "w", encoding="utf-8").write(s)
