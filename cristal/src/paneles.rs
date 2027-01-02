//! Los paneles que se abren: menú de inicio, tablero, centro de control, energía y fondos.
use crate::{menus, modelo::*, piezas::*, pinta::*};
use chrono::{Datelike, NaiveDate, Timelike};
use resvg::tiny_skia::Pixmap;
use std::{collections::HashMap, fs, rc::Rc};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel { Menu, Tablero, Centro, Energia, Fondos, Copias, Cambia }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vista { Inicio, Vidrio }

/// Lo que cada panel recuerda mientras está abierto
pub struct Mem {
    pub busca: String, pub cat: usize, pub vista: Vista, pub sel: usize, pub con_teclas: bool, pub roll: f32, pub tope: f32,
    pub mes: i32, pub pesta: u8, pub energia: usize, pub fondo: usize,
    /// el carrusel da la vuelta: posición sin límite
    pub vuelta: i32, pub desl: Option<(&'static str, f32)>,
    /// la contraseña del Wi-Fi mientras se escribe
    pub clave: String, pub ve_clave: bool,
    /// el nombre del acceso que tiene el mouse encima
    pub rotulo: &'static str,
}
impl Default for Mem { fn default() -> Self { Mem { busca: String::new(), cat: 0, vista: Vista::Inicio, sel: 0, con_teclas: true, roll: 0.0, tope: 0.0, mes: 0, pesta: 0, energia: 0, fondo: 0, vuelta: 0, desl: None, clave: String::new(), ve_clave: false, rotulo: "" } } }

pub struct Datos<'a> {
    pub est: &'a Estado, pub reloj: &'a Reloj, pub dock: &'a Dock, pub mus: &'a Musica, pub menu: &'a Menu, pub rec: &'a [String], pub cfg: &'a Cfg, pub centro: &'a Centro,
    pub fondos: &'a Fondos, pub nivel: (f32, f32), pub sis: &'a Sis, pub minis: &'a HashMap<String, Option<Rc<Pixmap>>>,
    /// el ajuste general, para los controles del menú
    pub modo: &'a Modo, pub red: &'a Red, pub copias: &'a [Copia], pub vents: &'a [Vent], pub letra: &'a Letra, pub pos: f32,
}

/// Números de puntos, como los del reloj del escritorio. Devuelve el ancho; con `p` en false solo mide.
pub fn puntos(c: &mut Ctx, s: &str, x: f32, cy: f32, e: f32, k: C, p: bool) -> f32 {
    const G: [[u8; 7]; 12] = [[14, 17, 17, 17, 17, 17, 14], [4, 12, 4, 4, 4, 4, 14], [14, 17, 1, 2, 4, 8, 31], [14, 17, 1, 6, 1, 17, 14], [2, 6, 10, 18, 31, 2, 2], [31, 16, 30, 1, 1, 17, 14], [6, 8, 16, 30, 17, 17, 14],
        [31, 1, 2, 2, 4, 4, 4], [14, 17, 17, 14, 17, 17, 14], [14, 17, 17, 15, 1, 2, 12], [0, 0, 4, 0, 4, 0, 0], [0, 0, 0, 31, 0, 0, 0]];
    let (mut ax, y) = (x, cy - 3.5 * e);
    for ch in s.chars() {
        let (g, w, des) = match ch { ':' => (10, 3.0, 1), '0'..='9' => (ch as usize - 48, 6.0, 0), _ => (11, 6.0, 0) };
        if p { for (f, b) in G[g].iter().enumerate() { for col in 0..5 { if b >> (4 - col) & 1 == 1 { caja(c.p, R::new(ax + (col - des) as f32 * e + e * 0.05, y + f as f32 * e + e * 0.05, e * 0.9, e * 0.9), e * 0.16, k); } } } }
        ax += w * e;
    }
    ax - x - e
}
/// Una órbita: elipse fina girada, con su electrón en la vuelta `v` (0 a 1)
pub fn orbita(c: &mut Ctx, cx: f32, cy: f32, rx: f32, ry: f32, giro: f32, v: f32, d: f32, k: C) {
    use resvg::tiny_skia::{Paint, PathBuilder, Rect, Stroke, Transform};
    let Some(f) = Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0).and_then(PathBuilder::from_oval) else { return };
    let mut p = Paint { anti_alias: true, ..Default::default() };
    let t = c.tema.tinta;
    p.set_color_rgba8((t[0] * 255.0) as u8, (t[1] * 255.0) as u8, (t[2] * 255.0) as u8, 66);
    c.p.stroke_path(&f, &p, &Stroke { width: 1.0, ..Default::default() }, Transform::from_rotate_at(giro, cx, cy), None);
    let (a, g) = ((v - 0.25) * std::f32::consts::TAU, giro.to_radians());
    let (x, y) = (rx * a.cos(), ry * a.sin());
    caja(c.p, R::new(cx + x * g.cos() - y * g.sin() - d / 2.0, cy + x * g.sin() + y * g.cos() - d / 2.0, d, d), d / 2.0, k);
}
/// Un deslizador grueso: se llena de luz y lleva su ícono adentro
fn grueso(c: &mut Ctx, r: R, v: f32, ic: &str, k: &'static str) {
    let (t, rad) = (c.tema.tinta, r.h / 2.0);
    c.carta(r, rad, false);
    let v = v.clamp(0.0, 1.0);
    if v > 0.004 { caja(c.p, R::new(r.x, r.y, r.h + (r.w - r.h) * v, r.h), rad, alfa(t, if c.encima(r) { 1.0 } else { 0.94 })); }
    let tk = if v > 0.004 { if c.tema.barra.oscuro { [0.06, 0.06, 0.07, 1.0] } else { [1.0; 4] } } else { t };
    c.ic(ic, r.x + rad, r.cy(), 18.0, tk);
    c.zonas.push((r, Acc::Desl(k)));
}
/// Un círculo que se llena como un vaso
fn vaso(c: &mut Ctx, r: R, v: f32, k: C) {
    let t = c.tema.tinta;
    caja(c.p, r, r.w / 2.0, alfa(t, 0.08));
    let h = (r.h * v.clamp(0.0, 1.0)).round();
    if h >= 1.0 && let Some(mut m) = Pixmap::new(r.w as u32, r.h as u32) { caja(&mut m, R::new(0.0, r.h - h, r.w, h), 0.0, k); foto(c.p, &m, r, r.w / 2.0, 1.0); }
    borde(c.p, r, r.w / 2.0, alfa(t, 0.16), 1.0);
}

fn acc(s: impl Into<String>) -> Acc { Acc::Cmd(s.into()) }
fn tarjeta(c: &mut Ctx, r: R, radio: f32) { c.carta(r, radio, false); }
pub fn centrado(c: &mut Ctx, s: &str, cx: f32, cy: f32, t: f32, peso: u16, k: C, max: f32) { let w = c.pin.ancho(s, t, peso).min(max); c.txt(s, cx - w / 2.0, cy, t, peso, k, max); }

/// Dibuja en una ventanita recortada (para lo que se desplaza)
pub fn ventana(c: &mut Ctx, r: R, f: impl FnOnce(&mut Ctx)) {
    let Some(mut p) = Pixmap::new(r.w.max(1.0) as u32, r.h.max(1.0) as u32) else { return };
    let mut z = vec![];
    let raton = c.raton.filter(|m| r.tiene(m.0, m.1)).map(|m| (m.0 - r.x, m.1 - r.y));
    { let mut d = Ctx { p: &mut p, pin: c.pin, mov: c.mov, tema: c.tema, zonas: &mut z, raton, apretado: c.apretado }; f(&mut d); }
    pega(c.p, &p, r.x, r.y, 1.0, 1.0);
    for (q, a) in z {
        let (y0, y1) = ((q.y + r.y).max(r.y), (q.y + q.h + r.y).min(r.y + r.h));
        if y1 > y0 { c.zonas.push((R::new(q.x + r.x, y0, q.w, y1 - y0), a)); }
    }
}
pub fn barrita(c: &mut Ctx, r: R, m: &Mem, y: f32) {
    if m.tope <= 1.0 { return; }
    let h = (r.h * r.h / (r.h + m.tope)).max(28.0);
    caja(c.p, R::new(r.x + r.w - 4.0, r.y + (r.h - h) * (y / m.tope).clamp(0.0, 1.0), 3.0, h), 1.5, alfa(c.tema.tinta, 0.28));
}

/// Tamaño y lugar en la pantalla
pub fn lugar(q: Panel, w: f32, h: f32, dock: f32, isla: f32, d: &Datos, m: &Mem) -> R {
    let abajo = h - dock - 12.0;
    match q {
        Panel::Menu => menus::lugar(d.menu.forma(), w, h, abajo, d, m),
        Panel::Tablero => { let l = 940f32.min(w - 32.0); R::new(((w - l) / 2.0).round(), isla.max(62.0), l, 430.0) }
        Panel::Centro => { let a = centro_alto(d, h).min(h - 58.0 - 12.0).round(); R::new(w - 12.0 - 372.0, 58.0, 372.0, a) }
        Panel::Energia => R::new(((w - 640.0) / 2.0).round(), ((h - 250.0) / 2.0 - 10.0).round(), 640.0, 250.0),
        Panel::Copias => { let a = (abajo - 62.0).clamp(330.0, 520.0).round(); let l = 540f32.min(w - 24.0); R::new(((w - l) / 2.0).round(), (abajo - a).round(), l, a) }
        Panel::Cambia => { let (n, f) = cambia_forma(d.vents.len(), w); let (l, a) = (n as f32 * CA + 24.0, f as f32 * CB + 24.0 + 40.0); R::new(((w - l) / 2.0).round(), ((h - a) / 2.0).round(), l, a) }
        Panel::Fondos => { let l = (w - 80.0).min(1480.0); let a = if d.fondos.vivo { 358.0 } else { 304.0 }; R::new(((w - l) / 2.0).round(), (abajo - 8.0 - a).round(), l, a) }
    }
}
pub fn radio(q: Panel) -> f32 { match q { Panel::Tablero | Panel::Fondos => 36.0, Panel::Energia => 40.0, _ => 34.0 } }
/// Con qué nombre se ajusta cada panel en Personalizar › Cristal
pub fn clave(q: Panel) -> &'static str { match q { Panel::Menu => "menu", Panel::Tablero => "tablero", Panel::Centro => "centro", Panel::Energia => "energia", Panel::Fondos => "fondos", Panel::Copias => "copias", Panel::Cambia => "cambia" } }
/// De cuántas piezas de vidrio es: el centro de control lleva las notificaciones aparte
pub fn piezas_de(q: Panel, r: R, d: &Datos) -> Vec<(R, f32)> {
    if q != Panel::Centro || d.est.wifi { return vec![(r, if q == Panel::Centro { 30.0 } else { radio(q) })]; }
    let a = centro_base(d);
    if r.h < a + 60.0 { return vec![(r, 30.0)]; } // pantalla muy baja: todo junto y se desplaza
    let mut v = vec![(R::new(r.x, r.y, r.w, a), 30.0)];
    let mut y = r.y + a + 10.0;
    if d.mus.has { v.push((R::new(r.x, y, r.w, 64.0), 26.0)); y += 74.0; }
    if r.y + r.h - y > 30.0 { v.push((R::new(r.x, y, r.w, r.y + r.h - y), 26.0)); }
    v
}

pub fn pinta(c: &mut Ctx, q: Panel, r: R, d: &Datos, m: &mut Mem) {
    match q { Panel::Menu => menu(c, r, d, m), Panel::Tablero => tablero(c, r, d, m), Panel::Centro => centro(c, r, d, m), Panel::Energia => energia(c, r, d, m), Panel::Fondos => fondos(c, r, d, m), Panel::Copias => copias(c, r, d, m), Panel::Cambia => cambia(c, r, d, m) }
}

// ------------------------------------------------------------------ menú de inicio
pub struct Fila<'a> { pub id: &'a str, pub nombre: &'a str, pub icono: &'a str, pub sub: String, pub abierta: bool }
/// Abiertas primero y después las recientes; la misma app no sale dos veces
pub fn inicio<'a>(d: &Datos<'a>) -> Vec<Fila<'a>> {
    let mut v: Vec<Fila> = vec![];
    let mut nombres = vec![];
    for a in d.dock.apps.iter().filter(|a| !a.wins.is_empty()) {
        let t = if a.wins.len() > 1 { format!("{} ventanas", a.wins.len()) } else { a.wins[0].t.clone() };
        nombres.push(normal(&a.name));
        v.push(Fila { id: &a.id, nombre: &a.name, icono: &a.icon, sub: if t.trim().chars().filter(|c| c.is_alphanumeric()).count() < 2 || t == a.name { "Abierta".into() } else { t }, abierta: true });
    }
    for id in d.rec {
        let Some(a) = d.menu.apps.iter().find(|a| a.id == *id) else { continue };
        if nombres.contains(&a.norm) { continue; }
        nombres.push(a.norm.clone());
        v.push(Fila { id: &a.id, nombre: &a.name, icono: &a.icon, sub: a.sub.clone(), abierta: false });
    }
    // siempre doce, como en el diseño: lo que falte se llena con el resto de tus apps
    for a in &d.menu.apps {
        if v.len() >= 12 { break; }
        if nombres.contains(&a.norm) { continue; }
        nombres.push(a.norm.clone());
        v.push(Fila { id: &a.id, nombre: &a.name, icono: &a.icon, sub: a.sub.clone(), abierta: false });
    }
    v
}
pub fn hallados<'a>(d: &Datos<'a>, q: &str) -> Vec<&'a Entrada> {
    let q = normal(q.trim());
    if q.is_empty() { return d.menu.apps.iter().collect(); }
    let mut v: Vec<(u8, &Entrada)> = d.menu.apps.iter().filter_map(|a| {
        let n = if a.norm.starts_with(&q) { 0 } else if a.norm.split_whitespace().any(|p| p.starts_with(&q)) { 1 } else if a.norm.contains(&q) { 2 } else if a.extra.contains(&q) { 3 } else { return None };
        Some((n, a))
    }).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.norm.cmp(&b.1.norm)));
    v.into_iter().map(|x| x.1).collect()
}
/// En la lista completa: cada letra ocupa una fila propia
pub fn letra(n: &str) -> char { n.chars().next().filter(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase()).unwrap_or('#') }
fn menu(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) { menus::pinta(c, d.menu.forma(), r, d, m) }
pub fn lateral(c: &mut Ctx, l: R, m: &Mem) -> Option<&'static str> {
    let t = c.tema.tinta;
    let mut nombre = None;
    tarjeta(c, l, 24.0);
    for (i, (id, ic, n)) in [("rusty", "rayo", "RustyFiles"), ("files", "carpeta", "Archivos"), ("center", "atomo", "Centro Quantum"), ("personalize", "pincel", "Personalizar"),
        ("power", "apagar", "Energía"), ("settings", "ajustes", "Ajustes"), ("glass", "gota", "Vidrio")].into_iter().enumerate() {
        let y = if i < 4 { l.y + 6.0 + i as f32 * 48.0 } else { l.y + l.h - 50.0 - (i - 4) as f32 * 48.0 };
        let b = R::new(l.cx() - 22.0, y, 44.0, 44.0);
        c.boton(b, 18.0, &format!("l{id}"), if id == "glass" && m.vista == Vista::Vidrio { 0.2 } else { 0.0 }, acc(if id == "glass" { "l:vidrio".into() } else { format!("lado:{id}") }));
        c.ic(ic, b.cx(), b.cy(), 20.0, t);
        if c.encima(b) && !(id == "glass" && m.vista == Vista::Vidrio) { nombre = Some(n); }
    }
    nombre
}
/// El buscador de todos los paneles
pub fn buscador(c: &mut Ctx, b: R, busca: &str, pista: &str) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    let rad = b.h / 2.0;
    c.carta(b, rad, false);
    let g = if b.h > 50.0 { 17.0 } else { 15.0 };
    c.ic("buscar", b.x + 27.0, b.cy(), g + 3.0, t);
    let x = b.x + 48.0;
    let tw = if busca.is_empty() { c.txt(pista, x + 2.0, b.cy(), g, 400, s, b.w - 74.0); 0.0 } else { c.txt(busca, x, b.cy(), g, 500, t, b.w - 96.0) };
    let ac = c.tema.acento;
    caja(c.p, R::new(x + tw, b.cy() - g * 0.62, 1.6, g * 1.24), 0.8, ac);
    if !busca.is_empty() { let q = R::new(b.x + b.w - 39.0, b.cy() - 15.0, 30.0, 30.0); c.boton(q, 15.0, "borra", 0.0, acc("l:borra")); c.ic("cerrar", q.cx(), q.cy(), 15.0, s); }
}
/// Un ícono sobre su ficha de color
pub fn en_ficha(c: &mut Ctx, ic: &str, n: &str, g: R, radio: f32, t: f32) {
    if c.tema.fichas { ficha(c, g, radio, ic, true); icono_app(c, ic, n, g.cx(), g.cy(), t); } else { icono_app(c, ic, n, g.cx(), g.cy(), t * 1.25); }
}
pub fn icono_app(c: &mut Ctx, ic: &str, n: &str, cx: f32, cy: f32, t: f32) {
    if c.pin.app(c.p, ic, cx, cy, t, 1.0) { return; }
    caja(c.p, R::new(cx - t / 2.0, cy - t / 2.0, t, t), t * 0.3, alfa(c.tema.tinta, 0.18));
    let s: String = n.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or("?".into());
    let k = c.tema.tinta;
    centrado(c, &s, cx, cy, t * 0.5, 700, k, t);
}

pub fn ajuste_vidrio(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    c.txt(if m.rotulo.is_empty() { "Vidrio" } else { m.rotulo }, r.x + 6.0, r.y + 10.0, 15.5, 600, t, 200.0);
    if m.rotulo.is_empty() { c.txt("Se aplica al instante en todo el escritorio", r.x + 62.0, r.y + 11.0, 12.5, 400, s, 320.0); }
    let an = (r.w + 10.0) / 4.0;
    let pared = c.pin.imagen(&d.cfg.wall, 256);
    for (i, p) in d.cfg.presets.iter().enumerate() {
        let q = R::new(r.x + (i % 4) as f32 * an, r.y + 34.0 + (i / 4) as f32 * 88.0, an - 10.0, 60.0);
        // muestra real: tu fondo detrás de ese vidrio
        if let Some(f) = &pared { foto(c.p, f, q, 18.0, 1.0); }
        caja(c.p, q, 18.0, color(&p.tint));
        let k = color(&p.ink);
        caja(c.p, R::new(q.cx() - 24.0, q.cy() - 5.0, 10.0, 10.0), 5.0, k);
        caja(c.p, R::new(q.cx() - 8.0, q.cy() - 2.0, 32.0, 4.0), 2.0, alfa(k, 0.7));
        let on = d.cfg.saved == p.v;
        borde(c.p, q, 18.0, if on { c.tema.acento } else { alfa(t, if c.encima(q) { 0.5 } else { 0.2 }) }, if on { 2.4 } else { 1.0 });
        c.zonas.push((R::new(q.x, q.y, q.w, 82.0), acc(format!("preset:{}", p.v))));
        centrado(c, &p.n, q.cx(), q.y + 72.0, 12.0, if on { 600 } else { 400 }, if on { t } else { s }, q.w);
    }
    let y = r.y + 34.0 + 3.0 * 88.0 + 6.0;
    let q = R::new(r.x, y, r.w, (r.h - (y - r.y)).min(112.0));
    c.carta(q, 24.0, false);
    let an = (q.w - 40.0 - 36.0) / 3.0;
    for (i, (n, k, v)) in [("Desenfoque", "a_px", (d.modo.px as f32 - 2.0) / 38.0), ("Tinte", "a_tinte", if d.modo.tinte < 0.0 { c.tema.panel.tinte[3] / 0.9 } else { d.modo.tinte / 0.9 }), ("Brillo del borde", "a_borde", d.modo.borde)].into_iter().enumerate() {
        let x = q.x + 20.0 + i as f32 * (an + 18.0);
        let v = m.desl.filter(|x| x.0 == k).map(|x| x.1).unwrap_or(v);
        c.txt(n, x, q.y + 26.0, 13.5, 600, t, an);
        linea(c, R::new(x, q.y + 53.0, an, 6.0), v, true, m.desl.is_some_and(|x| x.0 == k), k, Acc::Desl(k));
    }
    if q.h > 104.0 { let z = R::new(q.x + 14.0, q.y + 76.0, q.w - 28.0, 28.0); c.boton(z, 14.0, "aj_mas", 0.0, acc("lado:cristal")); centrado(c, "Ajustar cada menú, animaciones y cursores", z.cx(), z.cy(), 12.5, 500, s, z.w); }
    m.tope = 0.0;
}

// ------------------------------------------------------------------ tablero
/// Uso del equipo. Memoria, disco y temperatura solo se miran con la pestaña abierta.
#[derive(Default)]
pub struct Sis { antes: Option<(u64, u64)>, pub cpu: f32, pub ram: (f32, f32), pub disco: (f32, f32), pub temp: f32 }
impl Sis {
    /// Solo el procesador: hacen falta dos lecturas para saber cuánto trabajó
    pub fn pulso(&mut self) {
        if let Ok(s) = fs::read_to_string("/proc/stat") {
            let v: Vec<u64> = s.lines().next().unwrap_or("").split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            if v.len() > 4 {
                let (tot, ocio) = (v.iter().take(8).sum::<u64>(), v[3] + v[4]);
                if let Some((t, o)) = self.antes { if tot > t { self.cpu = 1.0 - (ocio.saturating_sub(o)) as f32 / (tot - t) as f32; } }
                self.antes = Some((tot, ocio));
            }
        }
    }
    pub fn mide(&mut self) {
        self.pulso();
        if let Ok(s) = fs::read_to_string("/proc/meminfo") {
            let k = |n: &str| s.lines().find(|l| l.starts_with(n)).and_then(|l| l.split_whitespace().nth(1)?.parse::<f32>().ok()).unwrap_or(0.0) / 1048576.0;
            let t = k("MemTotal:");
            self.ram = (t - k("MemAvailable:"), t);
        }
        self.temp = fs::read_to_string("/sys/class/thermal/thermal_zone0/temp").ok().and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(0.0) / 1000.0;
        let mut b: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c"/".as_ptr(), &mut b) } == 0 {
            let t = b.f_blocks as f32 * b.f_frsize as f32 / 1e9;
            self.disco = (t - b.f_bfree as f32 * b.f_frsize as f32 / 1e9, t);
        }
    }
}
const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const DIAS: [&str; 7] = ["Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado", "Domingo"];

const PESTAS: [&str; 3] = ["Inicio", "Música", "Rendimiento"];
fn tablero(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let (t, s, a) = (c.tema.tinta, c.tema.suave, c.tema.acento);
    let g = R::new(r.cx() - 198.0, r.y + 16.0, 396.0, 42.0);
    c.carta(g, 21.0, false);
    let px = c.mov.a("pesta", m.pesta as f32, 20.0);
    let pil = R::new((g.x + 4.0 + px * 129.5).round(), g.y + 4.0, 129.0, 34.0);
    for i in 0..3 { let q = R::new(g.x + 4.0 + i as f32 * 129.5, g.y + 4.0, 129.0, 34.0); c.boton(q, 17.0, &format!("pes{i}"), 0.0, acc(format!("l:pesta{i}"))); }
    let nombres = |c: &mut Ctx, dx: f32, dy: f32, k: C| for (i, n) in PESTAS.iter().enumerate() { centrado(c, n, g.x + 68.5 + i as f32 * 129.5 - dx, g.cy() - dy, 13.5, 600, k, 120.0); };
    nombres(c, 0.0, 0.0, t);
    // la píldora tapa y lleva su propia copia del texto: se lee entero también mientras se desliza
    let (tk, zz) = (c.tema.acento_tinta, c.zonas.len());
    ventana(c, pil, |c| { caja(c.p, R::new(0.0, 0.0, 129.0, 34.0), 17.0, a); nombres(c, pil.x, pil.y, tk); });
    c.zonas.truncate(zz);
    let z = R::new(r.x + 16.0, r.y + 72.0, r.w - 32.0, 342.0);
    if m.pesta == 2 { return rendimiento(c, z, d); }
    if m.pesta == 1 { return musica(c, z, d, m); }
    let n = chrono::Local::now();
    // hora, con las mismas órbitas del reloj del escritorio
    let w1 = 286.0;
    let q = R::new(z.x, z.y, w1, z.h);
    tarjeta(c, q, 26.0);
    let (cx, cy, l) = (q.cx(), q.y + 138.0, 236.0);
    let (hh, mm, ss) = (n.hour() as f32, n.minute() as f32, n.second() as f32);
    for (i, (v, dd)) in [((hh % 12.0 + mm / 60.0) / 12.0, 12.0), ((mm + ss / 60.0) / 60.0, 9.0), (ss / 60.0, 7.0)].into_iter().enumerate() { orbita(c, cx, cy, l / 2.0, l * 0.38, i as f32 * 60.0, v, dd, if i == 2 { a } else { t }); }
    let h = if d.reloj.h24 { format!("{:02}:{:02}", n.hour(), n.minute()) } else { format!("{}:{:02}", n.hour12().1, n.minute()) };
    let e = if h.len() > 4 { 6.4 } else { 7.4 };
    let w = puntos(c, &h, 0.0, 0.0, e, t, false);
    puntos(c, &h, (cx - w / 2.0).round(), cy, e, t, true);
    centrado(c, &format!("{}, {} de {}", DIAS[n.weekday().num_days_from_monday() as usize], n.day(), MESES[n.month0() as usize]), cx, q.y + z.h - 54.0, 16.0, 600, t, w1 - 30.0);
    let sal = if n.hour() < 5 || n.hour() >= 20 { "Buenas noches" } else if n.hour() < 12 { "Buenos días" } else { "Buenas tardes" };
    centrado(c, &format!("{sal}, {}", d.centro.user), cx, q.y + z.h - 30.0, 13.0, 400, s, w1 - 30.0);
    // calendario
    let w3 = 270.0;
    let q = R::new(z.x + w1 + 14.0, z.y, z.w - w1 - w3 - 28.0, z.h);
    tarjeta(c, q, 26.0);
    let k = n.year() * 12 + n.month0() as i32 + m.mes;
    let (an, me) = (k.div_euclid(12), k.rem_euclid(12) as u32);
    let mut tit = MESES[me as usize].to_string();
    if let Some(f) = tit.get_mut(0..1) { f.make_ascii_uppercase(); }
    let tw = c.txt(&tit, q.x + 24.0, q.y + 28.0, 16.0, 700, t, 160.0);
    c.txt(&an.to_string(), q.x + 32.0 + tw, q.y + 28.5, 13.0, 400, s, 80.0);
    for (x, ic, k) in [(q.x + q.w - 84.0, "izq", "l:mes-"), (q.x + q.w - 48.0, "der", "l:mes+")] { let b = R::new(x, q.y + 11.0, 34.0, 34.0); c.boton(b, 17.0, k, 0.0, acc(k)); c.ic(ic, b.cx(), b.cy(), 18.0, t); }
    if m.mes != 0 { c.zonas.push((R::new(q.x + 20.0, q.y + 12.0, 170.0, 32.0), acc("l:mes0"))); }
    let paso = (q.w - 36.0) / 7.0;
    for (i, x) in ["L", "M", "X", "J", "V", "S", "D"].iter().enumerate() { centrado(c, x, q.x + 18.0 + paso * (i as f32 + 0.5), q.y + 66.0, 12.5, 500, s, 30.0); }
    if let Some(p) = NaiveDate::from_ymd_opt(an, me + 1, 1) {
        let ini = p - chrono::Days::new(p.weekday().num_days_from_monday() as u64);
        for i in 0..42u64 {
            let f = ini + chrono::Days::new(i);
            if i >= 35 && f.month0() != me { break; } // la sexta semana solo si hace falta
            let (x, y) = (q.x + 18.0 + paso * ((i % 7) as f32 + 0.5), q.y + 103.0 + 39.0 * (i / 7) as f32);
            let hoy = f == n.date_naive();
            if hoy { caja(c.p, R::new(x - 20.0, y - 15.0, 40.0, 30.0), 15.0, a); }
            let k = if hoy { c.tema.acento_tinta } else if f.month0() == me { t } else { alfa(t, 0.35) };
            centrado(c, &f.day().to_string(), x, y, 13.0, if hoy { 700 } else { 500 }, k, 30.0);
        }
    }
    // música
    let q = R::new(z.x + z.w - w3, z.y, w3, z.h);
    tarjeta(c, q, 26.0);
    let mu = d.mus;
    disco(c, R::new(q.cx() - 70.0, q.y + 20.0, 140.0, 140.0), mu);
    let (ti, ar) = rotulos(mu);
    centrado(c, ti, q.cx(), q.y + 186.0, 16.0, 600, t, w3 - 36.0);
    centrado(c, ar, q.cx(), q.y + 207.0, 13.0, 400, s, w3 - 36.0);
    avance(c, R::new(q.x + 24.0, q.y + 232.0, w3 - 48.0, 6.0), d);
    controles(c, q.cx(), q.y + q.h - 44.0, mu, 1.0);
}
fn rotulos(m: &Musica) -> (&str, &str) {
    (if !m.has { "Nada sonando" } else if m.title.is_empty() { "Sin título" } else { &m.title }, if !m.has { "Pon música y aparecerá aquí" } else if m.artist.is_empty() { &m.from } else { &m.artist })
}
/// La carátula como un disco, con su agujero
fn disco(c: &mut Ctx, b: R, m: &Musica) {
    let s = c.tema.suave;
    if m.has { caratula(c, b, b.w / 2.0, m); if m.art.is_empty() { return; } let g = (b.w * 0.19).round(); caja(c.p, R::new(b.cx() - g / 2.0, b.cy() - g / 2.0, g, g), g / 2.0, [0.043, 0.043, 0.05, 1.0]); }
    else { c.carta(b, b.w / 2.0, false); c.ic("ondas", b.cx(), b.cy(), b.w * 0.3, s); }
}
/// Por dónde va la canción (solo se mira)
fn avance(c: &mut Ctx, r: R, d: &Datos) {
    let t = c.tema.tinta;
    caja(c.p, r, r.h / 2.0, alfa(t, 0.14));
    if d.mus.has && d.mus.len > 1.0 { let v = (d.pos / d.mus.len).clamp(0.0, 1.0); caja(c.p, R::new(r.x, r.y, (r.w * v).max(r.h), r.h), r.h / 2.0, t); }
}
/// La pestaña de música: el disco a un lado y la letra al otro
fn musica(c: &mut Ctx, z: R, d: &Datos, m: &mut Mem) {
    let (t, s, a) = (c.tema.tinta, c.tema.suave, c.tema.acento);
    let mu = d.mus;
    let q = R::new(z.x, z.y, 330.0, z.h);
    tarjeta(c, q, 26.0);
    disco(c, R::new(q.cx() - 82.0, q.y + 20.0, 164.0, 164.0), mu);
    let (ti, ar) = rotulos(mu);
    centrado(c, ti, q.cx(), q.y + 208.0, 17.0, 600, t, q.w - 40.0);
    centrado(c, ar, q.cx(), q.y + 230.0, 13.0, 400, s, q.w - 40.0);
    avance(c, R::new(q.x + 24.0, q.y + 254.0, q.w - 48.0, 6.0), d);
    if mu.has && mu.len > 1.0 { let y = q.y + 272.0; c.txt(&tiempo(d.pos), q.x + 24.0, y, 11.5, 500, s, 60.0); let f = tiempo(mu.len); let w = c.pin.ancho(&f, 11.5, 500); c.txt(&f, q.x + q.w - 24.0 - w, y, 11.5, 500, s, 60.0); }
    controles(c, q.cx(), q.y + q.h - 32.0, mu, 0.9);
    let q = R::new(z.x + 344.0, z.y, z.w - 344.0, z.h);
    tarjeta(c, q, 26.0);
    let x = d.letra;
    let di = |c: &mut Ctx, ic: &str, n: &str, e: &str| { c.ic(ic, q.cx(), q.cy() - 44.0, 34.0, s); centrado(c, n, q.cx(), q.cy() - 2.0, 15.0, 600, t, q.w - 50.0); centrado(c, e, q.cx(), q.cy() + 22.0, 12.5, 400, s, q.w - 50.0); };
    match x.est.as_str() {
        "apagada" | "" => {
            di(c, "texto", "La letra, al ritmo de la canción", "Se busca en lrclib.net con el título y el artista de lo que suena.");
            let b = R::new(q.cx() - 75.0, q.cy() + 48.0, 150.0, 40.0);
            let k = c.tema.acento_tinta;
            caja(c.p, b, 20.0, a); c.boton(b, 20.0, "letra_si", 0.0, acc("letra_si")); centrado(c, "Activar letra", b.cx(), b.cy(), 13.5, 600, k, 130.0);
        }
        _ if !mu.has => di(c, "ondas", "Nada sonando", "Pon una canción y su letra aparece aquí."),
        "busca" => di(c, "buscar", "Buscando la letra…", "Solo tarda un momento."),
        "ok" | "plana" if !x.l.is_empty() => {
            let (viva, n) = (x.est == "ok", x.l.len());
            let (alto, paso) = (q.h - 32.0, 42.0);
            // con tiempos se centra sola; sin tiempos se desplaza con la rueda
            let meta = if viva { m.tope = 0.0; x.i.max(0) as f32 * paso - alto / 2.0 + paso / 2.0 } else { m.tope = (n as f32 * 27.0 + 30.0 - alto).max(0.0); m.roll = m.roll.clamp(0.0, m.tope); m.roll };
            let y0 = c.mov.a("rolll", meta, if viva { 9.0 } else { 26.0 });
            ventana(c, R::new(q.x + 20.0, q.y + 16.0, q.w - 40.0, alto), |c| for (i, l) in x.l.iter().enumerate() {
                let p = if viva { paso } else { 27.0 };
                let y = i as f32 * p - y0 + p / 2.0;
                if y < -p || y > alto + p { continue; }
                if !viva { c.txt(l, 4.0, y, 14.0, 500, t, q.w - 50.0); continue; }
                let on = i as i32 == x.i;
                // lo que está lejos de la línea que suena se va apagando
                let f = (1.0 - ((y - alto / 2.0).abs() / (alto / 2.0))).clamp(0.0, 1.0);
                let v = if l.trim().is_empty() { "♪" } else { l };
                c.txt(v, 4.0, y, if on { 20.0 } else { 16.0 }, if on { 700 } else { 500 }, if on { t } else { alfa(t, 0.16 + 0.42 * f) }, q.w - 50.0);
            });
            if !viva { barrita(c, R::new(q.x, q.y + 20.0, q.w - 6.0, q.h - 40.0), m, y0); }
        }
        "red" => di(c, "wifi_off", "No pude buscar la letra", "Revisa tu conexión. Lo intento otra vez con la próxima canción."),
        _ => di(c, "ondas", "Esta canción no tiene letra guardada", "Lrclib no la conoce, o es instrumental."),
    }
}
fn controles(c: &mut Ctx, cx: f32, cy: f32, m: &Musica, e: f32) {
    let t = c.tema.tinta;
    for (n, k, on, x, w, h) in [("prev", "prev", m.prev, -58.0 * e, 44.0 * e, 44.0 * e), (if m.playing { "pausar" } else { "tocar" }, "play", m.ctl, 0.0, 56.0 * e, 48.0 * e), ("next", "next", m.next, 58.0 * e, 44.0 * e, 44.0 * e)] {
        let on = on && m.has;
        let q = R::new(cx + x - w / 2.0, cy - h / 2.0, w, h);
        if k == "play" { c.acentuado(q, n, (22.0 * e).round(), on, Acc::Di("play")); continue; }
        if on { c.boton(q, q.h / 2.0, if k == "prev" { "pprev" } else { "pnext" }, 0.0, Acc::Di(k)); }
        c.ic(n, q.cx(), q.cy(), (20.0 * e).round(), alfa(t, if on { 1.0 } else { 0.4 }));
    }
}
fn rendimiento(c: &mut Ctx, z: R, d: &Datos) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    let x = d.sis;
    let an = (z.w - 42.0) / 4.0;
    let nucleos = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let calor = if x.temp <= 0.0 { "Sin sensor" } else if x.temp < 70.0 { "Normal" } else if x.temp < 85.0 { "Alta" } else { "Muy alta" };
    let (ram, disco) = (x.ram.0 / x.ram.1.max(0.1), x.disco.0 / x.disco.1.max(0.1));
    for (i, (n, v, txt)) in [("Procesador", x.cpu, format!("{nucleos} núcleos")), ("Memoria", ram, format!("{:.1} de {:.1} GB", x.ram.0, x.ram.1).replace('.', ",")),
        ("Disco", disco, if disco > 0.9 { format!("Casi lleno: quedan {:.0} GB", x.disco.1 - x.disco.0) } else { format!("{:.0} de {:.0} GB", x.disco.0, x.disco.1) }), ("Temperatura", x.temp / 100.0, calor.to_string())].into_iter().enumerate() {
        let q = R::new(z.x + i as f32 * (an + 14.0), z.y, an, z.h);
        tarjeta(c, q, 26.0);
        centrado(c, n, q.cx(), q.y + 32.0, 15.0, 600, t, an - 24.0);
        let g = c.mov.a(&format!("g{i}"), v.clamp(0.0, 1.0), 9.0);
        let o = (an - 52.0).min(168.0).round();
        let b = R::new((q.cx() - o / 2.0).round(), (q.y + 62.0 + (190.0 - o) / 2.0).round(), o, o);
        vaso(c, b, g, if v > 0.88 { [0.93, 0.40, 0.38, 0.62] } else { alfa(t, 0.28) });
        // el número en puntos; el signo, al lado y pequeño
        let (num, u) = if i == 3 { if x.temp > 0.0 { (format!("{:.0}", x.temp), "°") } else { ("-".into(), "") } } else { (format!("{:.0}", v * 100.0), "%") };
        let e = 5.0;
        let w = puntos(c, &num, 0.0, 0.0, e, t, false);
        let uw = c.pin.ancho(u, 16.0, 700);
        let x0 = (b.cx() - (w + uw + 4.0) / 2.0).round();
        puntos(c, &num, x0, b.cy(), e, t, true);
        c.txt(u, x0 + w + 5.0, b.cy() + 8.0, 16.0, 700, t, 30.0);
        centrado(c, &txt, q.cx(), q.y + z.h - 46.0, 13.0, 400, s, an - 24.0);
    }
}

// ------------------------------------------------------------------ centro de control
fn aviso_alto(a: &Aviso) -> f32 { 56.0 + if a.acts.is_empty() { 0.0 } else { 36.0 } }
/// La pieza de arriba: saludo, botones y los dos deslizadores
fn centro_base(d: &Datos) -> f32 { 14.0 + 52.0 + 98.0 + chicos(d).len().div_ceil(4) as f32 * 78.0 + 2.0 + if d.centro.bri { 96.0 } else { 48.0 } + if d.centro.pow >= 0 { 46.0 } else { 0.0 } + 6.0 }
/// Red y Bluetooth van en grande; la energía tiene su propia fila; lo demás, en botones redondos
fn chicos<'a>(d: &Datos<'a>) -> Vec<&'a Boton> { d.centro.tiles.iter().filter(|b| !["wifi", "bt", "power"].contains(&b.k.as_str())).collect() }
fn avisos_alto(d: &Datos) -> f32 { let v = &d.centro.avisos; if v.is_empty() { 64.0 } else { 12.0 + 40.0 + v.iter().map(|a| aviso_alto(a) + 6.0).sum::<f32>() + 6.0 } }
pub fn centro_alto(d: &Datos, _h: f32) -> f32 {
    if d.est.wifi { return red_alto(d.red); }
    centro_base(d) + if d.mus.has { 74.0 } else { 0.0 } + 10.0 + avisos_alto(d)
}
fn icono_tile(n: &str) -> &str {
    match n {
        "nightlight" => "noche", "dark_mode" => "luna", "do_not_disturb_on" | "do_not_disturb_off" => "nomolestar", "sports_esports" => "juego", "grid_view" => "rejilla", "palette" => "pincel", "keyboard" => "teclado", "eco" => "hoja", "bolt" => "rayo",
        "balance" => "balanza", "bluetooth_disabled" => "bluetooth_off", "bluetooth_connected" => "bluetooth", "spa" | "self_improvement" => "persona", "bedtime" => "luna", "center_focus_strong" => "atomo", "battery_unknown" => "bateria", x if trazo(x).is_empty() => "quarki", x => x,
    }
}
fn centro(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    if d.est.wifi { return redes(c, r, d, m); }
    c.mov.fija("entra_red", 0.0);
    let v = piezas_de(Panel::Centro, r, d);
    let desl = m.desl;
    if v.len() == 1 {
        m.tope = (centro_alto(d, r.h) - r.h).max(0.0); m.roll = m.roll.clamp(0.0, m.tope);
        let y0 = c.mov.a("rollc", m.roll, 26.0);
        ventana(c, r, |c| { let mut y = -y0; centro_arriba(c, 0.0, y, r.w, d, desl); y += centro_base(d); if d.mus.has { centro_musica(c, R::new(0.0, y, r.w, 64.0), d.mus); y += 74.0; } avisos(c, R::new(0.0, y + 10.0, r.w, avisos_alto(d)), d); });
        if m.tope > 1.0 { barrita(c, R::new(r.x, r.y + 24.0, r.w - 4.0, r.h - 48.0), m, y0); }
        return;
    }
    centro_arriba(c, r.x, r.y, r.w, d, desl);
    if d.mus.has { centro_musica(c, v[1].0, d.mus); }
    let z = v[v.len() - 1].0;
    if v.len() < 2 + d.mus.has as usize { m.tope = 0.0; return; }
    m.tope = (avisos_alto(d) - z.h).max(0.0); m.roll = m.roll.clamp(0.0, m.tope);
    let y0 = c.mov.a("rollc", m.roll, 26.0);
    ventana(c, R::new(z.x, z.y + 1.0, z.w, z.h - 2.0), |c| avisos(c, R::new(0.0, -y0 - 1.0, z.w, avisos_alto(d)), d));
    if m.tope > 1.0 { barrita(c, R::new(z.x, z.y + 16.0, z.w - 4.0, z.h - 32.0), m, y0); }
}
fn centro_arriba(c: &mut Ctx, x0: f32, y0: f32, an_: f32, d: &Datos, desl: Option<(&'static str, f32)>) {
    let (t, s, a) = (c.tema.tinta, c.tema.suave, c.tema.acento);
    let x = d.centro;
    let (l, w) = (x0 + 14.0, an_ - 28.0);
    let mut y = y0 + 14.0;
    // saludo
    let f = R::new(l, y, 40.0, 40.0);
    let cara = x.fotos.iter().find_map(|p| if std::path::Path::new(p).is_file() { c.pin.imagen(p, 96) } else { None });
    if let Some(i) = cara { foto(c.p, &i, f, 20.0, 1.0); borde(c.p, f, 20.0, [1.0, 1.0, 1.0, 0.35], 1.0); }
    else { c.carta(f, 20.0, false); centrado(c, &x.user.chars().take(1).collect::<String>().to_uppercase(), f.cx(), f.cy(), 14.0, 700, t, 30.0); }
    c.txt(&format!("Hola, {}", x.user), l + 52.0, y + 11.0, 15.0, 600, t, w - 190.0);
    c.txt(&x.bat, l + 52.0, y + 29.5, 12.0, 400, s, w - 190.0);
    for (i, (k, ic)) in [("fondo_abre", "imagen"), ("lado:settings", "ajustes"), ("candado", "candado")].into_iter().enumerate() {
        let q = R::new(l + w - 38.0 - (2 - i) as f32 * 46.0, y + 1.0, 38.0, 38.0);
        c.carta_boton(q, 19.0, k, 0.0, acc(k)); c.ic(ic, q.cx(), q.cy(), 17.0, t);
    }
    y += 52.0;
    // red y bluetooth
    let an = (w - 10.0) / 2.0;
    for (i, b) in x.tiles.iter().filter(|b| b.k == "wifi" || b.k == "bt").enumerate() {
        let q = R::new(l + i as f32 * (an + 10.0), y, an, 88.0);
        let k = c.mov.a(&format!("on{}", b.k), if b.on { 1.0 } else { 0.0 }, 20.0);
        c.carta(q, 24.0, false);
        caja(c.p, q, 24.0, alfa(a, k));
        c.boton(q, 24.0, &format!("b{}", b.k), 0.0, acc(format!("tile:{}", b.k)));
        let (tk, sk) = if k > 0.5 { (c.tema.acento_tinta, alfa(c.tema.acento_tinta, 0.72)) } else { (t, s) };
        c.ic(icono_tile(&b.ic), q.x + 24.0, q.y + 24.0, 21.0, tk);
        c.txt(&b.n, q.x + 14.0, q.y + 51.0, 14.0, 600, tk, q.w - 24.0);
        c.txt(&b.s, q.x + 14.0, q.y + 69.0, 12.0, 400, sk, q.w - 24.0);
        if b.mas { let z = R::new(q.x + q.w - 40.0, q.y + 8.0, 32.0, 32.0); c.boton(z, 16.0, &format!("m{}", b.k), 0.07, acc(format!("mas:{}", b.k))); c.ic("der", z.cx(), z.cy(), 16.0, tk); }
    }
    y += 98.0;
    // los redondos, de a cuatro
    let v = chicos(d);
    let an = (w - 24.0) / 4.0;
    for (i, b) in v.iter().enumerate() {
        let q = R::new(l + (i % 4) as f32 * (an + 8.0), y + (i / 4) as f32 * 78.0, an, 46.0);
        let k = c.mov.a(&format!("on{}", b.k), if b.on { 1.0 } else { 0.0 }, 20.0);
        c.carta(q, 23.0, false);
        caja(c.p, q, 23.0, alfa(a, k));
        c.boton(q, 23.0, &format!("b{}", b.k), 0.0, acc(format!("tile:{}", b.k)));
        let tk = if k > 0.5 { c.tema.acento_tinta } else { t };
        c.ic(icono_tile(&b.ic), q.cx(), q.cy(), 19.0, tk);
        // los que tienen más opciones las abren tocando su nombre
        let n = match b.k.as_str() { "dark" => "Oscuro", "night" => "Luz noche", "game" => "Juego", "colors" => "Color fondo", "kbd" => "Teclado", "dnd" => "Silencio", _ => &b.n };
        let e = R::new(q.x - 2.0, q.y + 48.0, q.w + 4.0, 24.0);
        if b.mas { c.boton(e, 12.0, &format!("m{}", b.k), 0.0, acc(format!("mas:{}", b.k))); }
        centrado(c, n, e.cx(), e.cy(), 11.5, 500, s, e.w);
    }
    y += v.len().div_ceil(4) as f32 * 78.0 + 2.0;
    // volumen y brillo
    for (i, (k, ic, v)) in [("vol", d.est.vol.as_str(), d.nivel.0), ("bri", "sol", d.nivel.1)].into_iter().take(1 + x.bri as usize).enumerate() {
        let q = R::new(l, y, w, 40.0);
        let v = desl.filter(|z| z.0 == k).map(|z| z.1).unwrap_or(v);
        grueso(c, q, v, ic, if i == 0 { "vol" } else { "bri" });
        if i == 0 { c.zonas.push((R::new(q.x, q.y, 40.0, 40.0), acc("mudo"))); }
        y += 48.0;
    }
    // energía
    if x.pow >= 0 {
        let q = R::new(l, y, w, 38.0);
        c.carta(q, 19.0, false);
        let n = if x.powm { 3 } else { 2 };
        let an = (w - 8.0) / n as f32;
        let p = c.mov.a("pw", x.pow.min(n - 1) as f32, 22.0);
        caja(c.p, R::new(q.x + 4.0 + p * an, q.y + 4.0, an, 30.0), 15.0, alfa(t, 0.94));
        let tk = if c.tema.barra.oscuro { [0.06, 0.06, 0.07, 1.0] } else { [1.0; 4] };
        for (i, n) in ["Ahorro", "Equilibrado", "Máximo"].into_iter().take(n as usize).enumerate() {
            let z = R::new(q.x + 4.0 + i as f32 * an, q.y + 4.0, an, 30.0);
            c.boton(z, 15.0, &format!("pw{i}"), 0.0, acc(format!("pw:{i}")));
            centrado(c, n, z.cx(), z.cy(), 13.0, 600, if i as i32 == x.pow { tk } else { t }, an);
        }
    }
}
fn centro_musica(c: &mut Ctx, q: R, m: &Musica) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    let f = R::new(q.x + 14.0, q.y + 12.0, 40.0, 40.0);
    caratula(c, f, 14.0, m);
    c.zonas.push((R::new(q.x, q.y, q.w - 158.0, q.h), Acc::Di("raise")));
    c.txt(if m.title.is_empty() { "Sin título" } else { &m.title }, f.x + 52.0, q.cy() - 9.0, 14.0, 600, t, q.w - 222.0);
    c.txt(if m.artist.is_empty() { &m.from } else { &m.artist }, f.x + 52.0, q.cy() + 9.5, 12.0, 400, s, q.w - 222.0);
    controles(c, q.x + q.w - 76.0, q.cy(), m, 0.80);
}
fn avisos(c: &mut Ctx, r: R, d: &Datos) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    let v = &d.centro.avisos;
    let ficha = |c: &mut Ctx, g: R, ic: &str| { c.carta(g, 14.0, false); if ic.is_empty() || !c.pin.app(c.p, ic, g.cx(), g.cy(), 26.0, 1.0) { c.ic("campana", g.cx(), g.cy(), 20.0, t); } };
    if v.is_empty() {
        ficha(c, R::new(r.x + 14.0, r.y + 12.0, 40.0, 40.0), "");
        c.txt("Todo al día", r.x + 66.0, r.y + 23.0, 14.0, 600, t, 200.0);
        c.txt("No tienes notificaciones", r.x + 66.0, r.y + 41.5, 12.0, 400, s, 240.0);
        return;
    }
    c.txt("Notificaciones", r.x + 18.0, r.y + 29.0, 15.0, 600, t, 200.0);
    let z = R::new(r.x + r.w - 14.0 - 102.0, r.y + 12.0, 102.0, 34.0);
    c.carta_boton(z, 17.0, "cborra", 0.0, acc("limpia")); centrado(c, "Borrar todo", z.cx(), z.cy(), 13.0, 500, t, 90.0);
    let mut y = r.y + 52.0;
    for (i, n) in v.iter().enumerate() {
        let q = R::new(r.x + 6.0, y, r.w - 12.0, aviso_alto(n));
        c.boton(q, 20.0, &format!("n{i}"), 0.0, acc(format!("av:{i}")));
        ficha(c, R::new(q.x + 8.0, q.y + 8.0, 40.0, 40.0), &n.icon);
        c.txt(if n.title.is_empty() { &n.app } else { &n.title }, q.x + 60.0, q.y + 19.0, 14.0, 600, t, q.w - 104.0);
        c.txt(if n.body.is_empty() { &n.app } else { &n.body }, q.x + 60.0, q.y + 37.5, 12.0, 400, s, q.w - 100.0);
        let z = R::new(q.x + q.w - 36.0, q.y + 13.0, 30.0, 30.0);
        c.boton(z, 15.0, &format!("nx{i}"), 0.0, acc(format!("avx:{i}"))); c.ic("cerrar", z.cx(), z.cy(), 13.0, s);
        let mut bx = q.x + 60.0;
        for (j, b) in n.acts.iter().take(3).enumerate() {
            let bw = (c.pin.ancho(b, 12.0, 600) + 24.0).min(130.0);
            if bx + bw > q.x + q.w - 8.0 { break; }
            let z = R::new(bx, q.y + 55.0, bw, 28.0);
            c.carta_boton(z, 14.0, &format!("na{i}{j}"), 0.0, acc(format!("ava:{i}:{j}"))); centrado(c, b, z.cx(), z.cy(), 12.0, 600, t, bw - 16.0);
            bx += bw + 6.0;
        }
        y += q.h + 6.0;
    }
}

// ------------------------------------------------------------------ energía
pub const ENERGIA: [(&str, &str, &str); 5] = [("candado", "candado", "Bloquear"), ("cierra_sesion", "salir", "Cerrar sesión"), ("suspende", "luna", "Suspender"), ("reinicia", "reiniciar", "Reiniciar"), ("apaga", "apagar", "Apagar")];
fn energia(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let (t, s, a) = (c.tema.tinta, c.tema.suave, c.tema.acento);
    centrado(c, &format!("¿Qué hacemos, {}?", d.centro.user), r.cx(), r.y + 38.0, 20.0, 700, t, r.w - 40.0);
    let an = (r.w - 40.0) / 5.0;
    for (i, (k, ic, n)) in ENERGIA.iter().enumerate() {
        let q = R::new(r.x + 20.0 + i as f32 * an, r.y + 68.0, an, 134.0);
        if c.encima(q) { m.energia = i; }
        c.zonas.push((q, acc(format!("en:{k}"))));
        let on = m.energia == i;
        let e = c.mov.a(&format!("e{k}"), if on { 1.0 } else { 0.0 }, 26.0);
        let l = 74.0 + 12.0 * e;
        let b = R::new(q.cx() - l / 2.0, q.y + 48.0 - l / 2.0, l, l);
        c.carta(b, l * 0.4, false);
        let f = if i == 4 { [1.0, 0.48, 0.45, 1.0] } else { a };
        caja(c.p, b, l * 0.4, alfa(f, e));
        c.ic(ic, b.cx(), b.cy(), 30.0, if e > 0.5 { [0.03, 0.07, 0.09, 1.0] } else { t });
        centrado(c, n, q.cx(), q.y + 114.0, 13.5, if on { 700 } else { 500 }, if on { t } else { s }, an);
    }
    centrado(c, "Flechas para elegir, Enter para confirmar, Esc para volver", r.cx(), r.y + r.h - 24.0, 12.0, 400, s, r.w - 40.0);
}

// ------------------------------------------------------------------ fondos
fn fondos(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let (t, s, a) = (c.tema.tinta, c.tema.suave, c.tema.acento);
    let f = d.fondos;
    let tw = c.txt("Fondo de pantalla", r.x + 20.0, r.y + 34.0, 18.0, 600, t, 260.0);
    let mut x = r.x + r.w - 20.0;
    for (n, on, k) in [("Colores del fondo", f.dinam, "dinam"), ("Claro", !f.dark, "modo:light"), ("Oscuro", f.dark, "modo:dark")] {
        let w = (c.pin.ancho(n, 13.0, 600) + 32.0).ceil();
        x -= w;
        let q = R::new(x, r.y + 16.0, w, 36.0);
        let v = c.mov.a(&format!("o{k}"), if on { 1.0 } else { 0.0 }, 20.0);
        c.carta_boton(q, 18.0, k, v, acc(k));
        centrado(c, n, q.cx(), q.cy(), 13.0, 600, t, w);
        x -= 8.0;
    }
    if f.vivo { fondos_vivos(c, R::new(r.x + 20.0, r.y + r.h - 58.0, r.w - 40.0, 40.0), f); }
    let z = R::new(r.x + 2.0, r.y + 60.0, r.w - 4.0, 228.0);
    if f.lista.is_empty() { centrado(c, "Buscando fondos...", z.cx(), z.cy(), 14.0, 400, s, 300.0); return; }
    let n = f.lista.len() as i32;
    // con suficientes fondos el carrusel da la vuelta: siempre hay vecinos a los dos lados
    let gira = n >= 7;
    let pos = c.mov.a("fpos", m.vuelta as f32, 16.0);
    let elegido = pos.round() as i32;
    let nom = f.lista[elegido.rem_euclid(n) as usize].p.rsplit('/').next().unwrap_or("").rsplit_once('.').map(|x| x.0).unwrap_or("").replace(['-', '_'], " ");
    c.txt(&nom, r.x + 34.0 + tw, r.y + 35.0, 13.0, 400, s, (x - r.x - 60.0 - tw).max(20.0));
    ventana(c, z, |c| {
        let cx = z.w / 2.0;
        // los de los lados primero y el del centro al final, encima
        let mut v: Vec<i32> = (elegido - 4..=elegido + 4).filter(|i| gira || (0..n).contains(i)).collect();
        v.sort_by(|a, b| (*b as f32 - pos).abs().total_cmp(&(*a as f32 - pos).abs()));
        for i in v {
            let k = i as f32 - pos;
            let g = 1.0 - k.abs().min(1.0); // 1 en el centro
            let o = &f.lista[i.rem_euclid(n) as usize];
            let x = cx + k * 210.0 + k.clamp(-1.0, 1.0) * 80.0;
            let base = R::new(x - (98.0 + 80.0 * g), 112.0 - (74.0 + 28.0 * g), 196.0 + 160.0 * g, 148.0 + 56.0 * g);
            if base.x > z.w || base.x + base.w < 0.0 { continue; }
            let on = c.encima(base);
            let e = c.mov.a(&format!("fh{i}"), if on && g < 0.5 { 1.0 } else { 0.0 }, 18.0);
            let mut q = R::new(base.x - 5.0 * e, base.y - 7.0 * e, base.w + 10.0 * e, base.h + 7.0 * e);
            // con su tamaño final va en píxeles enteros: así la foto lista solo se copia
            let fija = e == 0.0 && (g == 0.0 || g == 1.0);
            if fija { q.x = q.x.round(); }
            if g > 0.3 { for (d, a) in [(9.0, 0.05), (6.0, 0.07), (3.0, 0.10)] { caja(c.p, R::new(q.x - d, q.y - d + 6.0, q.w + d * 2.0, (q.h + d * 2.0).min(z.h - q.y + d - 6.0)), 24.0 + d, [0.0, 0.0, 0.0, a * g]); } }
            match d.minis.get(&o.p) { Some(Some(p)) if fija => c.pin.foto_lista(c.p, p, q, 24.0, 0.82 + 0.18 * g), Some(Some(p)) => foto(c.p, p, q, 24.0, 0.82 + 0.18 * g), x => { caja(c.p, q, 24.0, alfa(t, 0.10)); c.ic("imagen", q.cx(), q.cy(), 26.0, if x.is_some() { s } else { alfa(s, 0.4) }) } }
            borde(c.p, q, 24.0, if i == elegido { [1.0, 1.0, 1.0, 0.95] } else { [1.0, 1.0, 1.0, 0.3] }, if i == elegido { 2.0 } else { 1.0 });
            if o.p == f.cur && i != elegido { let b = R::new(q.x + q.w - 34.0, q.y + 10.0, 24.0, 24.0); caja(c.p, b, 12.0, a); let k = c.tema.acento_tinta; c.ic("listo", b.cx(), b.cy(), 15.0, k); }
            c.zonas.push((q, acc(format!("fondo:{i}"))));
        }
    });
}
/// La fila de abajo: cuáles se ven y qué hace el fondo solo
fn fondos_vivos(c: &mut Ctx, r: R, f: &Fondos) {
    let (t, s, a) = (c.tema.tinta, c.tema.suave, c.tema.acento);
    let pil = |c: &mut Ctx, x: f32, n: &str, k: &str, on: bool, ic: &str| -> f32 {
        let w = (c.pin.ancho(n, 12.5, 600) + if ic.is_empty() { 26.0 } else { 48.0 }).ceil();
        let q = R::new(x, r.y + 3.0, w, 34.0);
        let v = c.mov.a(&format!("o{k}"), if on { 1.0 } else { 0.0 }, 20.0);
        c.carta_boton(q, 17.0, k, v, acc(k));
        if !ic.is_empty() { c.ic(ic, q.x + 19.0, q.cy(), 16.0, if on { a } else { s }); }
        c.txt(n, q.x + if ic.is_empty() { 13.0 } else { 34.0 }, q.cy(), 12.5, 600, t, w);
        w + 6.0
    };
    let mut x = r.x;
    for (i, n) in ["Todos", "Tuyos", "Quantum"].iter().enumerate() { x += pil(c, x, n, &format!("ffil:{i}"), f.fil as usize == i, ""); }
    x += 14.0;
    x += pil(c, x, "Desenfocar con ventanas", "fborr", f.borr, "gota");
    x += pil(c, x, "Según la hora", "fhora", f.hora, "reloj");
    if f.hora {
        // en cada franja queda el fondo que tengas puesto al tocarla
        for (i, n) in ["Madrugada", "Mañana", "Tarde", "Noche"].iter().enumerate() {
            let w = (c.pin.ancho(n, 12.5, 600) + 34.0).ceil();
            if x + w > r.x + r.w { break; }
            let q = R::new(x, r.y + 3.0, w, 34.0);
            c.boton(q, 17.0, &format!("fr{i}"), if f.ahora as usize == i { 0.10 } else { 0.0 }, acc(format!("franja:{i}")));
            let hay = f.franjas.get(i).is_some_and(|x| !x.is_empty());
            caja(c.p, R::new(q.x + 11.0, q.cy() - 3.5, 7.0, 7.0), 3.5, if hay { a } else { alfa(t, 0.25) });
            c.txt(n, q.x + 24.0, q.cy(), 12.5, 600, if hay { t } else { s }, w);
            x += w + 2.0;
        }
    }
}
/// Los fondos que hacen falta en pantalla, del centro hacia afuera
pub fn fondos_cerca(f: &Fondos, centro: i32) -> Vec<Pared> {
    let n = f.lista.len() as i32;
    let mut v: Vec<Pared> = vec![];
    for k in 0..5i32 { for s in [1, -1] { let i = centro + k * s; if n > 0 && (n >= 7 || (0..n).contains(&i)) { let o = &f.lista[i.rem_euclid(n) as usize]; if !v.iter().any(|x| x.p == o.p) { v.push(o.clone()); } } } }
    v
}

// ------------------------------------------------------------------ redes Wi-Fi
fn red_alto(x: &Red) -> f32 {
    let lista = if !x.hay || !x.on { 128.0 } else if x.lista.is_empty() { 72.0 } else { x.lista.len() as f32 * 54.0 };
    14.0 + 50.0 + if x.msj.is_empty() { 0.0 } else { 46.0 } + if x.pide.is_empty() { 0.0 } else { 112.0 } + lista + 8.0 + 46.0 + 12.0
}
fn redes(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let (t, s, a, at) = (c.tema.tinta, c.tema.suave, c.tema.acento, c.tema.acento_tinta);
    let x = d.red;
    m.tope = (red_alto(x) - r.h).max(0.0); m.roll = m.roll.clamp(0.0, m.tope);
    let y0 = c.mov.a("rollw", m.roll, 26.0);
    // entra deslizándose desde la derecha, como una página
    let dx = (1.0 - c.mov.a("entra_red", 1.0, 22.0)) * 36.0;
    let m = &*m;
    ventana(c, r, |c| {
        let (l, w) = (14.0 + dx, r.w - 28.0);
        let mut y = 14.0 - y0;
        let q = R::new(l, y + 1.0, 36.0, 36.0);
        c.carta_boton(q, 18.0, "watras", 0.0, acc("wifi_atras")); c.ic("izq", q.cx(), q.cy(), 18.0, t);
        c.txt("Wi-Fi", l + 48.0, y + 10.0, 15.5, 600, t, 120.0);
        c.txt(&x.sub, l + 48.0, y + 29.0, 12.0, 400, s, w - 170.0);
        if x.hay {
            // interruptor
            let v = c.mov.a("wsw", if x.on { 1.0 } else { 0.0 }, 26.0);
            let q = R::new(l + w - 50.0, y + 5.0, 50.0, 28.0);
            caja(c.p, q, 14.0, alfa(t, 0.16)); caja(c.p, q, 14.0, alfa(a, v));
            caja(c.p, R::new(q.x + 4.0 + 22.0 * v, q.y + 4.0, 20.0, 20.0), 10.0, if v > 0.5 { at } else { t });
            c.zonas.push((q, acc("tile:wifi")));
            if x.on { let q = R::new(l + w - 94.0, y + 1.0, 36.0, 36.0); c.boton(q, 18.0, "wbusca", 0.0, acc("wifi_busca")); c.ic("reiniciar", q.cx(), q.cy(), 17.0, t); }
        }
        y += 50.0;
        if !x.msj.is_empty() {
            let k = if x.mal { [1.0, 0.48, 0.45, 1.0] } else { a };
            let q = R::new(l, y, w, 38.0);
            caja(c.p, q, 16.0, alfa(k, 0.16));
            c.ic(if x.mal { "cerrar" } else { "wifi" }, q.x + 20.0, q.cy(), 16.0, k);
            c.txt(&x.msj, q.x + 36.0, q.cy(), 12.5, 500, t, w - 48.0);
            y += 46.0;
        }
        if !x.pide.is_empty() {
            let q = R::new(l, y, w, 104.0);
            tarjeta(c, q, 22.0);
            c.txt(&format!("Contraseña de «{}»", x.pide), q.x + 16.0, q.y + 20.0, 13.0, 600, t, w - 110.0);
            let z = R::new(q.x + w - 84.0, q.y + 7.0, 76.0, 27.0);
            c.boton(z, 13.0, "wno", 0.0, acc("red_no")); centrado(c, "Cancelar", z.cx(), z.cy(), 12.0, 500, s, 74.0);
            let f = R::new(q.x + 10.0, q.y + 42.0, w - 118.0, 50.0);
            caja(c.p, f, 20.0, alfa(t, 0.08)); borde(c.p, f, 20.0, alfa(a, 0.9), 1.6);
            c.ic("candado", f.x + 20.0, f.cy(), 16.0, s);
            let max = f.w - 76.0;
            let v: String = if m.ve_clave { m.clave.clone() } else { "\u{2022}".repeat(m.clave.chars().count()) };
            // si no cabe se ve el final, que es lo que se está escribiendo
            let mut v = v.as_str();
            while c.pin.ancho(v, 15.0, 500) > max && v.chars().count() > 1 { v = &v[v.chars().next().map_or(1, |c| c.len_utf8())..]; }
            let an = if v.is_empty() { c.txt("Escríbela aquí", f.x + 36.0, f.cy(), 13.5, 400, s, max); 0.0 } else { c.txt(v, f.x + 36.0, f.cy(), 15.0, 500, t, max + 20.0) };
            caja(c.p, R::new(f.x + 36.0 + an, f.cy() - 9.0, 1.6, 18.0), 0.8, a);
            let o = R::new(f.x + f.w - 40.0, f.y + 8.0, 34.0, 34.0);
            c.boton(o, 17.0, "wojo", if m.ve_clave { 0.14 } else { 0.0 }, acc("red_ojo")); c.ic("ojo", o.cx(), o.cy(), 17.0, s);
            let lista = m.clave.chars().count() >= 8;
            let b = R::new(q.x + w - 100.0, f.y, 90.0, 50.0);
            caja(c.p, b, 20.0, alfa(a, if lista { 1.0 } else { 0.35 }));
            if lista { c.boton(b, 20.0, "wok", 0.0, acc("red_ok")); }
            centrado(c, "Conectar", b.cx(), b.cy(), 13.0, 600, if lista { at } else { s }, 86.0);
            y += 112.0;
        }
        if !x.hay || !x.on {
            let q = R::new(l, y, w, 120.0);
            tarjeta(c, q, 22.0);
            c.ic("wifi_off", q.cx(), q.y + 34.0, 28.0, s);
            centrado(c, if x.hay { "El Wi-Fi está apagado" } else { "No se encontró un adaptador Wi-Fi" }, q.cx(), q.y + 68.0, 14.0, 600, t, w - 20.0);
            centrado(c, if x.hay { "Enciéndelo para ver las redes de alrededor" } else { "Conéctate con un cable de red" }, q.cx(), q.y + 91.0, 12.5, 400, s, w - 20.0);
            y += 128.0;
        } else if x.lista.is_empty() { centrado(c, "Buscando redes...", l + w / 2.0, y + 34.0, 13.0, 400, s, w); y += 72.0; }
        else { for (i, n) in x.lista.iter().enumerate() {
            let q = R::new(l, y, w, 50.0);
            if q.y < r.h && q.y + q.h > 0.0 {
                if n.c { caja(c.p, q, 20.0, alfa(a, 0.14)); }
                c.boton(q, 20.0, &format!("w{}", n.n), 0.0, acc(format!("red:{i}")));
                c.ic(if n.s > 66.0 { "wifi" } else if n.s > 33.0 { "wifi_2_bar" } else { "wifi_1_bar" }, q.x + 24.0, q.cy(), 20.0, if n.c { a } else { t });
                c.txt(&n.n, q.x + 46.0, q.cy() - 8.0, 13.5, 600, t, w - 110.0);
                c.txt(&n.h, q.x + 46.0, q.cy() + 10.0, 11.5, 400, s, w - 110.0);
                if n.c { c.ic("listo", q.x + w - 24.0, q.cy(), 17.0, a); } else if n.llave { c.ic("candado", q.x + w - 24.0, q.cy(), 15.0, s); }
            }
            y += 54.0;
        } }
        y += 8.0;
        let q = R::new(l, y, w, 40.0);
        c.boton(q, 20.0, "wava", 0.05, acc("wifi_avanzado")); c.ic("ajustes", q.x + 24.0, q.cy(), 17.0, s); c.txt("Configuración avanzada de red", q.x + 46.0, q.cy(), 12.5, 500, t, w - 60.0);
    });
    if m.tope > 1.0 { barrita(c, R::new(r.x, r.y + 24.0, r.w - 4.0, r.h - 48.0), m, y0); }
}

// ------------------------------------------------------------------ portapapeles
pub fn copiados<'a>(d: &Datos<'a>, q: &str) -> Vec<&'a Copia> { let q = normal(q.trim()); d.copias.iter().filter(|c| q.is_empty() || normal(&copia_txt(c)).contains(&q)).collect() }
fn copia_txt(c: &Copia) -> String {
    if !c.img { return c.t.split_whitespace().collect::<Vec<_>>().join(" "); }
    // «[[ binary data 87 KiB png 1360x768 ]]»
    let v: Vec<&str> = c.t.trim_matches(|x: char| x == '[' || x == ']' || x == ' ').split_whitespace().collect();
    if v.len() >= 6 { format!("Imagen de {}, {} {}", v[5], v[2], v[3]) } else { "Imagen".into() }
}
fn copias(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    let (x, w) = (r.x + 14.0, r.w - 28.0);
    buscador(c, R::new(x, r.y + 14.0, w, 48.0), &m.busca, "Busca en lo que copiaste");
    c.txt("Portapapeles", x + 6.0, r.y + 92.0, 17.0, 600, t, 300.0);
    if !d.copias.is_empty() { let z = R::new(x + w - 102.0, r.y + 76.0, 96.0, 32.0); c.carta_boton(z, 16.0, "pborra", 0.0, acc("copias_borra")); centrado(c, "Borrar todo", z.cx(), z.cy(), 13.0, 500, t, 92.0); }
    let z = R::new(x, r.y + 116.0, w, r.h - 130.0);
    let v = copiados(d, &m.busca);
    if v.is_empty() {
        m.tope = 0.0;
        c.ic("pegar", z.cx(), z.y + 56.0, 34.0, s);
        centrado(c, if d.copias.is_empty() { "Aún no has copiado nada" } else { "Nada de lo que copiaste coincide" }, z.cx(), z.y + 98.0, 13.5, 400, s, w);
        return;
    }
    m.tope = (v.len() as f32 * 46.0 - z.h).max(0.0); m.roll = m.roll.clamp(0.0, m.tope);
    m.sel = m.sel.min(v.len() - 1);
    let y0 = c.mov.a("rollp", m.roll, 26.0);
    let (sel, tec) = (m.sel, m.con_teclas);
    ventana(c, z, |c| for (i, n) in v.iter().enumerate() {
        let y = i as f32 * 46.0 - y0;
        if y < -46.0 || y > z.h { continue; }
        let q = R::new(2.0, y + 1.0, z.w - 12.0, 44.0);
        c.boton(q, 17.0, &format!("p{}", n.id), if i == sel && tec { 0.13 } else { 0.0 }, acc(format!("copia:{}", n.id)));
        c.ic(if n.img { "imagen" } else { "texto" }, q.x + 23.0, q.cy(), 17.0, s);
        c.txt(&copia_txt(n), q.x + 44.0, q.cy(), 13.5, 500, t, q.w - 58.0);
    });
    barrita(c, z, m, y0);
}

// ------------------------------------------------------------------ Alt+Tab
const CA: f32 = 136.0;
const CB: f32 = 118.0;
/// columnas y filas que caben
fn cambia_forma(n: usize, w: f32) -> (usize, usize) { let c = (((w - 80.0) / CA) as usize).clamp(1, 9); let n = n.clamp(1, c * 3); (n.min(c), n.div_ceil(c)) }
fn cambia(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    if d.vents.is_empty() { return; }
    let cols = (((r.w - 24.0) / CA).round() as usize).max(1);
    let hay = d.vents.len().min(cols * 3);
    m.sel = m.sel.min(hay - 1);
    let casa = |i: usize| (r.x + 12.0 + (i % cols) as f32 * CA, r.y + 12.0 + (i / cols) as f32 * CB);
    // la marca se desliza de una ventana a otra
    let (sx, sy) = casa(m.sel);
    let q = R::new(c.mov.a("cx", sx, 34.0) + 4.0, c.mov.a("cy", sy, 34.0) + 4.0, CA - 8.0, CB - 8.0);
    c.carta(q, 22.0, true);
    for (i, v) in d.vents.iter().take(hay).enumerate() {
        let (x, y) = casa(i);
        let q = R::new(x + 4.0, y + 4.0, CA - 8.0, CB - 8.0);
        let e = c.mov.a(&format!("cz{i}"), if i == m.sel { 1.12 } else { 1.0 }, 30.0);
        c.zonas.push((q, acc(format!("vent:{i}"))));
        icono_app(c, &v.icon, &v.n, q.cx(), q.y + 44.0, 48.0 * e);
        if v.m { let b = R::new(q.cx() + 14.0, q.y + 56.0, 18.0, 18.0); caja(c.p, b, 9.0, if c.tema.panel.oscuro { [0.05, 0.08, 0.09, 0.92] } else { [1.0, 1.0, 1.0, 0.95] }); c.ic("menos", b.cx(), b.cy(), 12.0, t); }
        centrado(c, &v.n, q.cx(), q.y + q.h - 19.0, 12.5, if i == m.sel { 600 } else { 500 }, if i == m.sel { t } else { s }, q.w - 16.0);
    }
    // el título completo de la elegida
    let v = &d.vents[m.sel];
    let n = if v.t.trim().chars().filter(|c| c.is_alphanumeric()).count() < 2 { &v.n } else { &v.t };
    centrado(c, n, r.cx(), r.y + r.h - 28.0, 13.0, 500, t, r.w - 48.0);
}
