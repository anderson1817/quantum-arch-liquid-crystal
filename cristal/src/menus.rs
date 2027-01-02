//! Los otros estilos del menú de inicio: tarjeta, clásico, pantalla completa, buscador, lateral y superior.
//! Todos comparten lo mismo: un «plano» dice dónde va cada app, y de ahí salen el dibujo, el teclado y el desplazamiento.
use crate::{modelo::*, paneles::*, piezas::*, pinta::*};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Estilo { Pulsar, Tarjeta, Clasico, Completo, Buscador, Lateral, Superior }
impl Estilo {
    pub fn de(s: &str) -> Estilo { match s { "quantum" => Estilo::Tarjeta, "windows" => Estilo::Clasico, "full" => Estilo::Completo, "spotlight" => Estilo::Buscador, "side" => Estilo::Lateral, "top" => Estilo::Superior, _ => Estilo::Pulsar } }
}
pub struct Cosa<'a> { pub id: &'a str, nombre: &'a str, icono: &'a str, sub: String, r: R, fila: bool, fija: bool, abierta: bool, /* tarjeta ancha con su detalle */ ancha: bool }
pub struct Plano<'a> { pub v: Vec<Cosa<'a>>, tit: Vec<(String, f32, f32, bool)>, alto: f32 }

pub fn lugar(e: Estilo, w: f32, h: f32, abajo: f32, d: &Datos, m: &Mem) -> R {
    let hay = abajo - 62.0; // de debajo de la barra al dock
    let centro = |l: f32| ((w - l) / 2.0).round();
    match e {
        Estilo::Pulsar => { let a = (hay - 4.0).clamp(330.0, 548.0).round(); let l = 680f32.min(w - 24.0); R::new(centro(l), (abajo - 4.0 - a).round(), l, a) }
        Estilo::Tarjeta => { let a = hay.clamp(330.0, 640.0).round(); let l = 720f32.min(w - 24.0); R::new(centro(l), (abajo - a).round(), l, a) }
        Estilo::Clasico => { let a = hay.clamp(330.0, 620.0).round(); R::new(12.0, (abajo - a).round(), 680f32.min(w - 24.0), a) }
        Estilo::Completo => R::new(12.0, 62.0, w - 24.0, hay.max(330.0).round()),
        Estilo::Lateral => R::new(12.0, 62.0, 400f32.min(w - 24.0), hay.max(330.0).round()),
        Estilo::Superior => { let l = 1180f32.min(w - 24.0); R::new(centro(l), 62.0, l, (h * 0.55).min(470.0).min(hay).round()) }
        Estilo::Buscador => {
            let n = if m.busca.is_empty() { 0 } else { hallados(d, &m.busca).len().clamp(1, 7) };
            let a = if n == 0 { 74.0 + 118.0 } else { 74.0 + n as f32 * 50.0 + 12.0 };
            R::new(centro(660f32.min(w - 24.0)), (h * 0.2).round(), 660f32.min(w - 24.0), a.min(h * 0.7).round())
        }
    }
}
/// Dónde va lo que se desplaza y dónde lo fijo
fn zonas(e: Estilo, r: R, busca: bool) -> (R, R) {
    let nada = R::new(r.x, r.y, 0.0, 0.0);
    match e {
        Estilo::Clasico => {
            let (x, w, a) = (r.x + 82.0, r.w - 82.0 - 14.0, r.h - 14.0 - 74.0);
            if busca { (R::new(x, r.y + 14.0, w, a), nada) } else { (R::new(x, r.y + 14.0, 262.0, a), R::new(x + 276.0, r.y + 14.0, w - 276.0, a)) }
        }
        Estilo::Pulsar => { let y = if busca { 76.0 } else { 116.0 }; (R::new(r.x + 84.0, r.y + y, r.w - 98.0, r.h - y - 14.0), nada) }
        Estilo::Tarjeta => (R::new(r.x + 16.0, r.y + 72.0, r.w - 32.0, r.h - 72.0 - 62.0), nada),
        Estilo::Completo => { let l = (r.w - 80.0).min(1160.0); (R::new((r.cx() - l / 2.0).round(), r.y + 86.0, l, r.h - 100.0), nada) }
        Estilo::Lateral => (R::new(r.x + 14.0, r.y + 122.0, r.w - 28.0, r.h - 122.0 - 62.0), nada),
        Estilo::Superior => (R::new(r.x + 16.0, r.y + 72.0, r.w - 32.0, r.h - 86.0), nada),
        _ => (R::new(r.x + 12.0, r.y + 70.0, r.w - 24.0, r.h - 80.0), nada),
    }
}
fn fijadas<'a>(d: &Datos<'a>, n: usize) -> Vec<Cosa<'a>> {
    // las de tu barra primero, después lo que más usas
    let mut v: Vec<Cosa> = vec![];
    let nulo = R::new(0.0, 0.0, 0.0, 0.0);
    for a in d.dock.apps.iter().filter(|a| a.pinned && a.entry) { v.push(Cosa { id: &a.id, nombre: &a.name, icono: &a.icon, sub: String::new(), r: nulo, fila: false, fija: false, abierta: !a.wins.is_empty(), ancha: false }); }
    for f in inicio(d) { if !v.iter().any(|x| x.id == f.id || normal(x.nombre) == normal(f.nombre)) { v.push(Cosa { id: f.id, nombre: f.nombre, icono: f.icono, sub: String::new(), r: nulo, fila: false, fija: false, abierta: f.abierta, ancha: false }); } }
    v.truncate(n);
    v
}
pub fn plano<'a>(e: Estilo, r: R, d: &Datos<'a>, m: &Mem) -> Plano<'a> {
    let busca = !m.busca.trim().is_empty();
    let (z, f) = zonas(e, r, busca);
    let mut p = Plano { v: vec![], tit: vec![], alto: 0.0 };
    let abierta = |id: &str| d.dock.apps.iter().any(|x| x.id == id && !x.wins.is_empty());
    let todas = hallados(d, &m.busca);
    let app = |a: &'a Entrada, r: R, fila: bool| Cosa { id: &a.id, nombre: &a.name, icono: &a.icon, sub: a.sub.clone(), r, fila, fija: false, abierta: abierta(&a.id), ancha: false };
    let mut y = 0.0;
    let rejilla = |p: &mut Plano<'a>, v: Vec<Cosa<'a>>, y: &mut f32, n: usize, alto: f32, an: f32, x0: f32, fija: bool| {
        let c = v.len();
        for (i, mut o) in v.into_iter().enumerate() { o.r = R::new(x0 + (i % n) as f32 * an, *y + (i / n) as f32 * alto, an, alto); o.fija = fija; p.v.push(o); }
        *y += c.div_ceil(n) as f32 * alto;
    };
    match e {
        // en lista
        _ if busca && matches!(e, Estilo::Pulsar | Estilo::Buscador | Estilo::Clasico | Estilo::Lateral) => {
            let h = if e == Estilo::Buscador { 50.0 } else { 48.0 };
            for a in todas { p.v.push(app(a, R::new(0.0, y, z.w - 8.0, h), true)); y += h; }
        }
        Estilo::Pulsar => {
            // arriba lo abierto (o lo último que usaste) y abajo todo, o solo la categoría elegida
            let cat = categorias(d).get(m.cat).copied().unwrap_or("Todo");
            if cat == "Todo" {
                let ab = inicio(d);
                let hay = ab.iter().any(|a| a.abierta);
                let v: Vec<Cosa> = ab.into_iter().filter(|a| a.abierta == hay).take(if hay { 9 } else { 3 })
                    .map(|a| Cosa { id: a.id, nombre: a.nombre, icono: a.icono, sub: a.sub, r: R::new(0.0, 0.0, 0.0, 0.0), fila: false, fija: false, abierta: a.abierta, ancha: true }).collect();
                if !v.is_empty() { p.tit.push((if hay { "Abiertas ahora" } else { "Recientes" }.into(), 6.0, y, false)); y += 28.0; rejilla(&mut p, v, &mut y, 3, 62.0, ((z.w - 8.0) / 3.0).floor(), 0.0, false); y += 8.0; }
                p.tit.push(("Todas las aplicaciones".into(), 6.0, y, false)); y += 28.0;
            }
            let v: Vec<Cosa> = todas.into_iter().filter(|a| cat == "Todo" || a.cat == cat).map(|a| app(a, R::new(0.0, 0.0, 0.0, 0.0), false)).collect();
            let n = ((z.w / 92.0) as usize).clamp(4, 7);
            rejilla(&mut p, v, &mut y, n, 96.0, ((z.w - 8.0) / n as f32).floor(), 0.0, false);
        }
        Estilo::Buscador => { let v = fijadas(d, 7); let n = v.len().max(1); let an = (z.w / 7.0).floor(); rejilla(&mut p, v, &mut y, 7, 104.0, an, ((z.w - n as f32 * an) / 2.0).round(), false); y = 0.0; }
        Estilo::Clasico | Estilo::Lateral => {
            if e == Estilo::Lateral {
                let v = fijadas(d, 4);
                if !v.is_empty() { p.tit.push(("Recientes".into(), 8.0, y, false)); y += 28.0; rejilla(&mut p, v, &mut y, 4, 92.0, (z.w - 8.0) / 4.0, 0.0, false); y += 6.0; }
            }
            let mut l = ' ';
            for a in todas {
                if letra(&a.norm) != l { l = letra(&a.norm); p.tit.push((l.to_string(), 12.0, y, false)); y += 28.0; }
                p.v.push(app(a, R::new(0.0, y, z.w - 8.0, 44.0), true)); y += 44.0;
            }
            if e == Estilo::Clasico {
                let mut fy = 30.0;
                p.tit.push(("Fijadas y recientes".into(), 6.0, 2.0, true));
                let n = (((f.h - 30.0) / 100.0) as usize).max(1) * 3;
                rejilla(&mut p, fijadas(d, n), &mut fy, 3, 100.0, (f.w / 3.0).floor(), 0.0, true);
            }
        }
        // en cuadros
        _ => {
            let (n, h) = match e { Estilo::Tarjeta => (6, 98.0), Estilo::Superior => (((z.w / 122.0) as usize).max(4), 98.0), _ => (((z.w / 144.0) as usize).max(4), 124.0) };
            let an = ((z.w - 8.0) / n as f32).floor();
            if !busca {
                let v = fijadas(d, n);
                if !v.is_empty() { p.tit.push(("Recientes".into(), 8.0, y, false)); y += 28.0; rejilla(&mut p, v, &mut y, n, h, an, 0.0, false); y += 6.0; }
                p.tit.push(("Todas las aplicaciones".into(), 8.0, y, false)); y += 28.0;
            }
            rejilla(&mut p, todas.into_iter().map(|a| app(a, R::new(0.0, 0.0, 0.0, 0.0), false)).collect(), &mut y, n, h, an, 0.0, false);
        }
    }
    p.alto = y;
    p
}
const CATEGORIAS: [&str; 7] = ["Todo", "Juegos", "Internet", "Multimedia", "Herramientas", "Sistema", "Otros"];
/// Las categorías que tienen algo
pub fn categorias(d: &Datos) -> Vec<&'static str> { CATEGORIAS.into_iter().filter(|c| *c == "Todo" || d.menu.apps.iter().any(|a| a.cat == *c)).collect() }
fn pestanas(c: &mut Ctx, r: R, d: &Datos, m: &mut Mem) {
    let v = categorias(d);
    m.cat = m.cat.min(v.len() - 1);
    let an: Vec<f32> = v.iter().map(|n| (c.pin.ancho(n, 13.0, 600) + 26.0).ceil()).collect();
    // si no caben todas, se aprietan un poco
    let hueco = ((r.w - an.iter().sum::<f32>()) / v.len() as f32).clamp(-10.0, 4.0);
    let mut x = r.x;
    let (mut px, mut pw) = (x, an[0]);
    for (i, a) in an.iter().enumerate() { if i == m.cat { (px, pw) = (x, *a); } x += a + hueco; }
    let q = R::new(c.mov.a("catx", px, 26.0), r.y, c.mov.a("catw", pw, 26.0), r.h);
    c.carta(q, r.h / 2.0, true);
    let (t, s) = (c.tema.tinta, c.tema.suave);
    let mut x = r.x;
    for (i, n) in v.iter().enumerate() {
        let q = R::new(x, r.y, an[i], r.h);
        c.boton(q, r.h / 2.0, &format!("cat{n}"), 0.0, Acc::Cmd(format!("cat:{i}")));
        centrado(c, n, q.cx(), q.cy(), 13.0, 600, if i == m.cat { t } else { s }, an[i]);
        x += an[i] + hueco;
    }
}

/// A dónde se va desde la elegida: la más cercana en esa dirección
pub fn vecina(p: &Plano, sel: usize, dx: i32, dy: i32) -> usize {
    let Some(a) = p.v.get(sel) else { return 0 };
    // las fijas viven a la derecha de la lista
    let en = |c: &Cosa| (c.r.cx() + if c.fija { 4000.0 } else { 0.0 }, c.r.cy());
    let (ax, ay) = en(a);
    let mut mejor = (f32::MAX, sel);
    for (i, b) in p.v.iter().enumerate() {
        let (bx, by) = en(b);
        let (x, y) = (bx - ax, by - ay);
        let k = if dx != 0 { if x * dx as f32 <= 4.0 || (a.fija == b.fija && y.abs() > 4.0) { continue } x.abs() + y.abs() }
            else { if y * dy as f32 <= 4.0 || a.fija != b.fija { continue } y.abs() * 8.0 + x.abs() };
        if k < mejor.0 { mejor = (k, i); }
    }
    if mejor.1 == sel && dx != 0 && !a.fija && !a.fila { return (sel as i32 + dx).clamp(0, p.v.len() as i32 - 1) as usize; } // sigue en la otra fila
    mejor.1
}
pub fn a_la_vista(p: &Plano, e: Estilo, r: R, m: &mut Mem) {
    let (z, _) = zonas(e, r, !m.busca.trim().is_empty());
    let Some(a) = p.v.get(m.sel).filter(|a| !a.fija) else { return };
    if a.r.y - 30.0 < m.roll { m.roll = (a.r.y - 30.0).max(0.0); } else if a.r.y + a.r.h > m.roll + z.h { m.roll = a.r.y + a.r.h - z.h; }
}

fn cara(c: &mut Ctx, f: R, d: &Datos) {
    let x = d.centro;
    let i = x.fotos.iter().find_map(|p| if std::path::Path::new(p).is_file() { c.pin.imagen(p, 96) } else { None });
    if let Some(i) = i { foto(c.p, &i, f, f.w / 2.0, 1.0); borde(c.p, f, f.w / 2.0, [1.0, 1.0, 1.0, 0.35], 1.0); }
    else { let (a, k) = (c.tema.acento, c.tema.acento_tinta); caja(c.p, f, f.w / 2.0, a); centrado(c, &x.user.chars().take(1).collect::<String>().to_uppercase(), f.cx(), f.cy(), f.w * 0.44, 700, k, 30.0); }
}
/// Archivos, Personalizar, Centro, Vidrio, Ajustes y apagar. Devuelve el nombre del que tiene el mouse encima.
fn accesos(c: &mut Ctx, x1: f32, cy: f32, m: &Mem, vidrio: bool) -> Option<&'static str> {
    let t = c.tema.tinta;
    let mut n = None;
    let v: Vec<_> = [("files", "carpeta", "Archivos"), ("personalize", "pincel", "Personalizar"), ("center", "atomo", "Centro Quantum"), ("glass", "gota", "Vidrio"), ("settings", "ajustes", "Ajustes"), ("power", "apagar", "Energía")].into_iter().filter(|x| vidrio || x.0 != "glass").collect();
    for (i, (id, ic, nom)) in v.iter().enumerate() {
        let q = R::new(x1 - (v.len() - i) as f32 * 42.0 + 4.0, cy - 19.0, 38.0, 38.0);
        let on = *id == "glass" && m.vista == Vista::Vidrio;
        c.carta_boton(q, 19.0, &format!("l{id}"), if on { 1.0 } else { 0.0 }, Acc::Cmd(if *id == "glass" { "l:vidrio".into() } else { format!("lado:{id}") }));
        c.ic(ic, q.cx(), q.cy(), 18.0, t);
        if c.encima(q) { n = Some(*nom); }
    }
    n
}
fn cosa(c: &mut Ctx, o: &Cosa, y0: f32, elegida: bool) {
    let (t, s, a) = (c.tema.tinta, c.tema.suave, c.tema.acento);
    let r = R::new(o.r.x, o.r.y - y0, o.r.w, o.r.h);
    let k = format!("m{}{}{}", o.fija as u8, o.r.y as i32, o.id);
    let ir = Acc::Cmd(format!("abre:{}", o.id));
    if o.fila {
        let q = R::new(r.x, r.y + 1.0, r.w, r.h - 2.0);
        c.boton(q, 18.0, &k, if elegida { 0.13 } else { 0.0 }, ir);
        en_ficha(c, o.icono, o.nombre, R::new(q.x + 7.0, q.cy() - 17.0, 34.0, 34.0), 12.0, 23.0);
        let sub = if o.abierta { "Abierta" } else { &o.sub };
        let sw = if r.w > 340.0 { c.pin.ancho(sub, 12.0, 400).min(q.w * 0.32) } else { 0.0 };
        c.txt(o.nombre, q.x + 50.0, q.cy(), 14.0, 500, t, q.w - 74.0 - sw);
        if sw > 0.0 { c.txt(sub, q.x + q.w - 16.0 - sw, q.cy(), 12.0, 400, s, q.w * 0.32); }
        if o.abierta { caja(c.p, R::new(q.x + q.w - 27.0 - sw + if sw > 0.0 { 0.0 } else { 10.0 }, q.cy() - 3.0, 6.0, 6.0), 3.0, a); }
        return;
    }
    let q = R::new(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0);
    if o.ancha {
        c.carta_boton(q, 18.0, &k, if elegida { 0.55 } else { 0.0 }, ir);
        en_ficha(c, o.icono, o.nombre, R::new(q.x + 9.0, q.cy() - 18.0, 36.0, 36.0), 12.0, 24.0);
        let (x, max) = (q.x + 55.0, q.w - 72.0);
        if o.sub.is_empty() { c.txt(o.nombre, x, q.cy(), 13.5, 600, t, max); }
        else { c.txt(o.nombre, x, q.cy() - 8.5, 13.5, 600, t, max); c.txt(&o.sub, x, q.cy() + 9.0, 12.0, 400, s, max); }
        if o.abierta { caja(c.p, R::new(q.x + q.w - 14.0, q.y + 9.0, 5.0, 5.0), 2.5, a); }
        return;
    }
    c.boton(q, 22.0, &k, if elegida { 0.13 } else if o.fija { 0.065 } else { 0.0 }, ir);
    let g = c.encima(q);
    let e = c.mov.a(&format!("e{k}"), if g { 1.1 } else { 1.0 }, 26.0);
    let t0 = if r.h > 110.0 { 52.0 } else { 40.0 };
    let g = t0 * 1.16 * e;
    en_ficha(c, o.icono, o.nombre, R::new(q.cx() - g / 2.0, q.y + 12.0 + t0 / 2.0 - g / 2.0, g, g), g * 0.33, t0 * 0.76 * e);
    centrado(c, o.nombre, q.cx(), q.y + q.h - 16.0, 12.5, 500, t, q.w - 10.0);
    if o.abierta { caja(c.p, R::new(q.x + q.w - 15.0, q.y + 9.0, 6.0, 6.0), 3.0, a); }
}

pub fn pinta(c: &mut Ctx, e: Estilo, r: R, d: &Datos, m: &mut Mem) {
    let (t, s) = (c.tema.tinta, c.tema.suave);
    let busca = !m.busca.trim().is_empty();
    let vidrio = m.vista == Vista::Vidrio && !busca && matches!(e, Estilo::Pulsar | Estilo::Tarjeta | Estilo::Clasico);
    let nombre = |c: &mut Ctx, n: Option<&str>, x: f32, cy: f32, max: f32| { let u = n.unwrap_or(&d.centro.user).to_string(); c.txt(&u, x, cy, 14.0, 600, t, max); };
    match e {
        Estilo::Pulsar => {
            let l = R::new(r.x + 14.0, r.y + 14.0, 56.0, r.h - 28.0);
            let b = R::new(r.x + 84.0, r.y + 14.0, r.w - 98.0, 46.0);
            let n = lateral(c, l, m);
            buscador(c, b, &m.busca, n.unwrap_or("Buscar aplicaciones"));
            let k = alfa(c.tema.acento, 0.85);
            borde(c.p, b, b.h / 2.0, k, 1.6);
            m.rotulo = "";
            if !busca && !vidrio { pestanas(c, R::new(b.x, r.y + 70.0, b.w, 34.0), d, m); }
        }
        Estilo::Tarjeta => {
            buscador(c, R::new(r.x + 16.0, r.y + 14.0, r.w - 32.0, 46.0), &m.busca, "Buscar aplicaciones");
            let cy = r.y + r.h - 32.0;
            linea_h(c, r.x + 18.0, r.y + r.h - 60.0, r.w - 36.0);
            cara(c, R::new(r.x + 18.0, cy - 18.0, 36.0, 36.0), d);
            let n = accesos(c, r.x + r.w - 14.0, cy, m, true);
            nombre(c, n, r.x + 64.0, cy, 260.0);
        }
        Estilo::Clasico => {
            let l = R::new(r.x + 12.0, r.y + 14.0, 56.0, r.h - 28.0);
            let n = lateral(c, l, m);
            buscador(c, R::new(r.x + 82.0, r.y + r.h - 60.0, r.w - 96.0, 46.0), &m.busca, "Buscar aplicaciones");
            if let (Some(n), false) = (n, vidrio) { m.rotulo = n; } else { m.rotulo = ""; }
        }
        Estilo::Completo => {
            let l = 480f32.min(r.w * 0.5);
            buscador(c, R::new((r.cx() - l / 2.0).round(), r.y + 20.0, l, 50.0), &m.busca, "Buscar aplicaciones");
            cara(c, R::new(r.x + 24.0, r.y + 26.0, 38.0, 38.0), d);
            let n = accesos(c, r.x + r.w - 22.0, r.y + 45.0, m, false);
            nombre(c, n, r.x + 72.0, r.y + 45.0, 200.0);
        }
        Estilo::Superior => {
            buscador(c, R::new(r.x + 16.0, r.y + 14.0, 440f32.min(r.w * 0.45), 46.0), &m.busca, "Buscar aplicaciones");
            let x1 = r.x + r.w - 14.0;
            let n = accesos(c, x1, r.y + 37.0, m, false);
            if let Some(n) = n { let w = c.pin.ancho(n, 14.0, 600); c.txt(n, x1 - 5.0 * 42.0 - 14.0 - w, r.y + 37.0, 14.0, 600, t, 200.0); }
        }
        Estilo::Lateral => {
            cara(c, R::new(r.x + 18.0, r.y + 16.0, 40.0, 40.0), d);
            c.txt(&format!("Hola, {}", d.centro.user), r.x + 70.0, r.y + 27.0, 15.5, 600, t, r.w - 90.0);
            c.txt(&d.centro.bat, r.x + 70.0, r.y + 46.0, 12.0, 400, s, r.w - 90.0);
            buscador(c, R::new(r.x + 14.0, r.y + 68.0, r.w - 28.0, 46.0), &m.busca, "Buscar aplicaciones");
            let cy = r.y + r.h - 32.0;
            linea_h(c, r.x + 18.0, r.y + r.h - 60.0, r.w - 36.0);
            let n = accesos(c, r.x + r.w - 14.0, cy, m, false);
            if let Some(n) = n { c.txt(n, r.x + 22.0, cy, 14.0, 600, t, 140.0); }
        }
        _ => buscador(c, R::new(r.x + 12.0, r.y + 11.0, r.w - 24.0, 52.0), &m.busca, "Buscar aplicaciones"),
    }
    let (z, f) = zonas(e, r, busca);
    if vidrio { let l = if e == Estilo::Clasico { r.w - 96.0 } else { z.w }; let sube = if e == Estilo::Pulsar { 38.0 } else { 0.0 }; return ajuste_vidrio(c, R::new(z.x, z.y + 2.0 - sube, l, z.h + sube), d, m); }
    let p = plano(e, r, d, m);
    m.tope = (p.alto - z.h).max(0.0); m.roll = m.roll.clamp(0.0, m.tope);
    if p.v.is_empty() {
        let q = if busca { format!("Ninguna aplicación coincide con «{}»", m.busca) } else { "Buscando tus aplicaciones…".into() };
        return centrado(c, &q, z.cx(), z.y + (z.h / 2.0).min(60.0), 13.5, 400, s, z.w - 20.0);
    }
    let y0 = c.mov.a("rollm", m.roll, 26.0);
    let (sel, tec, rot) = (m.sel, m.con_teclas && (busca || m.sel > 0), m.rotulo);
    for (z, fija) in [(z, false), (f, true)] {
        if z.w < 1.0 { continue; }
        let y0 = if fija { 0.0 } else { y0 };
        ventana(c, z, |c| {
            for (n, x, y, fj) in &p.tit { let y = y - y0; if *fj == fija && y > -30.0 && y < z.h {
                let letra = n.chars().count() == 1;
                let n = if e == Estilo::Pulsar && letra { continue } else { n };
                let n = if *fj && !rot.is_empty() { rot } else { n };
                c.txt(n, *x, y + 14.0, if letra { 12.0 } else { 14.5 }, if letra { 700 } else { 600 }, if letra { s } else { t }, z.w - 10.0);
            } }
            for (i, o) in p.v.iter().enumerate() { if o.fija == fija && o.r.y - y0 > -o.r.h && o.r.y - y0 < z.h { cosa(c, o, y0, i == sel && tec); } }
        });
    }
    barrita(c, z, m, y0);
}
fn linea_h(c: &mut Ctx, x: f32, y: f32, w: f32) { let k = alfa(c.tema.tinta, 0.10); caja(c.p, R::new(x, y, w, 1.0), 0.0, k); }
