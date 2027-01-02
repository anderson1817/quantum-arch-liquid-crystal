//! Lienzo: vidrio con refracción, texto, íconos y formas. Todo en CPU y con caché.
use cosmic_text::{Attrs, Buffer, Color as CtColor, Family, FontSystem, Metrics, Shaping, SwashCache, Weight};
use resvg::{tiny_skia::*, usvg};
use std::{collections::HashMap, fs, cell::RefCell, path::{Path as FsPath, PathBuf}, rc::Rc, sync::Arc};

pub type C = [f32; 4]; // r g b a, sin premultiplicar

pub fn color(s: &str) -> C {
    let h = s.trim_start_matches('#');
    let n = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255) as f32 / 255.0;
    // Qt escribe #AARRGGBB cuando hay transparencia
    if h.len() == 8 { [n(2), n(4), n(6), n(0)] } else { [n(0), n(2), n(4), 1.0] }
}
pub fn alfa(c: C, a: f32) -> C { [c[0], c[1], c[2], c[3] * a] }
fn tinta(c: C) -> Color { let k = |v: f32| v.clamp(0.0, 1.0); Color::from_rgba(k(c[0]), k(c[1]), k(c[2]), k(c[3])).unwrap() }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl R {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }
    pub fn tiene(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
    pub fn cx(&self) -> f32 { self.x + self.w / 2.0 }
    pub fn cy(&self) -> f32 { self.y + self.h / 2.0 }
}

// ------------------------------------------------------------------ fondo
/// Un trozo de pantalla recién copiado. `rgb`: el rojo va primero; `diez`: 10 bits por color; `vuelta`: viene de cabeza
pub struct Captura<'a> { pub d: &'a [u8], pub w: u32, pub h: u32, pub paso: usize, pub rgb: bool, pub diez: bool, pub vuelta: bool }
fn luma(p: [f32; 3]) -> f32 { 0.3 * p[0] + 0.59 * p[1] + 0.11 * p[2] }
/// La misma cuenta del vidrio de Soluz: el oscuro frena lo muy claro y el claro levanta lo muy oscuro
fn legible(p: [f32; 3], oscuro: bool) -> [f32; 3] {
    let l = luma(p);
    if oscuro { if l > 0.34 { let k = (0.34 + (l - 0.34) * 0.16) / l; p.map(|c| c * k) } else { p } }
    else if l < 0.62 { let k = (0.62 - l) / (1.0 - l) * 0.85; p.map(|c| c + (1.0 - c) * k) } else { p }
}
/// El fondo de pantalla ya recortado a la pantalla: una versión nítida a la mitad y otra desenfocada a un cuarto.
pub struct Fondo { /* dónde empieza en la pantalla: 0, 0 para tu fondo; una captura es solo un trozo */ pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub prom: [f32; 3], /* el 6 % más oscuro y el más claro */ pub puntas: ([f32; 3], [f32; 3]), nitido: Plano, cuarto: Plano,
    /// ya desenfocados, por píxeles: cada menú puede llevar el suyo
    suaves: RefCell<Vec<(u8, Arc<Plano>)>> }
#[derive(Clone)]
pub struct Plano { w: usize, h: usize, d: Vec<[f32; 3]> }
impl Plano {
    #[inline]
    fn lee(&self, x: f32, y: f32) -> [f32; 3] {
        let x = x.clamp(0.0, (self.w - 1) as f32 - 0.001);
        let y = y.clamp(0.0, (self.h - 1) as f32 - 0.001);
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let i = iy * self.w + ix;
        let (a, b, c, d) = (self.d[i], self.d[i + 1], self.d[i + self.w], self.d[i + self.w + 1]);
        let mut o = [0.0; 3];
        for k in 0..3 { o[k] = (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy; }
        o
    }
    fn difumina(&mut self, r: usize) {
        for _ in 0..3 {
            let mut t = vec![[0f32; 3]; self.d.len()];
            for y in 0..self.h { pasa(&self.d[y * self.w..], 1, self.w, r, &mut t[y * self.w..], 1); }
            for x in 0..self.w { pasa(&t[x..], self.w, self.h, r, &mut self.d[x..], self.w); }
        }
    }
}
fn pasa(s: &[[f32; 3]], paso: usize, n: usize, r: usize, d: &mut [[f32; 3]], dp: usize) {
    let k = 1.0 / (2 * r + 1) as f32;
    let en = |i: isize| s[(i.clamp(0, n as isize - 1) as usize) * paso];
    let mut a = [0f32; 3];
    for i in -(r as isize)..=(r as isize) { let v = en(i); for c in 0..3 { a[c] += v[c]; } }
    for i in 0..n as isize {
        for c in 0..3 { d[i as usize * dp][c] = a[c] * k; }
        let (v, w) = (en(i + r as isize + 1), en(i - r as isize));
        for c in 0..3 { a[c] += v[c] - w[c]; }
    }
}
/// El mismo resultado que «blur(px)» de la web, a un cuarto del tamaño
fn desenfoca(c: &Plano, px: u8) -> Plano {
    let s = px as f32 / 4.0;
    let r = (((4.0 * s * s + 1.0).sqrt() - 1.0) / 2.0).round() as usize;
    let mut p = c.clone();
    if r > 0 { p.difumina(r); }
    p
}
impl Fondo {
    pub fn suave(&self, px: u8) -> Arc<Plano> {
        let mut v = self.suaves.borrow_mut();
        if let Some(p) = v.iter().find(|p| p.0 == px) { return p.1.clone(); }
        let p = Arc::new(desenfoca(&self.cuarto, px));
        if v.len() > 7 { v.remove(1); }
        v.push((px, p.clone()));
        p
    }
    pub fn carga(ruta: &str, w: u32, h: u32, px: u8) -> Option<Fondo> {
        let img = image::ImageReader::open(ruta).ok()?.with_guessed_format().ok()?.decode().ok()?;
        let (iw, ih) = (img.width() as f32, img.height() as f32);
        // igual que el escritorio: llena la pantalla y recorta lo que sobra
        let e = (w as f32 / iw).max(h as f32 / ih);
        let (cw, ch) = ((w as f32 / e).min(iw).max(1.0), (h as f32 / e).min(ih).max(1.0));
        let img = img.crop_imm(((iw - cw) / 2.0) as u32, ((ih - ch) / 2.0) as u32, cw as u32, ch as u32);
        let plano = |div: u32| {
            let (a, b) = ((w / div).max(2), (h / div).max(2));
            let r = img.thumbnail_exact(a, b).to_rgb8();
            Plano { w: a as usize, h: b as usize, d: r.pixels().map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]).collect() }
        };
        let nitido = plano(2);
        let mut cuarto = plano(4);
        // más color: el vidrio de verdad lo concentra
        for p in &mut cuarto.d {
            let l = 0.3 * p[0] + 0.59 * p[1] + 0.11 * p[2];
            for c in p { *c = (l + (*c - l) * 1.45).clamp(0.0, 1.0); }
        }
        Some(Self::arma((0.0, 0.0), (w as f32, h as f32), nitido, cuarto, px))
    }
    fn arma((x, y): (f32, f32), (w, h): (f32, f32), nitido: Plano, cuarto: Plano, px: u8) -> Fondo {
        let suave = desenfoca(&cuarto, px);
        let n = suave.d.len().max(1) as f32;
        let mut prom = [0.0; 3];
        for p in &suave.d { for k in 0..3 { prom[k] += p[k] / n; } }
        let mut o: Vec<[f32; 3]> = suave.d.iter().step_by(7).copied().collect();
        o.sort_by(|a, b| brillo(*a).total_cmp(&brillo(*b)));
        let en = |k: f32| o.get((o.len() as f32 * k) as usize).copied().unwrap_or_default();
        let puntas = (en(0.06), en(0.94));
        Fondo { x, y, w, h, prom, puntas, nitido, cuarto, suaves: RefCell::new(vec![(px, Arc::new(suave))]) }
    }
    /// Lo que hay en la pantalla detrás de un menú, tal como lo entrega el escritorio. `lugar` = x, y, ancho y alto en la pantalla.
    /// `tapa`: trozos donde estaba la propia barra o la isla; ahí va tu fondo, que es lo que tienen debajo.
    pub fn de_captura(c: &Captura, lugar: R, px: u8, oscuro: bool, tapa: &[R], pared: Option<&Fondo>) -> Option<Fondo> {
        let (w, h) = (c.w as usize, c.h as usize);
        if w < 8 || h < 8 || c.paso < w * 4 || c.d.len() < c.paso * h || lugar.w < 8.0 || lugar.h < 8.0 { return None; }
        let (a, b) = ((lugar.w / 2.0).round() as usize, (lugar.h / 2.0).round() as usize);
        let (a, b) = (a.max(4), b.max(4));
        let mut nitido = Plano { w: a, h: b, d: vec![[0.0; 3]; a * b] };
        let fila = |y: usize| { let y = if c.vuelta { h - 1 - y } else { y }; &c.d[y * c.paso..y * c.paso + w * 4] };
        let uno = |q: &[u8]| -> [u32; 3] {
            if c.diez { let v = u32::from_le_bytes([q[0], q[1], q[2], q[3]]); let k = [v >> 22 & 255, v >> 12 & 255, v >> 2 & 255]; if c.rgb { [k[2], k[1], k[0]] } else { k } }
            else if c.rgb { [q[0] as u32, q[1] as u32, q[2] as u32] } else { [q[2] as u32, q[1] as u32, q[0] as u32] }
        };
        if w == a * 2 && h == b * 2 {
            for y in 0..b {
                let (f, g) = (fila(y * 2), fila(y * 2 + 1));
                for (o, (p, q)) in nitido.d[y * a..(y + 1) * a].iter_mut().zip(f.chunks_exact(8).zip(g.chunks_exact(8))) {
                    let v = [uno(&p[..4]), uno(&p[4..]), uno(&q[..4]), uno(&q[4..])];
                    *o = std::array::from_fn(|k| (v[0][k] + v[1][k] + v[2][k] + v[3][k]) as f32 * (1.0 / 1020.0));
                }
            }
        } else {
            // pantalla con escala: cada punto promedia los píxeles que le tocan
            for y in 0..b { let (y0, y1) = (y * h / b, ((y + 1) * h / b).max(y * h / b + 1).min(h)); for x in 0..a {
                let (x0, x1) = (x * w / a, ((x + 1) * w / a).max(x * w / a + 1).min(w));
                let (mut s, mut n) = ([0u32; 3], 0u32);
                for yy in y0..y1 { let f = fila(yy); for xx in x0..x1 { let v = uno(&f[xx * 4..xx * 4 + 4]); for k in 0..3 { s[k] += v[k]; } n += 1; } }
                nitido.d[y * a + x] = std::array::from_fn(|k| s[k] as f32 / (n.max(1) as f32 * 255.0));
            } }
        }
        if let Some(f) = pared {
            let (ex, ey) = (f.nitido.w as f32 / f.w, f.nitido.h as f32 / f.h);
            for t in tapa {
                let (x0, x1) = (((t.x - lugar.x) / 2.0).max(0.0) as usize, (((t.x + t.w - lugar.x) / 2.0).max(0.0) as usize).min(a));
                let (y0, y1) = (((t.y - lugar.y) / 2.0).max(0.0) as usize, (((t.y + t.h - lugar.y) / 2.0).max(0.0) as usize).min(b));
                for y in y0..y1 { for x in x0..x1 { nitido.d[y * a + x] = f.nitido.lee((lugar.x + x as f32 * 2.0 + 0.5 - f.x) * ex, (lugar.y + y as f32 * 2.0 + 0.5 - f.y) * ey); } }
            }
        }
        let (a4, b4) = ((a / 2).max(2), (b / 2).max(2));
        let mut cuarto = Plano { w: a4, h: b4, d: Vec::with_capacity(a4 * b4) };
        for y in 0..b4 { for x in 0..a4 {
            let i = (y * 2).min(b - 2) * a + (x * 2).min(a - 2);
            let v = [nitido.d[i], nitido.d[i + 1], nitido.d[i + a], nitido.d[i + a + 1]];
            let mut p: [f32; 3] = std::array::from_fn(|k| (v[0][k] + v[1][k] + v[2][k] + v[3][k]) * 0.25);
            let l = luma(p);
            for c in &mut p { *c = (l + (*c - l) * 1.45).clamp(0.0, 1.0); }
            cuarto.d.push(p);
        } }
        // sobre una página blanca o un juego de día, la letra se tiene que seguir leyendo: se baja la luz, no el color
        for p in nitido.d.iter_mut().chain(cuarto.d.iter_mut()) { *p = legible(*p, oscuro); }
        Some(Self::arma((lugar.x, lugar.y), (lugar.w, lugar.h), nitido, cuarto, px))
    }
    pub fn luz(&self) -> f32 { 0.3 * self.prom[0] + 0.59 * self.prom[1] + 0.11 * self.prom[2] }
    /// El fondo ya desenfocado, para que el Centro, Capture y Personalizar usen exactamente el mismo
    pub fn guarda(&self, f: &FsPath, px: u8, br: f32) -> bool {
        let suave = self.suave(px);
        let d: Vec<u8> = suave.d.iter().flat_map(|p| p.map(|c| ((c * br).min(1.0) * 255.0 + 0.5) as u8)).collect();
        let t = f.with_extension("nuevo");
        image::save_buffer_with_format(&t, &d, suave.w as u32, suave.h as u32, image::ColorType::Rgb8, image::ImageFormat::Png).is_ok() && fs::rename(&t, f).is_ok()
    }
}

/// Luminancia de verdad, para medir si un texto se lee
fn brillo(c: [f32; 3]) -> f32 { let f = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }; 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]) }
/// Cuánta luz deja pasar: sobre un fondo muy claro el vidrio lo apaga, sobre uno negro lo levanta un poco
pub fn paso_de_luz(f: &Fondo, oscuro: bool) -> f32 { if !oscuro { return 1.06; } let k = ((f.luz() - 0.10) / 0.24).clamp(0.0, 1.0); 1.12 - 0.40 * k }
/// Tinte propio de cada fondo: su mismo color, muy oscuro. Es el del diseño: agua sobre el fondo agua, humo sobre el negro.
pub fn tinte_propio(f: &Fondo) -> C {
    let l = f.luz().max(0.004);
    let k = ((f.luz() - 0.10) / 0.24).clamp(0.0, 1.0);
    let sat = 1.0 + 0.7 * k;
    let v: [f32; 3] = std::array::from_fn(|i| ((l + (f.prom[i] - l) * sat).max(0.0) / l * (0.13 - 0.005 * k)).clamp(0.012, 0.26));
    // un fondo sin color da un humo apenas azulado
    let h = [0.118, 0.133, 0.165];
    let q = (1.0 - k) * 0.65;
    [v[0] + (h[0] - v[0]) * q, v[1] + (h[1] - v[1]) * q, v[2] + (h[2] - v[2]) * q, 0.36 + 0.18 * k]
}
/// Sube el tinte lo justo para que la letra se lea también sobre lo más difícil de TU fondo
pub fn afina(t: C, tinta: C, f: &Fondo, br: f32, minimo: f32) -> C {
    let mut t = t;
    let l = brillo([tinta[0], tinta[1], tinta[2]]);
    let d = if l > 0.4 { f.puntas.1 } else { f.puntas.0 };
    while t[3] < 0.93 {
        let b = brillo(std::array::from_fn(|i| (d[i] * br).min(1.0) * (1.0 - t[3]) + t[i] * t[3]));
        if (l.max(b) + 0.05) / (l.min(b) + 0.05) >= minimo { break; }
        t[3] += 0.015;
    }
    t
}

/// Aspecto del vidrio
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vidrio { pub tinte: C, pub oscuro: bool, /* desenfoque en píxeles */ pub px: u8, /* luz que deja pasar */ pub br: f32, /* brillo del borde, 0 a 1 */ pub borde: f32, /* cuánto dobla la luz el filo */ pub lente: f32, /* la lente ancha de Soluz, que separa los colores */ pub soluz: bool }
/// Sombra: qué tan fuerte y hasta dónde llega
#[derive(Clone, Copy, PartialEq)]
pub struct Sombra(pub f32, pub f32);

/// Dibuja una pieza de vidrio en `p`. `(ox, oy)` = dónde está el lienzo dentro de la pantalla.
/// Cerca del borde los rayos se doblan como en una lente; por dentro el fondo queda desenfocado.
pub fn vidrio(p: &mut Pixmap, f: Option<&Fondo>, r: R, radio: f32, ox: f32, oy: f32, v: Vidrio, sombra: Sombra, op: f32) {
    let (pw, ph) = (p.width() as i32, p.height() as i32);
    // sobre fondos claros una sombra fuerte se ve sucia
    let fs = sombra.0 * op * f.map(|f| 1.0 - 0.55 * ((f.luz() - 0.5) / 0.35).clamp(0.0, 1.0)).unwrap_or(1.0);
    let m = if fs > 0.0 { sombra.1 } else { 1.0 };
    let baja = m * 0.30; // la sombra cae hacia abajo
    let (x0, x1) = (((r.x - m).floor() as i32).max(0), ((r.x + r.w + m).ceil() as i32).min(pw));
    let (y0, y1) = (((r.y - m).floor() as i32).max(0), ((r.y + r.h + m + baja).ceil() as i32).min(ph));
    if x1 <= x0 || y1 <= y0 { return; }
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let rad = radio.min(hw).min(hh);
    let bisel = if v.soluz { 30f32.min(hw).min(hh) } else { (rad * 0.85).clamp(6.0, 18.0).min(hh) };
    let suave = f.map(|f| f.suave(v.px));
    let par = f.zip(suave.as_deref()).map(|(f, s)| Par { s, n: &f.nitido, es: (s.w as f32 / f.w, s.h as f32 / f.h), en: (f.nitido.w as f32 / f.w, f.nitido.h as f32 / f.h) });
    let (ox, oy) = f.map_or((ox, oy), |f| (ox - f.x, oy - f.y));
    let o = Obra { x0, x1, pw, r, hw, hh, rad, bisel, v, fs, baja, sig: m * 0.34, op, ox, oy, par, claro: if v.oscuro { 1.0 } else { 2.0 }, largo_luz: r.w * 0.342 + r.h * 0.94,
        // cuánto se ve nítido por dentro: con mucho desenfoque, nada
        nit: if v.soluz { (1.0 - v.px as f32 / 12.0).clamp(0.0, 1.0) * 0.6 } else { 0.0 } };
    let filas = &mut p.pixels_mut()[(y0 * pw) as usize..(y1 * pw) as usize];
    // un menú entero se reparte entre dos núcleos; una pieza chica no lo vale
    let n = if (x1 - x0) as i64 * (y1 - y0) as i64 > 90_000 { *NUCLEOS } else { 1 };
    if n < 2 { o.pinta(filas, y0); return; }
    let alto = ((y1 - y0) as usize).div_ceil(n);
    std::thread::scope(|e| {
        let mut t = filas.chunks_mut(alto * pw as usize).enumerate();
        let mia = t.next();
        for (i, f) in t { let o = &o; e.spawn(move || o.pinta(f, y0 + (i * alto) as i32)); }
        if let Some((_, f)) = mia { o.pinta(f, y0); }
    });
}
static NUCLEOS: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(3));
struct Par<'a> { s: &'a Plano, n: &'a Plano, es: (f32, f32), en: (f32, f32) }
/// Todo lo que hace falta para pintar una lámina, fila por fila
struct Obra<'a> { x0: i32, x1: i32, pw: i32, r: R, hw: f32, hh: f32, rad: f32, bisel: f32, v: Vidrio, fs: f32, baja: f32, sig: f32, op: f32, ox: f32, oy: f32, par: Option<Par<'a>>, claro: f32, largo_luz: f32, nit: f32 }
fn escalon(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn mezcla(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
/// Una fila del plano a la altura `y`, ya mezclada: después solo falta recorrerla a lo ancho
fn renglon(p: &Plano, y: f32, o: &mut Vec<[f32; 3]>) {
    let y = y.clamp(0.0, (p.h - 1) as f32 - 0.001);
    let (i, k) = (y as usize, y.fract());
    o.clear();
    o.extend(p.d[i * p.w..(i + 1) * p.w].iter().zip(&p.d[(i + 1) * p.w..(i + 2) * p.w]).map(|(a, b)| mezcla(*a, *b, k)));
}
#[inline]
fn en_renglon(f: &[[f32; 3]], x: f32) -> [f32; 3] { let x = x.clamp(0.0, (f.len() - 1) as f32 - 0.001); let i = x as usize; mezcla(f[i], f[i + 1], x - i as f32) }
impl Obra<'_> {
    #[inline]
    fn sdf(&self, px: f32, py: f32) -> (f32, f32, f32, f32, f32, f32) { let (qx, qy) = (px.abs() - self.hw + self.rad, py.abs() - self.hh + self.rad); let (mx, my) = (qx.max(0.0), qy.max(0.0)); let l = (mx * mx + my * my).sqrt(); (-(l + qx.max(qy).min(0.0) - self.rad), qx, qy, mx, my, l) }
    /// la luz entra por arriba a la izquierda (160°) y vuelve un poco abajo
    #[inline]
    fn velo(&self, px: f32, py: f32) -> f32 {
        if self.v.soluz { return 0.05 * self.v.borde * escalon(-1.0, 1.0, -py / self.hh) * self.claro; }
        let k = 0.5 + (px * 0.342 + py * 0.94) / self.largo_luz; (if k < 0.45 { 0.13 - 0.10 * (k / 0.45).max(0.0) } else { 0.03 + 0.04 * (k - 0.45) / 0.55 }) * self.claro
    }
    /// el filo: brillante arriba a la izquierda, casi nada al medio, y otra vez abajo a la derecha (135°)
    fn filo(&self, px: f32, py: f32) -> f32 {
        const P: [(f32, f32); 5] = [(0.0, 0.95), (0.24, 0.16), (0.5, 0.05), (0.76, 0.20), (1.0, 0.75)];
        let k = (0.5 + (px + py) / (self.r.w + self.r.h)).clamp(0.0, 1.0);
        let i = P.iter().rposition(|p| p.0 <= k).unwrap_or(0).min(3);
        let u = (k - P[i].0) / (P[i + 1].0 - P[i].0);
        P[i].1 + (P[i + 1].1 - P[i].1) * u
    }
    fn pinta(&self, datos: &mut [PremultipliedColorU8], y0: i32) {
        let (mut fs, mut fnit) = (vec![], vec![]);
        for (j, fila) in datos.chunks_exact_mut(self.pw as usize).enumerate() {
            let y = y0 + j as i32;
            let py = y as f32 + 0.5 - self.r.cy();
            let mut x = self.x0;
            while x < self.x1 {
                let px = x as f32 + 0.5 - self.r.cx();
                // distancia al borde del rectángulo redondeado: positiva hacia adentro
                let d = self.sdf(px, py);
                // la zona plana es casi todo el panel: ahí no hay lente ni filo y se resuelve de corrido
                if d.0 >= self.bisel && d.0 > 5.0 && self.op >= 1.0 && let Some(par) = &self.par {
                    let (mut a, mut b) = (x + 1, self.x1);
                    while a < b { let m = (a + b) / 2; let d = self.sdf(m as f32 + 0.5 - self.r.cx(), py).0; if d >= self.bisel && d > 5.0 { a = m + 1 } else { b = m } }
                    self.plano(par, &mut fila[x as usize..a as usize], x, y as f32, py, &mut fs, &mut fnit);
                    x = a;
                    continue;
                }
                self.punto(&mut fila[x as usize], x as f32, y as f32, px, py, d);
                x += 1;
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn plano(&self, par: &Par, o: &mut [PremultipliedColorU8], x: i32, y: f32, py: f32, fs: &mut Vec<[f32; 3]>, fnit: &mut Vec<[f32; 3]>) {
        let (t, ta, br) = (self.v.tinte, self.v.tinte[3], self.v.br);
        renglon(par.s, (y + self.oy) * par.es.1, fs);
        if self.nit > 0.0 { renglon(par.n, (y + self.oy) * par.en.1, fnit); }
        for (i, o) in o.iter_mut().enumerate() {
            let sx = (x + i as i32) as f32;
            let mut b = en_renglon(fs, (sx + self.ox) * par.es.0);
            if self.nit > 0.0 { b = mezcla(b, en_renglon(fnit, (sx + self.ox) * par.en.0), self.nit); }
            let luz = self.velo(sx + 0.5 - self.r.cx(), py);
            let k = |i: usize| { let c = (b[i] * br).min(1.0) * (1.0 - ta) + t[i] * ta; ((c + (1.0 - c) * luz) * 255.0 + 0.5) as u8 };
            *o = PremultipliedColorU8::from_rgba(k(0), k(1), k(2), 255).unwrap_or(*o);
        }
    }
    fn punto(&self, o: &mut PremultipliedColorU8, x: f32, y: f32, px: f32, py: f32, (d, qx, qy, mx, my, largo): (f32, f32, f32, f32, f32, f32)) {
        let (v, op, bisel, fs) = (&self.v, self.op, self.bisel, self.fs);
        let (t, ta, br) = (v.tinte, v.tinte[3], v.br);
        if d < -0.5 {
            if fs > 0.0 {
                let k = -self.sdf(px, py - self.baja).0 / self.sig;
                if k < 3.0 {
                    // campana de Gauss acumulada, más una sombra corta que asienta la pieza
                    let a = fs * (0.5 - 0.5 * (k * 1.7 / (1.0 + (k * 1.7).abs().powf(1.6)).powf(0.625))).clamp(0.0, 1.0) * (1.0 - (k / 3.0).max(0.0)) + fs * 0.42 * (1.0 + d / 5.0).max(0.0).powi(2);
                    let a = a.min(0.8);
                    let de = *o;
                    let q = 1.0 - a;
                    let g = |c: u8| (c as f32 * q) as u8;
                    *o = PremultipliedColorU8::from_rgba(g(de.red()), g(de.green()), g(de.blue()), ((de.alpha() as f32) * q + a * 255.0) as u8).unwrap_or(de);
                }
            }
            return;
        }
        let cob = (d + 0.5).clamp(0.0, 1.0);
        // normal hacia afuera
        let (nx, ny) = if qx > 0.0 && qy > 0.0 { let l = largo.max(0.001); (mx / l * px.signum(), my / l * py.signum()) }
            else if qx > qy { (px.signum(), 0.0) } else { (0.0, py.signum()) };
        let te = (d / bisel).clamp(0.0, 1.0); // 0 en el borde, 1 ya plano
        let u = 1.0 - te;
        let (sx, sy) = (x + self.ox, y + self.oy);
        let mut c = [t[0], t[1], t[2]];
        let mut ca = ta;
        let mira = |f: &Par, k: f32, nit: f32| { let (rx, ry) = (sx - nx * k, sy - ny * k); let a = f.s.lee(rx * f.es.0, ry * f.es.1); if nit > 0.0 { mezcla(a, f.n.lee(rx * f.en.0, ry * f.en.1), nit) } else { a } };
        if let Some(f) = &self.par {
            let base = if te >= 1.0 { mira(f, 0.0, self.nit) } else if v.soluz {
                // la lente de Soluz: ancha, y cada color se dobla un poco distinto
                let k = u * u * u.sqrt() * v.lente * 0.6 * bisel * 1.7;
                let m = (self.nit + u * u * 0.35).min(1.0);
                let a = mira(f, k, m);
                if k > 0.6 { [a[0], mira(f, k * 1.09, m)[1], mira(f, k * 1.18, m)[2]] } else { a }
            } else {
                // perfil de lente: mucho desvío al filo, nada al centro
                mira(f, bisel * 1.5 * v.lente * (1.0 - (1.0 - u * u).max(0.0).sqrt()), u * u * 0.55 * v.lente.min(1.0))
            };
            ca = ta * (0.90 + 0.10 * te); // el filo deja pasar un poco más de luz
            for k in 0..3 { c[k] = (base[k] * br).min(1.0) * (1.0 - ca) + t[k] * ca; }
            ca = 1.0;
        } else { ca = ca.max(0.92); }
        if v.soluz {
            let q = (nx * -0.55 + ny * -0.835).powi(2);
            let filo = escalon(1.7, 0.0, (d - 0.9).abs());
            let luz = self.velo(px, py) + (filo * (0.14 + 0.7 * q) + u.powi(4) * 0.13 * (0.3 + q)) * v.borde * if v.oscuro { 1.0 } else { 1.3 };
            for k in &mut c { *k += (1.0 - *k) * luz.min(0.95); }
        } else {
            let luz = self.velo(px, py) + 0.035 * u.powi(2) * self.claro;
            for k in &mut c { *k += (1.0 - *k) * luz.min(0.9); }
            let fi = (1.55 - d).clamp(0.0, 1.0) * v.borde;
            if fi > 0.0 { let k = (self.filo(px, py) * fi).min(1.0); for v in &mut c { *v += (1.0 - *v) * k; } }
        }
        let a = ca * cob * op;
        let de = *o;
        let q = 1.0 - a;
        let g = |n: f32, o: u8| ((n * a * 255.0 + o as f32 * q) + 0.5).min(255.0) as u8;
        let al = ((a * 255.0 + de.alpha() as f32 * q) + 0.5).min(255.0) as u8;
        *o = PremultipliedColorU8::from_rgba(g(c[0], de.red()).min(al), g(c[1], de.green()).min(al), g(c[2], de.blue()).min(al), al).unwrap_or(de);
    }
}
/// Una gota de vidrio sobre lo que ya está pintado (los botones del estilo Soluz): dobla lo de abajo cerca del filo y le pone su luz
pub fn gota(p: &mut Pixmap, r: R, radio: f32, k: f32) {
    let (pw, ph) = (p.width() as i32, p.height() as i32);
    let (x0, x1) = ((r.x.floor() as i32).max(0), ((r.x + r.w).ceil() as i32).min(pw));
    let (y0, y1) = ((r.y.floor() as i32).max(0), ((r.y + r.h).ceil() as i32).min(ph));
    if x1 - x0 < 6 || y1 - y0 < 6 || k <= 0.0 { return; }
    let (hw, hh) = (r.w / 2.0, r.h / 2.0);
    let rad = radio.min(hw).min(hh).max(0.0);
    let bisel = 13f32.min(hw).min(hh);
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let datos = p.pixels_mut();
    let mut copia = Vec::with_capacity(w * h);
    for y in y0..y1 { copia.extend_from_slice(&datos[(y * pw + x0) as usize..(y * pw + x1) as usize]); }
    let toma = |x: f32, y: f32| -> [f32; 4] {
        let (x, y) = (x.clamp(0.0, w as f32 - 1.001), y.clamp(0.0, h as f32 - 1.001));
        let (i, j, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
        let v = |i: usize, j: usize| { let c = copia[j * w + i]; [c.red() as f32, c.green() as f32, c.blue() as f32, c.alpha() as f32] };
        let (a, b, c, d) = (v(i, j), v(i + 1, j), v(i, j + 1), v(i + 1, j + 1));
        std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    };
    for y in y0..y1 {
        let py = y as f32 + 0.5 - r.cy();
        let mut x = x0;
        while x < x1 {
            let px = x as f32 + 0.5 - r.cx();
            let (qx, qy) = (px.abs() - hw + rad, py.abs() - hh + rad);
            let (mx, my) = (qx.max(0.0), qy.max(0.0));
            let l = (mx * mx + my * my).sqrt();
            let d = -(l + qx.max(qy).min(0.0) - rad);
            // por dentro no cambia nada: se salta entero hasta el otro lado
            if d >= bisel { let salta = (r.cx() * 2.0 - x as f32 - 1.0).floor() as i32; x = salta.max(x + 1); continue; }
            if d > -0.5 {
                let (nx, ny) = if qx > 0.0 && qy > 0.0 { (mx / l.max(0.001) * px.signum(), my / l.max(0.001) * py.signum()) } else if qx > qy { (px.signum(), 0.0) } else { (0.0, py.signum()) };
                let u = 1.0 - (d / bisel).clamp(0.0, 1.0);
                let des = u * u * bisel * 1.2 * k;
                let (cx, cy) = ((x - x0) as f32, (y - y0) as f32);
                let c = toma(cx - nx * des, cy - ny * des);
                let q = (nx * -0.55 + ny * -0.835).powi(2);
                let luz = (escalon(1.6, 0.0, (d - 0.8).abs()) * (0.05 + 0.34 * q) + u.powi(4) * 0.07 * (0.3 + q)) * k.min(1.0);
                let cob = (d + 0.5).clamp(0.0, 1.0);
                let i = (y * pw + x) as usize;
                let de = datos[i];
                let g = |n: f32, o: u8| { let v = n + (255.0 - n) * luz; (v * cob + o as f32 * (1.0 - cob) + 0.5).clamp(0.0, 255.0) as u8 };
                let al = g(c[3], de.alpha());
                datos[i] = PremultipliedColorU8::from_rgba(g(c[0], de.red()).min(al), g(c[1], de.green()).min(al), g(c[2], de.blue()).min(al), al).unwrap_or(de);
            }
            x += 1;
        }
    }
}
/// El reflejo que cruza un botón cuando el mouse llega. `t` va de 0 a 1
pub fn reflejo(p: &mut Pixmap, r: R, radio: f32, t: f32, a: f32) {
    if t <= 0.02 || t >= 0.98 { return; }
    let Some(k) = camino(r, radio) else { return };
    let an = (r.w * 0.5).clamp(18.0, 90.0);
    let x = r.x - an + (r.w + an) * t;
    let b = |a: f32| Color::from_rgba(1.0, 1.0, 1.0, a.clamp(0.0, 1.0)).unwrap();
    let mut q = Paint { anti_alias: true, ..Default::default() };
    if let Some(s) = LinearGradient::new(Point::from_xy(x, r.y), Point::from_xy(x + an, r.y + an * 0.35), vec![GradientStop::new(0.0, b(0.0)), GradientStop::new(0.5, b(a * (std::f32::consts::PI * t).sin())), GradientStop::new(1.0, b(0.0))], SpreadMode::Pad, Transform::identity()) { q.shader = s; p.fill_path(&k, &q, FillRule::Winding, Transform::identity(), None); }
}

// ------------------------------------------------------------------ formas
pub fn camino(r: R, radio: f32) -> Option<Path> {
    let q = radio.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    if w <= 0.0 || h <= 0.0 { return None; }
    let k = q * 0.5523;
    let mut b = PathBuilder::new();
    b.move_to(x + q, y);
    b.line_to(x + w - q, y); b.cubic_to(x + w - q + k, y, x + w, y + q - k, x + w, y + q);
    b.line_to(x + w, y + h - q); b.cubic_to(x + w, y + h - q + k, x + w - q + k, y + h, x + w - q, y + h);
    b.line_to(x + q, y + h); b.cubic_to(x + q - k, y + h, x, y + h - q + k, x, y + h - q);
    b.line_to(x, y + q); b.cubic_to(x, y + q - k, x + q - k, y, x + q, y);
    b.close();
    b.finish()
}
pub fn caja(p: &mut Pixmap, r: R, radio: f32, c: C) {
    if c[3] <= 0.003 { return; }
    if let Some(k) = camino(r, radio) {
        let mut t = Paint::default(); t.set_color(tinta(c)); t.anti_alias = true;
        p.fill_path(&k, &t, FillRule::Winding, Transform::identity(), None);
    }
}
/// Tarjeta de vidrio del diseño: velo, una línea de luz arriba y un anillo casi invisible
pub fn carta(p: &mut Pixmap, r: R, radio: f32, velo: C, luz: C, anillo: C) {
    caja(p, r, radio, velo);
    borde(p, r, radio, anillo, 1.0);
    if luz[3] <= 0.003 { return; }
    if let (Some(a), Some(b)) = (camino(r, radio), camino(R::new(r.x, r.y + 1.0, r.w, r.h - 1.0), radio)) {
        let mut q = PathBuilder::new(); q.push_path(&a); q.push_path(&b);
        if let Some(k) = q.finish() { let mut t = Paint::default(); t.set_color(tinta(luz)); t.anti_alias = true; p.fill_path(&k, &t, FillRule::EvenOdd, Transform::identity(), None); }
    }
}
pub fn borde(p: &mut Pixmap, r: R, radio: f32, c: C, g: f32) {
    if let Some(k) = camino(R::new(r.x + g / 2.0, r.y + g / 2.0, r.w - g, r.h - g), radio - g / 2.0) {
        let mut t = Paint::default(); t.set_color(tinta(c)); t.anti_alias = true;
        p.stroke_path(&k, &t, &Stroke { width: g, ..Default::default() }, Transform::identity(), None);
    }
}

// ------------------------------------------------------------------ íconos propios (trazos)
pub fn trazo(n: &str) -> &'static str {
    match n {
        "tux" => "M12 3c-3 0-4 2-4 5 0 3-3 5-3 9 0 2 2 4 7 4s7-2 7-4c0-4-3-6-3-9 0-3-1-5-4-5zM10 8h.01M14 8h.01M10.5 11h3l-1.500 1.500z",
        "reloj" => "M12 4a8 8 0 1 0 0 16a8 8 0 0 0 0-16M12 8v4.500l3 2",
        "pegar" => "M8.500 4h7v3.500h-7zM8.500 5.500H5.500v15h13v-15h-3M9 12h6M9 16h4", "texto" => "M5 7h14M5 12h14M5 17h8", "menos" => "M6 12h12",
        "ojo" => "M2.500 12s3.500-6.500 9.500-6.500S21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z",
        "abajo" => "M6 9l6 6 6-6", "arriba" => "M6 15l6-6 6 6",
        "wifi" => "M3 9.500a13 13 0 0 1 18 0M6.500 13a8 8 0 0 1 11 0M10 16.500a3 3 0 0 1 4 0M12 20h.01",
        "wifi_2_bar" => "M6.500 13a8 8 0 0 1 11 0M10 16.500a3 3 0 0 1 4 0M12 20h.01", "wifi_1_bar" => "M10 16.500a3 3 0 0 1 4 0M12 20h.01",
        "wifi_off" | "wifi_find" => "M3 9.500a13 13 0 0 1 18 0M6.500 13a8 8 0 0 1 11 0M10 16.500a3 3 0 0 1 4 0M12 20h.01M4 4l16 16",
        "lan" => "M9.500 3h5v5h-5zM4 16h5v5H4zM15 16h5v5h-5zM12 8v4M6.500 16v-4h11v4",
        "volume_up" => "M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 9a4 4 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11",
        "volume_down" | "volume_mute" => "M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.500 9a4 4 0 0 1 0 6",
        "volume_off" => "M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM16 9.500l5 5M21 9.500l-5 5",
        "bluetooth" => "M7 8l10 8-5 4V4l5 4L7 16",
        "enchufe" => "M9 3v5M15 3v5M6.500 8h11v3a5.500 5.500 0 0 1-11 0zM12 16.500V21",
        "bateria" => "M4 8h14v8H4zM21 11v2", "rayo" => "M13 3L5 13.500h6L10 21l9-11h-6.500z",
        "juego" => "M7 8h10a4.500 4.500 0 0 1 4.300 5.800l-.8 2.700a2 2 0 0 1-3.500.7L15 15H9l-2 2.200a2 2 0 0 1-3.500-.7l-.8-2.700A4.500 4.500 0 0 1 7 8zM8 10.500v2M7 11.500h2M16 11.500h.01",
        "campana" => "M6 16V11a6 6 0 0 1 12 0v5l1.500 2h-15zM10 21h4", "campana_off" => "M6 16V11a6 6 0 0 1 12 0v5l1.500 2h-15zM10 21h4M4 4l16 16",
        "apagar" => "M12 3v8M7 6.500a7.500 7.500 0 1 0 10 0", "bajar" => "M12 4v11M7 10.500l5 5 5-5M5 20h14", "reiniciar" => "M19 12a7 7 0 1 1-2-5l2 2M19 4v5h-5",
        "buscar" => "M10.500 4a6.500 6.500 0 1 0 0 13 6.500 6.500 0 0 0 0-13zM15.500 15.500L20 20", "quarki" => "M12 3l2.300 6.700L21 12l-6.700 2.300L12 21l-2.300-6.700L3 12l6.700-2.300z",
        "escritorio" => "M8 4h12v10H8zM4 9v11h12v-2.500", "sol" => "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2.500v2M12 19.500v2M2.500 12h2M19.500 12h2M5.500 5.500l1.300 1.300M17.200 17.200l1.300 1.300M18.500 5.500l-1.300 1.300M6.800 17.200l-1.300 1.300",
        "ondas" => "M4 10v4M8 6v12M12 9v6M16 4v16M20 10v4", "mundo" => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18",
        "mas" => "M12 5v14M5 12h14", "fijar" => "M9 3h6l-1 6 3 3v2H7v-2l3-3zM12 14v7", "cerrar" => "M6 6l12 12M18 6L6 18", "cambia" => "M8 9l4-4 4 4M8 15l4 4 4-4",
        "app" => "M5 5h14v14H5zM9 9h6v6H9z",
        "persona" => "M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4.500 20c1-4 4-5.500 7.500-5.500s6.500 1.500 7.500 5.500", "prev" => "M18 6v12l-9-6zM6 6v12", "next" => "M6 6v12l9-6zM18 6v12", "tocar" => "M7 5l12 7-12 7z", "pausar" => "M9 5v14M15 5v14",
        "carpeta" => "M3 7a2 2 0 0 1 2-2h4l2 2.500h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z", "atomo" => "M12 12h.01M12 7.500c5.500 0 9.500 2 9.500 4.500s-4 4.500-9.500 4.500S2.500 14.500 2.500 12 6.500 7.500 12 7.500zM8 9.500c2.700-4.700 6.500-7.300 8.500-6.200s1.600 5.600-1.100 10.300-6.400 7.300-8.400 6.200-1.700-5.600 1-10.300z",
        "pincel" => "M4 20c4 0 5-1.500 5-3.500S7.500 14 6.500 14 4 15 4 17zM9.500 14.500L19 4.500l1 1-9.500 10", "gota" => "M12 3s7 7 7 11.500a7 7 0 0 1-14 0C5 10 12 3 12 3zM9 15a3 3 0 0 0 3 3",
        "ajustes" => "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.500v5M9 14.500v5", "candado" => "M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3", "salir" => "M10 4H5v16h5M14 8l4 4-4 4M18 12H9",
        "luna" => "M19 14.500A8 8 0 0 1 9.500 5 8 8 0 1 0 19 14.500z", "nomolestar" => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM8 12h8", "noche" => "M17 13a6.500 6.500 0 0 1-7-8.500A8 8 0 1 0 17 13zM18 4v4M16 6h4",
        "rejilla" => "M4 4h6.500v6.500H4zM13.500 4H20v6.500h-6.500zM4 13.500h6.500V20H4zM13.500 13.500H20V20h-6.500z", "hoja" => "M5 19c0-9 5-14 14-14 0 9-5 14-14 14zM5 19l7-7", "balanza" => "M12 4v16M8 20h8M5 7h14M5 7l-2.500 6h5zM19 7l-2.500 6h5z",
        "flor" => "M12 20c-5 0-8-3-9-8 4 0 7 2 9 5 2-3 5-5 9-5-1 5-4 8-9 8zM12 17c-3-4-3-8 0-13 3 5 3 9 0 13", "teclado" => "M3 7h18v10H3zM7 10.500h.01M10.500 10.500h.01M14 10.500h.01M17 10.500h.01M8 14h8", "imagen" => "M4 5h16v14H4zM4 16l5-5 4 4 2.500-2.500L20 17M15.500 9h.01",
        "izq" => "M15 6l-6 6 6 6", "der" => "M9 6l6 6-6 6", "casa" => "M4 11l8-7 8 7v9h-5v-6H9v6H4z", "pulso" => "M3 12h4l3-8 4 16 3-8h4", "chip" => "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
        "ram" => "M3 8h18v8H3zM7 11v2M11 11v2M15 11v2M6 16v2M18 16v2", "disco" => "M4 6h16v12H4zM4 14h16M16 16h.01", "termo" => "M10 13.500V5a2 2 0 0 1 4 0v8.500a4 4 0 1 1-4 0zM12 9v7", "listo" => "M5 12.500l4.500 4.500L19 7.500", "cuadros" => "M6 6h.01M12 6h.01M18 6h.01M6 12h.01M12 12h.01M18 12h.01M6 18h.01M12 18h.01M18 18h.01",
        "bluetooth_off" => "M7 8l10 8-5 4V4l5 4L7 16M4 4l16 16", _ => "",
    }
}
/// Los botones de música van rellenos
fn relleno(n: &str) -> &'static str {
    match n {
        "play" => "M8 5.500c0-.9 1-1.400 1.700-.9l9.300 6.500c.6.400.6 1.400 0 1.800l-9.300 6.500c-.7.500-1.700 0-1.700-.9z", "pausa" => "M7.500 5h2a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM14.500 5h2a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z",
        "ant" => "M18 6.500v11c0 .8-.9 1.200-1.500.8L9 13v4.500a1 1 0 0 1-2 0v-11a1 1 0 0 1 2 0V11l7.500-5.300c.6-.4 1.500 0 1.500.8z", "sig" => "M6 6.500v11c0 .8.900 1.200 1.500.8L15 13v4.500a1 1 0 0 0 2 0v-11a1 1 0 0 0-2 0V11L7.500 5.700C6.900 5.300 6 5.700 6 6.500z", _ => "",
    }
}

// ------------------------------------------------------------------ pintor
/// fondo, lugar en la pantalla y aspecto
type ClaveRot = (*const Fondo, R, f32, Vidrio);
pub struct Pintor {
    letras: FontSystem, trazos: SwashCache,
    textos: HashMap<(String, u32, u16, [u8; 3], u32), Rc<(Pixmap, f32)>>,
    iconos: HashMap<(String, u32, [u8; 3]), Option<Rc<Pixmap>>>,
    /// el color propio de cada ícono, para su ficha
    tonos: HashMap<String, C>,
    /// fotos del carrusel ya achicadas y con esquinas redondas, de la más vieja a la más nueva
    fotos: Vec<(Rc<Pixmap>, (u32, u32), Pixmap)>,
    /// el vidrio del nombre que sale sobre el dock, mientras no se mueva
    rot: Option<(ClaveRot, Pixmap)>,
    pub tema: String, rutas: HashMap<String, Option<PathBuf>>, temas: Vec<(PathBuf, Vec<(String, u32, bool)>)>,
}
fn rgb8(c: C) -> [u8; 3] { [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8] }

/// Inter viene dentro del programa: así se ve igual aunque el sistema solo tenga la versión variable
fn letras() -> FontSystem {
    let mut db = cosmic_text::fontdb::Database::new();
    db.load_font_data(include_bytes!("../fuentes/Inter-Regular.otf").to_vec());
    db.load_font_data(include_bytes!("../fuentes/Inter-Medium.otf").to_vec());
    db.load_font_data(include_bytes!("../fuentes/Inter-SemiBold.otf").to_vec());
    db.load_font_data(include_bytes!("../fuentes/Inter-Bold.otf").to_vec());
    let mias: Vec<_> = db.faces().map(|f| f.id).collect();
    db.load_system_fonts();
    let otras: Vec<_> = db.faces().filter(|f| !mias.contains(&f.id) && f.families.iter().any(|n| n.0 == "Inter")).map(|f| f.id).collect();
    for i in otras { db.remove_face(i); }
    FontSystem::new_with_locale_and_db("es".into(), db)
}

impl Pintor {
    pub fn new() -> Pintor {
        Pintor { letras: letras(), trazos: SwashCache::new(), textos: HashMap::new(), iconos: HashMap::new(), tonos: HashMap::new(), fotos: vec![], rot: None, tema: String::new(), rutas: HashMap::new(), temas: vec![] }
    }
    pub fn pon_tema(&mut self, t: &str) {
        if t == self.tema && !self.temas.is_empty() { return; }
        self.tema = t.into();
        self.temas = carga_temas(t);
        self.rutas.clear(); self.iconos.clear(); self.tonos.clear();
    }

    fn ancho_de(&mut self, s: &str, tam: f32, peso: u16) -> (Buffer, f32) {
        let mut b = Buffer::new(&mut self.letras, Metrics::new(tam, tam * 1.3));
        b.set_size(&mut self.letras, None, None);
        b.set_text(&mut self.letras, s, Attrs::new().family(Family::Name("Inter")).weight(Weight(peso)), Shaping::Advanced);
        b.shape_until_scroll(&mut self.letras, false);
        let w = b.layout_runs().map(|r| r.line_w).fold(0.0, f32::max);
        (b, w)
    }
    fn texto_(&mut self, s: &str, tam: f32, peso: u16, c: C, max: f32) -> Rc<(Pixmap, f32)> {
        let k = (s.to_string(), (tam * 8.0) as u32, peso, rgb8(c), max.min(9999.0) as u32);
        if let Some(t) = self.textos.get(&k) { return t.clone(); }
        if self.textos.len() > 500 { self.textos.clear(); }
        let limpio: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(200).collect();
        let (mut b, mut w) = self.ancho_de(&limpio, tam, peso);
        if w > max {
            let l: Vec<char> = limpio.chars().collect();
            let (mut lo, mut hi) = (0, l.len());
            while lo < hi {
                let m = (lo + hi + 1) / 2;
                let t = l[..m].iter().collect::<String>().trim_end().to_string() + "…";
                if self.ancho_de(&t, tam, peso).1 <= max { lo = m } else { hi = m - 1 }
            }
            let t = l[..lo].iter().collect::<String>().trim_end().to_string() + "…";
            (b, w) = self.ancho_de(&t, tam, peso);
        }
        let (pw, ph) = (w.ceil() as u32 + 4, (tam * 1.3).ceil() as u32 + 2);
        let mut p = Pixmap::new(pw.max(1), ph.max(1)).unwrap();
        let q = rgb8(c);
        let datos = p.pixels_mut();
        b.draw(&mut self.letras, &mut self.trazos, CtColor::rgb(q[0], q[1], q[2]), |x, y, w, h, c| {
            for yy in y..y + h as i32 { for xx in x..x + w as i32 {
                let xx = xx + 1;
                if xx < 0 || yy < 0 || xx >= pw as i32 || yy >= ph as i32 { continue; }
                let i = (yy * pw as i32 + xx) as usize;
                let (a, d) = (c.a() as u32, datos[i]);
                let m = |n: u8, o: u8| ((n as u32 * a + o as u32 * (255 - a)) / 255) as u8;
                let al = (a + d.alpha() as u32 * (255 - a) / 255).min(255) as u8;
                datos[i] = PremultipliedColorU8::from_rgba(m(c.r(), d.red()).min(al), m(c.g(), d.green()).min(al), m(c.b(), d.blue()).min(al), al).unwrap_or(d);
            } }
        });
        let r = Rc::new((p, w));
        self.textos.insert(k, r.clone());
        r
    }
    pub fn ancho(&mut self, s: &str, tam: f32, peso: u16) -> f32 { if s.is_empty() { 0.0 } else { self.texto_(s, tam, peso, [1.0; 4], 9999.0).1 } }
    /// Escribe con el centro vertical en `cy`. Devuelve el ancho.
    pub fn texto(&mut self, p: &mut Pixmap, s: &str, x: f32, cy: f32, tam: f32, peso: u16, c: C, max: f32) -> f32 {
        if s.is_empty() || max < 8.0 { return 0.0; }
        let t = self.texto_(s, tam, peso, c, max);
        pega(p, &t.0, (x - 1.0).round(), (cy - tam * 0.65).round(), 1.0, c[3]);
        t.1
    }

    /// Ícono de trazo propio, centrado
    pub fn icono(&mut self, p: &mut Pixmap, n: &str, cx: f32, cy: f32, t: f32, c: C) {
        let k = (format!(":{n}"), (t * 4.0) as u32, rgb8(c));
        let q = k.2;
        let px = t.ceil() as u32;
        let m = self.iconos.entry(k).or_insert_with(|| {
            let hex = format!("#{:02x}{:02x}{:02x}", q[0], q[1], q[2]);
            let f = relleno(n);
            let s = if f.is_empty() { format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{}" fill="none" stroke="{hex}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/></svg>"#, trazo(n)) }
                else { format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{f}" fill="{hex}"/></svg>"#) };
            svg(s.as_bytes(), px, None).map(Rc::new)
        }).clone();
        if let Some(m) = m { pega(p, &m, (cx - px as f32 / 2.0).round(), (cy - px as f32 / 2.0).round(), 1.0, c[3]); }
    }

    /// Ícono de una app: ruta de archivo o nombre del tema
    pub fn app(&mut self, p: &mut Pixmap, n: &str, cx: f32, cy: f32, t: f32, a: f32) -> bool {
        // se guarda al doble para que crezca suave al pasar el mouse
        let Some(m) = self.imagen(n, 64) else { return false };
        let e = t / m.width().max(m.height()) as f32;
        pega(p, &m, cx - m.width() as f32 * e / 2.0, cy - m.height() as f32 * e / 2.0, e, a);
        true
    }
    pub fn foto_lista(&mut self, p: &mut Pixmap, m: &Rc<Pixmap>, r: R, radio: f32, a: f32) {
        let t = (r.w as u32, r.h as u32);
        let i = match self.fotos.iter().position(|f| Rc::ptr_eq(&f.0, m) && f.1 == t) { Some(i) => i, None => {
            let Some(mut n) = Pixmap::new(t.0.max(1), t.1.max(1)) else { return };
            foto(&mut n, m, R::new(0.0, 0.0, r.w, r.h), radio, 1.0);
            if self.fotos.len() >= 26 { self.fotos.remove(0); }
            self.fotos.push((m.clone(), t, n));
            self.fotos.len() - 1
        } };
        pega(p, &self.fotos[i].2, r.x, r.y, 1.0, a);
    }
    pub fn olvida_rotulo(&mut self) { self.rot = None; }
    /// Vidrio del nombre del dock: quieto se copia, no se vuelve a calcular
    pub fn vidrio_rotulo(&mut self, p: &mut Pixmap, f: Option<&Fondo>, r: R, oy: f32, v: Vidrio) {
        let k = (f.map_or(std::ptr::null(), |f| f as *const Fondo), r, oy, v);
        let (x, y) = (r.x - 16.0, r.y - 16.0);
        if self.rot.as_ref().is_none_or(|c| c.0 != k) {
            let Some(mut m) = Pixmap::new(r.w as u32 + 32, r.h as u32 + 32) else { return };
            vidrio(&mut m, f, R::new(16.0, 16.0, r.w, r.h), 16.0, x, y + oy, v, Sombra(0.28, 12.0), 1.0);
            self.rot = Some((k, m));
        }
        if let Some((_, m)) = &self.rot { pega(p, m, x, y, 1.0, 1.0); }
    }
    /// El color que más pesa en un ícono (los grises casi no cuentan)
    pub fn tono(&mut self, n: &str) -> C {
        if let Some(c) = self.tonos.get(n) { return *c; }
        let mut s = [0f32; 4];
        if let Some(m) = self.imagen(n, 64) { for q in m.pixels().iter().step_by(5) {
            let c = q.demultiply();
            let v = [c.red() as f32 / 255.0, c.green() as f32 / 255.0, c.blue() as f32 / 255.0];
            let (a, b) = (v[0].max(v[1]).max(v[2]), v[0].min(v[1]).min(v[2]));
            let k = c.alpha() as f32 / 255.0 * ((a - b) * (a - b) + 0.004);
            for i in 0..3 { s[i] += v[i] * k; }
            s[3] += k;
        } }
        let mut c = if s[3] > 0.0 { [s[0] / s[3], s[1] / s[3], s[2] / s[3], 0.5] } else { [1.0, 1.0, 1.0, 0.12] };
        let (a, b) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        if a - b < 0.12 { c = [1.0, 1.0, 1.0, 0.12]; } // sin color propio: vidrio claro
        else if a < 0.62 { for v in &mut c[..3] { *v *= 0.62 / a.max(0.05); } }
        self.tonos.insert(n.into(), c);
        c
    }
    pub fn imagen(&mut self, n: &str, t: u32) -> Option<Rc<Pixmap>> {
        if n.is_empty() { return None; }
        let k = (n.to_string(), t, [0; 3]);
        if let Some(m) = self.iconos.get(&k) { return m.clone(); }
        if self.iconos.len() > 420 { self.iconos.clear(); }
        let m = self.busca(n, t).and_then(|r| abre(&r, t)).map(Rc::new);
        self.iconos.insert(k, m.clone());
        m
    }
    fn busca(&mut self, n: &str, t: u32) -> Option<PathBuf> {
        let n = n.strip_prefix("file://").unwrap_or(n).trim();
        if n.starts_with('/') { return Some(n.into()); }
        if n.contains('/') { return None; }
        if let Some(r) = self.rutas.get(n) { return r.clone(); }
        let r = self.en_tema(n, t).or_else(|| {
            ["/usr/share/pixmaps", "/usr/share/icons"].iter().flat_map(|d| ["svg", "png"].map(|e| FsPath::new(d).join(format!("{n}.{e}")))).find(|f| f.is_file())
        });
        self.rutas.insert(n.into(), r.clone());
        r
    }
    fn en_tema(&self, n: &str, t: u32) -> Option<PathBuf> {
        for (base, dirs) in &self.temas {
            let mut mejor: Option<(u32, PathBuf)> = None;
            for (d, tam, esc) in dirs {
                let falta = if *esc { 0 } else if *tam >= t { *tam - t + 1 } else { (t - *tam) * 4 };
                if mejor.as_ref().is_some_and(|m| m.0 <= falta) { continue; }
                for e in ["svg", "png"] {
                    let f = base.join(d).join(format!("{n}.{e}"));
                    // un SVG se ve bien a cualquier tamaño
                    if f.is_file() { mejor = Some((if e == "svg" { falta.min(64 / (*tam).max(1)) } else { falta }, f)); break; }
                }
            }
            if let Some(m) = mejor { return Some(m.1); }
        }
        None
    }
}

fn bases() -> Vec<PathBuf> {
    let casa = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let mut v = vec![std::env::var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or(casa.join(".local/share")).join("icons"), casa.join(".icons")];
    let d = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
    v.extend(d.split(':').filter(|s| !s.is_empty()).map(|s| FsPath::new(s).join("icons")));
    for s in ["/var/lib/flatpak/exports/share/icons", "/usr/local/share/icons", "/usr/share/icons"] { v.push(s.into()); }
    v.push(casa.join(".local/share/flatpak/exports/share/icons"));
    let mut u = vec![];
    for b in v { if b.is_dir() && !u.contains(&b) { u.push(b); } }
    u
}
fn carga_temas(t: &str) -> Vec<(PathBuf, Vec<(String, u32, bool)>)> {
    let bases = bases();
    let mut cola: Vec<String> = vec![t.to_string()];
    let (mut vistos, mut out, mut i) = (vec![], vec![], 0);
    let mut final_ = false;
    loop {
        if i >= cola.len() {
            if final_ { break; }
            final_ = true;
            cola.extend(["Papirus-Dark", "Papirus", "breeze", "Adwaita", "hicolor"].map(String::from));
            continue;
        }
        let n = cola[i].clone(); i += 1;
        if n.is_empty() || vistos.contains(&n) || (n == "hicolor" && !final_) { continue; }
        vistos.push(n.clone());
        let Some(ini) = bases.iter().find_map(|b| fs::read_to_string(b.join(&n).join("index.theme")).ok()) else { continue };
        let (mut dirs, mut sec) = (vec![], String::new());
        let (mut tam, mut esc, mut escala) = (0, false, 1);
        let mut cierra = |s: &str, tam: u32, esc: bool, escala: u32| if !s.is_empty() && s != "Icon Theme" && tam > 0 && escala == 1 { dirs.push((s.to_string(), tam, esc)) };
        for l in ini.lines() {
            let l = l.trim();
            if let Some(s) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                cierra(&sec, tam, esc, escala);
                sec = s.into(); tam = 0; esc = false; escala = 1;
            } else if let Some((k, v)) = l.split_once('=') {
                match (k.trim(), v.trim()) {
                    ("Size", v) => tam = v.parse().unwrap_or(0),
                    ("Type", v) => esc = v.eq_ignore_ascii_case("scalable"),
                    ("Scale", v) => escala = v.parse().unwrap_or(1),
                    ("Inherits", v) if sec == "Icon Theme" => cola.extend(v.split(',').map(|s| s.trim().to_string())),
                    _ => {}
                }
            }
        }
        cierra(&sec, tam, esc, escala);
        // solo interesan las apps y poco más; los símbolos de una tinta, no
        dirs.retain(|d| !d.0.contains("symbolic") && !d.0.contains("animations"));
        dirs.sort_by_key(|d| !d.0.contains("app"));
        for b in &bases { if b.join(&n).is_dir() { out.push((b.join(&n), dirs.clone())); } }
    }
    out
}

pub fn svg(d: &[u8], t: u32, dir: Option<&FsPath>) -> Option<Pixmap> {
    let o = usvg::Options { resources_dir: dir.map(|d| d.to_path_buf()), ..Default::default() };
    let a = usvg::Tree::from_data(d, &o).ok()?;
    let s = a.size();
    let e = t as f32 / s.width().max(s.height());
    let mut p = Pixmap::new(((s.width() * e).round() as u32).max(1), ((s.height() * e).round() as u32).max(1))?;
    resvg::render(&a, Transform::from_scale(e, e), &mut p.as_mut());
    Some(p)
}
pub fn abre(r: &FsPath, t: u32) -> Option<Pixmap> {
    let d = fs::read(r).ok()?;
    let e = r.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if e == "svg" || e == "svgz" || d.starts_with(b"<svg") || d.starts_with(b"<?xml") { return svg(&d, t, r.parent()); }
    let i = image::load_from_memory(&d).ok()?;
    let i = if i.width().max(i.height()) > t { i.resize(t, t, image::imageops::FilterType::Triangle) } else { i }.to_rgba8();
    let mut p = Pixmap::new(i.width(), i.height())?;
    for (o, c) in p.pixels_mut().iter_mut().zip(i.pixels()) { *o = ColorU8::from_rgba(c[0], c[1], c[2], c[3]).premultiply(); }
    Some(p)
}
pub fn pega(p: &mut Pixmap, m: &Pixmap, x: f32, y: f32, e: f32, a: f32) {
    if e == 1.0 && (x.fract() == 0.0 && y.fract() == 0.0) {
        // sin escalar es solo copiar filas
        let (x, y, w, h, mw) = (x as i32, y as i32, p.width() as i32, p.height() as i32, m.width() as i32);
        let (x0, x1) = (x.max(0), (x + mw).min(w));
        if x0 >= x1 { return; }
        let (s, d) = (m.pixels(), p.pixels_mut());
        for f in y.max(0)..(y + m.height() as i32).min(h) {
            let (o, i) = ((f * w) as usize, ((f - y) * mw - x) as isize);
            fila(&mut d[o + x0 as usize..o + x1 as usize], &s[(i + x0 as isize) as usize..(i + x1 as isize) as usize], (a.min(1.0) * 256.0) as u32);
        }
        return;
    }
    if a <= 0.003 { return; }
    let q = PixmapPaint { opacity: a.min(1.0), quality: if e == 1.0 && x.fract() == 0.0 { FilterQuality::Nearest } else { FilterQuality::Bilinear }, ..Default::default() };
    p.draw_pixmap(0, 0, m.as_ref(), &q, Transform::from_row(e, 0.0, 0.0, e, x, y), None);
}
/// Imagen recortada con esquinas redondas
pub fn foto(p: &mut Pixmap, m: &Pixmap, r: R, radio: f32, a: f32) {
    // llena el rectángulo sin deformar, con esquinas redondas. Hecho a mano: el carrusel de fondos lo usa en cada cuadro
    let (mw, mh) = (m.width() as i32, m.height() as i32);
    if mw < 2 || mh < 2 || r.w < 1.0 || r.h < 1.0 || a <= 0.004 { return; }
    let (w, h) = (p.width() as i32, p.height() as i32);
    let e = (mw as f32 / r.w).min(mh as f32 / r.h);
    let (sx, sy) = ((mw as f32 - r.w * e) / 2.0, (mh as f32 - r.h * e) / 2.0);
    let q = radio.min(r.w / 2.0).min(r.h / 2.0);
    let k = a.min(1.0);
    let (s, d) = (m.pixels(), p.pixels_mut());
    let (tx, ty) = ((mw - 1) as f32 - 0.004, (mh - 1) as f32 - 0.004);
    for y in (r.y.floor() as i32).max(0)..((r.y + r.h).ceil() as i32).min(h) {
        let cy = ((y as f32 + 1.0).min(r.y + r.h) - (y as f32).max(r.y)).clamp(0.0, 1.0); // cuánto de esta fila queda adentro
        let fy = (y as f32 + 0.5).clamp(r.y, r.y + r.h);
        let c = (r.y + q - fy).max(fy - (r.y + r.h - q)).max(0.0);
        let mete = if c > 0.0 { q - (q * q - c * c).max(0.0).sqrt() } else { 0.0 };
        let (x0, x1) = (r.x + mete, r.x + r.w - mete);
        let v = ((fy - r.y) * e + sy - 0.5).clamp(0.0, ty);
        let (vi, vf) = (v as i32, (v.fract() * 256.0) as u32);
        let (f0, f1) = (&s[(vi * mw) as usize..((vi + 1) * mw) as usize], &s[((vi + 1) * mw) as usize..((vi + 2) * mw) as usize]);
        // los cuatro canales van juntos en un u64, en casillas de 16 bits: una cuenta por píxel en vez de cuatro
        let paso = (e * 65536.0) as i64;
        let u0 = ((0.5 - r.x) * e + sx - 0.5) as f64 * 65536.0;
        let fin = (tx * 65536.0) as i64;
        let junta = |p: PremultipliedColorU8| p.red() as u64 | (p.green() as u64) << 16 | (p.blue() as u64) << 32 | (p.alpha() as u64) << 48;
        const M: u64 = 0x00ff_00ff_00ff_00ff;
        let (a0, a1) = ((x0.floor() as i32).max(0), (x1.ceil() as i32).min(w));
        let lleno = (cy * k * 256.0) as u64;
        for x in a0..a1 {
            let u = (u0 as i64 + x as i64 * paso).clamp(0, fin);
            let (ui, uf) = ((u >> 16) as usize, ((u >> 8) & 255) as u64);
            let arr = ((junta(f0[ui]) * (256 - uf) + junta(f0[ui + 1]) * uf) >> 8) & M;
            let aba = ((junta(f1[ui]) * (256 - uf) + junta(f1[ui + 1]) * uf) >> 8) & M;
            let n = ((arr * (256 - vf as u64) + aba * vf as u64) >> 8) & M;
            // el borde redondo solo toca los extremos de la fila
            let g = if x as f32 >= x0 && x as f32 + 1.0 <= x1 { lleno } else { (((x as f32 + 1.0).min(x1) - (x as f32).max(x0)).clamp(0.0, 1.0) * lleno as f32) as u64 };
            let o = &mut d[(y * w + x) as usize];
            let al = ((n >> 48) * g) >> 8;
            let z = if al >= 255 { n } else { (((n * g) >> 8) & M) + (((junta(*o) * (256 - al - (al >> 7))) >> 8) & M) };
            let c = |b: u32| ((z >> b) & 0xffff).min(255) as u8;
            let na = c(48);
            *o = PremultipliedColorU8::from_rgba(c(0).min(na), c(16).min(na), c(32).min(na), na).unwrap_or(*o);
        }
    }
}

/// Pega una capa recortada a la forma redonda (nada se sale del vidrio), con opacidad y desplazamiento
pub fn pega_en(p: &mut Pixmap, m: &Pixmap, r: R, radio: f32, a: f32, dy: i32) {
    if a <= 0.004 { return; }
    let (w, h) = (p.width() as i32, p.height() as i32);
    if m.width() as i32 != w || m.height() as i32 != h { return; }
    let q = radio.min(r.h / 2.0).min(r.w / 2.0) - 1.0;
    let k = (a.min(1.0) * 256.0) as u32;
    let (s, d) = (m.pixels(), p.pixels_mut());
    for y in ((r.y + 1.0) as i32).max(0)..((r.y + r.h - 1.0) as i32).min(h) {
        let ys = y - dy;
        if ys < 0 || ys >= h { continue; }
        let fy = y as f32 + 0.5;
        let e = (r.y + 1.0 + q - fy).max(fy - (r.y + r.h - 1.0 - q)).max(0.0);
        let mete = if e > 0.0 { q - (q * q - e * e).max(0.0).sqrt() } else { 0.0 };
        let (x0, x1) = (((r.x + 1.0 + mete) as i32).max(0), ((r.x + r.w - 1.0 - mete) as i32).min(w));
        if x0 < x1 { fila(&mut d[(y * w + x0) as usize..(y * w + x1) as usize], &s[(ys * w + x0) as usize..(ys * w + x1) as usize], k); }
    }
}
#[inline]
fn fila(d: &mut [PremultipliedColorU8], s: &[PremultipliedColorU8], k: u32) {
    for (o, c) in d.iter_mut().zip(s) {
        let ca = c.alpha() as u32;
        if ca == 0 { continue; }
        if k >= 256 && ca == 255 { *o = *c; continue; }
        let q = 255 - ((ca * k) >> 8);
        let g = |n: u8, v: u8| (((n as u32 * k) >> 8) + v as u32 * q / 255) as u8;
        let al = g(c.alpha(), o.alpha());
        *o = PremultipliedColorU8::from_rgba(g(c.red(), o.red()).min(al), g(c.green(), o.green()).min(al), g(c.blue(), o.blue()).min(al), al).unwrap_or(*o);
    }
}
/// Mueve, escala y funde un cuadro ya dibujado: así abren y cierran todos los paneles, con el vidrio y todo lo de adentro.
/// Corre en cada cuadro de la animación: trabaja con los cuatro canales juntos y salta lo que está vacío.
pub fn transforma(p: &mut Pixmap, m: &Pixmap, cx: f32, cy: f32, e: f32, dy: f32, a: f32) {
    let (w, h) = (p.width() as usize, p.height() as usize);
    if m.width() as usize != w || m.height() as usize != h { return; }
    let k = (a.clamp(0.0, 1.0) * 256.0) as u32;
    let (s, d) = (m.data(), p.data_mut());
    // dos canales por mitad: rojo-azul y verde-alfa
    const M: u32 = 0x00ff_00ff;
    let en = |c: &[u8]| u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
    let atenua = |v: u32| ((((v & M) * k) >> 8) & M) | ((((v >> 8) & M) * k) & !M);
    let ancho = w * 4;
    // menos de medio píxel en la orilla no se nota: ya es copiar filas
    if (e - 1.0).abs() * (w.max(h) as f32) < 1.6 {
        let dy = dy.round() as isize;
        for (y, f) in d.chunks_exact_mut(ancho).enumerate() {
            let ys = y as isize - dy;
            if ys < 0 || ys >= h as isize { f.fill(0); continue; }
            let o = &s[ys as usize * ancho..(ys as usize + 1) * ancho];
            if k >= 256 { f.copy_from_slice(o); } else { for (f, o) in f.chunks_exact_mut(4).zip(o.chunks_exact(4)) { f.copy_from_slice(&atenua(en(o)).to_le_bytes()); } }
        }
        return;
    }
    // la escala es la misma en todas las filas: de qué píxel sale cada columna se calcula una vez
    let cols: Vec<(u32, u32)> = (0..w).map(|x| { let u = ((x as f32 + 0.5 - cx) / e + cx - 0.5).clamp(0.0, (w - 1) as f32 - 0.01); (u as u32 * 4, (u.fract() * 256.0) as u32) }).collect();
    let mezcla = |a: u32, b: u32, t: u32| { let q = 256 - t; ((((a & M) * q + (b & M) * t) >> 8) & M) | (((a >> 8) & M) * q + ((b >> 8) & M) * t) & !M };
    let mut fila = vec![0u8; ancho];
    for (y, f) in d.chunks_exact_mut(ancho).enumerate() {
        let v = (y as f32 + 0.5 - dy - cy) / e + cy - 0.5;
        if v < 0.0 || v >= (h - 1) as f32 { f.fill(0); continue; }
        let (vi, vf) = (v as usize, (v.fract() * 256.0) as u32);
        let (a0, a1) = (&s[vi * ancho..(vi + 1) * ancho], &s[(vi + 1) * ancho..(vi + 2) * ancho]);
        // primero entre filas (el compilador lo hace de a varios píxeles) y después entre columnas
        for ((o, a), b) in fila.chunks_exact_mut(4).zip(a0.chunks_exact(4)).zip(a1.chunks_exact(4)) { o.copy_from_slice(&atenua(mezcla(en(a), en(b), vf)).to_le_bytes()); }
        for (o, (i, t)) in f.chunks_exact_mut(4).zip(&cols) {
            let i = *i as usize;
            let g = &fila[i..i + 8];
            o.copy_from_slice(&mezcla(en(&g[..4]), en(&g[4..]), *t).to_le_bytes());
        }
    }
}
