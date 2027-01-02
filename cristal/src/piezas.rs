//! Cómo se ve cada pieza: barra, dock, isla y globos. Aquí no hay nada de Wayland.
use crate::{modelo::*, pinta::*};
use chrono::{Datelike, Timelike};
use resvg::tiny_skia::Pixmap;
use std::collections::HashMap;

/// Qué pasa al tocar una zona
#[derive(Clone, PartialEq, Debug)]
pub enum Acc { Di(&'static str), Bandeja, App(usize), Desl(&'static str), Aviso(usize), Win(usize), Menu(&'static str), Cmd(String), Nada }

/// Valores que se mueven suave hacia su destino
/// Un solo lugar para la velocidad de todas las animaciones
pub const RITMO: f32 = 1.4;
#[derive(Default)]
pub struct Mov { pub v: HashMap<String, (f32, f32)>, pub dt: f32, pub sigue: bool, pub mult: f32 }
impl Mov {
    pub fn a(&mut self, k: &str, meta: f32, vel: f32) -> f32 {
        let e = self.v.entry(k.to_string()).or_insert((meta, 0.0));
        if self.mult <= 0.0 { e.0 = meta; return meta; }
        e.0 += (meta - e.0) * (1.0 - (-self.dt * vel * RITMO / self.mult).exp());
        if (e.0 - meta).abs() < (meta.abs() * 0.001).max(0.004) { e.0 = meta } else { self.sigue = true }
        e.0
    }
    /// con rebote, para la isla
    pub fn resorte(&mut self, k: &str, meta: f32) -> f32 {
        let e = self.v.entry(k.to_string()).or_insert((meta, 0.0));
        if self.mult <= 0.0 { *e = (meta, 0.0); return meta; }
        let mut t = self.dt / self.mult;
        while t > 0.0 {
            let h = t.min(0.004);
            e.1 += ((meta - e.0) * 1000.0 - e.1 * 54.0) * h;
            e.0 += e.1 * h;
            t -= h;
        }
        if (e.0 - meta).abs() < 0.2 && e.1.abs() < 4.0 { *e = (meta, 0.0) } else { self.sigue = true }
        e.0
    }
    pub fn fija(&mut self, k: &str, v: f32) { self.v.insert(k.into(), (v, 0.0)); }
    pub fn olvida(&mut self, k: &str) { self.v.remove(k); }
}

/// La curva del diseño: cubic-bezier(.2, .9, .3, 1.1). Llega rápido, se pasa apenas y asienta.
pub fn curva(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if t <= 0.0 { return 0.0; } if t >= 1.0 { return 1.0; }
    let b = |a: f32, b: f32, u: f32| { let v = 1.0 - u; 3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u };
    let (mut a, mut z) = (0.0, 1.0);
    for _ in 0..18 { let m = (a + z) / 2.0; if b(x1, x2, m) < t { a = m } else { z = m } }
    b(y1, y2, (a + z) / 2.0)
}
/// Segundos que tarda en abrir cualquier panel, y en cerrarse
pub const ABRE: f32 = 0.24;
pub const CIERRA: f32 = 0.12;
/// Cómo entra un panel: opacidad, escala y cuánto le falta por subir
pub fn entrada(estilo: &str, t: f32, sale: bool) -> (f32, f32, f32) {
    if sale { let u = 1.0 - (1.0 - t).powi(2); return match estilo { "fundido" => (u, 1.0, 0.0), "deslizar" => (u, 1.0, (1.0 - u) * 18.0), _ => (u, 0.98 + 0.02 * u, (1.0 - u) * 8.0) }; }
    match estilo {
        "suave" => { let u = curva(t, 0.2, 0.8, 0.2, 1.0); (u, 0.97 + 0.03 * u, (1.0 - u) * 14.0) }
        "deslizar" => { let u = curva(t, 0.16, 1.0, 0.3, 1.0); ((u * 1.4).min(1.0), 1.0, (1.0 - u) * 34.0) }
        "fundido" => (curva(t, 0.3, 0.0, 0.3, 1.0), 1.0, 0.0),
        _ => { let u = curva(t, 0.2, 0.9, 0.3, 1.1); (u.min(1.0), 0.97 + 0.03 * u, (1.0 - u) * 14.0) }
    }
}

pub struct Tema { pub tinta: C, pub suave: C, pub acento: C, pub acento_tinta: C, pub barra: Vidrio, pub panel: Vidrio, pub esc: f32, pub fichas: bool, /* con el estilo Soluz, cuánto doblan la luz los botones; si no, 0 */ pub gota: f32 }
impl Tema {
    pub fn de(a: &Aspecto) -> Tema {
        let t = color(&a.ink);
        let v = |c: &str| Vidrio { tinte: color(c), oscuro: a.dark, px: 18, br: 1.0, borde: 0.85, lente: 1.0, soluz: false };
        Tema { tinta: t, suave: alfa(t, 0.80), fichas: true, gota: 0.0, acento: color(&a.accent), acento_tinta: color(&a.accent_ink),
            barra: v(&a.tint), panel: v(&a.panel), esc: if a.scale > 0.0 { a.scale } else { 1.0 } }
    }
}

/// Todo lo que hace falta para dibujar una superficie
pub struct Ctx<'a> {
    pub p: &'a mut Pixmap, pub pin: &'a mut Pintor, pub mov: &'a mut Mov, pub tema: &'a Tema, pub zonas: &'a mut Vec<(R, Acc)>,
    pub raton: Option<(f32, f32)>, pub apretado: bool,
}
impl Ctx<'_> {
    pub fn encima(&self, r: R) -> bool { self.raton.is_some_and(|m| r.tiene(m.0, m.1)) }
    /// Zona que se ilumina suave al pasar el mouse
    pub fn boton(&mut self, r: R, radio: f32, k: &str, fijo: f32, a: Acc) {
        let on = self.encima(r);
        let h = self.mov.a(k, if on { if self.apretado { 0.24 } else { 0.17 } } else { 0.0 }, 24.0);
        let c = alfa(self.tema.tinta, (h + fijo).min(0.3));
        caja(self.p, r, radio, c);
        // el reflejo aprovecha los cuadros en que el botón ya se está encendiendo: no pide ninguno de más
        if self.tema.gota > 0.0 && on && r.w > 24.0 { reflejo(self.p, r, radio, h / 0.17, 0.30); }
        self.zonas.push((r, a));
    }
    fn tonos(&self, on: bool) -> (C, C, C) {
        let (t, b) = (self.tema.tinta, [1.0, 1.0, 1.0, 1.0]);
        match (self.tema.barra.oscuro, on) {
            (true, false) => (alfa(b, 0.075), alfa(b, 0.20), alfa(b, 0.055)), (true, true) => (alfa(b, 0.20), alfa(b, 0.50), alfa(b, 0.12)),
            (false, false) => (alfa(t, 0.055), alfa(b, 0.75), alfa(t, 0.06)), (false, true) => (alfa(t, 0.15), alfa(b, 0.85), alfa(t, 0.14)),
        }
    }
    /// Tarjeta del diseño; «on» es la elegida
    pub fn carta(&mut self, r: R, radio: f32, on: bool) { gota(self.p, r, radio, self.tema.gota); let (v, l, a) = self.tonos(on); carta(self.p, r, radio, v, l, a); }
    /// Tarjeta que se toca; `k` lleva su paso de apagada a elegida
    pub fn carta_boton(&mut self, r: R, radio: f32, k: &str, on: f32, a: Acc) {
        let (x, y) = (self.tonos(false), self.tonos(true));
        let m = |a: C, b: C| -> C { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * on) };
        gota(self.p, r, radio, self.tema.gota);
        carta(self.p, r, radio, m(x.0, y.0), m(x.1, y.1), m(x.2, y.2));
        self.boton(r, radio, k, 0.0, a);
    }
    /// Botón redondo del color de acento
    pub fn acentuado(&mut self, r: R, ic: &str, t: f32, vivo: bool, a: Acc) {
        let v = if vivo { 1.0 } else { 0.4 };
        let on = vivo && self.encima(r);
        let e = self.mov.a("sac", if on && self.apretado { 0.94 } else if on { 1.04 } else { 1.0 }, 26.0);
        let q = R::new(r.cx() - r.w * e / 2.0, r.cy() - r.h * e / 2.0, r.w * e, r.h * e);
        caja(self.p, q, q.h / 2.0, alfa(self.tema.acento, v));
        if vivo { self.zonas.push((r, a)); }
        let k = alfa(self.tema.acento_tinta, v);
        self.ic(ic, r.cx(), r.cy(), t, k);
    }
    pub fn txt(&mut self, s: &str, x: f32, cy: f32, t: f32, peso: u16, c: C, max: f32) -> f32 { self.pin.texto(self.p, s, x, cy, t, peso, c, max) }
    pub fn ic(&mut self, n: &str, cx: f32, cy: f32, t: f32, c: C) { self.pin.icono(self.p, n, cx, cy, t, c) }
}

// ------------------------------------------------------------------ barra
pub const BARRA_H: f32 = 38.0;
pub const BARRA_Y: f32 = 10.0;

pub fn hora(r: &Reloj, con_seg: bool) -> String {
    let n = chrono::Local::now();
    let s = if r.seg && con_seg { format!(":{:02}", n.second()) } else { String::new() };
    if r.h24 { format!("{:02}:{:02}{s}", n.hour(), n.minute()) } else {
        let (pm, h) = n.hour12();
        format!("{h}:{:02}{s}{}", n.minute(), if con_seg { if pm { " PM" } else { " AM" } } else { "" })
    }
}
pub fn fecha(r: &Reloj) -> String {
    let n = chrono::Local::now();
    let d = r.dias.get(n.weekday().num_days_from_sunday() as usize).cloned().unwrap_or_default();
    let m = r.meses.get(n.month0() as usize).cloned().unwrap_or_default();
    format!("{d} {} {m}", n.day())
}

enum Seg { Tux, Act(u32), Rei, Est(f32), Hora(String, String, f32), Avisos, Apagar }

/// Devuelve el rectángulo de la píldora (se necesita antes para poner el vidrio)
pub fn barra_mide(pin: &mut Pintor, e: &Estado, r: &Reloj, ancho: f32) -> R { let s = segs(pin, e, r); if e.bar_flat { R::new((ancho - 6.0 - s.1).round(), 4.0, s.1, BARRA_H) } else { R::new((ancho - 12.0 - s.1).round(), BARRA_Y, s.1, BARRA_H) } }

fn segs(pin: &mut Pintor, e: &Estado, r: &Reloj) -> (Vec<(Seg, f32)>, f32) {
    let mut v = vec![];
    if e.tray { v.push((Seg::Tux, 54.0)); }
    if e.updates > 0 { v.push((Seg::Act(e.updates), 36.0)); }
    if e.reboot { v.push((Seg::Rei, 32.0)); }
    let wb = if e.bat && !e.plugged { pin.ancho(&e.bat_text, 12.0, 600) + 4.0 } else { 0.0 };
    let n = 2 + e.bt as u32 + e.game as u32 + e.bat as u32;
    v.push((Seg::Est(wb), n as f32 * 28.0 + 12.0 + wb));
    let (f, h) = (fecha(r), hora(r, true));
    // el ancho de la hora se mide con ceros: así no baila cada segundo
    let ceros: String = h.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
    let (wf, wh) = (pin.ancho(&f, 13.0, 600), pin.ancho(&ceros, 13.0, 600));
    v.push((Seg::Hora(f, h, wf), (wf + wh + 32.0).ceil()));
    v.push((Seg::Avisos, 32.0));
    v.push((Seg::Apagar, 32.0));
    let w = v.iter().map(|s| s.1 + 2.0).sum::<f32>() + 8.0;
    (v, w)
}

pub fn barra(c: &mut Ctx, r: R, e: &Estado, rel: &Reloj) {
    let (v, _) = segs(c.pin, e, rel);
    let (t, cy) = (c.tema.tinta, r.cy());
    let mut x = r.x + 5.0;
    for (s, w) in v {
        let b = R::new(x, r.y + 5.0, w, r.h - 10.0);
        let cx = b.cx();
        match s {
            Seg::Tux => {
                c.boton(b, 14.0, "tux", if e.tray_open { 0.17 } else { 0.0 }, Acc::Bandeja);
                c.ic("tux", cx - 9.0, cy, 16.0, t);
                c.ic(if e.tray_open { "arriba" } else { "abajo" }, cx + 11.0, cy, 12.0, t);
            }
            Seg::Act(n) => {
                c.boton(b, 14.0, "act", 0.0, Acc::Di("updates"));
                c.ic("bajar", cx - 2.0, cy, 17.0, t);
                let s = n.to_string();
                let w = c.pin.ancho(&s, 10.0, 700);
                let q = R::new(cx + 2.0, b.y + 1.0, (w + 8.0).max(15.0), 14.0);
                caja(c.p, q, 7.0, c.tema.acento);
                c.txt(&s, q.cx() - w / 2.0, q.cy(), 10.0, 700, c.tema.acento_tinta, 99.0);
            }
            Seg::Rei => { c.boton(b, 14.0, "rei", 0.0, Acc::Di("reboot")); c.ic("reiniciar", cx, cy, 17.0, t); }
            Seg::Est(wb) => {
                c.boton(b, 14.0, "est", if e.cc { 0.14 } else { 0.0 }, Acc::Di("cc"));
                let mut ix = b.x + 20.0;
                let mut l = vec![(e.net.as_str(), t)];
                if e.bt { l.push(("bluetooth", t)); }
                l.push((e.vol.as_str(), t));
                if e.game { l.push(("juego", c.tema.acento)); }
                if e.bat { l.push((if e.plugged { "enchufe" } else { "bateria" }, t)); }
                for (n, k) in l { c.ic(n, ix, cy, 16.0, k); ix += 28.0; }
                if wb > 0.0 { c.txt(&e.bat_text, ix - 15.0, cy, 12.0, 600, t, 99.0); }
            }
            Seg::Hora(f, h, wf) => {
                c.boton(b, 14.0, "hora", if e.dash { 0.14 } else { 0.0 }, Acc::Di("dash"));
                c.txt(&f, b.x + 12.0, cy, 13.0, 600, t, 200.0);
                c.txt(&h, b.x + 12.0 + wf + 8.0, cy, 13.0, 600, t, 200.0);
            }
            Seg::Avisos => {
                c.boton(b, 14.0, "avi", 0.0, Acc::Di("cc"));
                c.ic(if e.dnd { "campana_off" } else { "campana" }, cx, cy, 16.0, t);
                if e.notifs > 0 { caja(c.p, R::new(b.x + 18.0, b.y + 4.0, 7.0, 7.0), 3.5, c.tema.acento); }
            }
            Seg::Apagar => { c.boton(b, 14.0, "apa", 0.0, Acc::Di("session")); c.ic("apagar", cx, cy, 16.0, t); }
        }
        x += w + 2.0;
    }
}

// ------------------------------------------------------------------ dock
pub struct Arrastre { pub i: usize, pub dx: f32 }
#[derive(Clone, Copy, PartialEq)]
enum It { Boton(&'static str, &'static str, &'static str), App(usize) }

fn orden(d: &Dock) -> Vec<It> {
    let mut v = vec![];
    let i = d.order.iter().position(|o| o == "apps").unwrap_or(0);
    let uno = |o: &str| Some(match o {
        "start" => It::Boton("launcher", "marca", "Inicio"), "search" => It::Boton("launcher", "buscar", "Buscar"),
        "quarki" => It::Boton("ai", "quarki", "Quarki"), "desktop" => It::Boton("desktop", "escritorio", "Mostrar escritorio"), _ => return None,
    });
    v.extend(d.order[..i].iter().filter_map(|o| uno(o)));
    v.extend((0..d.apps.len()).map(It::App));
    v.extend(d.order.iter().skip(i + 1).filter_map(|o| uno(o)));
    v
}
pub fn dock_alto(e: f32) -> f32 { (62.0 * e).round() }
fn casilla(e: f32) -> f32 { (46.0 * e).round() }
const HUECO: f32 = 6.0;
fn suma(v: &[It], e: f32) -> f32 { v.len() as f32 * (casilla(e) + HUECO) }
pub fn dock_ancho(d: &Dock, e: f32) -> f32 { suma(&orden(d), e) - HUECO + 20.0 }
/// Dónde queda el dock dentro de la pantalla según la forma elegida en Personalizar
pub fn dock_forma(d: &Dock, e: f32, w: f32, base: f32, ancho: f32) -> (R, f32) {
    let a = dock_alto(e);
    match d.forma.as_str() {
        "flotante" => (R::new(12.0, base - 12.0 - a, w - 24.0, a), a / 2.0),
        // un poco más grande que la pantalla: así solo se ve el filo de arriba
        "pegada" => (R::new(-24.0, base - a, w + 48.0, a + 24.0), 2.0),
        _ => (R::new((w - ancho) / 2.0, base - 12.0 - a, ancho, a), a / 2.0),
    }
}
/// A qué posición caería la app que se arrastra
pub fn destino(a: &Arrastre, n: usize, e: f32) -> usize { (a.i as f32 + (a.dx / (casilla(e) + HUECO)).round()).clamp(0.0, n as f32 - 1.0) as usize }

/// Nombre y centro de lo que está bajo el mouse, para el globo
pub struct Bajo { pub app: Option<usize>, pub nombre: &'static str, pub cx: f32 }


pub fn dock(c: &mut Ctx, r: R, d: &Dock, e: &Estado, arr: Option<&Arrastre>, abriendo: &HashMap<String, f32>, marca: &str) -> Option<Bajo> {
    let esc = c.tema.esc;
    let l = casilla(esc);
    let it = orden(d);
    let lleno = d.forma == "flotante" || d.forma == "pegada";
    // a lo ancho, lo que va después de las apps se pega a la derecha
    let corte = if lleno { it.iter().rposition(|i| matches!(i, It::App(_))).map_or(it.len(), |n| n + 1) } else { it.len() };
    let izq = suma(&it[..corte], esc);
    let mut x = if lleno && d.left { r.x.max(0.0) + 10.0 } else { r.cx() - (izq - HUECO) / 2.0 };
    let fin = r.x + r.w.min(r.w + r.x * 2.0) - r.x.min(0.0) - 10.0 - it[corte..].len() as f32 * (l + HUECO) + HUECO;
    let y = r.y + (dock_alto(esc) - l) / 2.0;
    let radio = l * 0.37;
    let mut bajo = None;
    let mut ultimo = None; // la que se arrastra va encima de todas
    for (n_, i) in it.into_iter().enumerate() {
        if n_ == corte { x = fin; }
        let b = R::new(x, y, l, l);
        match i {
            It::Boton(que, ic, nombre) => {
                let on = c.encima(b);
                let activo = (que == "launcher" && ic == "marca" && e.launcher) || (que == "ai" && e.ai);
                c.zonas.push((b, Acc::Di(que)));
                let (v, s) = alza(c, b, ic, on);
                let h = c.mov.a(ic, if on { 0.17 } else if activo { 0.20 } else { 0.0 }, 24.0);
                caja(c.p, v, radio * s, alfa(c.tema.tinta, h));
                if ic == "marca" { c.pin.app(c.p, marca, v.cx(), v.cy(), 28.0 * esc * s, 1.0); } else { c.ic(ic, v.cx(), v.cy(), (22.0 * esc * s).round(), c.tema.tinta); }
                if on { bajo = Some(Bajo { app: None, nombre, cx: b.cx() }); }
            }
            It::App(n) => {
                let a = &d.apps[n];
                let dx = match arr {
                    Some(k) if k.i == n => { c.mov.fija(&format!("x{}", a.id), k.dx); k.dx }
                    Some(k) => {
                        let (de, ha) = (k.i, destino(k, d.apps.len(), esc));
                        let m = if de < ha && n > de && n <= ha { -(l + HUECO) } else if de > ha && n < de && n >= ha { l + HUECO } else { 0.0 };
                        c.mov.a(&format!("x{}", a.id), m, 24.0)
                    }
                    None => { c.mov.olvida(&format!("x{}", a.id)); 0.0 }
                };
                let v = R::new(b.x + dx, b.y, b.w, b.h);
                if arr.is_some_and(|k| k.i == n) { ultimo = Some((n, v)); c.zonas.push((v, Acc::App(n))); }
                else {
                    app(c, a, n, v, radio, esc, abriendo, arr.is_none());
                    if arr.is_none() && c.encima(b) { bajo = Some(Bajo { app: Some(n), nombre: "", cx: b.cx() }); }
                }
            }
        }
        x += l + HUECO;
    }
    if let Some((n, v)) = ultimo { app(c, &d.apps[n], n, v, radio, esc, abriendo, false); }
    bajo
}
/// Al pasar el mouse la pieza entera sube 4 y crece un 10 %, como en el diseño
fn alza(c: &mut Ctx, b: R, k: &str, on: bool) -> (R, f32) {
    let u = c.mov.a(&format!("s{k}"), if on { if c.apretado { 0.45 } else { 1.0 } } else { 0.0 }, 20.0);
    let s = 1.0 + 0.10 * u;
    (R::new(b.cx() - b.w * s / 2.0, b.cy() - b.h * s / 2.0 - 4.0 * u, b.w * s, b.h * s), s)
}
/// La ficha de color de un ícono; sin color propio, vidrio claro
pub fn ficha(c: &mut Ctx, r: R, radio: f32, ic: &str, luz: bool) {
    let k = if c.tema.fichas { c.pin.tono(ic) } else { alfa(c.tema.tinta, 0.10) };
    let k = if k[3] < 0.2 { alfa(c.tema.tinta, 0.12) } else if c.tema.barra.oscuro { k } else { alfa(k, 0.62) };
    if luz { carta(c.p, r, radio, k, [1.0, 1.0, 1.0, 0.2], [1.0, 1.0, 1.0, 0.055]); } else { caja(c.p, r, radio, k); }
}
fn app(c: &mut Ctx, a: &App, n: usize, b: R, radio: f32, esc: f32, abriendo: &HashMap<String, f32>, vivo: bool) {
    let on = vivo && c.encima(b);
    let activa = a.activa();
    let k = format!("a{}", a.id);
    if vivo { c.zonas.push((b, Acc::App(n))); }
    let (mut v, s) = alza(c, b, &k, on);
    if let Some(t) = abriendo.get(&a.id) { v.y -= 7.0 * (t * 5.6).sin().abs(); c.mov.sigue = true; }
    if c.tema.fichas { ficha(c, v, radio * s, &a.icon, false); }
    let h = c.mov.a(&k, if on { 0.14 } else if activa && !c.tema.fichas { 0.17 } else { 0.0 }, 24.0);
    caja(c.p, v, radio * s, alfa(c.tema.tinta, h));
    let tam = if c.tema.fichas { 28.0 } else { 32.0 } * esc * s;
    let velo = if !a.wins.is_empty() && a.wins.iter().all(|w| w.m) { 0.75 } else { 1.0 };
    let cy = v.cy() - if a.wins.is_empty() { 0.0 } else { 1.0 };
    if !c.pin.app(c.p, &a.icon, v.cx(), cy, tam, velo) {
        // sin ícono en el tema: la inicial, nunca un hueco
        let l: String = a.name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or("?".into());
        let w = c.pin.ancho(&l, tam * 0.62, 700);
        c.txt(&l, v.cx() - w / 2.0, cy, tam * 0.62, 700, c.tema.tinta, 99.0);
    }
    let w = c.mov.a(&format!("w{}", a.id), if activa { 18.0 } else if a.wins.len() > 1 { 9.0 } else if !a.wins.is_empty() { 5.0 } else { 0.0 }, 18.0);
    if w > 0.5 { caja(c.p, R::new(v.cx() - w / 2.0, v.y + v.h - 6.0, w, 3.0), 1.5, c.tema.acento); }
}

// ------------------------------------------------------------------ isla
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cara { Reposo, Musica, Grande, Nivel, Juego, Aviso, Tarea }
/// Un aviso llega chico, como una píldora que se estira un poco; con el mouse encima se abre y muestra todo
pub fn isla_tam(c: Cara, m: &Musica, a: Option<&Aviso>, cancion: bool, abierto: bool) -> (f32, f32) {
    match c {
        Cara::Reposo => (118.0, 38.0), Cara::Musica => (if cancion { 268.0 } else { 168.0 }, 38.0), Cara::Grande => (440.0, if m.len > 0.0 { 174.0 } else { 146.0 }),
        Cara::Nivel => (320.0, 46.0), Cara::Juego => (300.0, 46.0), Cara::Tarea => (340.0, 46.0),
        Cara::Aviso => if abierto { (400.0, if a.is_some_and(|a| !a.acts.is_empty()) { 118.0 } else { 76.0 }) } else { (if a.is_some_and(|a| a.body.is_empty()) { 268.0 } else { 312.0 }, 52.0) },
    }
}
pub fn isla_radio(h: f32) -> f32 { (h / 2.0).min(32.0) }

pub struct Isla<'a> {
    pub cara: Cara, pub mus: &'a Musica, pub pos: f32, pub aviso: Option<&'a Aviso>, pub flash: &'a str, pub nivel: f32, pub job: &'a str,
    pub reloj: &'a Reloj, pub est: &'a Estado, pub ola: f32, pub pista: Option<f32>, pub vol: Option<f32>, pub marca: &'a str, pub cancion: bool, pub abierto: bool,
}
/// El ícono de ondas del diseño; con música sus cinco líneas laten
fn ondas(c: &mut Ctx, cx: f32, cy: f32, ola: f32, suena: bool, k: C) {
    for (i, h) in [3.0f32, 9.0, 4.5, 12.0, 3.0].into_iter().enumerate() {
        let h = if suena { h * (0.55 + 0.65 * (ola * (2.2 + i as f32 * 0.7) + i as f32 * 1.7).sin().abs()) } else { h } + 1.4;
        caja(c.p, R::new(cx - 6.7 + i as f32 * 3.0, cy - h / 2.0, 1.5, h), 0.75, k);
    }
}
fn barritas(c: &mut Ctx, x: f32, cy: f32, ola: f32, m: &Musica) {
    let (a, b) = (color(&m.tone_a), color(&m.tone_b));
    for i in 0..4 {
        let h = if m.playing { 5.0 + 9.0 * (ola * (2.0 + i as f32 * 0.9) + i as f32).sin().abs() } else { 4.0 };
        caja(c.p, R::new(x + i as f32 * 6.0, cy - h / 2.0, 3.0, h), 1.5, if i < 2 { a } else { b });
    }
}
pub fn caratula(c: &mut Ctx, r: R, radio: f32, m: &Musica) {
    let a = if m.changing { 0.4 } else { 1.0 };
    if let Some(i) = if m.art.is_empty() { None } else { c.pin.imagen(&m.art, 128) } { foto(c.p, &i, r, radio, a); borde(c.p, r, radio, [1.0, 1.0, 1.0, 0.18], 1.0); return; }
    caja(c.p, r, radio, alfa(c.tema.tinta, 0.12));
    if !c.pin.app(c.p, &m.icon, r.cx(), r.cy(), r.w * 0.6, 1.0) { c.ic("ondas", r.cx(), r.cy(), (r.w * 0.5).round(), c.tema.tinta); }
}
/// Deslizador del diseño: riel de 6 y una pastilla de vidrio de 28 × 18
pub fn linea(c: &mut Ctx, r: R, v: f32, viva: bool, sujeta: bool, k: &str, acc: Acc) {
    let zona = R::new(r.x - 4.0, r.cy() - 14.0, r.w + 8.0, 28.0);
    let on = viva && (sujeta || c.encima(zona));
    let g = c.mov.a(k, if sujeta { 1.0 } else if on { 0.5 } else { 0.0 }, 20.0);
    let v = v.clamp(0.0, 1.0);
    let y = r.cy() - 3.0;
    let ve = if viva { 1.0 } else { 0.45 };
    caja(c.p, R::new(r.x, y, r.w, 6.0), 3.0, alfa(c.tema.tinta, 0.24 * ve));
    let x = r.x + 14.0 + (r.w - 28.0) * v;
    if v > 0.0 { caja(c.p, R::new(r.x, y, x - r.x, 6.0), 3.0, alfa(c.tema.tinta, 0.34 * ve)); }
    if viva {
        let (w, m) = (28.0 + 4.0 * g, 18.0 + 2.0 * g);
        for (d, a) in [(3.0, 0.07), (2.0, 0.09), (1.0, 0.12)] { caja(c.p, R::new(x - w / 2.0 - d, r.cy() - m / 2.0 + 2.0 - d, w + d * 2.0, m + d * 2.0), m / 2.0 + d, [0.0, 0.0, 0.0, a]); }
        caja(c.p, R::new(x - w / 2.0, r.cy() - m / 2.0, w, m), m / 2.0, [1.0, 1.0, 1.0, 0.96]);
        c.zonas.push((zona, acc));
    }
}

pub fn isla(c: &mut Ctx, r: R, i: &Isla) {
    let (t, s, cy) = (c.tema.tinta, c.tema.suave, r.cy());
    let m = i.mus;
    match i.cara {
        Cara::Reposo => {
            c.zonas.push((r, Acc::Di("dash")));
            let h = hora(i.reloj, false);
            let w = c.pin.ancho(&h, 13.0, 600);
            c.pin.app(c.p, i.marca, r.cx() - w / 2.0 - 6.0, cy, 20.0, 1.0);
            c.txt(&h, r.cx() - w / 2.0 + 11.0, cy, 13.0, 600, t, 99.0);
        }
        Cara::Musica => {
            c.zonas.push((r, Acc::Nada));
            caratula(c, R::new(r.x + 8.0, r.y + 7.0, 24.0, 24.0), 12.0, m);
            if !i.cancion {
                let h = hora(i.reloj, false);
                let w = c.pin.ancho(&h, 13.0, 600);
                c.txt(&h, r.x + 32.0 + (r.w - 32.0 - 32.0 - w) / 2.0, cy, 13.0, 600, t, 99.0);
                let k = c.tema.acento;
                if m.playing { ondas(c, r.x + r.w - 23.0, cy, i.ola, true, k) } else { c.ic("pausar", r.x + r.w - 23.0, cy, 16.0, k) }
                return;
            }
            c.txt(if m.title.is_empty() { &m.from } else { &m.title }, r.x + 41.0, cy, 13.0, 600, if m.changing { alfa(t, 0.45) } else { t }, r.w - 92.0);
            if m.playing { barritas(c, r.x + r.w - 38.0, cy, i.ola, m) } else { c.ic("pausa", r.x + r.w - 24.0, cy, 15.0, s) }
        }
        Cara::Nivel => {
            let bri = i.flash == "brightness";
            let ic = if bri { "sol" } else if i.est.vol.is_empty() { "volume_up" } else { &i.est.vol };
            c.zonas.push((r, Acc::Nada));
            c.ic(ic, r.x + 26.0, cy, 20.0, t);
            let v = c.mov.a("nivel", i.nivel, 22.0);
            let l = R::new(r.x + 48.0, cy - 3.0, r.w - 104.0, 6.0);
            caja(c.p, l, 3.0, alfa(t, 0.24));
            if v > 0.0 { caja(c.p, R::new(l.x, l.y, (l.w * v.min(1.0)).max(6.0), 6.0), 3.0, c.tema.acento); }
            let n = format!("{}", (i.nivel * 100.0).round());
            let w = c.pin.ancho(&n, 13.0, 700);
            c.txt(&n, r.x + r.w - 20.0 - w, cy, 13.0, 700, t, 60.0);
        }
        Cara::Juego => {
            let x = if i.est.game { "Modo juego activado" } else { "Modo juego desactivado" };
            let w = c.pin.ancho(x, 14.0, 600);
            c.zonas.push((r, Acc::Nada));
            c.ic("juego", r.cx() - w / 2.0 - 6.0, cy, 22.0, if i.est.game { c.tema.acento } else { t });
            c.txt(x, r.cx() - w / 2.0 + 14.0, cy, 14.0, 600, t, 300.0);
        }
        Cara::Tarea => {
            c.zonas.push((r, Acc::Di("ai")));
            c.ic("quarki", r.x + 25.0, cy, 20.0, c.tema.acento);
            c.txt(i.job, r.x + 46.0, cy, 13.5, 600, t, r.w - 100.0);
            for k in 0..3 { let a = 0.3 + 0.7 * ((i.ola * 5.0 - k as f32 * 0.9).sin() * 0.5 + 0.5); caja(c.p, R::new(r.x + r.w - 42.0 + k as f32 * 9.0, cy - 3.0, 6.0, 6.0), 3.0, alfa(c.tema.acento, a)); }
        }
        Cara::Aviso => if let Some(a) = i.aviso {
            c.zonas.push((r, Acc::Aviso(99)));
            if !i.abierto {
                // una línea para el título y otra para el texto; el ícono sin marco
                let x = r.x + 52.0;
                if !c.pin.app(c.p, &a.icon, r.x + 29.0, cy, 30.0, 1.0) { c.ic("campana", r.x + 29.0, cy, 20.0, t); }
                let tit = if a.title.is_empty() { &a.app } else { &a.title };
                c.txt(tit, x, if a.body.is_empty() { cy } else { cy - 8.5 }, 13.0, 700, t, r.x + r.w - 22.0 - x);
                c.txt(&a.body, x, cy + 9.0, 12.0, 400, s, r.x + r.w - 22.0 - x);
                return;
            }
            let q = R::new(r.x + 16.0, r.y + 15.0, 46.0, 46.0);
            c.carta(q, 15.0, false);
            if !c.pin.app(c.p, &a.icon, q.cx(), q.cy(), 34.0, 1.0) { c.ic("campana", q.cx(), q.cy(), 22.0, t); }
            let w = c.pin.ancho(&a.app, 11.0, 500).min(110.0);
            c.txt(&a.app, r.x + r.w - 20.0 - w, q.y + 13.0, 11.0, 500, s, 110.0);
            let x = q.x + 60.0;
            let tit = if a.title.is_empty() { &a.app } else { &a.title };
            c.txt(tit, x, if a.body.is_empty() { q.cy() } else { q.y + 13.0 }, 14.0, 700, t, r.x + r.w - 34.0 - w - x);
            c.txt(&a.body, x, q.y + 33.0, 12.5, 400, s, r.x + r.w - 20.0 - x);
            let mut x = r.x + 16.0;
            for (n, b) in a.acts.iter().take(3).enumerate() {
                let w = c.pin.ancho(b, 12.5, 600).min(180.0) + 28.0;
                let q = R::new(x, r.y + 75.0, w, 30.0);
                c.carta_boton(q, 15.0, &format!("ac{n}"), 0.0, Acc::Aviso(n));
                c.txt(b, x + 14.0, q.cy(), 12.5, 600, t, 180.0);
                x += w + 8.0;
            }
        }
        Cara::Grande => {
            c.zonas.push((r, Acc::Nada));
            let q = R::new(r.x + 18.0, r.y + 16.0, 60.0, 60.0);
            caratula(c, q, 18.0, m);
            c.zonas.push((q, Acc::Di("raise")));
            let x = q.x + 74.0;
            // de dónde suena
            let w = c.pin.ancho(&m.from, 12.0, 600).min(130.0) + if m.many { 38.0 } else { 20.0 };
            let ch = R::new(r.x + r.w - 18.0 - w, q.y, w, 24.0);
            c.carta_boton(ch, 12.0, "chip", 0.0, Acc::Di(if m.many { "cycle" } else { "raise" }));
            c.txt(&m.from, ch.x + 10.0, ch.cy(), 12.0, 600, t, 130.0);
            if m.many { c.ic("cambia", ch.x + ch.w - 15.0, ch.cy(), 13.0, t); }
            let v = if m.changing { 0.45 } else { 1.0 };
            let ancho = ch.x - 12.0 - x;
            c.txt(if m.title.is_empty() { "Sin título" } else { &m.title }, x, q.y + 20.0, 17.0, 600, alfa(t, v), ancho);
            c.txt(&m.artist, x, q.y + 42.0, 14.0, 400, alfa(s, v), r.x + r.w - 18.0 - x);
            let mut y = r.y + 100.0;
            if m.len > 0.0 {
                let f = i.pista.unwrap_or(i.pos / m.len);
                let (ini, fin) = (tiempo(f * m.len), tiempo(m.len));
                let w = c.pin.ancho(&fin, 12.0, 400);
                c.txt(&ini, r.x + 18.0, y, 12.0, 400, t, 60.0);
                c.txt(&fin, r.x + r.w - 18.0 - w, y, 12.0, 400, t, 60.0);
                linea(c, R::new(r.x + 30.0 + w, y - 3.0, r.w - 60.0 - w * 2.0, 6.0), f, m.seek, i.pista.is_some(), "lpis", Acc::Desl("pista"));
                y += 38.0;
            } else { y += 10.0; }
            let mut x = r.x + 18.0;
            for (n, k, on, g) in [("prev", "prev", m.prev, false), (if m.playing { "pausar" } else { "tocar" }, "play", m.ctl, true), ("next", "next", m.next, false)] {
                let w = if g { 52.0 } else { 44.0 };
                let z = R::new(x, y - 22.0, w, 44.0);
                if g { c.acentuado(z, n, 20.0, on, Acc::Di(k)); } else if on { c.boton(z, 22.0, k, 0.0, Acc::Di(k)); c.ic(n, z.cx(), z.cy(), 20.0, t); } else { c.ic(n, z.cx(), z.cy(), 20.0, alfa(t, 0.4)); }
                x += w + 8.0;
            }
            // volumen de esta app, no el del equipo
            let vol = i.vol.unwrap_or(if m.muted { 0.0 } else { m.vol });
            let l = R::new(r.x + r.w - 158.0, y - 3.0, 140.0, 6.0);
            let z = R::new(l.x - 35.0, y - 16.0, 32.0, 32.0);
            if m.vol_ready { c.boton(z, 16.0, "mute", 0.0, Acc::Di("mmute")); }
            c.ic(if m.muted || vol <= 0.001 { "volume_off" } else if vol < 0.5 { "volume_down" } else { "volume_up" }, z.cx(), z.cy(), 18.0, alfa(t, if m.vol_ready { 1.0 } else { 0.45 }));
            linea(c, l, vol, m.vol_ready, i.vol.is_some(), "lvol", Acc::Desl("mvol"));
        }
    }
}

// ------------------------------------------------------------------ globos del dock
#[derive(Clone, PartialEq, Debug)]
pub enum Globo { Ventanas(String), Menu(String) }
pub fn opciones(a: &App) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v = vec![];
    if a.entry { v.push(("launch", "mas", "Nueva ventana")); v.push(("pin", "fijar", if a.pinned { "Quitar de la barra" } else { "Fijar en la barra" })); }
    if !a.wins.is_empty() { v.push(("close", "cerrar", if a.wins.len() > 1 { "Cerrar todas las ventanas" } else { "Cerrar ventana" })); }
    v
}
pub fn globo_tam(pin: &mut Pintor, g: &Globo, a: Option<&App>) -> (f32, f32) {
    match (g, a) {
        (Globo::Ventanas(_), Some(a)) => {
            let w = a.wins.iter().map(|w| pin.ancho(&w.t, 13.0, 600)).fold(0.0, f32::max);
            ((w + 62.0).clamp(180.0, 360.0).ceil(), a.wins.len() as f32 * 38.0 + 12.0)
        }
        (Globo::Menu(_), Some(a)) => (246.0, 46.0 + opciones(a).len() as f32 * 40.0 + 8.0),
                _ => (60.0, 34.0),
    }
}
pub fn globo(c: &mut Ctx, r: R, g: &Globo, a: Option<&App>) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    match (g, a) {
        (Globo::Ventanas(_), Some(a)) => for (i, w) in a.wins.iter().enumerate() {
            let q = R::new(r.x + 6.0, r.y + 6.0 + i as f32 * 38.0, r.w - 12.0, 36.0);
            c.boton(q, 14.0, &format!("v{i}"), if w.a { 0.08 } else { 0.0 }, Acc::Win(i));
            c.pin.app(c.p, &a.icon, q.x + 18.0, q.cy(), 20.0, 1.0);
            c.txt(if w.t.is_empty() { &a.name } else { &w.t }, q.x + 36.0, q.cy(), 13.0, if w.a { 700 } else { 500 }, t, q.w - 46.0);
        },
        (Globo::Menu(_), Some(a)) => {
            c.zonas.push((r, Acc::Nada));
            c.pin.app(c.p, &a.icon, r.x + 26.0, r.y + 24.0, 22.0, 1.0);
            c.txt(&a.name, r.x + 46.0, r.y + 24.0, 14.0, 700, t, r.w - 60.0);
            for (i, (k, ic, n)) in opciones(a).into_iter().enumerate() {
                let q = R::new(r.x + 6.0, r.y + 46.0 + i as f32 * 40.0, r.w - 12.0, 38.0);
                c.boton(q, 15.0, k, 0.0, Acc::Menu(k));
                c.ic(ic, q.x + 20.0, q.cy(), 18.0, s);
                c.txt(n, q.x + 40.0, q.cy(), 13.5, 500, t, q.w - 50.0);
            }
        }
        _ => {}
    }
}

/// El nombre que sale sobre el dock: se dibuja con él, así nunca llega tarde
pub fn rotulo(c: &mut Ctx, f: Option<&Fondo>, v: Vidrio, nombre: &str, titulo: &str, cx: f32, abajo: f32, oy: f32, a: f32, ancho: f32) {
    if a <= 0.01 { return; }
    let n = c.pin.ancho(nombre, 13.0, 600).min(240.0);
    let t = if titulo.is_empty() { 0.0 } else { c.pin.ancho(titulo, 12.5, 400).min(210.0) + 9.0 };
    let w = (n + t + 28.0).ceil();
    let r = R::new((cx - w / 2.0).clamp(8.0, (ancho - w - 8.0).max(8.0)).round(), abajo - 32.0 + ((1.0 - a) * 5.0).round(), w, 32.0);
    crate::medida::cuenta(crate::medida::VIDRIO, || if a >= 1.0 { c.pin.vidrio_rotulo(c.p, f, r, oy, v) } else { vidrio(c.p, f, r, 16.0, 0.0, oy, v, Sombra(0.28, 12.0), a) });
    c.txt(nombre, r.x + 14.0, r.cy(), 13.0, 600, alfa(c.tema.tinta, a), 244.0);
    if t > 0.0 { c.txt(titulo, r.x + 14.0 + n + 9.0, r.cy(), 12.5, 400, alfa(c.tema.suave, a), 214.0); }
}
