//! Los cursores de vidrio: se dibujan aquí (SVG a píxeles) y se guardan en el formato Xcursor que usan Wayfire, GTK y XWayland.
use std::{f32::consts::TAU, fs, os::unix::fs::symlink, path::{Path, PathBuf}};

/// Un juego de cursores: con qué vidrio y con qué forma
struct Juego { id: &'static str, nombre: &'static str, nota: &'static str, /* arriba, abajo */ vidrio: [(&'static str, f32); 2], filo: (&'static str, &'static str), linea: &'static str, contorno: (&'static str, f32), forma: Forma }
#[derive(Clone, Copy, PartialEq)]
enum Forma { Flecha, Gota, Minima }
const JUEGOS: [Juego; 12] = [
    Juego { id: "Cristal", nombre: "Cristal", nota: "Vidrio claro", vidrio: [("#FFFFFF", 0.62), ("#DCEBF5", 0.20)], filo: ("#FFFFFF", "#E8F2F8"), linea: "#FFFFFF", contorno: ("#0B1218", 0.62), forma: Forma::Flecha },
    Juego { id: "Cristal-Noche", nombre: "Cristal Noche", nota: "Vidrio ahumado", vidrio: [("#3A4350", 0.80), ("#0A0E13", 0.72)], filo: ("#FFFFFF", "#8E9AA8"), linea: "#F4F7FA", contorno: ("#05080B", 0.70), forma: Forma::Flecha },
    Juego { id: "Cristal-Aqua", nombre: "Cristal Aqua", nota: "Vidrio de agua", vidrio: [("#B8FFF5", 0.82), ("#17B8C4", 0.48)], filo: ("#F2FFFD", "#A8F5EC"), linea: "#B4FFF4", contorno: ("#03262B", 0.68), forma: Forma::Flecha },
    Juego { id: "Cristal-Minimo", nombre: "Cristal Mínimo", nota: "Solo el filo", vidrio: [("#FFFFFF", 0.24), ("#FFFFFF", 0.06)], filo: ("#FFFFFF", "#FFFFFF"), linea: "#FFFFFF", contorno: ("#0B1218", 0.55), forma: Forma::Minima },
    Juego { id: "Cristal-Gota", nombre: "Cristal Gota", nota: "Una gota que apunta", vidrio: [("#FFFFFF", 0.70), ("#A9D8FF", 0.30)], filo: ("#FFFFFF", "#DDF0FF"), linea: "#FFFFFF", contorno: ("#0A1520", 0.60), forma: Forma::Gota },
    Juego { id: "Cristal-Lavanda", nombre: "Cristal Lavanda", nota: "Vidrio violeta", vidrio: [("#EBDFFF", 0.84), ("#8A5BF0", 0.52)], filo: ("#FBF7FF", "#D3BEFF"), linea: "#E6D8FF", contorno: ("#1A0F33", 0.66), forma: Forma::Flecha },
    Juego { id: "Cristal-Brasa", nombre: "Cristal Brasa", nota: "Vidrio ámbar y coral", vidrio: [("#FFE6C2", 0.86), ("#FF6B52", 0.56)], filo: ("#FFF8EE", "#FFC7A8"), linea: "#FFE1C0", contorno: ("#2E0F08", 0.66), forma: Forma::Flecha },
    Juego { id: "Cristal-Carbon", nombre: "Cristal Carbón", nota: "Negro con filo blanco", vidrio: [("#1C1C1E", 0.94), ("#000000", 0.90)], filo: ("#FFFFFF", "#C8C8CC"), linea: "#FFFFFF", contorno: ("#000000", 0.75), forma: Forma::Flecha },
    Juego { id: "Cristal-Quasar", nombre: "Cristal Quásar", nota: "Gota negra con luz fría", vidrio: [("#22303C", 0.90), ("#020406", 0.88)], filo: ("#E6F5FF", "#8CCBFF"), linea: "#DDF1FF", contorno: ("#01060A", 0.75), forma: Forma::Gota },
    Juego { id: "Cristal-Menta", nombre: "Cristal Menta", nota: "Vidrio verde suave", vidrio: [("#E2FFF0", 0.86), ("#4FCF9A", 0.52)], filo: ("#F7FFFB", "#BDF5DA"), linea: "#CDFBE4", contorno: ("#04261A", 0.66), forma: Forma::Flecha },
    Juego { id: "Cristal-Rosa", nombre: "Cristal Rosa", nota: "Gota rosada", vidrio: [("#FFEAF3", 0.86), ("#FF7FB0", 0.50)], filo: ("#FFF7FB", "#FFC9DF"), linea: "#FFDCEA", contorno: ("#2E0817", 0.64), forma: Forma::Gota },
    Juego { id: "Cristal-Trazo", nombre: "Cristal Trazo", nota: "Mínimo y negro", vidrio: [("#101012", 0.86), ("#000000", 0.80)], filo: ("#FFFFFF", "#FFFFFF"), linea: "#FFFFFF", contorno: ("#000000", 0.60), forma: Forma::Minima },
];
const TAMANOS: [u32; 5] = [16, 24, 32, 48, 64];
const CUADROS: usize = 18;

// Todo se dibuja en una hoja de 32 × 32
const FLECHA: &str = "M5.500 4.200L24.800 16.200C25.900 16.900 25.600 18.500 24.300 18.700L16.700 19.900L12.700 26.700C12 27.900 10.300 27.600 10 26.300L4 5.500C3.700 4.400 4.600 3.600 5.500 4.200Z";
const MINIMA: &str = "M5 5L20.500 14L13.400 15.700L9.800 22Z";
const GOTA: &str = "M4.300 4.300C10 4.800 15.500 6.300 19.600 9.900A8.300 8.300 0 1 1 9.900 19.600C6.300 15.500 4.800 10 4.300 4.300Z";
const MANO: &str = "M11 16.300V6.400a2.450 2.450 0 0 1 4.900 0V12.300c.5-.7 1.300-1.100 2.100-1.100 1.200 0 2.100.8 2.300 1.800.4-.5 1.100-.8 1.800-.8 1.200 0 2.100.9 2.300 2 .3-.2.800-.4 1.300-.4 1.300 0 2.300 1 2.300 2.300V20.500a7.700 7.700 0 0 1-7.700 7.700h-2.700c-2.200 0-4.200-1-5.600-2.700L7 19.600c-.8-1-.7-2.400.2-3.200.9-.8 2.200-.8 3.100 0z";
const ABIERTA: &str = "M8.200 16.500V9.600a2 2 0 0 1 4 0V7.200a2.100 2.100 0 0 1 4.200 0V6.800a2.100 2.100 0 0 1 4.200 0V9a2 2 0 0 1 4 0V19.500a8.300 8.300 0 0 1-8.300 8.300h-1.600c-2.600 0-5-1.200-6.600-3.300L4.300 19.700c-.7-.9-.6-2.200.3-2.900.8-.7 2-.7 2.800 0z";
const PUNO: &str = "M8.400 16V13.700a2.050 2.050 0 0 1 4.100-.6 2.100 2.100 0 0 1 4.100-.5 2.100 2.100 0 0 1 4.100.5 2 2 0 0 1 3.900.9V19.900a7.700 7.700 0 0 1-7.700 7.700h-2a7.700 7.700 0 0 1-7.700-7.700V17.500c0-.7.500-1.300 1.200-1.500z";
const TEXTO: &str = "M12.500 6.500c1.800 0 3 .6 3.500 1.700.5-1.100 1.700-1.700 3.500-1.700M16 8.200v15.600M12.500 25.500c1.800 0 3-.6 3.500-1.700.5 1.100 1.700 1.700 3.500 1.700";
const DOBLE: &str = "M6.500 16h19M10.500 11.500L6 16l4.500 4.500M21.500 11.500L26 16l-4.500 4.500";
const PARTE: &str = "M13 8v16M19 8v16M9.500 12.500L6 16l3.500 3.500M22.500 12.500L26 16l-3.500 3.500";
const MUEVE: &str = "M16 5.500v21M5.500 16h21M12.700 8.800L16 5.500l3.300 3.300M12.700 23.200L16 26.500l3.300-3.300M8.800 12.700L5.500 16l3.300 3.300M23.200 12.700L26.500 16l-3.300 3.300";
const CRUZ: &str = "M16 5v8M16 19v8M5 16h8M19 16h8M16 16h.01";

enum Dib { Cuerpo(&'static str), Trazo(String, f32), /* giro */ Aro(f32), Insignia(&'static str) }
/// nombre, punto que toca, dibujo, otros nombres del mismo
type Pieza = (&'static str, (f32, f32), fn(&Juego, f32) -> Vec<Dib>, &'static [&'static str]);
fn puntero(j: &Juego) -> Dib { Dib::Cuerpo(match j.forma { Forma::Flecha => FLECHA, Forma::Gota => GOTA, Forma::Minima => MINIMA }) }
fn gira(p: &str, _g: u8) -> Dib { Dib::Trazo(p.to_string(), _g as f32 * 45.0) }
fn piezas() -> Vec<Pieza> { vec![
    ("default", (4.5, 4.5), |j, _| vec![puntero(j)], &["left_ptr", "arrow", "top_left_arrow", "left-arrow"]),
    ("pointer", (13.4, 4.5), |_, _| vec![Dib::Cuerpo(MANO)], &["hand2", "hand1", "hand", "pointing_hand", "openhand_pointer"]),
    ("text", (16.0, 16.0), |_, _| vec![gira(TEXTO, 0)], &["xterm", "ibeam"]),
    ("vertical-text", (16.0, 16.0), |_, _| vec![gira(TEXTO, 2)], &[]),
    ("wait", (16.0, 16.0), |_, k| vec![Dib::Aro(k)], &["watch"]),
    ("progress", (4.5, 4.5), |j, k| vec![puntero(j), Dib::Aro(k)], &["left_ptr_watch", "half-busy"]),
    ("grab", (16.0, 16.0), |_, _| vec![Dib::Cuerpo(ABIERTA)], &["openhand", "dnd-ask"]),
    ("grabbing", (16.0, 16.0), |_, _| vec![Dib::Cuerpo(PUNO)], &["closedhand", "dnd-move", "dnd-none"]),
    ("move", (16.0, 16.0), |_, _| vec![gira(MUEVE, 0)], &["all-scroll", "fleur", "size_all"]),
    ("crosshair", (16.0, 16.0), |_, _| vec![gira(CRUZ, 0)], &["cross", "tcross", "cross_reverse", "color-picker"]),
    ("cell", (16.0, 16.0), |_, _| vec![gira("M16 7.500v17M7.500 16h17", 0)], &["plus"]),
    ("ew-resize", (16.0, 16.0), |_, _| vec![gira(DOBLE, 0)], &["e-resize", "w-resize", "size_hor", "left_side", "right_side", "sb_h_double_arrow", "h_double_arrow"]),
    ("ns-resize", (16.0, 16.0), |_, _| vec![gira(DOBLE, 2)], &["n-resize", "s-resize", "size_ver", "top_side", "bottom_side", "sb_v_double_arrow", "v_double_arrow", "double_arrow"]),
    ("nwse-resize", (16.0, 16.0), |_, _| vec![gira(DOBLE, 1)], &["nw-resize", "se-resize", "size_fdiag", "top_left_corner", "bottom_right_corner", "bd_double_arrow"]),
    ("nesw-resize", (16.0, 16.0), |_, _| vec![gira(DOBLE, 3)], &["ne-resize", "sw-resize", "size_bdiag", "top_right_corner", "bottom_left_corner", "fd_double_arrow"]),
    ("col-resize", (16.0, 16.0), |_, _| vec![gira(PARTE, 0)], &["split_h"]),
    ("row-resize", (16.0, 16.0), |_, _| vec![gira(PARTE, 2)], &["split_v"]),
    ("not-allowed", (16.0, 16.0), |_, _| vec![gira("M16 6.500a9.500 9.500 0 1 0 0 19 9.500 9.500 0 0 0 0-19zM9.500 9.500l13 13", 0)], &["no-drop", "crossed_circle", "forbidden", "circle", "dnd-no-drop"]),
    ("help", (4.5, 4.5), |j, _| vec![puntero(j), Dib::Insignia("M21.800 20.600a2.300 2.300 0 1 1 3.300 2.100c-.8.4-1 .8-1 1.500M24.100 26.700h.01")], &["question_arrow", "whats_this", "left_ptr_help"]),
    ("copy", (4.5, 4.5), |j, _| vec![puntero(j), Dib::Insignia("M24 20.500v7M20.500 24h7")], &["dnd-copy"]),
    ("alias", (4.5, 4.5), |j, _| vec![puntero(j), Dib::Insignia("M21 27l6-6M22.500 21h4.500v4.500")], &["link", "dnd-link"]),
    ("context-menu", (4.5, 4.5), |j, _| vec![puntero(j), Dib::Insignia("M21 22h6M21 24.500h6M21 27h4")], &[]),
    ("zoom-in", (14.0, 14.0), |_, _| vec![gira("M14 6.500a7.500 7.500 0 1 0 0 15 7.500 7.500 0 0 0 0-15zM19.500 19.500l6 6M14 11v6M11 14h6", 0)], &["zoom"]),
    ("zoom-out", (14.0, 14.0), |_, _| vec![gira("M14 6.500a7.500 7.500 0 1 0 0 15 7.500 7.500 0 0 0 0-15zM19.500 19.500l6 6M11 14h6", 0)], &[]),
    ("up-arrow", (16.0, 5.5), |_, _| vec![gira("M16 6v20M10.500 11.500L16 6l5.500 5.500", 0)], &["center_ptr", "sb_up_arrow"]),
] }

fn svg(j: &Juego, v: &[Dib], t: u32) -> String {
    // en chico el filo se engrosa un poco: a 16 píxeles una línea fina se pierde
    let g = if t <= 16 { 1.28 } else if t <= 24 { 1.12 } else { 1.0 };
    let fino = j.forma == Forma::Minima;
    let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><defs>
<linearGradient id="v" x1="0" y1="0" x2=".75" y2="1"><stop offset="0" stop-color="{}" stop-opacity="{}"/><stop offset="1" stop-color="{}" stop-opacity="{}"/></linearGradient>
<linearGradient id="f" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{}"/><stop offset=".5" stop-color="{}" stop-opacity=".78"/><stop offset="1" stop-color="{}"/></linearGradient>
<filter id="s" x="-40%" y="-40%" width="180%" height="190%"><feGaussianBlur stdDeviation="1.300"/></filter></defs>
<g stroke-linejoin="round" stroke-linecap="round" fill="none">"##, j.vidrio[0].0, j.vidrio[0].1, j.vidrio[1].0, j.vidrio[1].1, j.filo.0, j.filo.1, j.filo.0);
    let (cc, ca) = j.contorno;
    let trazo = |s: &mut String, p: &str, tr: &str, a: f32| {
        s.push_str(&format!(r##"<g transform="{tr}"><path d="{p}" stroke="#000" stroke-opacity=".34" stroke-width="{0}" filter="url(#s)" transform="translate(0 .9)"/><path d="{p}" stroke="{cc}" stroke-opacity="{ca}" stroke-width="{0}"/><path d="{p}" stroke="{1}" stroke-width="{2}"/></g>"##, (a + 2.1) * g, j.linea, a * g));
    };
    let hay = v.len() > 1;
    for d in v { match d {
        Dib::Cuerpo(p) => {
            let e = if hay { r#"transform="scale(.86)""# } else { "" };
            let (b, f) = if fino { (3.6, 1.7) } else { (3.7, 1.75) };
            s.push_str(&format!(r##"<g {e}><path d="{p}" stroke="#000" stroke-width="3.400" opacity=".42" filter="url(#s)" transform="translate(0 1.100)"/><path d="{p}" stroke="{cc}" stroke-opacity="{ca}" stroke-width="{}"/><path d="{p}" fill="url(#v)"/><path d="{p}" stroke="url(#f)" stroke-width="{}"/></g>"##, b * g, f * g));
        }
        Dib::Trazo(p, r) => trazo(&mut s, p, &format!("rotate({r} 16 16)"), if fino { 1.6 } else { 2.0 }),
        Dib::Insignia(p) => trazo(&mut s, p, "", 1.7),
        Dib::Aro(k) => {
            // un aro de vidrio con una luz que da la vuelta
            let (x, y, r, a) = if hay { (23.2, 23.2, 5.2, 2.2) } else { (16.0, 16.0, 9.2, 3.2) };
            let en = |t: f32| (x + r * (t * TAU).cos(), y + r * (t * TAU).sin());
            let (p, q) = (en(*k - 0.25), en(*k + 0.09));
            s.push_str(&format!(r##"<circle cx="{x}" cy="{y}" r="{r}" stroke="#000" stroke-opacity=".3" stroke-width="{0}" filter="url(#s)"/><circle cx="{x}" cy="{y}" r="{r}" stroke="{cc}" stroke-opacity="{ca}" stroke-width="{0}"/><circle cx="{x}" cy="{y}" r="{r}" stroke="{1}" stroke-opacity=".34" stroke-width="{a}"/><path d="M{2} {3}A{r} {r} 0 0 1 {4} {5}" stroke="{1}" stroke-width="{a}"/>"##, a + 2.0, j.linea, p.0, p.1, q.0, q.1));
        }
    } }
    s.push_str("</g></svg>");
    s
}
/// Escribe un Xcursor: una tabla con todos los tamaños y, si se mueve, todos los cuadros
fn xcursor(v: &[(u32, u32, u32, u32, resvg::tiny_skia::Pixmap)]) -> Vec<u8> {
    let mut o = vec![];
    let n = |o: &mut Vec<u8>, x: u32| o.extend(x.to_le_bytes());
    o.extend(b"Xcur");
    for x in [16, 0x10000, v.len() as u32] { n(&mut o, x); }
    let mut pos = 16 + 12 * v.len() as u32;
    for (t, _, _, _, p) in v { for x in [0xfffd0002, *t, pos] { n(&mut o, x); } pos += 36 + p.width() * p.height() * 4; }
    for (t, x, y, ms, p) in v {
        for k in [36, 0xfffd0002, *t, 1, p.width(), p.height(), *x, *y, *ms] { n(&mut o, k); }
        for c in p.data().chunks_exact(4) { o.extend([c[2], c[1], c[0], c[3]]); } // ya viene con el alfa aplicado, como pide el formato
    }
    o
}
/// Deja los siete juegos en ~/.local/share/icons
pub fn pon(dir: &Path) -> Result<(), String> {
    let e = |x: std::io::Error| x.to_string();
    std::thread::scope(|s| JUEGOS.iter().map(|j| s.spawn(move || -> Result<(), String> {
        let nuevo = dir.join(format!(".{}.nuevo", j.id));
        let _ = fs::remove_dir_all(&nuevo);
        fs::create_dir_all(nuevo.join("cursors")).map_err(e)?;
        fs::write(nuevo.join("index.theme"), format!("[Icon Theme]\nName={}\nComment={}\nInherits=Adwaita\nX-Cristal=true\n", j.nombre, j.nota)).map_err(e)?;
        for (n, h, f, otros) in piezas() {
            let cuadros = if matches!(n, "wait" | "progress") { CUADROS } else { 1 };
            let mut v = vec![];
            for t in TAMANOS { if cuadros > 1 && t > 48 { continue; } for k in 0..cuadros {
                let p = crate::pinta::svg(svg(j, &f(j, k as f32 / cuadros as f32), t).as_bytes(), t, None).ok_or("no pude dibujar un cursor")?;
                let z = t as f32 / 32.0;
                v.push((t, (h.0 * z) as u32, (h.1 * z) as u32, if cuadros > 1 { 45 } else { 0 }, p));
            } }
            let c = nuevo.join("cursors");
            fs::write(c.join(n), xcursor(&v)).map_err(e)?;
            for o in otros { let _ = symlink(n, c.join(o)); }
        }
        let fin = dir.join(j.id);
        let _ = fs::remove_dir_all(&fin);
        fs::rename(&nuevo, &fin).map_err(e)
    })).collect::<Vec<_>>().into_iter().try_for_each(|h| h.join().map_err(|_| "se cayó dibujando cursores".to_string())?))
}
pub fn quita(dir: &Path) { for j in &JUEGOS { let p: PathBuf = dir.join(j.id); if fs::read_to_string(p.join("index.theme")).is_ok_and(|s| s.contains("X-Cristal=true")) { let _ = fs::remove_dir_all(p); } } }
