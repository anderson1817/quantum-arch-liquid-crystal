"""Centro Quantum con el vidrio de Cristal.

No cambia el programa de Quantum: lo carga tal cual está instalado y le pone encima
la apariencia (fondo desenfocado, tarjetas de vidrio, barra lateral) y dos atajos de velocidad.
Si algo no encaja con una versión futura, abre el Centro original sin más.
"""
import json
import math
import os
import sys
import time
import traceback
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from pathlib import Path

ORIGINAL = os.environ.get("CRISTAL_CENTRO", "/usr/bin/quantum-center")
CACHE = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache") / "quantum"
LOOK = CACHE / "cristal-look.json"
INICIO = time.monotonic()


def original():
    os.execv(sys.executable, [sys.executable, ORIGINAL] + sys.argv[1:])


sys.pycache_prefix = str(CACHE / "py")       # la segunda vez no hay que compilarlo
_loader = SourceFileLoader("quantum_center", ORIGINAL)
m = module_from_spec(spec_from_loader("quantum_center", _loader))
sys.modules["quantum_center"] = m
try:
    _loader.exec_module(m)
except SystemExit:
    raise
except BaseException:
    traceback.print_exc()
    original()

from PyQt6.QtCore import QFileSystemWatcher, QPointF, QRectF, QSize, Qt, QTimer, QEasingCurve  # noqa: E402
from PyQt6.QtGui import QColor, QFont, QLinearGradient, QPainter, QPainterPath, QIcon, QPen, QPixmap  # noqa: E402
from PyQt6.QtWidgets import QAbstractButton, QApplication, QGridLayout, QSizePolicy, QVBoxLayout, QWidget  # noqa: E402


# ------------------------------------------------------------------ colores
def lee():
    try:
        d = json.loads(LOOK.read_text())
        return d if isinstance(d, dict) else {}
    except (OSError, ValueError):
        return {}


def mezcla(a, b, k):
    a, b = QColor(a), QColor(b)
    return QColor(*(round(x * (1 - k) + y * k) for x, y in zip(a.getRgb()[:3], b.getRgb()[:3])))


class Aspecto:
    """Lo que hay puesto ahora mismo en el escritorio (lo escribe quantum-cristal)."""
    def __init__(self):
        self.firma = None
        self.paleta = None
        self.fondo = QPixmap()
        self.lee()

    def lee(self):
        d = lee()
        # sin Cristal corriendo: el modo del sistema con los colores de Quantum
        osc = d.get("dark", m.read_json(m.COLORS_CONF).get("mode") != "light")
        suave = d.get("suave", "")
        try:
            sello = os.stat(suave).st_mtime_ns if suave else 0
        except OSError:
            sello = 0
        firma = (json.dumps(d, sort_keys=True), osc, sello)
        if firma == self.firma:
            return False
        self.firma, self.osc = firma, osc
        self.tinta = QColor(d.get("ink") or ("#F1F4F8" if osc else "#121A26"))
        self.acento = QColor(d.get("accent") or ("#8DB9F2" if osc else "#3A6DB5"))
        self.acento_tinta = QColor(d.get("accent_ink") or ("#0B1116" if osc else "#FFFFFF"))
        self.panel = QColor(d.get("panel") or ("#CC0F1626" if osc else "#CCFFFFFF"))
        self.base = QColor(d.get("barra") or ("#0F1626" if osc else "#F4F7FA"))
        self.fondo = QPixmap(suave) if sello else QPixmap()
        # la ventana es grande y se lee mucho: un poco más de tinte que en un panel
        self.panel.setAlphaF(min(0.95, self.panel.alphaF() + (1 - self.panel.alphaF()) * 0.25))
        h = lambda c: c.name()  # noqa: E731
        base, tinta = self.base, self.tinta
        self.paleta = m.Palette(
            AZ=h(mezcla(base, self.acento, 0.30)), AZ2=h(mezcla(base, self.acento, 0.42)), AZ3=h(mezcla(base, tinta, 0.18)),
            CARD=h(mezcla(base, tinta, 0.09)), INK=h(tinta), MUT=h(mezcla(base, tinta, 0.72)), ACC=h(self.acento), BG=h(base))
        return True


A = None


def apariencia():
    """El original compara con «is»: mientras nada cambie se devuelve la misma."""
    if A.lee() or (m.DARK if A.osc else m.LIGHT) is not A.paleta:
        if A.osc:
            m.DARK = A.paleta
        else:
            m.LIGHT = A.paleta
    return A.paleta


def rgba(c, a):
    return f"rgba({c.red()},{c.green()},{c.blue()},{a})"


def hoja():
    t, a, k = A.tinta, A.acento, A.acento_tinta
    # sobre claro, una tarjeta más blanca; sobre oscuro, un velo de luz
    velo = (lambda x: rgba(t, x)) if A.osc else (lambda x: f"rgba(255,255,255,{min(0.9, x * 5.5):.2f})")
    filo = rgba(t, 0.13) if A.osc else rgba(t, 0.10)
    mut, solido = m.PAL.MUT, m.PAL.BG
    toque = lambda x: rgba(t, x)  # noqa: E731
    return f"""
* {{ font-family: "Inter"; color: {t.name()}; }}
QDialog, QMessageBox, QMenu {{ background: {solido}; }}
QToolTip {{ background: {solido}; color: {t.name()}; border: 1px solid {filo}; border-radius: 8px; padding: 5px 9px; }}
QMainWindow, #content, #pageStack, #pageStack > QWidget, QScrollArea, QScrollArea > QWidget {{ background: transparent; }}
#h1 {{ font-size: 32px; font-weight: 600; }}
#h2 {{ font-size: 17px; font-weight: 600; }}
#lead {{ color: {mut}; font-size: 15px; }}
#muted {{ color: {mut}; font-size: 13px; }}
#apps {{ color: {a.name()}; font-size: 12px; }}
#card, #creditCard, #linkCard {{ background: {velo(0.075)}; border: 1px solid {filo}; border-top-color: {rgba(t, 0.24) if A.osc else 'rgba(255,255,255,0.95)'}; border-radius: 24px; }}
#heroCard {{ background: qlineargradient(x1:0,y1:0,x2:1,y2:1, stop:0 {rgba(a, 0.26)}, stop:1 {velo(0.07)}); border: 1px solid {filo}; border-top-color: {rgba(t, 0.28) if A.osc else 'rgba(255,255,255,0.95)'}; border-radius: 28px; }}
#heroCard QLabel#motto {{ color: {a.name()}; font-size: 15px; font-weight: 600; }}
#featureTitle {{ font-size: 16px; font-weight: 600; }}
#tag {{ color: {mut}; font-size: 11px; font-weight: 600; }}
#factValue {{ font-size: 17px; font-weight: 600; }}
#accent {{ color: {a.name()}; font-size: 16px; font-weight: 600; }}
#creditName {{ font-size: 17px; font-weight: 600; }}
#creditRole {{ color: {a.name()}; font-size: 13px; font-weight: 600; }}
#creditBio {{ color: {mut}; font-size: 12px; }}
#featureGlyph {{ font-family: "{m.SYMBOLS}"; font-size: 28px; color: {a.name()}; }}
#linkCard:hover, #linkCard:focus {{ background: {velo(0.15)}; }}
QPushButton {{ background: {toque(0.10)}; border: 1px solid {toque(0.10)}; border-radius: 16px; padding: 9px 18px; font-size: 13px; font-weight: 600; }}
QPushButton:hover {{ background: {toque(0.18)}; }}
QPushButton:pressed {{ background: {toque(0.24)}; }}
QPushButton:focus {{ border-color: {rgba(a, 0.8)}; }}
#primary, #heroCard QPushButton#primary {{ background: {a.name()}; border: none; border-radius: 17px; color: {k.name()}; padding: 10px 22px; font-size: 14px; font-weight: 600; }}
#primary:hover, #primary:pressed {{ background: {rgba(a, 0.84)}; }}
QPushButton:disabled, #primary:disabled {{ color: {mut}; background: {toque(0.06)}; }}
#choice {{ border-radius: 19px; padding: 12px 18px; }}
#choice:checked {{ background: {a.name()}; border-color: {a.name()}; color: {k.name()}; }}
#wall {{ border: 2px solid transparent; border-radius: 18px; padding: 3px; background: transparent; }}
#wall:checked {{ border-color: {a.name()}; background: {rgba(a, 0.25)}; }}
#shortcut {{ background: {toque(0.10)}; border: 1px solid {toque(0.12)}; border-radius: 9px; padding: 2px 9px; font-size: 12px; color: {a.name()}; }}
QComboBox, QDateTimeEdit, QLineEdit {{ background: {toque(0.09)}; border: 1px solid {toque(0.14)}; border-radius: 16px; padding: 8px 16px; }}
QComboBox:hover, QDateTimeEdit:hover {{ background: {toque(0.14)}; }}
QComboBox:focus, QDateTimeEdit:focus, QLineEdit:focus {{ border-color: {a.name()}; }}
QComboBox {{ min-width: 260px; }}
QComboBox::drop-down {{ border: none; width: 30px; }}
QComboBox QAbstractItemView, QListView {{ background: {solido}; border: 1px solid {filo}; selection-background-color: {a.name()}; selection-color: {k.name()}; outline: 0; }}
QCheckBox {{ color: {mut}; font-size: 13px; spacing: 8px; }}
QCheckBox::indicator {{ width: 18px; height: 18px; border-radius: 6px; border: 1px solid {toque(0.3)}; background: {toque(0.08)}; }}
QCheckBox::indicator:checked {{ background: {a.name()}; border-color: {a.name()}; }}
QProgressBar {{ background: {toque(0.14)}; border: none; border-radius: 4px; }}
QProgressBar::chunk {{ background: {a.name()}; border-radius: 4px; }}
QScrollArea {{ border: none; }}
QScrollBar:vertical, QScrollBar:horizontal {{ background: transparent; margin: 2px; border: none; }}
QScrollBar:vertical {{ width: 9px; }}
QScrollBar:horizontal {{ height: 9px; }}
QScrollBar::handle {{ background: {toque(0.28)}; border-radius: 2px; }}
QScrollBar::handle:hover {{ background: {toque(0.42)}; }}
QScrollBar::handle:vertical {{ min-height: 34px; }}
QScrollBar::handle:horizontal {{ min-width: 34px; }}
QScrollBar::add-page, QScrollBar::sub-page {{ background: transparent; }}
QScrollBar::add-line, QScrollBar::sub-line {{ width: 0; height: 0; }}
"""


# ------------------------------------------------------------------ dibujo
def vidrio_tarjeta(p, r, radio, luz):
    """Una tarjeta: velo, filo y la raya de luz de arriba."""
    osc, t = A.osc, A.tinta
    c = QPainterPath()
    c.addRoundedRect(r, radio, radio)
    v = QColor(t) if osc else QColor(255, 255, 255)
    v.setAlphaF(luz if osc else min(0.9, luz * 5.5))
    p.fillPath(c, v)
    g = QLinearGradient(r.topLeft(), r.bottomLeft())
    a, b = QColor(255, 255, 255), QColor(t)
    a.setAlphaF(0.34 if osc else 0.95)
    b.setAlphaF(0.10)
    g.setColorAt(0, a)
    g.setColorAt(min(0.9, 40 / max(41, r.height())), b)
    g.setColorAt(1, b)
    p.setPen(QPen(g, 1))
    p.setBrush(Qt.BrushStyle.NoBrush)
    p.drawRoundedRect(r.adjusted(0.5, 0.5, -0.5, -0.5), radio, radio)


class Lienzo(QWidget):
    """El fondo de la ventana: tu fondo de pantalla desenfocado y el tinte."""
    def __init__(self):
        super().__init__()
        self.setAttribute(Qt.WidgetAttribute.WA_OpaquePaintEvent)
        self.hecho, self.de = QPixmap(), None

    def paintEvent(self, event):
        k = (self.size(), A.firma)
        if self.de != k:
            self.de = k
            self.hecho = QPixmap(self.size())
            self.hecho.fill(A.base)
            p = QPainter(self.hecho)
            p.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
            f, w, h = A.fondo, self.width(), self.height()
            if not f.isNull():
                e = max(w / f.width(), h / f.height())
                aw, ah = w / e, h / e
                p.drawPixmap(QRectF(0, 0, w, h), f, QRectF((f.width() - aw) / 2, (f.height() - ah) / 2, aw, ah))
                p.fillRect(self.rect(), A.panel)
            g = QLinearGradient(0, 0, 0, h * 0.5)
            g.setColorAt(0, QColor(255, 255, 255, 16 if A.osc else 60))
            g.setColorAt(1, QColor(255, 255, 255, 0))
            p.fillRect(self.rect(), g)
            p.end()
        p = QPainter(self)
        r = event.rect()
        p.drawPixmap(r, self.hecho, r)


class Lateral(m.LiquidSidebar):
    """La barra lateral en una tarjeta. Las filas se achican si la ventana es baja: antes la última quedaba debajo del interruptor."""
    M = 12

    def __init__(self, *a):
        super().__init__(*a)
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground)
        self.pista = True

    def resizeEvent(self, event):
        super().resizeEvent(event)
        alto, n, s = self.height() - 2 * self.M, len(self.rows), len(self.sections)
        self.pista = alto > 640
        pie = 74 if self.pista else 50
        hueco = 24 if alto > 560 else 20
        self.ROW = max(24, min(38, (alto - 84 - pie - s * hueco) // max(1, n)))
        nombres = [x[0] for x in self.sections]
        de, i = {}, 0
        ult = None
        for fila, pag in enumerate(m.CenterWindow.PAGES):
            de[fila] = pag[1]
        y, filas, secs = self.M + 80, [], []
        for fila, viejo in enumerate(self.rows):
            if de.get(fila) != ult and i < len(nombres):
                ult = de.get(fila)
                secs.append((nombres[i], y))
                i += 1
                y += hueco
            filas.append((y,) + viejo[1:])
            y += self.ROW
        self.rows, self.sections = filas, secs
        self.motion.stop()
        self.origin = self.target = self.center(self.current)
        self.settle_tongue()

    # la elegida es una píldora que se estira hacia donde va
    def move_tongue(self, k):
        r = self.ROW / 2 - 1
        e = QEasingCurve(QEasingCurve.Type.OutCubic).valueForProgress
        if self.appearing:
            self.y0, self.y1 = self.target - r, self.target + r
        else:
            a, b = e(min(1.0, k * 1.7)), e(max(0.0, min(1.0, k * 1.5 - 0.18)))
            arriba, abajo = (b, a) if self.target >= self.origin else (a, b)
            self.y0 = m.lerp(self.origin - r, self.target - r, arriba)
            self.y1 = m.lerp(self.origin + r, self.target + r, abajo)
        self.update()

    def animate_tongue(self, duration, appearing):
        super().animate_tongue(300, appearing)

    def settle_tongue(self):
        r = self.ROW / 2 - 1
        self.y0, self.y1 = self.target - r, self.target + r
        self.update()

    def switch_rect(self):
        return QRectF(self.M + 6, self.height() - self.M - (66 if self.pista else 44), self.width() - self.M - 14, 34)

    def paintEvent(self, event):
        t, F, W = A.tinta, m.pixel_font, QFont.Weight
        p = QPainter(self)
        p.setRenderHints(QPainter.RenderHint.Antialiasing | QPainter.RenderHint.SmoothPixmapTransform)
        c = QRectF(self.M, self.M, self.width() - self.M, self.height() - 2 * self.M)
        vidrio_tarjeta(p, c, 24, 0.075)
        x = c.x()
        p.drawPixmap(QPointF(x + 14, c.y() + 18), self.logo)
        p.setPen(t)
        p.setFont(F("Inter", 16, W.DemiBold))
        p.drawText(QPointF(x + 64, c.y() + 36), m._("Centro Quantum"))
        p.setPen(m.tint(t, 0.66))
        p.setFont(F("Inter", 12))
        p.drawText(QPointF(x + 64, c.y() + 54), m._("Quantum Linux {0} «{1}»").format(m.VERSION, m.CODENAME))
        f = F("Inter", 11, W.DemiBold)
        p.setFont(f)
        p.setPen(m.tint(t, 0.60))
        for s, y in self.sections:
            p.drawText(QPointF(x + 18, y + 15), s)
        izq = Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter
        # la elegida, del color de la tinta: la misma píldora de Personalizar
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(m.tint(t, 0.94))
        p.drawRoundedRect(QRectF(x + 8, self.y0, c.width() - 16, max(8.0, self.y1 - self.y0)), (self.ROW - 2) / 2, (self.ROW - 2) / 2)
        for i, (y, simbolo, icono, titulo) in enumerate(self.rows):
            on = i == self.current
            r = QRectF(x + 8, y + 1, c.width() - 16, self.ROW - 2)
            if i == self.hovered and not on:
                p.setPen(Qt.PenStyle.NoPen)
                p.setBrush(m.tint(t, 0.09))
                p.drawRoundedRect(r, r.height() / 2, r.height() / 2)
            sobre = QColor("#101012" if A.osc else "#ffffff")
            color = sobre if on else m.tint(t, 0.84)
            g = 20 if self.ROW > 28 else 17
            p.setPen(color)
            if self.has_symbols:
                p.setFont(F(m.SYMBOLS, g))
                p.drawText(QRectF(r.x() + 14, r.y(), 26, r.height()), izq, simbolo)
            elif not icono.isNull():
                pm = icono.pixmap(g, g)
                if not pm.isNull():
                    q = QPainter(pm)
                    q.setCompositionMode(QPainter.CompositionMode.CompositionMode_SourceIn)
                    q.fillRect(pm.rect(), color)
                    q.end()
                    p.drawPixmap(QPointF(r.x() + 14, r.center().y() - g / 2), pm)
            p.setPen(sobre if on else m.tint(t, 0.88))
            p.setFont(F("Inter", 14 if self.ROW > 28 else 13, W.DemiBold if on else W.Medium))
            p.drawText(QRectF(r.x() + 46, r.y(), r.width() - 54, r.height()), izq, titulo)
        if m.LIVE:
            return
        r = self.switch_rect()
        k = self.switch_pos
        p.setPen(m.tint(t, 0.12))
        p.drawLine(QPointF(x + 18, r.top() - 5), QPointF(c.right() - 18, r.top() - 5))
        p.setPen(t)
        p.setFont(F("Inter", 13, W.Medium))
        p.drawText(QRectF(x + 18, r.y(), c.width() - 90, r.height()), izq, m._("Abrir al encender"))
        b = QRectF(c.right() - 18 - 42, r.center().y() - 12, 42, 24)
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(m.tint(t, 0.20))
        p.drawRoundedRect(b, 12, 12)
        p.setBrush(m.tint(A.acento, k))
        p.drawRoundedRect(b, 12, 12)
        p.setBrush(mezcla("#FFFFFF", A.acento_tinta, k))
        p.drawEllipse(QRectF(b.x() + 3 + 18 * k, b.y() + 3, 18, 18))
        if self.pista:
            p.setPen(m.tint(t, 0.60))
            p.setFont(F("Inter", 11))
            s = m._("Se abre una vez cada vez que enciendes el PC") if self.autostart else m._("Puedes abrirlo desde el menú de aplicaciones")
            p.drawText(QRectF(x + 18, r.bottom() - 1, c.width() - 34, 28), Qt.TextFlag.TextWordWrap, s)


# ------------------------------------------------------------------ portada y tarjetas
CIFRAS = ((14, 17, 17, 17, 17, 17, 14), (4, 12, 4, 4, 4, 4, 14), (14, 17, 1, 2, 4, 8, 31), (14, 17, 1, 6, 1, 17, 14), (2, 6, 10, 18, 31, 2, 2), (31, 16, 30, 1, 1, 17, 14),
          (6, 8, 16, 30, 17, 17, 14), (31, 1, 2, 2, 4, 4, 4), (14, 17, 17, 14, 17, 17, 14), (14, 17, 17, 15, 1, 2, 12))


def puntos(p, s, cx, cy, e, color):
    """La hora en puntos, como en el escritorio."""
    x = cx - (sum(3 if c == ":" else 6 for c in s) - 1) * e / 2
    p.setPen(Qt.PenStyle.NoPen)
    p.setBrush(color)
    for c in s:
        if c == ":":
            for f in (2, 4):
                p.drawRoundedRect(QRectF(x + e, cy + (f - 3.5) * e, e * 0.9, e * 0.9), e * 0.16, e * 0.16)
            x += 3 * e
            continue
        for f, b in enumerate(CIFRAS[int(c)]):
            for k in range(5):
                if b >> (4 - k) & 1:
                    p.drawRoundedRect(QRectF(x + k * e, cy + (f - 3.5) * e, e * 0.9, e * 0.9), e * 0.16, e * 0.16)
        x += 6 * e


class Portada(QWidget):
    """Saludo, hora con órbitas y cómo está el equipo. Solo trabaja mientras se ve."""
    def __init__(self):
        super().__init__()
        self.setFixedHeight(236)
        self.cpu, self.antes = 0.0, None
        self.reloj = QTimer(self, interval=2000, timeout=self.mide)
        self.mide()

    def showEvent(self, event):
        self.reloj.start()

    def hideEvent(self, event):
        self.reloj.stop()

    def mide(self):
        try:
            v = [int(x) for x in Path("/proc/stat").read_text().split("\n", 1)[0].split()[1:9]]
            tot, ocio = sum(v), v[3] + v[4]
            if self.antes and tot > self.antes[0]:
                self.cpu = 1 - (ocio - self.antes[1]) / (tot - self.antes[0])
            self.antes = (tot, ocio)
            d = dict(x.split(":", 1) for x in Path("/proc/meminfo").read_text().splitlines() if ":" in x)
            total, libre = (int(d[k].split()[0]) / 1048576 for k in ("MemTotal", "MemAvailable"))
            self.ram = (total - libre, total)
        except (OSError, ValueError, KeyError, IndexError):
            self.ram = getattr(self, "ram", (0.0, 1.0))
        try:
            b = os.statvfs("/")
            self.disco = (b.f_bavail * b.f_frsize / 1e9, 1 - b.f_bfree / max(1, b.f_blocks))
        except OSError:
            self.disco = (0.0, 0.0)
        self.update()

    def paintEvent(self, event):
        t, F, W = A.tinta, m.pixel_font, QFont.Weight
        p = QPainter(self)
        p.setRenderHints(QPainter.RenderHint.Antialiasing)
        n = time.localtime()
        alto, ancho = self.height(), self.width()
        a = QRectF(0, 0, 250, alto)
        vidrio_tarjeta(p, a, 28, 0.075)
        # las tres órbitas: horas, minutos y segundos
        c = a.center() - QPointF(0, 4)
        for i, (v, d) in enumerate((((n.tm_hour % 12 + n.tm_min / 60) / 12, 11), (n.tm_min / 60, 9), (n.tm_sec / 60, 7))):
            p.save()
            p.translate(c)
            p.rotate(i * 60)
            p.setPen(QPen(m.tint(t, 0.28), 1))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawEllipse(QPointF(0, 0), 104, 78)
            g = (v - 0.25) * 2 * math.pi
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(QColor(A.acento) if i == 2 else t)
            p.drawEllipse(QPointF(104 * math.cos(g), 78 * math.sin(g)), d / 2, d / 2)
            p.restore()
        h24 = (m.read_json(m.SETTINGS_CONF).get("clock") or {}).get("format24h", True)
        puntos(p, f"{n.tm_hour:02d}:{n.tm_min:02d}" if h24 else f"{n.tm_hour % 12 or 12}:{n.tm_min:02d}", c.x(), c.y(), 5.6, t)
        # saludo y estado
        b = QRectF(264, 0, ancho - 264, alto)
        vidrio_tarjeta(p, b, 28, 0.075)
        izq = Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter
        sal = m._("Buenas noches") if n.tm_hour < 5 or n.tm_hour >= 20 else m._("Buenos días") if n.tm_hour < 12 else m._("Buenas tardes")
        p.setPen(t)
        p.setFont(F("Inter", 27, W.Bold))
        p.drawText(QRectF(b.x() + 26, 20, b.width() - 52, 38), izq, f"{sal}, {os.environ.get('USER', '')}".rstrip(", "))
        p.setPen(m.tint(t, 0.72))
        p.setFont(F("Inter", 14))
        p.drawText(QRectF(b.x() + 26, 57, b.width() - 52, 24), izq, m._("Tu disco está casi lleno: libera espacio para que todo vaya bien.") if self.disco[1] > 0.9 else m._("Tu PC está lista. Aquí tienes todo para dejarla a tu gusto."))
        paso = (b.width() - 52) / 3
        for i, (v, nom, det) in enumerate(((self.cpu, m._("Procesador"), m._("{0} núcleos").format(os.cpu_count() or 1)), (self.ram[0] / max(0.1, self.ram[1]), m._("Memoria"), f"{self.ram[0]:.1f} / {self.ram[1]:.1f} GB"),
                                           (self.disco[1], m._("Disco"), m._("{0:.0f} GB libres").format(self.disco[0])))):
            x = b.x() + 26 + i * paso
            r = QRectF(x, 118, 74, 74)
            v = max(0.0, min(1.0, v))
            g = QPainterPath()
            g.addEllipse(r)
            p.fillPath(g, m.tint(t, 0.08))
            p.save()
            p.setClipPath(g)
            p.fillRect(QRectF(r.x(), r.bottom() - r.height() * v, r.width(), r.height() * v), QColor(237, 102, 97, 160) if v > 0.9 and i else m.tint(t, 0.28))
            p.restore()
            p.setPen(QPen(m.tint(t, 0.18), 1))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawEllipse(r)
            p.setPen(t)
            p.setFont(F("Inter", 19, W.Bold))
            p.drawText(r, Qt.AlignmentFlag.AlignCenter, f"{v * 100:.0f}%")
            hueco = paso - 86
            if hueco > 50:
                p.setFont(F("Inter", 14, W.DemiBold))
                p.drawText(QRectF(r.right() + 11, r.y() + 14, hueco, 24), izq, nom)
                p.setPen(m.tint(t, 0.70))
                p.setFont(F("Inter", 12))
                p.drawText(QRectF(r.right() + 11, r.y() + 37, hueco, 22), izq, det)


class Tarjeta(QAbstractButton):
    """Ícono, título y descripción; se toca entera."""
    def __init__(self, icono, titulo, texto, accion, hacer):
        super().__init__()
        self.icono, self.titulo, self.texto = QIcon.fromTheme(icono, QIcon.fromTheme("application-x-executable")), titulo, texto
        self.setAccessibleName(f"{titulo}: {accion}")
        self.setToolTip(accion)
        self.setCursor(Qt.CursorShape.PointingHandCursor)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Fixed)
        self.setFixedHeight(104)
        self.clicked.connect(lambda _x=False: hacer())

    def sizeHint(self):
        return QSize(300, 104)

    def enterEvent(self, event):
        self.update()

    def leaveEvent(self, event):
        self.update()

    def paintEvent(self, event):
        t, F, W = A.tinta, m.pixel_font, QFont.Weight
        p = QPainter(self)
        p.setRenderHints(QPainter.RenderHint.Antialiasing | QPainter.RenderHint.SmoothPixmapTransform)
        if not self.isEnabled():
            p.setOpacity(0.45)
        r = QRectF(self.rect())
        vidrio_tarjeta(p, r, 24, 0.20 if self.isDown() else 0.13 if self.underMouse() and self.isEnabled() else 0.075)
        if self.hasFocus():
            p.setPen(QPen(QColor(A.acento), 2))
            p.drawRoundedRect(r.adjusted(1, 1, -1, -1), 23, 23)
        g = QRectF(16, (r.height() - 52) / 2, 52, 52)
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(m.tint(t, 0.09))
        p.drawEllipse(g)
        if not self.icono.isNull():
            self.icono.paint(p, g.adjusted(10, 10, -10, -10).toRect())
        w = r.width() - 82 - 18
        p.setPen(t)
        p.setFont(F("Inter", 15, W.DemiBold))
        fm = p.fontMetrics()
        p.drawText(QRectF(82, 17, w, 22), Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter, fm.elidedText(self.titulo, Qt.TextElideMode.ElideRight, int(w)))
        p.setPen(m.tint(t, 0.72))
        p.setFont(F("Inter", 12))
        # hasta tres líneas; si no cabe, termina en puntos suspensivos
        fm, linea, lineas = p.fontMetrics(), "", []
        for x in self.texto.split():
            if linea and fm.horizontalAdvance(f"{linea} {x}") > w:
                lineas.append(linea)
                linea = x
            else:
                linea = f"{linea} {x}".strip()
        lineas.append(linea)
        if len(lineas) > 3:
            lineas = lineas[:2] + [fm.elidedText(" ".join(lineas[2:]), Qt.TextElideMode.ElideRight, int(w))]
        for i, x in enumerate(lineas):
            p.drawText(QRectF(82, 40 + i * 16, w, 16), Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignVCenter, x)


def rejilla(lay, items, live_disabled=False):
    g = QGridLayout()
    g.setSpacing(12)
    for i, (ic, titulo, texto, accion, hacer) in enumerate(items):
        x = Tarjeta(ic, titulo, texto, accion, hacer)
        if m.LIVE and live_disabled:
            x.setEnabled(False)
            x.setToolTip(m._("Disponible después de instalar Quantum Linux"))
        g.addWidget(x, i // 2, i % 2)
    g.setColumnStretch(0, 1)
    g.setColumnStretch(1, 1)
    lay.addLayout(g)


def inicio():
    w, lay = m.page(None, None)
    lay.setContentsMargins(28, 20, 28, 24)
    lay.addWidget(Portada())
    lay.addSpacing(2)
    lay.addWidget(m.label(m._("Empieza por aquí"), "h2"))
    salud = lambda: m.launch("quantum-salud")  # noqa: E731
    rejilla(lay, [
        ("foton", m._("Juega"), m._("Fotón junta tus juegos de Steam, Epic y GOG. Steam con Proton ya viene listo."), m._("Abrir Fotón"), lambda: m.launch("foton")),
        ("quantum-store", m._("Instala apps"), m._("Miles de apps y juegos, con un clic."), m._("Abrir Quantum Store"), lambda: m.launch("quantum-store")),
        ("quantum-personalize", m._("Personaliza"), m._("Cambia el aspecto, la barra, el dock y las ventanas al instante."), m._("Abrir Personalizar"), m.open_personalize),
        ("system-software-update", m._("Actualiza"), m._("Mantén tu sistema al día y seguro."), m._("Actualizar ahora"), m.update_system),
        ("quantum-salud", m._("Quantum Salud"), m._("Revisa tu PC y arregla los problemas más comunes sin comandos."), m._("Abrir"), salud),
        ("utilities-system-monitor", m._("Mi PC"), m._("Procesador, gráfica, memoria y uso en tiempo real."), m._("Abrir"), lambda: m.launch("missioncenter")),
    ])
    lay.addStretch()
    return w


# ------------------------------------------------------------------ velocidad
class Perezosa(QWidget):
    """Cada página se arma al visitarla. El original armaba las once antes de mostrar la ventana."""
    def __init__(self, fabrica):
        super().__init__()
        self.fabrica = fabrica
        QVBoxLayout(self).setContentsMargins(0, 0, 0, 0)

    def arma(self):
        if self.fabrica is None:
            return
        f, self.fabrica = self.fabrica, None
        w = f()
        for s in ("on_first_show",):
            if getattr(w, s, None):
                setattr(self, s, getattr(w, s))
        self.layout().addWidget(w)


_theme_get = m.theme_get


def theme_get(key, default=None):
    """Lo mismo que «quantum-theme get», sin abrir otro programa por cada dato."""
    d = m.read_json(m.SETTINGS_CONF)
    for k in str(key).split("."):
        if not isinstance(d, dict) or k not in d:
            return _theme_get(key, default)
        d = d[k]
    return d


class Ventana(m.CenterWindow):
    # probando Quantum sin instalar se deja la portada original, que trae el botón de instalar
    PAGES = [(*p[:-1], (lambda f: lambda: Perezosa(f))(inicio if p[0] == "inicio" and not m.LIVE else p[-1])) for p in m.CenterWindow.PAGES]

    def __init__(self, conf):
        super().__init__(conf)
        self.setMinimumSize(860, 540)
        viejo = self.takeCentralWidget()
        lienzo = Lienzo()
        lienzo.setLayout(viejo.layout())     # la barra y las páginas pasan al lienzo
        self.setCentralWidget(lienzo)
        self.lienzo = lienzo
        self.avisa = QFileSystemWatcher([str(CACHE)] if CACHE.is_dir() else [], self)
        self.espera = QTimer(self, interval=120, singleShot=True, timeout=self.refresh_preferences)
        self.avisa.directoryChanged.connect(lambda _x: self.espera.start())

    def refresh_preferences(self):
        era = self.appearance
        super().refresh_preferences()
        if self.appearance is not era:
            app = QApplication.instance()
            app.setPalette(m.dark_qt_palette(self.light_qt_palette))
            if hasattr(self, "lienzo"):
                self.lienzo.update()
            for w in self.findChildren(m.Avatar):
                w.update()

    def select_page(self, index, animate=True):
        self.stack.widget(index).arma()
        super().select_page(index, animate)

    def open_animated(self, intro):
        self.reveal()                        # sin los dos segundos de presentación

    def animate_page(self):
        super().animate_page()
        if self.page_animation:
            self.page_animation[1].setDuration(180)


def prepara():
    global A
    for n in ("Palette", "CenterWindow", "LiquidSidebar", "stylesheet", "system_appearance", "pixel_font", "tint", "lerp", "page", "label", "launch", "open_personalize", "update_system", "tile_grid", "read_json"):
        getattr(m, n)
    _main = m.main

    # los colores necesitan la aplicación ya abierta: se leen la primera vez que se piden
    def primera():
        global A
        if A is None:
            A = Aspecto()
        return apariencia()
    m.system_appearance = primera
    m.stylesheet = hoja
    m.tile_grid = rejilla
    m.theme_get = theme_get
    m.LiquidSidebar = Lateral
    m.CenterWindow = Ventana
    return _main


def aviso(tipo, valor, traza):
    traceback.print_exception(tipo, valor, traza)   # un error de dibujo no cierra la ventana


try:
    principal = prepara()
except BaseException:
    traceback.print_exc()
    original()
sys.excepthook = aviso
if os.environ.get("CRISTAL_MIDE"):
    _rev = Ventana.reveal
    Ventana.reveal = lambda s: (_rev(s), print(f"abierto en {time.monotonic() - INICIO:.2f} s", file=sys.stderr))
try:
    codigo = principal()
except SystemExit:
    raise
except BaseException:
    traceback.print_exc()
    original()
sys.exit(codigo)
