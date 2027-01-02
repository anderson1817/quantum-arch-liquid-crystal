//! La parte de Wayland: superficies, ratón, teclado, ritmo de dibujo y la conversación con Quantum.
use crate::{detras::{self, Para, Toma, Vista as Detras, ESPERA}, instala, medida::{self, Medida}, menus::{self, Estilo}, modelo::*, paneles::{self, *}, piezas::{self, *}, pinta::*};
use chrono::Timelike;
use resvg::tiny_skia::{Color as Tinta, Pixmap};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_keyboard, delegate_layer, delegate_output, delegate_pointer, delegate_registry, delegate_seat, delegate_shm,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::{channel, EventLoop},
        calloop_wayland_source::WaylandSource,
        client::{globals::registry_queue_init, protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_shm, wl_surface}, Connection, Dispatch, QueueHandle},
        protocols_wlr::screencopy::v1::client::{zwlr_screencopy_frame_v1::ZwlrScreencopyFrameV1, zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1},
        protocols::wp::viewporter::client::{wp_viewport::{self, WpViewport}, wp_viewporter::{self, WpViewporter}},
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RepeatInfo},
        pointer::{CursorIcon, PointerEvent, PointerEventKind, PointerHandler, ThemeSpec, ThemedPointer, BTN_LEFT, BTN_MIDDLE, BTN_RIGHT}, Capability, SeatHandler, SeatState,
    },
    shell::{wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure}, WaylandSurface},
    shm::{slot::{Buffer, SlotPool}, Shm, ShmHandler},
};
use std::{collections::{HashMap, HashSet}, io::{BufRead, Write}, path::PathBuf, rc::Rc, sync::mpsc, time::{Duration, Instant}};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Que { Barra, Dock, Isla, Tapa, Globo, Panel }
const TODAS: [Que; 6] = [Que::Barra, Que::Dock, Que::Isla, Que::Tapa, Que::Globo, Que::Panel];
/// aire alrededor de los paneles, para la sombra
const AIRE: f32 = 38.0;
const SOMBRA: Sombra = Sombra(0.42, 30.0);
const SOMBRITA: Sombra = Sombra(0.36, 22.0);

/// Una superficie y lo último que se dibujó en ella. Cada una lleva su propio reloj de animación.
struct Sup {
    /// solo la lámina de los clics: Wayfire estira un píxel transparente a toda la pantalla
    vista: Option<Estirado>,
    /// un lienzo de repuesto (el otro guarda lo último que se mostró) y si hay margen o zona pendiente de avisar
    otro: Option<Pixmap>, debe: bool,
    capa: LayerSurface, w: u32, h: u32, lista: bool, sucia: bool, espera: Option<Instant>,
    zonas: Vec<(R, Acc)>, region: Vec<R>, region_puesta: bool,
    pix: Option<Pixmap>, cristal: Option<(Clave, Pixmap)>, buf: Option<Buffer>, mov: Mov, ultimo: Instant, movia: bool,
}
#[derive(Clone, Copy, PartialEq)]
struct Clave { r: R, ox: f32, oy: f32, ver: u32, radio: f32, op: f32, /* altos de las piezas */ partes: [f32; 3] }
fn altos(v: &[(R, f32)]) -> [f32; 3] { std::array::from_fn(|i| v.get(i).map_or(0.0, |x| x.0.h)) }

struct Estirado(WpViewport);
impl Drop for Estirado { fn drop(&mut self) { self.0.destroy(); } }
/// La zona que cambió entre dos cuadros (x, y, ancho, alto), o nada si son iguales. Sale de comparar los píxeles: no puede quedar un resto sin limpiar.
fn cambio(a: &[u8], b: &[u8], w: u32, h: u32) -> Option<(i32, i32, i32, i32)> {
    const B: usize = 64; // de a 16 píxeles
    let n = w as usize * 4;
    let (mut y0, mut y1, mut x0, mut x1) = (usize::MAX, 0, usize::MAX, 0usize);
    for (y, (p, q)) in a.chunks_exact(n).zip(b.chunks_exact(n)).enumerate() {
        if p == q { continue; }
        if y0 == usize::MAX { y0 = y; }
        y1 = y + 1;
        if let Some(i) = p.chunks(B).zip(q.chunks(B)).position(|(p, q)| p != q) { x0 = x0.min(i * 16); }
        let t = n.div_ceil(B);
        if let Some(i) = (x1.div_ceil(16)..t).rev().find(|i| { let r = i * B..((i + 1) * B).min(n); p[r.clone()] != q[r] }) { x1 = x1.max(((i + 1) * 16).min(w as usize)); }
    }
    let _ = h;
    (y0 != usize::MAX).then(|| (x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32))
}

struct Vivo { q: Panel, r: R, pk: f32, cierra: bool, capa: Option<Pixmap>, zonas: Vec<(R, Acc)>, de_nuevo: bool }

struct Pantalla {
    salida: wl_output::WlOutput, nombre: String, w: f32, h: f32, fondo: Option<Rc<Fondo>>, pedido: String,
    barra: Sup, dock: Sup, isla: Sup, tapa: Option<Sup>, globo: Option<Sup>, panel: Option<Sup>,
    que_globo: Option<Globo>, globo_cx: f32, globo_r: R, vivo: Option<Vivo>,
    rotulo: Option<(String, String, f32)>, asoma: bool, llena_hasta: Option<Instant>, tapada: bool,
    cara: Cara, cara_t: Instant, cara_capa: Option<Pixmap>, cara_vieja: Option<Pixmap>,
    dock_hasta: Option<Instant>, barra_hasta: Option<Instant>, dock_r: R, barra_r: R, isla_r: R,
    /// el vidrio de cada panel queda listo de antes: abrir no tiene que calcularlo
    vidrios: Vec<(Panel, Clave, Pixmap)>,
    /// copias de lo que hay detrás: las pedidas y las que ya están en uso. «pidio» evita pedir dos veces la misma mientras algo asoma
    tomas: Vec<Toma>, vistas: Vec<Detras>, pidio: Vec<Para>, recta: bool,
}
impl Pantalla {
    fn s(&self, q: Que) -> Option<&Sup> { match q { Que::Barra => Some(&self.barra), Que::Dock => Some(&self.dock), Que::Isla => Some(&self.isla), Que::Tapa => self.tapa.as_ref(), Que::Globo => self.globo.as_ref(), Que::Panel => self.panel.as_ref() } }
    fn sm(&mut self, q: Que) -> Option<&mut Sup> { match q { Que::Barra => Some(&mut self.barra), Que::Dock => Some(&mut self.dock), Que::Isla => Some(&mut self.isla), Que::Tapa => self.tapa.as_mut(), Que::Globo => self.globo.as_mut(), Que::Panel => self.panel.as_mut() } }
    fn ensucia(&mut self, q: Que) { if q == Que::Panel { if let Some(v) = &mut self.vivo { v.de_nuevo = true; } } if let Some(s) = self.sm(q) { s.sucia = true; } }
    fn espera(&self, q: Que) -> bool {
        let x = match q { Que::Panel | Que::Tapa => Para::Panel, Que::Globo => Para::Globo, Que::Isla => Para::Isla, Que::Barra => Para::Barra, Que::Dock => Para::Dock };
        self.tomas.iter().any(|t| t.para == x) && (q != Que::Tapa || self.vivo.is_some())
    }
    /// Suelta la copia de una pieza y lo que se hubiera pedido
    fn olvida(&mut self, x: Para) { self.tomas.retain(|t| t.para != x); self.vistas.retain(|v| v.para != x); self.pidio.retain(|p| *p != x); }
    fn vista(&self, x: Para) -> Option<&Detras> { self.vistas.iter().find(|v| v.para == x) }
    fn todo_sucio(&mut self) { for q in TODAS { self.ensucia(q); } }
    fn abierto(&self) -> Option<Panel> { self.vivo.as_ref().filter(|v| !v.cierra).map(|v| v.q) }
}

enum Ev { Msj(Box<Msj>), Fin, Fondo(String, String, Option<Fondo>), Tecla(String), Mini(String, Option<Pixmap>), Hecha }

pub struct Cristal {
    pub med: Medida, vistas: Option<WpViewporter>,
    /// quien copia trozos de pantalla (si el escritorio sabe) y el número de la última copia
    fotos: Option<ZwlrScreencopyManagerV1>, foto_n: u32,
    /// miniaturas en memoria, de la menos usada a la más reciente
    minis_uso: Vec<String>,
    registro: RegistryState, asientos: SeatState, salidas: OutputState, comp: CompositorState, shell: LayerShell, shm: Shm, pool: SlotPool, 
    puntero: Option<ThemedPointer>, asiento: Option<wl_seat::WlSeat>, teclado: Option<wl_keyboard::WlKeyboard>, ctrl: bool, cursor: CursorIcon, conn: Connection, qh: QueueHandle<Cristal>, tx: channel::Sender<Ev>, obrero: mpsc::Sender<(Vec<Pared>, bool)>,
    pant: Vec<Pantalla>, pin: Pintor, tema: Tema, ver: u32, marca: String, fin: bool,
    /// lo elegido en Personalizar › Cristal, y el vidrio que le toca a cada menú
    aj: Ajuste, modo: Modo, vids: HashMap<&'static str, Vidrio>,
    look: Aspecto, est: Estado, reloj: Reloj, dock: Dock, mus: Musica, pos: f32, aviso: Option<Aviso>, job: String, niveles: (f32, f32),
    menu: Menu, rec: Vec<String>, cfg: Cfg, centro: Centro, fondos: Fondos, minis: HashMap<String, Option<Rc<Pixmap>>>, pedidos: HashSet<String>, precarga: Vec<String>, sis: Sis, letra: Letra, sis_t: Instant, mem: Mem, fondo_fin: Option<Instant>,
    flash: String, flash_fin: Option<Instant>, full: Vec<String>, quieto: Vec<String>, maxi: Vec<String>,
    raton: Option<(usize, Que, f32, f32)>, apretado: Option<(u32, Acc, f32)>, arrastre: Option<Arrastre>,
    globo_fin: Option<Instant>, abriendo: HashMap<String, Instant>, ola: f32, ola_t: Instant, minuto: (u32, u32), dicho: bool, rueda: f64,
    red: Red, copias: Vec<Copia>, vents: Vec<Vent>,
    /// Alt+Tab abierto, y si Alt ya se soltó (se espera un instante por si el aviso llega tarde)
    cambia: bool, cambia_fin: Option<Instant>, cambia_alt: bool,
    /// tecla sostenida y cuándo toca la próxima. Se lleva aquí: la de la biblioteca se cae si el teclado se va a mitad de una repetición
    repite: Option<(KeyEvent, Instant)>, ritmo: Option<(Duration, Duration)>, por_hacer: Vec<Pared>, haciendo: bool,
    /// el cuadro fijo de un fondo animado puede tardar en existir
    reintenta: Option<Instant>, intentos: u8,
    /// el acento cambia fundido, y cuándo contarles el aspecto nuevo a las demás ventanas
    funde: Option<(C, C, Instant)>, cuenta: Option<Instant>, titulos: Option<Instant>,
    /// lo último que contó Quickshell, el cambio de panel que aún no confirma y el número del último pedido
    real: Estado, pend: Option<Pendiente>, serie: u64,
}

/// Un panel que ya se abrió (o cerró) aquí sin esperar a Quickshell. Mientras no confirme este número,
/// lo que cuente sobre los paneles es viejo y no se mira; el resto de lo que cuente sí vale.
struct Pendiente { id: u64, abre: Option<Panel>, wifi: bool, desde: Instant }
/// Si Quickshell no contesta en este tiempo, manda lo último que él dijo
const CONFIRMA: Duration = Duration::from_secs(4);
impl Pendiente {
    fn pon(&self, e: &mut Estado) {
        let es = |q| self.abre == Some(q);
        (e.session, e.launcher, e.clip, e.cc, e.wall, e.dash) = (es(Panel::Energia), es(Panel::Menu), es(Panel::Copias), es(Panel::Centro), es(Panel::Fondos), es(Panel::Tablero));
        (e.wifi, e.dash_hover, e.ai) = (self.wifi && e.cc, false, false);
    }
}

fn di(s: String) {
    let mut o = std::io::stdout().lock();
    let _ = writeln!(o, "{s}");
    let _ = o.flush();
}
macro_rules! manda { ($($t:tt)*) => { di(serde_json::json!($($t)*).to_string()) } }
fn orden(k: &str) { manda!({ "do": k }) }

pub fn enchufe() -> PathBuf { PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())).join("quantum-cristal.sock") }

/// Achica los fondos en otro hilo y guarda la miniatura: la próxima vez sale al instante.
/// Lo que se está viendo va primero; el resto de tus fondos se prepara de a uno, en los ratos libres.
fn miniaturas(rx: mpsc::Receiver<(Vec<Pared>, bool)>, tx: channel::Sender<Ev>) {
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10); } // solo este hilo: que no le quite tiempo a las animaciones
    let dir = std::env::var("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or(PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache")).join("quantum/cristal-minis");
    let _ = std::fs::create_dir_all(&dir);
    let mut pila: Vec<Pared> = vec![];
    let mut fondo: Vec<Pared> = vec![];
    loop {
        if pila.is_empty() && fondo.is_empty() { match rx.recv() { Ok((v, ver)) => if ver { pila = v } else { fondo = v }, Err(_) => return } }
        while let Ok((v, ver)) = rx.try_recv() { if ver { pila.extend(v) } else { fondo.extend(v) } }
        let ver = !pila.is_empty();
        let Some(o) = pila.pop().or_else(|| fondo.pop()) else { continue };
        // Personalizar usa las mismas: el nombre sale de la ruta
        let f = dir.join(format!("{:x}.jpg", md5::compute(o.p.as_bytes())));
        let hace = || -> Option<image::DynamicImage> {
            let nueva = std::fs::metadata(&o.s).ok()?.modified().ok()?;
            if std::fs::metadata(&f).and_then(|m| m.modified()).is_ok_and(|m| m >= nueva) { if !ver { return None; } if let Ok(i) = image::open(&f) { return Some(i); } }
            let i = image::ImageReader::open(&o.s).ok()?.with_guessed_format().ok()?.decode().ok()?;
            let i = image::DynamicImage::ImageRgb8(i.thumbnail(420, 420).to_rgb8());
            let mut b = vec![];
            if image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 86).encode_image(&i).is_ok() {
                let t = f.with_extension("nuevo");
                if std::fs::write(&t, b).is_ok() { let _ = std::fs::rename(&t, &f); }
            }
            Some(i)
        };
        let i = hace();
        let e = if ver { Ev::Mini(o.p.clone(), i.and_then(|i| { let i = i.to_rgba8(); let mut p = Pixmap::new(i.width(), i.height())?; p.data_mut().copy_from_slice(&i); Some(p) })) } else { Ev::Hecha };
        if tx.send(e).is_err() { return; }
    }
}

pub fn corre() -> Result<(), String> {
    let conn = Connection::connect_to_env().map_err(|e| format!("sin Wayland: {e}"))?;
    let (globals, cola) = registry_queue_init::<Cristal>(&conn).map_err(|e| e.to_string())?;
    let qh = cola.handle();
    let mut bucle: EventLoop<'static, Cristal> = EventLoop::try_new().map_err(|e| e.to_string())?;
    WaylandSource::new(conn.clone(), cola).insert(bucle.handle()).map_err(|e| e.to_string())?;
    let (tx, rx) = channel::channel();
    bucle.handle().insert_source(rx, |e, _, c: &mut Cristal| match e { channel::Event::Msg(m) => c.recibe(m), channel::Event::Closed => c.fin = true }).map_err(|e| e.to_string())?;
    let t = tx.clone();
    std::thread::spawn(move || {
        for l in std::io::stdin().lock().lines() {
            let Ok(l) = l else { break };
            match serde_json::from_str::<Msj>(&l) { Ok(m) => { if t.send(Ev::Msj(Box::new(m))).is_err() { return; } } Err(e) => eprintln!("mensaje que no entiendo ({e}): {}", l.chars().take(120).collect::<String>()) }
        }
        let _ = t.send(Ev::Fin); // Quantum se cerró: la barra se va con él
    });
    // las teclas (Super, Super+A…) llegan por aquí sin abrir Quickshell cada vez
    let t = tx.clone();
    let _ = std::fs::remove_file(enchufe());
    match std::os::unix::net::UnixListener::bind(enchufe()) {
        Ok(l) => { std::thread::spawn(move || for s in l.incoming().flatten() {
            let _ = s.set_read_timeout(Some(Duration::from_millis(300)));
            let mut n = String::new();
            let mut s = std::io::BufReader::new(std::io::Read::take(s, 64));
            if s.read_line(&mut n).is_ok() && !n.trim().is_empty() && t.send(Ev::Tecla(n.trim().into())).is_err() { return; }
        }); }
        Err(e) => eprintln!("sin enchufe para las teclas: {e}"),
    }
    let (obrero, rx) = mpsc::channel();
    let t = tx.clone();
    std::thread::spawn(move || miniaturas(rx, t));
    let shm = Shm::bind(&globals, &qh).map_err(|e| e.to_string())?;
    let pool = SlotPool::new(1360 * 220 * 4, &shm).map_err(|e| e.to_string())?;
    let ya = Instant::now();
    let mut c = Cristal {
        med: Medida::nueva(&globals, &qh), vistas: globals.bind(&qh, 1..=1, ()).ok(), fotos: detras::fotografo(&globals, &qh), foto_n: 0, minis_uso: vec![],
        registro: RegistryState::new(&globals), asientos: SeatState::new(&globals, &qh), salidas: OutputState::new(&globals, &qh),
        comp: CompositorState::bind(&globals, &qh).map_err(|e| e.to_string())?,
        shell: LayerShell::bind(&globals, &qh).map_err(|_| "este escritorio no tiene layer-shell".to_string())?,
        shm, pool, puntero: None, asiento: None, teclado: None, ctrl: false, cursor: CursorIcon::Default, conn, qh, tx, obrero, pant: vec![], pin: Pintor::new(), tema: Tema::de(&Aspecto::default()), ver: 0, marca: String::new(), fin: false,
        aj: Ajuste::default(), modo: Modo::default(), vids: HashMap::new(),
        look: Aspecto::default(), est: Estado::default(), reloj: Reloj::default(), dock: Dock::default(), mus: Musica::default(), pos: 0.0, aviso: None, job: String::new(), niveles: (0.0, 0.0),
        menu: Menu::default(), rec: vec![], cfg: Cfg::default(), centro: Centro::default(), fondos: Fondos::default(), minis: HashMap::new(), pedidos: HashSet::new(), precarga: vec![], sis: Sis::default(), letra: Letra::default(), sis_t: ya, mem: Mem::default(), fondo_fin: None,
        flash: String::new(), flash_fin: None, full: vec![], quieto: vec![], maxi: vec![], raton: None, apretado: None, arrastre: None,
        globo_fin: None, abriendo: HashMap::new(), ola: 0.0, ola_t: ya, minuto: (99, 99), dicho: false, rueda: 0.0,
        red: Red::default(), copias: vec![], vents: vec![], cambia: false, cambia_fin: None, cambia_alt: false, repite: None, ritmo: Some((Duration::from_millis(400), Duration::from_millis(40))), por_hacer: vec![], haciendo: false, reintenta: None, intentos: 0, funde: None, cuenta: None, titulos: None, real: Estado::default(), pend: None, serie: 0,
    };
    while !c.fin {
        let d = c.duerme();
        bucle.dispatch(d, &mut c).map_err(|e| format!("se cortó Wayland: {e}"))?;
        c.tictac();
        c.pinta_todo();
        c.conn.flush().ok();
    }
    let _ = std::fs::remove_file(enchufe());
    Ok(())
}

impl Cristal {
    // -------------------------------------------------------------- mensajes
    fn recibe(&mut self, e: Ev) {
        let mut afinar = false;
        match e {
            Ev::Fin => self.fin = true,
            Ev::Tecla(k) if self.med.orden(&k, self.shm.formats().contains(&wl_shm::Format::Abgr8888)) => if k != "medir:off" && k != "medir:on" {} else { self.cierra() },
            Ev::Tecla(k) if k == "alttab" => self.pasa(1),
            Ev::Tecla(k) if k == "alttabr" => self.pasa(-1),
            Ev::Tecla(k) => self.atajo(&k),
            Ev::Hecha => self.haciendo = false,
            Ev::Mini(p, m) => {
                self.usa_mini(&p);
                self.minis.insert(p, m.map(Rc::new));
                // mientras el panel entra no se vuelve a dibujar entero por cada una: aparecen todas al llegar
                for p in &mut self.pant { if p.vivo.as_ref().is_some_and(|v| v.q == Panel::Fondos) { if let Some(s) = &mut p.panel { s.sucia = true; } } }
            }
            Ev::Fondo(n, pedido, f) => { let hay = self.vents.iter().any(|v| !v.m); for p in &mut self.pant {
                if p.nombre == n && p.pedido == pedido { p.fondo = f.map(Rc::new); self.pin.olvida_rotulo(); /* sin ventanas abiertas, detrás solo estaba el fondo viejo */ if !hay { p.vistas.clear(); } afinar = true; self.cuenta = Some(Instant::now() + Duration::from_millis(60)); if p.fondo.is_some() { self.intentos = 0; } else if self.intentos < 6 { self.intentos += 1; p.pedido.clear(); self.reintenta = Some(Instant::now() + Duration::from_millis(1200)); } else { eprintln!("no pude leer el fondo: {pedido}"); } self.ver += 1; p.todo_sucio(); break; }
            } },
            Ev::Msj(m) => self.msj(*m),
        }
        if afinar { self.afina(); }
    }
    fn toca(&mut self, q: Que) { for p in &mut self.pant { p.ensucia(q); } }
    fn toca_panel(&mut self, q: Panel) { for p in &mut self.pant { if p.vivo.as_ref().is_some_and(|v| v.q == q) { p.ensucia(Que::Panel); } } }
    fn msj(&mut self, m: Msj) {
        match m {
            Msj::Look(l) => {
                self.pin.pon_tema(&l.icons);
                let (era, listo) = (self.tema.acento, !self.look.ink.is_empty());
                self.tema = Tema::de(&l);
                if listo && self.look.anim > 0.0 && era != self.tema.acento { self.funde = Some((era, self.tema.acento, Instant::now())); self.tema.acento = era; } else { self.funde = None; }
                // si solo cambió un color de encima, el vidrio ya calculado sirve
                let v = |a: &Aspecto| (a.wall.clone(), a.tint.clone(), a.panel.clone(), a.dark);
                if v(&l) != v(&self.look) { self.ver += 1; }
                self.cuenta = Some(Instant::now() + Duration::from_millis(60));
                self.marca = format!("{}/assets/quantum-mark.svg", l.dir);
                let zona = l.scale != self.look.scale;
                if l.wall != self.look.wall { self.intentos = 0; }
                let otro = (&l.cursor, l.cursor_t) != (&self.look.cursor, self.look.cursor_t);
                self.look = l;
                if otro { self.pon_puntero(); if listo { std::thread::spawn(instala::puntero_libre); } }
                self.afina();
                self.fondos_();
                for p in &mut self.pant { p.todo_sucio(); }
                if zona { self.mide(); }
            }
            Msj::Ajuste(a) => {
                if a == self.aj { return; }
                if !a.detras { for p in &mut self.pant { for x in [Para::Panel, Para::Globo, Para::Isla, Para::Barra, Para::Dock, Para::Rotulo] { p.olvida(x); } } }
                self.aj = a;
                self.modo = self.aj.de("todo");
                self.afina();
                self.cuenta = Some(Instant::now() + Duration::from_millis(350));
                for p in &mut self.pant { p.todo_sucio(); }
            }
            Msj::Est(e) => {
                if self.pend.as_ref().is_some_and(|p| e.serie >= Some(p.id)) { self.pend = None; }
                self.real = e;
                self.pon_estado();
            }
            Msj::Reloj(r) => { self.reloj = r; self.minuto = (99, 99); }
            Msj::Dock(d) => {
                let ab = &d.apps;
                self.abriendo.retain(|k, _| !ab.iter().any(|a| a.id == *k && !a.wins.is_empty()));
                let forma = (d.forma != self.dock.forma) || d.hide != self.dock.hide;
                self.dock = d;
                if forma { self.mide(); }
                self.toca(Que::Dock);
                self.toca_panel(Panel::Menu);
                for i in 0..self.pant.len() { self.acomoda_globo(i); }
            }
            Msj::Mus(m) => { if m.title != self.mus.title { self.mem.desl = None; } self.mus = m; self.toca(Que::Isla); self.toca_panel(Panel::Centro); self.toca_panel(Panel::Tablero); }
            Msj::Pos { pos } => { self.pos = pos; if self.pant.iter().any(|p| p.cara == Cara::Grande) { self.toca(Que::Isla); } self.toca_panel(Panel::Tablero); }
            Msj::Letra(l) => { self.letra = l; if self.mem.pesta == 1 { self.toca_panel(Panel::Tablero); } }
            Msj::Aviso { n } => { self.aviso = n; self.toca(Que::Isla); self.acomoda_panel(); }
            Msj::Flash { k } => { if self.est.cc && k != "game" { return; } self.flash = k; self.flash_fin = Some(Instant::now() + Duration::from_millis(1600)); self.toca(Que::Isla); }
            Msj::Nivel { vol, bri } => { self.niveles = (vol, bri); if !self.flash.is_empty() { self.toca(Que::Isla); } self.toca_panel(Panel::Centro); }
            Msj::Job { txt } => { self.job = txt; self.toca(Que::Isla); }
            Msj::Menu(mut m) => {
                for a in &mut m.apps { a.norm = normal(&a.name); a.extra = normal(&a.key); }
                // los íconos se preparan de a poco, para que el menú abra completo desde la primera vez
                self.precarga = m.apps.iter().rev().map(|a| a.icon.clone()).collect();
                if m.estilo != self.menu.estilo { for p in &mut self.pant { p.vidrios.retain(|v| v.0 != Panel::Menu); } }
                self.menu = m; self.toca_panel(Panel::Menu); self.acomoda_panel(); self.paneles();
            }
            Msj::Vent { l } => { let n = l.len() != self.vents.len(); self.vents = l; if self.cambia { if self.vents.is_empty() { self.deja(); } else if n { self.acomoda_panel(); } } self.toca_panel(Panel::Cambia); }
            Msj::Red(x) => { if x.pide != self.red.pide { self.mem.clave.clear(); self.mem.ve_clave = false; self.mem.roll = 0.0; } self.red = x; if self.est.wifi { self.toca_panel(Panel::Centro); self.acomoda_panel(); } }
            Msj::Clip { l } => { self.copias = l; self.toca_panel(Panel::Copias); }
            Msj::Rec { ids } => { self.rec = ids; self.toca_panel(Panel::Menu); }
            Msj::Cfg(c) => { let otro = c.saved != self.cfg.saved; self.cfg = c; if otro { self.afina(); } self.toca_panel(Panel::Menu); }
            Msj::Centro(c) => { self.centro = c; self.toca_panel(Panel::Centro); self.acomoda_panel(); }
            Msj::Fondos(f) => {
                let nuevo = f.lista != self.fondos.lista;
                self.fondos = f;
                if nuevo { self.por_hacer = self.fondos.lista.clone(); }
                if nuevo { self.mem.fondo = self.fondos.lista.iter().position(|p| p.p == self.fondos.cur).unwrap_or(0); self.mem.vuelta = self.mem.fondo as i32; }
                if self.est.wall { self.pide_minis(); }
                self.toca_panel(Panel::Fondos);
            }
            Msj::Fs { full, quiet, max } => {
                self.full = full; self.quieto = quiet; self.maxi = max;
                let ahora = Instant::now();
                for p in &mut self.pant {
                    let f = self.full.contains(&p.nombre);
                    // se esconde de una; para volver espera un instante, así no parpadea encima de un juego
                    if f { p.tapada = true; p.llena_hasta = None; p.asoma = false; } else if p.tapada && p.llena_hasta.is_none() { p.llena_hasta = Some(ahora + Duration::from_millis(350)); }
                    p.todo_sucio();
                }
                if self.pant.iter().any(|p| p.tapada) { self.cierra_globos(); }
            }
        }
    }

    /// El fondo se lee y se desenfoca una vez, en otro hilo: la barra nunca se traba por eso
    fn fondos_(&mut self) {
        let (ruta, nivel) = (self.look.wall.clone(), self.modo.px);
        for p in &mut self.pant {
            let ped = format!("{ruta}|{}x{}", p.w, p.h);
            if ped == p.pedido { continue; }
            p.pedido = ped.clone();
            if ruta.is_empty() { p.fondo = None; continue; }
            let (tx, r, n, w, h) = (self.tx.clone(), ruta.clone(), p.nombre.clone(), p.w as u32, p.h as u32);
            std::thread::spawn(move || { let f = Fondo::carga(&r, w, h, nivel); let _ = tx.send(Ev::Fondo(n, ped, f)); });
        }
    }
    /// El mouse sobre la barra y el dock usa el mismo cursor que elegiste, y cambia al instante
    fn pon_puntero(&mut self) {
        let Some(s) = self.asiento.clone() else { return };
        let sf = self.comp.create_surface(&self.qh);
        let n = self.look.cursor.clone();
        let tema = if n.is_empty() { ThemeSpec::System } else { ThemeSpec::Named { name: &n, size: self.look.cursor_t.clamp(12, 96) } };
        self.puntero = None;
        self.puntero = self.asientos.get_pointer_with_theme(&self.qh, &s, self.shm.wl_shm(), sf, tema).ok();
    }
    /// La pone como la más reciente y suelta las que pasan de 24 (unos 10 MB): reabrir Fondos ya no las pierde
    fn usa_mini(&mut self, p: &str) {
        self.minis_uso.retain(|x| x != p);
        self.minis_uso.push(p.into());
        while self.minis_uso.len() > 24 { let v = self.minis_uso.remove(0); self.minis.remove(&v); self.pedidos.remove(&v); }
    }
    fn pide_minis(&mut self) {
        let cerca = fondos_cerca(&self.fondos, self.mem.vuelta);
        for o in &cerca { if self.minis.contains_key(&o.p) { self.usa_mini(&o.p); } }
        let mut v: Vec<Pared> = cerca.into_iter().filter(|o| self.pedidos.insert(o.p.clone())).collect();
        v.reverse(); // se saca del final: primero la del centro
        if !v.is_empty() { let _ = self.obrero.send((v, true)); }
    }

    // -------------------------------------------------------------- superficies
    fn sup(&mut self, que: Que, o: &wl_output::WlOutput, ancla: Anchor, tam: (u32, u32), zona: i32, margen: (i32, i32, i32, i32), teclas: KeyboardInteractivity) -> Sup {
        let s = self.comp.create_surface(&self.qh);
        let (nivel, n) = match que { Que::Barra => (Layer::Top, "quantum-bar"), Que::Dock => (Layer::Top, "quantum-dock"), Que::Isla => (Layer::Overlay, "quantum-island"), Que::Globo => (Layer::Overlay, "quantum-dock-globo"), Que::Tapa => (Layer::Overlay, "quantum-tapa"), Que::Panel => (Layer::Overlay, "quantum-panel") };
        let capa = self.shell.create_layer_surface(&self.qh, s, nivel, Some(n), Some(o));
        capa.set_anchor(ancla);
        capa.set_size(tam.0, tam.1);
        capa.set_exclusive_zone(zona);
        capa.set_margin(margen.0, margen.1, margen.2, margen.3);
        capa.set_keyboard_interactivity(teclas);
        capa.commit();
        Sup { vista: None, otro: None, debe: false, capa, w: tam.0, h: tam.1, lista: false, sucia: true, espera: None, zonas: vec![], region: vec![], region_puesta: false, pix: None, cristal: None, buf: None,
            mov: Mov { mult: self.look.anim, dt: 0.016, ..Default::default() }, ultimo: Instant::now(), movia: false }
    }
    fn zona_dock(&self) -> i32 { let a = dock_alto(self.tema.esc) as i32; if self.dock.hide { 0 } else if self.dock.forma == "pegada" { a } else { a + 18 } }
    fn zona_barra(&self) -> (u32, i32) { let h = if self.est.bar_flat { 46 } else { 54 }; (h + 26, if self.est.bar_hide { 0 } else { h as i32 }) }
    /// alto del dock más el lugar del nombre que sale encima
    fn alto_dock(&self) -> u32 { dock_alto(self.tema.esc) as u32 + 14 + 46 }
    fn nueva(&mut self, o: wl_output::WlOutput) {
        let Some(i) = self.salidas.info(&o) else { return };
        let nombre = i.name.clone().unwrap_or_default();
        if nombre == "NOOP-1" || self.pant.iter().any(|p| p.salida == o) { return; }
        let (w, h) = i.logical_size.or_else(|| i.modes.iter().find(|m| m.current).map(|m| m.dimensions)).unwrap_or((1366, 768));
        if w <= 0 || h <= 0 { return; }
        let no = KeyboardInteractivity::None;
        let (bh, bz) = self.zona_barra();
        let barra = self.sup(Que::Barra, &o, Anchor::TOP | Anchor::LEFT | Anchor::RIGHT, (0, bh), bz, (0, 0, 0, 0), no);
        let (da, dz) = (self.alto_dock(), self.zona_dock());
        let dock = self.sup(Que::Dock, &o, Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT, (0, da), dz, (0, 0, 0, 0), no);
        let isla = self.sup(Que::Isla, &o, Anchor::TOP, (508, 224), -1, (0, 0, 0, 0), no);
        let ya = Instant::now();
        self.pant.push(Pantalla { salida: o, nombre, w: w as f32, h: h as f32, fondo: None, pedido: String::new(), barra, dock, isla, tapa: None, globo: None, panel: None, que_globo: None, globo_cx: 0.0, globo_r: R::default(), vivo: None,
            rotulo: None, asoma: false, llena_hasta: None, tapada: false, cara: Cara::Reposo, cara_t: ya, cara_capa: None, cara_vieja: None, dock_hasta: None, barra_hasta: None, dock_r: R::default(), barra_r: R::default(), isla_r: R::default(), vidrios: vec![],
            tomas: vec![], vistas: vec![], pidio: vec![], recta: i.transform == wl_output::Transform::Normal });
        self.fondos_();
        self.paneles();
    }
    /// Cambió el tamaño o la forma en Personalizar: se acomoda sin cerrar nada
    fn mide(&mut self) {
        let (a, z, (_, bz)) = (self.alto_dock(), self.zona_dock(), self.zona_barra());
        for p in &mut self.pant {
            p.barra.capa.set_exclusive_zone(bz);
            p.barra.sucia = true;
            (p.barra.debe, p.dock.debe) = (true, true);
            p.dock.capa.set_exclusive_zone(z);
            if p.dock.h != a { p.dock.capa.set_size(0, a); p.dock.lista = false; p.dock.capa.commit(); }
            p.dock.sucia = true;
        }
    }
    fn busca(&self, s: &wl_surface::WlSurface) -> Option<(usize, Que)> {
        for (i, p) in self.pant.iter().enumerate() { for q in TODAS { if p.s(q).is_some_and(|x| x.capa.wl_surface() == s) { return Some((i, q)); } } }
        None
    }

    // -------------------------------------------------------------- paneles
    // -------------------------------------------------------------- abrir y cerrar sin esperar
    /// Lo que contó Quickshell, con el cambio propio encima si aún no lo confirma
    fn pon_estado(&mut self) {
        let mut e = self.real.clone();
        if let Some(p) = &self.pend { p.pon(&mut e); }
        let barra = (e.bar_hide, e.bar_flat) != (self.est.bar_hide, self.est.bar_flat);
        if e.wifi != self.est.wifi { self.mem.roll = 0.0; self.mem.clave.clear(); self.mem.ve_clave = false; }
        self.est = e;
        self.toca(Que::Barra); self.toca(Que::Dock); self.toca(Que::Isla);
        self.toca_panel(Panel::Centro);
        if barra { self.mide(); }
        self.acomoda_panel();
        self.paneles();
    }
    /// Abre `q` (o cierra lo que haya) ya mismo y se lo pide a Quickshell por su nombre, no como interruptor:
    /// repetirlo o que llegue tarde no lo deja al revés. Falso si la shell instalada no sabe confirmar.
    fn pide(&mut self, q: Option<Panel>, wifi: bool) -> bool {
        if self.real.serie.is_none() { return false; }
        let k = match q { None => "nada", Some(Panel::Menu) => "menu", Some(Panel::Copias) => "copias", Some(Panel::Centro) => "centro", Some(Panel::Tablero) => "tablero", Some(Panel::Fondos) => "fondos", Some(Panel::Energia) => "energia", Some(Panel::Cambia) => return false };
        self.serie += 1;
        manda!({"do": "panel", "k": k, "wifi": wifi, "id": self.serie});
        self.pend = Some(Pendiente { id: self.serie, abre: q, wifi, desde: Instant::now() });
        self.pon_estado();
        true
    }
    fn cierra(&mut self) { if !self.pide(None, false) { orden("cierra"); } }
    /// Una tecla o un botón que abre y cierra un panel
    fn atajo(&mut self, k: &str) {
        let e = &self.est;
        let (q, esta) = match k {
            // el menú de otra forma de shell no lo dibuja Cristal
            "launcher" if self.menu.on => (Panel::Menu, e.launcher), "clipboard" if self.menu.on => (Panel::Copias, e.clip),
            "controlCenter" => (Panel::Centro, e.cc), "dashboard" => (Panel::Tablero, e.dash), "wallpapers" => (Panel::Fondos, e.wall), "session" => (Panel::Energia, e.session),
            _ => { manda!({"do": "atajo", "k": k}); return; }
        };
        if !self.pide(if esta { None } else { Some(q) }, false) { manda!({"do": "atajo", "k": k}); }
    }
    fn paneles(&mut self) {
        let e = &self.est;
        let quiero = if self.cambia { Some(Panel::Cambia) } else if e.session { Some(Panel::Energia) } else if e.launcher && self.menu.on { Some(Panel::Menu) } else if e.clip { Some(Panel::Copias) } else if e.cc { Some(Panel::Centro) } else if e.wall { Some(Panel::Fondos) } else if e.dash { Some(Panel::Tablero) } else { None };
        let aqui = self.pant.iter().position(|p| p.nombre == e.pant).unwrap_or(0);
        for i in 0..self.pant.len() {
            let q = quiero.filter(|_| i == aqui);
            if self.pant[i].abierto() == q { continue; }
            match q {
                Some(q) => self.abre_panel(i, q),
                // se cerró antes de alcanzar a verse: no queda nada que animar
                None if self.pant[i].espera(Que::Panel) => { let p = &mut self.pant[i]; p.olvida(Para::Panel); p.vivo = None; p.panel = None; p.tapa = None; self.fondo_fin = None; }
                None => { if let Some(v) = &mut self.pant[i].vivo { v.cierra = true; } self.pant[i].tapa = None; self.pant[i].ensucia(Que::Panel); self.fondo_fin = None; }
            }
        }
    }
    // -------------------------------------------------------------- Alt+Tab
    fn pasa(&mut self, d: i32) {
        let n = self.vents.len() as i32;
        if self.cambia { self.mem.sel = (self.mem.sel as i32 + d).rem_euclid(n.max(1)) as usize; self.toca_panel(Panel::Cambia); return; }
        if n == 0 || self.pant.is_empty() { return; }
        if self.pant.iter().any(|p| p.vivo.is_some()) { self.cierra(); }
        self.cambia = true; self.cambia_alt = false; self.cambia_fin = Some(Instant::now() + Duration::from_secs(8));
        self.paneles();
        // la primera es donde ya estás: se empieza en la anterior
        self.mem.sel = if d < 0 { n as usize - 1 } else if self.vents[0].a { 1.min(n as usize - 1) } else { 0 };
    }
    fn deja(&mut self) { self.cambia = false; self.cambia_fin = None; self.paneles(); }
    fn elige(&mut self) {
        if !self.cambia { return; }
        if let Some(v) = self.vents.get(self.mem.sel) { manda!({"do": "ventana", "i": self.mem.sel, "t": v.t}); }
        self.deja();
    }
    fn datos(&self) -> Datos<'_> {
        Datos { est: &self.est, reloj: &self.reloj, dock: &self.dock, mus: &self.mus, menu: &self.menu, rec: &self.rec, cfg: &self.cfg, centro: &self.centro, fondos: &self.fondos, nivel: self.niveles, sis: &self.sis, minis: &self.minis, modo: &self.modo, red: &self.red, copias: &self.copias, vents: &self.vents, letra: &self.letra, pos: self.pos }
    }
    /// Cuánto se estiran los tiempos de una pieza; 0 es sin animación
    fn mult(&self, k: &str) -> f32 { let m = self.aj.de(k); if self.look.anim <= 0.0 || m.estilo == "nada" { 0.0 } else { 1.0 / m.vel.clamp(0.25, 4.0) } }
    fn vid(&self, k: &str) -> Vidrio { self.vids.get(k).copied().unwrap_or(self.tema.panel) }
    fn lugar(&self, i: usize, q: Panel) -> R {
        let p = &self.pant[i];
        // si la isla está mostrando un aviso, el tablero le deja sitio
        let isla = if self.aviso.is_some() && self.est.island { BARRA_Y + isla_tam(Cara::Aviso, &self.mus, self.aviso.as_ref(), false, false).1 + 12.0 } else { 0.0 };
        let dock = if self.dock.hide { 6.0 } else { self.zona_dock() as f32 - 4.0 };
        paneles::lugar(q, p.w, p.h, dock, isla, &self.datos(), &self.mem)
    }
    fn margenes(p: &Pantalla, r: R) -> ((u32, u32), (i32, i32, i32, i32)) {
        let (x0, y0) = ((r.x - AIRE).max(0.0), (r.y - AIRE).max(0.0));
        let (x1, y1) = ((r.x + r.w + AIRE).min(p.w), (r.y + r.h + AIRE).min(p.h));
        (((x1 - x0) as u32, (y1 - y0) as u32), (y0 as i32, 0, 0, x0 as i32))
    }
    fn abre_panel(&mut self, i: usize, q: Panel) {
        self.med.abre();
        self.cierra_globos();
        let n = self.fondos.lista.iter().position(|p| p.p == self.fondos.cur).unwrap_or(0);
        self.mem = Mem { fondo: n, vuelta: n as i32, pesta: if q == Panel::Tablero { self.mem.pesta } else { 0 }, ..Default::default() };
        if q == Panel::Fondos { self.pide_minis(); }
        if q == Panel::Tablero { self.sis.pulso(); self.sis_t = Instant::now() - Duration::from_millis(1200); }
        let r = self.lugar(i, q);
        let o = self.pant[i].salida.clone();
        self.pant[i].panel = None;
        self.pant[i].tapa = None;
        self.pant[i].rotulo = None;
        // abierto solo por pasar el mouse arriba: sin lámina, para que se pueda ir al salir
        if !(q == Panel::Tablero && self.est.dash_hover) { let t = self.sup(Que::Tapa, &o, Anchor::all(), (0, 0), -1, (0, 0, 0, 0), KeyboardInteractivity::None); self.pant[i].tapa = Some(t); }
        // antes de que nada aparezca, se copia lo que va a quedar detrás. El Centro y el portapapeles cambian de alto: llevan toda la columna
        let zona = if matches!(q, Panel::Centro | Panel::Copias) { R::new(r.x - 48.0, 0.0, r.w + 96.0, self.pant[i].h) } else { R::new(r.x - 48.0, r.y - 48.0, r.w + 96.0, r.h + 96.0) };
        let detras = self.pide_vista(i, Para::Panel, zona);
        let (tam, mar) = Self::margenes(&self.pant[i], r);
        // con el teclado puesto desde el principio: Escape cierra sin tener que hacer clic antes
        let te = if self.est.dash_hover && q == Panel::Tablero { KeyboardInteractivity::None } else { KeyboardInteractivity::Exclusive };
        let mut s = self.sup(Que::Panel, &o, Anchor::TOP | Anchor::LEFT, tam, -1, mar, te);
        if !detras && let Some(n) = self.pant[i].vidrios.iter().position(|v| v.0 == q) { let v = self.pant[i].vidrios.remove(n); s.cristal = Some((v.1, v.2)); }
        self.pant[i].panel = Some(s);
        self.pant[i].vivo = Some(Vivo { q, r, pk: 0.0, cierra: false, capa: None, zonas: vec![], de_nuevo: true });
        self.toca(Que::Dock);
    }
    /// Cambió lo que hay adentro (llegó una notificación…): el panel se ajusta
    fn acomoda_panel(&mut self) {
        for i in 0..self.pant.len() {
            let Some(q) = self.pant[i].abierto() else { continue };
            let r = self.lugar(i, q);
            if self.pant[i].vivo.as_ref().is_some_and(|v| v.r == r) { continue; }
            let (tam, mar) = Self::margenes(&self.pant[i], r);
            if let Some(v) = &mut self.pant[i].vivo { v.r = r; }
            if let Some(s) = &mut self.pant[i].panel {
                if (s.w, s.h) != tam { s.capa.set_size(tam.0, tam.1); s.lista = false; }
                s.capa.set_margin(mar.0, mar.1, mar.2, mar.3);
                s.debe = true;
                if !s.lista { s.capa.commit(); }
            }
            self.pant[i].ensucia(Que::Panel);
        }
    }
    fn alto_panel(&self) -> f32 { self.pant.iter().find_map(|p| p.vivo.as_ref()).map(|v| v.r.h).unwrap_or(500.0) }

    // -------------------------------------------------------------- globo del dock
    fn abre_globo(&mut self, i: usize, g: Globo, cx: f32) {
        self.globo_fin = None;
        let p = &self.pant[i];
        if p.que_globo.as_ref() == Some(&g) && (p.globo_cx - cx).abs() < 1.0 { return; }
        let (menu, era) = (matches!(g, Globo::Menu(_)), matches!(p.que_globo, Some(Globo::Menu(_))));
        let p = &mut self.pant[i];
        if menu != era { p.globo = None; p.tapa = None; }
        p.que_globo = Some(g);
        p.globo_cx = cx;
        self.acomoda_globo(i);
    }
    fn acomoda_globo(&mut self, i: usize) {
        let Some(g) = self.pant[i].que_globo.clone() else { return };
        let (Globo::Ventanas(id) | Globo::Menu(id)) = &g;
        let a = self.dock.apps.iter().find(|a| a.id == *id).cloned();
        let menu = matches!(g, Globo::Menu(_));
        if a.as_ref().is_none_or(|a| !menu && a.wins.len() < 2) { self.cierra_globo(i); return; }
        let (w, h) = globo_tam(&mut self.pin, &g, a.as_ref());
        let (pw, ph, cx) = (self.pant[i].w, self.pant[i].h, self.pant[i].globo_cx);
        let x = (cx - w / 2.0).clamp(8.0, (pw - w - 8.0).max(8.0)).round();
        let sube = if self.dock.forma == "pegada" { 0.0 } else { 12.0 };
        let y = (ph - sube - dock_alto(self.tema.esc) - 9.0 - h).round();
        let r = R::new(x, y, w, h);
        self.pant[i].globo_r = r;
        let cerca = R::new(cx - 330.0, y + h - 380.0, 660.0, 384.0);
        // saltó a otra app, lejos de lo ya copiado
        if self.pant[i].globo.is_some() && self.pant[i].vista(Para::Globo).is_some_and(|v| r.x < v.lugar.x || r.x + r.w > v.lugar.x + v.lugar.w) { self.pide_vista(i, Para::Globo, cerca); }
        let (tam, mar) = ((w as u32 + 32, h as u32 + 32), (0, 0, (ph - y - h) as i32 - 16, x as i32 - 16));
        let no = KeyboardInteractivity::None;
        // debajo del menú va una lámina invisible: un clic afuera lo cierra
        if menu && self.pant[i].tapa.is_none() { let o = self.pant[i].salida.clone(); let t = self.sup(Que::Tapa, &o, Anchor::all(), (0, 0), -1, (0, 0, 0, 0), no); self.pant[i].tapa = Some(t); }
        if let Some(s) = &mut self.pant[i].globo {
            if (s.w, s.h) != tam { s.capa.set_size(tam.0, tam.1); s.lista = false; }
            s.capa.set_margin(mar.0, mar.1, mar.2, mar.3);
            s.debe = true;
            if !s.lista { s.capa.commit(); }
            s.sucia = true;
        } else {
            self.pide_vista(i, Para::Globo, cerca);
            let o = self.pant[i].salida.clone();
            let mut s = self.sup(Que::Globo, &o, Anchor::BOTTOM | Anchor::LEFT, tam, -1, mar, no);
            s.mov.fija("globo", 0.0);
            self.pant[i].globo = Some(s);
        }
    }
    fn cierra_globo(&mut self, i: usize) {
        let p = &mut self.pant[i];
        if p.que_globo.is_none() { return; }
        p.globo = None;
        p.que_globo = None;
        p.olvida(Para::Globo);
        if p.vivo.is_none() { p.tapa = None; }
        p.dock.sucia = true;
        if self.raton.is_some_and(|r| matches!(r.1, Que::Globo | Que::Tapa)) { self.raton = None; }
    }
    fn cierra_globos(&mut self) { for i in 0..self.pant.len() { self.cierra_globo(i); } self.globo_fin = None; }

    // -------------------------------------------------------------- isla
    fn cara(&self, i: usize) -> Cara {
        let p = &self.pant[i];
        match self.flash.as_str() { "volume" | "brightness" => return Cara::Nivel, "game" => return Cara::Juego, _ => {} }
        if self.aviso.is_some() && !p.tapada && !self.est.cc { return Cara::Aviso; }
        if !self.job.is_empty() { return Cara::Tarea; }
        if self.mus.has && p.vivo.is_none() && self.sobre_isla(i) { return Cara::Grande; }
        if self.mus.has && (self.mus.playing || self.mus.lately) { return Cara::Musica; }
        Cara::Reposo
    }
    fn lleva_isla(&self) -> bool { self.mem.desl.is_some_and(|d| d.0 == "pista" || d.0 == "mvol") }
    fn sobre_isla(&self, i: usize) -> bool { self.raton.is_some_and(|r| r.0 == i && r.1 == Que::Isla) || (self.lleva_isla() && self.pant[i].cara == Cara::Grande) }
    fn isla_fuera(&self, i: usize) -> bool {
        let p = &self.pant[i];
        let pedida = p.tapada && !self.est.game && matches!(self.flash.as_str(), "volume" | "brightness");
        ((p.tapada && !pedida) || (self.est.hide_max && self.maxi.contains(&p.nombre) && !p.asoma)) && !(self.est.hide_max && !p.tapada && self.sobre_isla(i) && p.asoma)
    }
    fn sobre(&self, i: usize, q: Que) -> bool { self.raton.is_some_and(|r| r.0 == i && r.1 == q) }
    fn dock_fuera(&self, i: usize) -> bool { let p = &self.pant[i]; self.dock.hide && !self.sobre(i, Que::Dock) && p.dock_hasta.is_none() && p.que_globo.is_none() && p.abierto() != Some(Panel::Menu) }
    fn barra_fuera(&self, i: usize) -> bool { let p = &self.pant[i]; self.est.bar_hide && !self.sobre(i, Que::Barra) && p.barra_hasta.is_none() && !self.est.cc && !self.est.dash && !self.est.tray_open }

    // -------------------------------------------------------------- tiempo
    fn beat(&self) -> bool {
        self.est.island && self.pant.iter().enumerate().any(|(i, p)| !self.isla_fuera(i) && match p.cara { Cara::Musica | Cara::Grande => self.mus.playing, Cara::Tarea => true, _ => false })
    }
    /// cada cuánto laten las ondas de la isla
    fn compas(&self) -> Duration { Duration::from_millis(if self.aj.fps < 45 { 250 } else { 100 }) }
    /// Fluidez: lo mínimo entre un cuadro y el siguiente mientras algo se mueve
    fn paso(&self) -> Duration { if self.aj.fps >= 58 { Duration::ZERO } else { Duration::from_micros(1_000_000 / self.aj.fps.max(20) as u64 - 3000) } }
    fn midiendo(&self) -> bool { self.mem.pesta == 2 && self.pant.iter().any(|p| p.abierto() == Some(Panel::Tablero)) }
    fn quieto_(&self) -> bool { self.pant.iter().all(|p| TODAS.iter().all(|q| p.s(*q).is_none_or(|s| !s.sucia))) }
    fn duerme(&self) -> Option<Duration> {
        let ya = Instant::now();
        let mut t: Option<Duration> = None;
        let mut mas = |d: Duration| t = Some(t.map_or(d, |x| x.min(d)));
        let n = chrono::Local::now();
        let ms = 1000 - (n.nanosecond() / 1_000_000).min(999) as u64;
        let seg = self.reloj.seg || self.pant.iter().any(|p| p.abierto() == Some(Panel::Tablero));
        mas(Duration::from_millis(if seg { ms + 4 } else { (59 - n.second() as u64) * 1000 + ms + 4 }));
        for f in [self.flash_fin, self.globo_fin, self.fondo_fin].into_iter().flatten().chain(self.reintenta).chain(self.cuenta).chain(self.titulos).chain(self.funde.map(|_| ya + Duration::from_millis(14))).chain(self.cambia_fin).chain(self.pend.as_ref().map(|p| p.desde + CONFIRMA)).chain(self.repite.as_ref().map(|r| r.1)).chain(self.pant.iter().flat_map(|p| [p.llena_hasta, p.dock_hasta, p.barra_hasta].into_iter().flatten())) { mas(f.saturating_duration_since(ya)); }
        if self.beat() { mas((self.ola_t + self.compas()).saturating_duration_since(ya)); }
        if self.midiendo() { mas((self.sis_t + Duration::from_millis(1500)).saturating_duration_since(ya)); }
        if !self.abriendo.is_empty() { mas(Duration::from_millis(500)); }
        if self.dicho && ((!self.precarga.is_empty() && !self.juego()) || self.falta_vidrio().is_some()) { mas(Duration::from_millis(12)); }
        // Si el escritorio olvida avisar que ya mostró un cuadro, no nos quedamos congelados
        for p in &self.pant { for t in &p.tomas { mas((t.desde + ESPERA).saturating_duration_since(ya)); } }
        for p in &self.pant { for s in TODAS.iter().filter(|q| !p.espera(**q)).filter_map(|q| p.s(*q)) { if let (true, true, Some(e)) = (s.sucia, s.lista, s.espera) { mas((e + Duration::from_millis(300)).saturating_duration_since(ya)); } else if s.sucia && s.lista && s.movia { mas((s.ultimo + self.paso()).saturating_duration_since(ya)); } } }
        t
    }
    fn tictac(&mut self) {
        let ya = Instant::now();
        let n = chrono::Local::now();
        let m = (n.minute(), n.second());
        if m != self.minuto {
            if self.reloj.seg || m.0 != self.minuto.0 { self.toca(Que::Barra); }
            if m.0 != self.minuto.0 { self.toca(Que::Isla); }
            self.toca_panel(Panel::Tablero);
            self.minuto = m;
        }
        if self.flash_fin.is_some_and(|f| f <= ya) { self.flash_fin = None; self.flash.clear(); self.toca(Que::Isla); }
        if self.globo_fin.is_some_and(|f| f <= ya) { self.cierra_globos(); }
        if self.fondo_fin.is_some_and(|f| f <= ya) { self.fondo_fin = None; self.pon_fondo(); }
        for p in &mut self.pant {
            if p.llena_hasta.is_some_and(|f| f <= ya) { p.llena_hasta = None; p.tapada = false; p.todo_sucio(); }
            if p.dock_hasta.is_some_and(|f| f <= ya) { p.dock_hasta = None; p.dock.sucia = true; }
            if p.barra_hasta.is_some_and(|f| f <= ya) { p.barra_hasta = None; p.barra.sucia = true; }
        }
        if self.beat() && ya >= self.ola_t + self.compas() { self.ola += self.compas().as_secs_f32(); self.ola_t = ya; self.toca(Que::Isla); }
        if self.midiendo() && ya >= self.sis_t + Duration::from_millis(1500) { self.sis.mide(); self.sis_t = ya; self.toca_panel(Panel::Tablero); }
        if let (Some((e, c)), Some(r)) = (self.repite.clone(), self.ritmo) && c <= ya { self.repite = Some((e.clone(), ya + r.1)); self.tecla(e); }
        if let Some((a, b, t0)) = self.funde {
            let k = (t0.elapsed().as_secs_f32() / 0.24).min(1.0);
            let k = k * k * (3.0 - 2.0 * k);
            self.tema.acento = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k);
            if k >= 1.0 { self.funde = None; }
            for p in &mut self.pant { p.todo_sucio(); }
        }
        if self.cuenta.is_some_and(|f| f <= ya) { self.cuenta = None; self.di_aspecto(); }
        // las barras de título, cuando el tema ya terminó de cambiar. Se repasa una vez más por si el tema las pisó
        if self.titulos.is_some_and(|f| f <= ya) { self.titulos = None; std::thread::spawn(|| for espera in [0, 5] { std::thread::sleep(Duration::from_secs(espera)); instala::titulos(); }); }
        if self.reintenta.is_some_and(|f| f <= ya) { self.reintenta = None; self.fondos_(); }
        if self.cambia_fin.is_some_and(|f| f <= ya) { self.elige(); }
        // el escritorio no entregó la copia a tiempo: ese menú sale con tu fondo, como antes
        for i in 0..self.pant.len() { while let Some(n) = self.pant[i].tomas.iter().position(|t| t.desde + ESPERA <= ya) { let t = self.pant[i].tomas.remove(n); self.llega(i, t, false); } }
        if self.pend.as_ref().is_some_and(|p| p.desde + CONFIRMA <= ya) { eprintln!("Quickshell no confirmó un panel: vuelve a lo que él dijo"); self.pend = None; self.pon_estado(); }
        let antes = self.abriendo.len();
        self.abriendo.retain(|_, t| t.elapsed().as_secs() < 6);
        if self.abriendo.len() != antes { self.toca(Que::Dock); }
        for p in &mut self.pant { for q in TODAS { if let Some(s) = p.sm(q) { if s.espera.is_some_and(|e| ya >= e + Duration::from_millis(300)) { s.espera = None; } } } }
        if self.dicho && self.quieto_() { if !self.juego() && let Some(n) = self.precarga.pop() { self.pin.imagen(&n, 64); } else if self.falta_vidrio().is_some() { self.prepara(); } else if !self.haciendo && self.pant.iter().all(|p| p.vivo.is_none() && !p.tapada) && let Some(o) = self.por_hacer.pop() { self.haciendo = self.obrero.send((vec![o], false)).is_ok(); } }
    }
    /// El vidrio de `k` sobre lo que haya en `f`: toma su color y se oscurece (o aclara) lo justo para que la letra se lea
    fn vid_sobre(&self, k: &str, f: &Fondo) -> Vidrio {
        let tinta = color(&self.look.ink);
        let osc = self.look.dark;
        // el vidrio toma el color de tu fondo, salvo que hayas elegido otro tono
        let propio = osc && matches!(self.cfg.saved.as_str(), "" | "auto" | "cristal");
        let br = if propio || !osc { paso_de_luz(f, osc) } else { 1.0 };
        let mas = if osc { 0.0 } else { 1.3 + (1.0 - f.luz()) * 4.0 }; // en claro sobre un fondo oscuro, más blanco: si no queda gris
        let m = self.aj.de(k);
        let fino = matches!(k, "barra" | "dock" | "isla");
        let base = if propio { tinte_propio(f) } else { color(if fino { &self.look.tint } else { &self.look.panel }) };
        // con el tinte a tu gusto se respeta casi todo: solo se evita que las letras desaparezcan
        let t = if m.tinte >= 0.0 { afina([base[0], base[1], base[2], m.tinte.min(0.95)], tinta, f, br, if fino { 4.5 } else { 3.4 }) } else { afina(base, tinta, f, br, 4.6 + mas) };
        Vidrio { tinte: t, oscuro: osc, px: m.px.clamp(2, 40), br, borde: m.borde.clamp(0.0, 1.0), lente: m.lente.clamp(0.0, 2.0), soluz: m.soluz }
    }
    fn afina(&mut self) {
        let Some(f) = self.pant.iter().find_map(|p| p.fondo.clone()) else { return };
        let mut n = HashMap::new();
        for k in ["todo", "barra", "dock", "isla", "menu", "centro", "tablero", "fondos", "copias", "cambia", "energia"] { n.insert(k, self.vid_sobre(k, &f)); }
        self.tema.fichas = self.aj.fichas;
        if n != self.vids { (self.tema.barra, self.tema.panel) = (n["barra"], n["todo"]); self.vids = n; self.ver += 1; for p in &mut self.pant { p.todo_sucio(); } }
    }
    /// Les deja escrito a Centro Quantum, Capture y las barras de título qué vidrio hay puesto
    fn di_aspecto(&mut self) {
        let Some(f) = self.pant.first().and_then(|p| p.fondo.clone()) else { return };
        let dir = instala::cache();
        let _ = std::fs::create_dir_all(&dir);
        let (png, l) = (dir.join("cristal-fondo.png"), &self.look);
        let px = self.modo.px.clamp(2, 40);
        let br = self.tema.panel.br;
        f.guarda(&png, px, br);
        let (t, b) = (self.tema.panel.tinte, self.tema.barra.tinte);
        let hex = |c: C| { let k = |v: f32| (v * 255.0 + 0.5) as u8; format!("#{:02x}{:02x}{:02x}{:02x}", k(c[3]), k(c[0]), k(c[1]), k(c[2])) };
        // lo que se ve de verdad en un panel: el fondo a través del tinte
        let ve = |a: f32| { let c: [u8; 3] = std::array::from_fn(|i| (((f.prom[i] * br).min(1.0) * (1.0 - a) + t[i] * a) * 255.0 + 0.5) as u8); format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]) };
        let s = serde_json::json!({ "wall": l.wall, "suave": png, "w": f.w, "h": f.h, "tint": hex(b), "panel": hex(t), "ink": l.ink, "accent": l.accent, "accent_ink": l.accent_ink, "dark": l.dark, "borde": self.tema.panel.borde, "px": px, "luz": (br * 100.0).round() / 100.0, "ms": if self.mult("todo") <= 0.0 { 0.0 } else { (ABRE * 1000.0 * self.mult("todo")).round() }, "barra": ve(t[3]), "barra2": ve((t[3] - 0.12).max(0.0)) }).to_string();
        let j = dir.join("cristal-look.json");
        let n = j.with_extension("nuevo");
        if std::fs::write(&n, s).is_ok() { let _ = std::fs::rename(&n, &j); }
        self.titulos = Some(Instant::now() + Duration::from_millis(2500));
    }
    fn juego(&self) -> bool { self.pant.iter().any(|p| p.tapada) }
    fn falta_vidrio(&self) -> Option<(usize, Panel)> {
        if self.mira_detras() { return None; } // cada vez hay algo distinto detrás: no sirve prepararlo
        self.pant.iter().enumerate().filter(|(_, p)| p.vivo.is_none() && !p.tapada && p.fondo.is_some()).find_map(|(i, p)| [Panel::Menu, Panel::Centro, Panel::Tablero, Panel::Fondos, Panel::Copias, Panel::Energia].into_iter().find(|q| !p.vidrios.iter().any(|v| v.0 == *q && v.1.ver == self.ver)).map(|q| (i, q)))
    }
    /// En los ratos libres deja hecho el vidrio de los paneles más usados
    fn prepara(&mut self) {
        let Some((i, q)) = self.falta_vidrio() else { return };
        let r = self.lugar(i, q);
        let (tam, _) = Self::margenes(&self.pant[i], r);
        let (ox, oy) = ((r.x - AIRE).max(0.0), (r.y - AIRE).max(0.0));
        let f = R::new(r.x - ox, r.y - oy, r.w, r.h);
        let v = piezas_de(q, f, &self.datos());
        let k = Clave { r: f, ox, oy, ver: self.ver, radio: v[0].1, op: 1.0, partes: altos(&v) };
        let vid = self.vid(clave(q));
        let Some(mut m) = Pixmap::new(tam.0, tam.1) else { return };
        let p = &mut self.pant[i];
        for (r, rad) in v { vidrio(&mut m, p.fondo.as_deref(), r, rad, ox, oy, vid, SOMBRA, 1.0); }
        p.vidrios.retain(|v| v.0 != q);
        p.vidrios.push((q, k, m));
    }

    // -------------------------------------------------------------- lo que hay detrás
    fn mira_detras(&self) -> bool { self.aj.detras && self.fotos.is_some() }
    /// Pide una copia de ese trozo de pantalla. Falso si no se puede: entonces el vidrio usa tu fondo
    fn pide_vista(&mut self, i: usize, para: Para, r: R) -> bool {
        self.pant[i].olvida(para);
        if !self.mira_detras() || !self.pant[i].recta { return false; }
        let (Some(m), Some(r)) = (&self.fotos, detras::recorta(r, self.pant[i].w, self.pant[i].h)) else { return false };
        let t = Toma::pide(m, &self.pant[i].salida, para, r, &self.qh);
        self.pant[i].tomas.push(t);
        self.pant[i].pidio.push(para);
        true
    }
    pub fn toma_de(&mut self, m: &ZwlrScreencopyFrameV1) -> Option<(&mut SlotPool, &mut Toma)> { let Cristal { pant, pool, .. } = self; pant.iter_mut().find_map(|p| p.tomas.iter_mut().find(|t| t.es(m))).map(|t| (pool, t)) }
    fn saca(&mut self, m: &ZwlrScreencopyFrameV1) -> Option<(usize, Toma)> { self.pant.iter_mut().enumerate().find_map(|(i, p)| p.tomas.iter().position(|t| t.es(m)).map(|n| (i, p.tomas.remove(n)))) }
    pub fn con_vista(&mut self, m: &ZwlrScreencopyFrameV1) { if let Some((i, t)) = self.saca(m) { self.llega(i, t, true); } }
    pub fn sin_vista(&mut self, m: &ZwlrScreencopyFrameV1) { if let Some((i, t)) = self.saca(m) { self.llega(i, t, false); } }
    fn llega(&mut self, i: usize, t: Toma, bien: bool) {
        let k = match t.para { Para::Panel => self.pant[i].vivo.as_ref().map_or("todo", |v| clave(v.q)), Para::Isla => "isla", Para::Barra => "barra", Para::Dock | Para::Globo => "dock", Para::Rotulo | Para::Bandeja => "todo" };
        let px = self.aj.de(k).px.clamp(2, 40);
        // la isla y la barra salen en su propia copia: ahí se pone tu fondo, que es lo que hay debajo de esa franja
        let p = &self.pant[i];
        let franja = R::new(0.0, 0.0, p.w, self.zona_barra().1 as f32);
        let isla = R::new(p.isla_r.x - 16.0, 0.0, p.isla_r.w + 32.0, p.isla_r.h + 20.0);
        let nombre = p.vista(Para::Rotulo).map_or(R::default(), |v| v.lugar);
        let tapa: &[R] = match t.para { Para::Isla if p.isla_r.w > 0.0 => &[franja, isla], Para::Isla => &[franja],
            Para::Globo if p.vista(Para::Rotulo).is_some() => &[nombre], _ => &[] };
        // el nombre de la app estaba a la vista cuando se abrió su menú: ahí va lo que ya se sabía que tenía debajo
        let pared = if t.para == Para::Globo { p.vista(Para::Rotulo).map(|v| v.f.clone()) } else { p.fondo.clone() };
        let f = if bien { t.revela(&mut self.pool, px, self.look.dark, tapa, pared.as_deref()) } else { None };
        if t.para == Para::Bandeja { self.abre_bandeja(t.lugar, f); return; }
        if let Some(f) = f {
            self.foto_n = (self.foto_n + 1) & 0x7fff;
            if t.para == Para::Rotulo || t.para == Para::Dock { self.pin.olvida_rotulo(); }
            self.pant[i].vistas.push(Detras { para: t.para, id: self.foto_n, lugar: t.lugar, f: Rc::new(f) });
        }
        for q in match t.para { Para::Panel => &[Que::Panel, Que::Tapa][..], Para::Globo => &[Que::Globo], Para::Isla => &[Que::Isla], Para::Barra => &[Que::Barra], _ => &[Que::Dock] } { self.pant[i].ensucia(*q); }
    }
    /// Sobre qué se dibuja una pieza: su copia si la tiene, o tu fondo. Con su vidrio y el número que la distingue
    fn lo_de(&self, i: usize, para: Para, k: &str) -> (Option<Rc<Fondo>>, Vidrio, u32) {
        match self.pant[i].vista(para) {
            Some(v) => (Some(v.f.clone()), self.vid_sobre(k, &v.f), DETRAS | v.id << 16 | self.ver & 0xffff),
            None => (self.pant[i].fondo.clone(), self.vid(k), self.ver & !DETRAS),
        }
    }
    /// Lo que se esconde y vuelve (barra, dock) o crece sobre una ventana (la isla) también mira qué tiene detrás, justo antes de moverse.
    /// Cierto si hay que esperar la copia.
    fn asoma_antes(&mut self, i: usize, q: Que) -> bool {
        if !self.mira_detras() || self.pant[i].fondo.is_none() { return false; }
        let (para, sale, lejos) = match q {
            Que::Barra => (Para::Barra, self.est.bar_hide && !self.barra_fuera(i), self.pant[i].barra.mov.v.get("by").is_some_and(|v| v.0 < -58.0)),
            Que::Dock => (Para::Dock, self.dock.hide && !self.dock_fuera(i), self.pant[i].dock.mov.v.get("dy").is_some_and(|v| v.0 > dock_alto(self.tema.esc) + 20.0)),
            Que::Isla => { let c = self.cara(i); (Para::Isla, matches!(c, Cara::Grande | Cara::Aviso) && !self.isla_fuera(i) && self.est.island, true) }
            _ => return false,
        };
        let ya = self.pant[i].pidio.contains(&para);
        if !sale { if ya && q != Que::Isla && lejos { self.pant[i].olvida(para); } return false; }
        if ya || !lejos || self.pant[i].tapada { return false; }
        let (w, h) = (self.pant[i].w, self.pant[i].h);
        let r = match q { Que::Barra => R::new(0.0, 0.0, w, 100.0), Que::Dock => { let a = self.alto_dock() as f32 + 16.0; R::new(0.0, h - a, w, a) } _ => R::new(w / 2.0 - 256.0, 0.0, 512.0, 240.0) };
        self.pide_vista(i, para, r)
    }
    /// El nombre que sale sobre el dock cae encima de las ventanas: se copia esa franja al llegar el mouse
    fn pide_rotulo(&mut self, i: usize) {
        if self.dock.hide || self.pant[i].rotulo.is_some() || self.pant[i].dock_r.w <= 0.0 { return; }
        let (y, w) = (self.pant[i].dock_r.y, self.pant[i].w);
        self.pide_vista(i, Para::Rotulo, R::new(0.0, y - 64.0, w, 62.0));
    }
    /// La bandeja la dibuja Quickshell: se le deja lista la imagen de lo que va a tapar y luego se abre
    fn pide_bandeja(&mut self, i: usize) -> bool { let (w, h) = (self.pant[i].w, self.pant[i].h); self.pide_vista(i, Para::Bandeja, R::new(w - 340.0, 40.0, 340.0, h - 40.0)) }
    fn abre_bandeja(&mut self, l: R, f: Option<Fondo>) {
        for p in &mut self.pant { p.olvida(Para::Bandeja); }
        let ruta = std::env::var("XDG_RUNTIME_DIR").ok().map(|d| PathBuf::from(d).join("quantum-cristal-bandeja.png"));
        if let (Some(f), Some(r)) = (f, ruta) {
            let v = self.vid_sobre("todo", &f);
            if f.guarda(&r, v.px, v.br) { let t = v.tinte.map(|c| (c * 1000.0).round() / 1000.0); manda!({"do": "tray", "f": r, "x": l.x, "y": l.y, "w": l.w, "h": l.h, "tinte": t}); return; }
        }
        orden("tray");
    }

    // -------------------------------------------------------------- dibujo
    fn pinta_todo(&mut self) {
        if self.look.ink.is_empty() { return; } // todavía no se sabe de qué color es
        for i in 0..self.pant.len() { for q in TODAS { self.pinta(i, q); } }
        if !self.dicho && !self.pant.is_empty() && self.pant.iter().all(|p| p.barra.buf.is_some() && p.dock.buf.is_some()) { self.dicho = true; orden("listo"); }
    }
    fn pinta(&mut self, i: usize, q: Que) {
        let paso = self.paso();
        if self.pant[i].s(q).is_none_or(|s| !s.lista || !s.sucia || s.espera.is_some() || s.w == 0 || s.h == 0 || (s.movia && s.ultimo.elapsed() < paso)) { return; }
        if self.pant[i].espera(q) || self.asoma_antes(i, q) { return; } // todavía no se sabe qué hay detrás
        let raton = self.raton.filter(|r| r.0 == i && r.1 == q).map(|r| (r.2, r.3));
        let mide = self.med.empieza();
        if q == Que::Tapa && self.vistas.is_some() && self.pant[i].abierto() != Some(Panel::Energia) { self.lamina(i, mide); return; }
        // la superficie se saca un momento: así el resto se puede consultar mientras se dibuja
        let mult = self.mult(match q { Que::Barra => "barra", Que::Dock | Que::Globo => "dock", Que::Isla => "isla", Que::Tapa => "energia", Que::Panel => self.pant[i].vivo.as_ref().map_or("todo", |v| clave(v.q)) });
        let p = &mut self.pant[i];
        let mut pix;
        let antes;
        let (w, h);
        let sigue_el_ultimo = q == Que::Panel && p.vivo.as_ref().is_some_and(|v| v.cierra && v.capa.is_none());
        {
            let s = p.sm(q).unwrap();
            // si venía quieta, el primer paso es el de un cuadro: no salta
            s.mov.dt = if s.movia { s.ultimo.elapsed().as_secs_f32().clamp(0.001, 0.05) } else { 0.016 };
            s.mov.mult = mult;
            s.mov.sigue = false;
            s.sucia = false;
            s.zonas.clear();
            (w, h) = (s.w, s.h);
            antes = s.pix.take().filter(|x| x.width() == w && x.height() == h);
            pix = s.otro.take().filter(|x| x.width() == w && x.height() == h).unwrap_or_else(|| Pixmap::new(w, h).unwrap());
            // el cierre parte del último cuadro que se vio
            if sigue_el_ultimo && let Some(a) = &antes { pix.data_mut().copy_from_slice(a.data()); }
        }
        let mut region: Vec<R> = vec![];
        let mut menos: Vec<R> = vec![];
        match q {
            Que::Barra => self.pinta_barra(i, &mut pix, raton, &mut region),
            Que::Dock => self.pinta_dock(i, &mut pix, raton, &mut region),
            Que::Isla => self.pinta_isla(i, &mut pix, raton, &mut region),
            Que::Globo => self.pinta_globo(i, &mut pix, raton, &mut region),
            Que::Panel => if !self.pinta_panel(i, &mut pix, raton, &mut region) { return },
            Que::Tapa => {
                let estilo = self.aj.de("energia").estilo;
                let p = &mut self.pant[i];
                let osc = if p.abierto() == Some(Panel::Energia) { p.tapa.as_mut().unwrap().mov.a("osc", 0.5, 16.0) } else { 0.0 };
                pix.fill(Tinta::from_rgba(0.0, 0.0, 0.0, osc).unwrap());
                // con un hueco donde va el panel: da igual cuál ponga encima el escritorio
                if let Some(v) = &p.vivo { menos.push(v.r); if osc > 0.0 {
                    let q = R::new(v.r.x + 1.0, v.r.y + 1.0, v.r.w - 2.0, v.r.h - 2.0);
                    hueco(&mut pix, q, 39.0);
                    // mientras el panel llega, el hueco también está oscuro: si no, se ve un rectángulo claro
                    if v.pk < 1.0 { caja(&mut pix, q, 39.0, [0.0, 0.0, 0.0, osc * (1.0 - entrada(&estilo, v.pk, false).0)]); p.tapa.as_mut().unwrap().mov.sigue = true; }
                } } else { menos.push(p.globo_r); }
                region.push(R::new(0.0, 0.0, w as f32, h as f32));
                // la barra, la isla y el dock siguen vivos debajo: un clic allí funciona a la primera
                if p.vivo.is_some() && osc == 0.0 { menos.extend([p.barra_r, p.isla_r, p.dock_r]); }
            }
        }
        // a la pantalla
        let Some(s) = self.pant[i].sm(q) else { return };
        let sf = s.capa.wl_surface().clone();
        s.vista = None;
        // si quedó igual que lo que ya está en pantalla no se manda nada; si no, solo la zona distinta
        let zona = medida::cuenta(medida::COLOR, || match &antes { Some(a) if s.buf.is_some() => cambio(a.data(), pix.data(), w, h), _ => Some((0, 0, w as i32, h as i32)) });
        let toda = [region.clone(), menos.clone()].concat();
        let otra_region = !s.region_puesta || s.region != toda;
        let Some(zona) = zona else {
            if otra_region { Self::pon_region(&self.comp, s, &region, &menos, toda); }
            if otra_region || s.debe { s.capa.commit(); s.debe = false; }
            (s.pix, s.otro) = (antes, Some(pix));
            s.movia = s.mov.sigue;
            s.sucia |= s.movia;
            s.ultimo = Instant::now();
            // sin envío no hay aviso del escritorio: el próximo paso se da en un cuadro
            if s.movia { s.espera = Instant::now().checked_sub(Duration::from_millis(285)); }
            self.med.termina(mide, nombre(q), 0, s.movia, false);
            return;
        };
        let abgr = self.shm.formats().contains(&wl_shm::Format::Abgr8888);
        let Ok((buf, dest)) = self.pool.create_buffer(w as i32, h as i32, w as i32 * 4, if abgr { wl_shm::Format::Abgr8888 } else { wl_shm::Format::Argb8888 }) else { eprintln!("sin memoria compartida"); s.sucia = true; return };
        // si Wayfire acepta el mismo orden de colores, es una copia directa
        medida::cuenta(medida::COLOR, || if abgr { dest[..pix.data().len()].copy_from_slice(pix.data()) } else { for (o, c) in dest.chunks_exact_mut(4).zip(pix.data().chunks_exact(4)) { let v = u32::from_le_bytes([c[0], c[1], c[2], c[3]]); o.copy_from_slice(&((v & 0xff00ff00) | ((v & 0xff) << 16) | ((v >> 16) & 0xff)).to_le_bytes()); } });
        if otra_region { Self::pon_region(&self.comp, s, &region, &menos, toda); }
        if buf.attach_to(&sf).is_err() { s.sucia = true; return; }
        sf.damage_buffer(zona.0, zona.1, zona.2, zona.3);
        sf.frame(&self.qh, sf.clone());
        s.espera = Some(Instant::now());
        self.med.pide(&sf, &self.qh);
        s.capa.commit();
        s.debe = false;
        let nueva = s.buf.is_none();
        s.buf = Some(buf);
        if q != Que::Tapa { s.pix = Some(pix); s.otro = antes; }
        s.movia = s.mov.sigue;
        s.sucia |= s.movia;
        s.ultimo = Instant::now();
        self.med.termina(mide, nombre(q), (zona.2 * zona.3) as u32, s.movia, nueva);
    }
    fn pon_region(comp: &CompositorState, s: &mut Sup, region: &[R], menos: &[R], toda: Vec<R>) {
        if let Ok(rg) = Region::new(comp) {
            for r in region { rg.add(r.x.floor() as i32, r.y.floor() as i32, r.w.ceil() as i32, r.h.ceil() as i32); }
            for r in menos { rg.subtract(r.x.floor() as i32, r.y.floor() as i32, r.w.ceil() as i32, r.h.ceil() as i32); }
            s.capa.set_input_region(Some(rg.wl_region()));
        }
        s.region = toda; s.region_puesta = true;
    }
    /// La lámina invisible que recibe los clics de afuera: un solo píxel transparente que Wayfire estira
    fn lamina(&mut self, i: usize, mide: medida::Inicio) {
        let p = &mut self.pant[i];
        let menos = if let Some(v) = &p.vivo { vec![v.r, p.barra_r, p.isla_r, p.dock_r] } else { vec![p.globo_r] };
        let (Some(s), Some(vs)) = (p.tapa.as_mut(), self.vistas.as_ref()) else { return };
        s.sucia = false;
        let region = [R::new(0.0, 0.0, s.w as f32, s.h as f32)];
        let toda = [&region[..], &menos[..]].concat();
        let sf = s.capa.wl_surface().clone();
        if s.region != toda { Self::pon_region(&self.comp, s, &region, &menos, toda); }
        let nueva = s.buf.is_none();
        if nueva {
            let Ok((buf, dest)) = self.pool.create_buffer(1, 1, 4, wl_shm::Format::Argb8888) else { s.sucia = true; return };
            dest.fill(0);
            if buf.attach_to(&sf).is_err() { s.sucia = true; return; }
            sf.damage_buffer(0, 0, 1, 1);
            s.buf = Some(buf);
        }
        let v = s.vista.get_or_insert_with(|| Estirado(vs.get_viewport(&sf, &self.qh, ())));
        v.0.set_destination(s.w as i32, s.h as i32);
        self.med.pide(&sf, &self.qh);
        s.capa.commit();
        s.ultimo = Instant::now();
        self.med.termina(mide, "tapa", 1, false, nueva);
    }

    /// El vidrio de una pieza: si nada cambió se reutiliza el de antes
    fn base(p: &mut Pantalla, q: Que, pix: &mut Pixmap, v: &[(R, f32)], vid: Vidrio, o: (f32, f32), ver: u32, sombra: Sombra, op: f32, f: Option<&Fondo>) {
        let s = p.sm(q).unwrap();
        let (a, b) = (v[0].0, v[v.len() - 1].0);
        let k = Clave { r: R::new(a.x, a.y, a.w, b.y + b.h - a.y), ox: o.0, oy: o.1, ver, radio: v[0].1, op, partes: altos(v) };
        if let Some((c, m)) = &s.cristal && *c == k && m.width() == pix.width() && m.height() == pix.height() { pix.data_mut().copy_from_slice(m.data()); return; }
        pix.fill(Tinta::TRANSPARENT);
        medida::cuenta(medida::VIDRIO, || for (r, rad) in v { vidrio(pix, f, *r, *rad, o.0, o.1, vid, sombra, op); });
        // mientras cambia de tamaño no vale la pena guardarlo
        s.cristal = if s.mov.sigue { None } else { Some((k, pix.clone())) };
    }
    fn pinta_barra(&mut self, i: usize, pix: &mut Pixmap, raton: Option<(f32, f32)>, region: &mut Vec<R>) {
        let fuera = self.barra_fuera(i);
        let (fd, vid, ver) = self.lo_de(i, Para::Barra, "barra");
        self.tema.gota = gotas(vid);
        let p = &mut self.pant[i];
        let mut r = barra_mide(&mut self.pin, &self.est, &self.reloj, pix.width() as f32);
        let dy = p.barra.mov.a("by", if fuera { -60.0 } else { 0.0 }, 24.0).round();
        if p.tapada { pix.fill(Tinta::TRANSPARENT); p.barra_r = R::default(); return; }
        r.y += dy;
        // pegada: una franja más grande que la pantalla, así solo se ve su filo de abajo
        let (f, rad) = if self.est.bar_flat { (R::new(-24.0, -24.0 + dy, pix.width() as f32 + 48.0, 70.0), 2.0) } else { (r, BARRA_H / 2.0) };
        Self::base(p, Que::Barra, pix, &[(f, rad)], vid, (0.0, 0.0), ver, SOMBRITA, self.est.bar_op.unwrap_or(1.0), fd.as_deref());
        let s = &mut p.barra;
        let mut c = Ctx { p: pix, pin: &mut self.pin, mov: &mut s.mov, tema: &self.tema, zonas: &mut s.zonas, raton, apretado: self.apretado.is_some() };
        piezas::barra(&mut c, r, &self.est, &self.reloj);
        p.barra_r = r;
        // escondida queda una rayita invisible para asomarla
        region.push(if fuera { R::new(0.0, 0.0, pix.width() as f32, 3.0) } else if self.est.bar_hide { R::new(r.x, 0.0, r.w, r.y + r.h) } else { r });
    }
    fn pinta_dock(&mut self, i: usize, pix: &mut Pixmap, raton: Option<(f32, f32)>, region: &mut Vec<R>) {
        let fuera = self.dock_fuera(i);
        let (fd, vid, ver) = self.lo_de(i, Para::Dock, "dock");
        let (fr, vr, _) = self.lo_de(i, if self.dock.hide { Para::Dock } else { Para::Rotulo }, "todo");
        self.tema.gota = gotas(vid);
        let (w, h) = (pix.width() as f32, pix.height() as f32);
        let esc = self.tema.esc;
        let ab: HashMap<String, f32> = self.abriendo.iter().map(|(k, t)| (k.clone(), t.elapsed().as_secs_f32())).collect();
        let p = &mut self.pant[i];
        let an = p.dock.mov.a("dockw", dock_ancho(&self.dock, esc), 24.0);
        let dy = p.dock.mov.a("dy", if fuera { dock_alto(esc) + 24.0 } else { 0.0 }, 24.0).round();
        let oy = p.h - h;
        if p.tapada { pix.fill(Tinta::TRANSPARENT); p.dock_r = R::default(); p.rotulo = None; return; }
        let (f, rad) = dock_forma(&self.dock, esc, w, h + dy, an);
        Self::base(p, Que::Dock, pix, &[(f, rad)], vid, (0.0, oy), ver, SOMBRITA, self.dock.op.unwrap_or(1.0), fd.as_deref());
        let s = &mut p.dock;
        let mut c = Ctx { p: pix, pin: &mut self.pin, mov: &mut s.mov, tema: &self.tema, zonas: &mut s.zonas, raton, apretado: self.apretado.is_some() };
        let bajo = medida::cuenta(medida::CONTENIDO, || piezas::dock(&mut c, f, &self.dock, &self.est, self.arrastre.as_ref(), &ab, &self.marca));
        // el nombre se dibuja aquí mismo: aparece en el mismo cuadro y se desliza de una app a otra
        let mut ventanas = None;
        let libre = p.vivo.is_none() && !matches!(p.que_globo, Some(Globo::Menu(_))) && self.arrastre.is_none() && !p.tomas.iter().any(|t| t.para == Para::Rotulo);
        let quiero = bajo.filter(|_| libre).and_then(|b| match b.app.and_then(|a| self.dock.apps.get(a)) {
            Some(a) if a.wins.len() > 1 => { ventanas = Some((Globo::Ventanas(a.id.clone()), b.cx)); None }
            Some(a) => { let t = a.wins.first().map(|w| w.t.as_str()).filter(|t| t.chars().filter(|c| c.is_alphanumeric()).count() > 1 && !normal(t).contains(&normal(&a.name))).unwrap_or(""); Some((a.name.clone(), t.to_string(), b.cx)) }
            None => Some((b.nombre.to_string(), String::new(), b.cx)),
        });
        let on = quiero.is_some();
        if let Some(n) = quiero { if p.rotulo.is_none() { c.mov.fija("tx", n.2); } p.rotulo = Some(n); }
        let a = c.mov.a("ta", if on { 1.0 } else { 0.0 }, 34.0);
        if let Some((n, t, cx)) = &p.rotulo {
            let x = c.mov.a("tx", *cx, 34.0);
            let arriba = f.y.max(0.0) - 8.0;
            rotulo(&mut c, fr.as_deref(), vr, n, t, x, arriba, oy, a, w);
        }
        if a <= 0.01 && !on { p.rotulo = None; }
        let vis = R::new(f.x.max(0.0), f.y, f.w.min(w), h - f.y);
        p.dock_r = R::new(vis.x, vis.y + oy, vis.w, vis.h);
        // hasta el borde de abajo: con el mouse pegado al filo también se acierta
        region.push(if fuera { R::new(0.0, h - 3.0, w, 3.0) } else { vis });
        if raton.is_some() && libre {
            match ventanas { Some((g, cx)) => self.abre_globo(i, g, cx), None => if self.globo_fin.is_none() && self.pant[i].que_globo.is_some() { self.globo_fin = Some(Instant::now() + Duration::from_millis(if on { 1 } else { 180 })); } }
        }
    }
    fn pinta_globo(&mut self, i: usize, pix: &mut Pixmap, raton: Option<(f32, f32)>, region: &mut Vec<R>) {
        let (fd, vid, ver) = self.lo_de(i, Para::Globo, "dock");
        self.tema.gota = gotas(vid);
        let p = &mut self.pant[i];
        let Some(g) = p.que_globo.clone() else { return };
        let r = p.globo_r;
        let f = R::new(16.0, 16.0, r.w, r.h);
        let e = p.globo.as_mut().unwrap().mov.a("globo", 1.0, 34.0);
        Self::base(p, Que::Globo, pix, &[(f, 20.0)], vid, (r.x - 16.0, r.y - 16.0), ver, Sombra(0.34, 12.0), 1.0, fd.as_deref());
        let (Globo::Ventanas(id) | Globo::Menu(id)) = &g;
        let a = self.dock.apps.iter().find(|a| a.id == *id);
        let s = p.globo.as_mut().unwrap();
        let mut c = Ctx { p: pix, pin: &mut self.pin, mov: &mut s.mov, tema: &self.tema, zonas: &mut s.zonas, raton, apretado: self.apretado.is_some() };
        piezas::globo(&mut c, f, &g, a);
        region.push(if matches!(g, Globo::Menu(_)) { f } else { R::new(f.x, f.y, f.w, f.h + 12.0) });
        if e < 0.99 { apaga(pix, e); }
    }
    fn pinta_isla(&mut self, i: usize, pix: &mut Pixmap, raton: Option<(f32, f32)>, region: &mut Vec<R>) {
        let (fuera, cara) = (self.isla_fuera(i), self.cara(i));
        let (anim, cancion) = (self.mult("isla"), self.aj.cancion);
        let (fd, vid, ver) = self.lo_de(i, Para::Isla, "isla");
        self.tema.gota = gotas(vid);
        let w = pix.width() as f32;
        let quieto = self.quieto.contains(&self.pant[i].nombre);
        let p = &mut self.pant[i];
        if cara != p.cara { p.cara = cara; p.cara_t = Instant::now(); p.cara_vieja = p.cara_capa.take(); }
        let abierto = cara == Cara::Aviso && raton.is_some();
        let (tw, th) = isla_tam(cara, &self.mus, self.aviso.as_ref(), cancion, abierto);
        let m = &mut p.isla.mov;
        let (iw, ih) = (m.resorte("iw", tw).max(40.0), m.resorte("ih", th).max(30.0));
        let y = m.a("iy", if fuera { -(th + 30.0) } else { BARRA_Y }, 22.0);
        let f = R::new((w - iw) / 2.0, y, iw, ih);
        let ox = (p.w - w) / 2.0;
        let asomable = fuera && !p.tapada && self.est.island && !quieto;
        if !self.est.island || self.est.bienvenida || y + ih < -14.0 || (fuera && p.tapada) {
            pix.fill(Tinta::TRANSPARENT);
            p.isla.cristal = None; p.isla_r = R::default(); p.cara_vieja = None;
            if asomable { region.push(R::new(w / 2.0 - 120.0, 0.0, 240.0, 8.0)); }
            return;
        }
        let rad = isla_radio(ih);
        Self::base(p, Que::Isla, pix, &[(f, rad)], vid, (ox, 0.0), ver, SOMBRITA, 1.0, fd.as_deref());
        // ya se encogió: vuelve a tu fondo, que es lo que tiene debajo cuando está quieta
        if th <= 46.0 && ih <= 47.0 && p.pidio.contains(&Para::Isla) { p.olvida(Para::Isla); p.isla.mov.sigue = true; }
        // lo de antes se va mientras lo nuevo llega, siempre recortado al vidrio: nunca queda vacía ni se sale nada
        let e = if anim <= 0.0 { 9.0 } else { p.cara_t.elapsed().as_secs_f32() / anim };
        if let Some(v) = &p.cara_vieja { let a = 1.0 - e / 0.09; if a > 0.0 { pega_en(pix, v, f, rad, a, 0); } }
        if e >= 0.09 { p.cara_vieja = None; }
        let entra = ((e - 0.03) / 0.13).clamp(0.0, 1.0);
        let mut capa = p.cara_capa.take().unwrap_or_else(|| Pixmap::new(pix.width(), pix.height()).unwrap());
        capa.fill(Tinta::TRANSPARENT);
        {
            let s = &mut p.isla;
            let mut c = Ctx { p: &mut capa, pin: &mut self.pin, mov: &mut s.mov, tema: &self.tema, zonas: &mut s.zonas, raton, apretado: self.apretado.is_some() };
            let nivel = if self.flash == "brightness" { self.niveles.1 } else { self.niveles.0 };
            let de = |k: &str| self.mem.desl.filter(|d| d.0 == k).map(|d| d.1);
            let datos = Isla { cara, mus: &self.mus, pos: self.pos, aviso: self.aviso.as_ref(), flash: &self.flash, nivel, job: &self.job, reloj: &self.reloj, est: &self.est, ola: self.ola, pista: de("pista"), vol: de("mvol"), marca: &self.marca, cancion, abierto };
            medida::cuenta(medida::CONTENIDO, || piezas::isla(&mut c, R::new(((w - tw) / 2.0).round(), y.round(), tw, th), &datos));
            if entra < 1.0 { c.mov.sigue = true; }
        }
        pega_en(pix, &capa, f, rad, entra, ((1.0 - entra) * 4.0).round() as i32);
        p.cara_capa = Some(capa);
        p.isla_r = R::new(f.x + ox, 0.0, f.w, f.y + f.h);
        // asomada con una ventana maximizada, cubre también el hueco de arriba para que no se cierre
        if !fuera && !quieto { region.push(if self.est.hide_max && self.maxi.contains(&p.nombre) { R::new(f.x, 0.0, f.w, f.y + f.h) } else { f }); }
        if asomable { region.push(R::new(w / 2.0 - 120.0, 0.0, 240.0, 8.0)); }
    }
    /// Devuelve false si el panel terminó de cerrarse
    fn pinta_panel(&mut self, i: usize, pix: &mut Pixmap, raton: Option<(f32, f32)>, region: &mut Vec<R>) -> bool {
        let Some(q) = self.pant[i].vivo.as_ref().map(|v| v.q) else { self.pant[i].panel = None; return false };
        let (mult, estilo) = (self.mult(clave(q)), self.aj.de(clave(q)).estilo);
        let (fd, vid, ver) = self.lo_de(i, Para::Panel, clave(q));
        self.tema.gota = gotas(vid);
        let p = &mut self.pant[i];
        let v = p.vivo.as_mut().unwrap();
        let dt = p.panel.as_ref().unwrap().mov.dt;
        // todos los paneles comparten el mismo tiempo y la misma curva
        v.pk = if mult <= 0.0 { if v.cierra { 0.0 } else { 1.0 } } else if v.cierra { v.pk - dt / (CIERRA * mult) } else { (v.pk + dt / (ABRE * mult)).min(1.0) };
        if v.cierra && v.pk <= 0.0 {
            if let Some((c, m)) = p.panel.as_mut().and_then(|s| s.cristal.take()).filter(|c| c.0.ver & DETRAS == 0) { p.vidrios.retain(|x| x.0 != v.q); p.vidrios.push((v.q, c, m)); }
            p.vivo = None; p.panel = None; p.olvida(Para::Panel);
            if self.raton.is_some_and(|r| r.0 == i && r.1 == Que::Panel) { self.raton = None; }
            // las que no se pudieron leer se vuelven a intentar la próxima vez
            if !self.est.wall { let Cristal { minis, pedidos, minis_uso, .. } = self; minis.retain(|k, m| { if m.is_none() { pedidos.remove(k); minis_uso.retain(|x| x != k); } m.is_some() }); }
            unsafe { libc::malloc_trim(0); } // lo que usó el panel vuelve al sistema
            return false;
        }
        let (q, r, pk, cierra) = (v.q, v.r, v.pk, v.cierra);
        let (ox, oy) = ((r.x - AIRE).max(0.0), (r.y - AIRE).max(0.0));
        let f = R::new(r.x - ox, r.y - oy, r.w, r.h);
        let datos = Datos { est: &self.est, reloj: &self.reloj, dock: &self.dock, mus: &self.mus, menu: &self.menu, rec: &self.rec, cfg: &self.cfg, centro: &self.centro, fondos: &self.fondos, nivel: self.niveles, sis: &self.sis, minis: &self.minis, modo: &self.modo, red: &self.red, copias: &self.copias, vents: &self.vents, letra: &self.letra, pos: self.pos };
        let partes = piezas_de(q, f, &datos);
        let quieto = pk >= 1.0 && !cierra;
        let mut capa = p.vivo.as_mut().unwrap().capa.take().filter(|c| c.width() == pix.width() && c.height() == pix.height());
        // al cerrar se usa el último cuadro tal como estaba
        if cierra && capa.is_none() { capa = Some(pix.clone()); }
        let hecho = capa.is_some() && (cierra || !p.vivo.as_ref().unwrap().de_nuevo);
        if quieto || !hecho {
            Self::base(p, Que::Panel, pix, &partes, vid, (ox, oy), ver, SOMBRA, 1.0, fd.as_deref());
            let s = p.panel.as_mut().unwrap();
            let mut c = Ctx { p: pix, pin: &mut self.pin, mov: &mut s.mov, tema: &self.tema, zonas: &mut s.zonas, raton: if quieto { raton } else { None }, apretado: self.apretado.is_some() };
            medida::cuenta(medida::CONTENIDO, || paneles::pinta(&mut c, q, f, &datos, &mut self.mem));
        }
        let v = p.vivo.as_mut().unwrap();
        let s = p.panel.as_mut().unwrap();
        v.de_nuevo = false;
        if !quieto {
            // mientras entra o sale se dibuja una sola vez y se mueve entero, vidrio incluido
            if !hecho { v.zonas = s.zonas.clone(); capa = Some(pix.clone()); } else if !cierra { s.zonas = v.zonas.clone(); }
            let capa = capa.unwrap();
            let (a, e, dy) = entrada(&estilo, pk, cierra);
            medida::cuenta(medida::MUEVE, || transforma(pix, &capa, f.cx(), f.cy(), e, dy, a));
            v.capa = Some(capa);
            s.mov.sigue = true;
        }
        if !cierra { for (r, _) in partes { region.push(r); } }
        true
    }

    // -------------------------------------------------------------- ratón
    fn zona(&self, i: usize, q: Que, x: f32, y: f32) -> Option<(R, Acc)> { self.pant.get(i)?.s(q)?.zonas.iter().rev().find(|z| z.0.tiene(x, y)).cloned() }
    /// En el dock y la barra el filo de la pantalla también cuenta
    fn ajusta(&self, i: usize, q: Que, y: f32) -> f32 {
        let p = &self.pant[i];
        match q { Que::Dock => { let r = p.dock_r; y.min(r.y - (p.h - p.dock.h as f32) + dock_alto(self.tema.esc) - 8.0 * self.tema.esc) } Que::Barra => y.max(p.barra_r.y + 5.0), _ => y }
    }
    fn mueve(&mut self, i: usize, q: Que, x: f32, y: f32) {
        let y = self.ajusta(i, q, y);
        let antes = self.raton.and_then(|r| self.zona(r.0, r.1, r.2, r.3)).map(|z| z.0);
        let otra = self.raton.is_none_or(|r| r.0 != i || r.1 != q);
        self.raton = Some((i, q, x, y));
        let z = self.zona(i, q, x, y);
        if let Some((_, a, x0)) = &self.apretado {
            let (a, x0) = (a.clone(), *x0);
            match a {
                Acc::App(n) if q == Que::Dock && (self.arrastre.is_some() || (x - x0).abs() > 10.0) => {
                    if self.arrastre.is_none() { self.cierra_globos(); }
                    self.arrastre = Some(Arrastre { i: n, dx: x - x0 });
                    self.pant[i].dock.sucia = true;
                }
                Acc::Desl(k) => self.lleva(k, i, q, x),
                _ => {}
            }
        }
        if q == Que::Panel && !otra { self.mem.con_teclas = false; if self.cambia && let Some((_, Acc::Cmd(k))) = &z && let Some(n) = k.strip_prefix("vent:").and_then(|n| n.parse().ok()) && n != self.mem.sel { self.mem.sel = n; self.pant[i].ensucia(q); } }
        if otra || antes != z.as_ref().map(|z| z.0) { self.pant[i].ensucia(q); }
        if otra { match q {
            Que::Isla => { manda!({"do": "hover", "v": true}); if self.est.hide_max { self.pant[i].asoma = true; } }
            Que::Globo => self.globo_fin = None,
            Que::Panel => manda!({"do": "tab_hover", "v": true}),
            Que::Dock => { self.pant[i].dock_hasta = None; self.pide_rotulo(i); }
            Que::Barra => self.pant[i].barra_hasta = None,
            Que::Tapa => {}
        } }
        let c = if z.is_some_and(|z| z.1 != Acc::Nada) { CursorIcon::Pointer } else { CursorIcon::Default };
        if c != self.cursor || otra { self.cursor = c; if let Some(p) = &self.puntero { let _ = p.set_cursor(&self.conn, c); } }
    }
    /// Arrastrar cualquier línea: canción, volumen, brillo o tinte
    fn lleva(&mut self, k: &'static str, i: usize, q: Que, x: f32) {
        let Some(z) = self.pant[i].s(q).and_then(|s| s.zonas.iter().find(|z| z.1 == Acc::Desl(k)).map(|z| z.0)) else { return };
        let v = ((x - z.x - 18.0) / (z.w - 36.0)).clamp(0.0, 1.0);
        let antes = self.mem.desl.map(|d| d.1).unwrap_or(-1.0);
        self.mem.desl = Some((k, v));
        self.pant[i].ensucia(q);
        match k {
            "pista" => {}
            "a_px" => { let t = |v: f32| (2.0 + 38.0 * v).round(); if antes < 0.0 || t(v) != t(antes) { manda!({"do": "ajuste", "k": "px", "v": t(v)}); } }
            "a_tinte" | "a_borde" => { let e = if k == "a_tinte" { 0.9 } else { 1.0 }; let t = |v: f32| (v * e * 50.0).round() / 50.0; if antes < 0.0 || t(v) != t(antes) { manda!({"do": "ajuste", "k": &k[2..], "v": t(v)}); } }
            _ => if (v - antes).abs() > 0.004 { manda!({"do": "desl", "k": k, "v": v}); }
        }
    }
    fn aprieta(&mut self, i: usize, q: Que, b: u32, x: f32, y: f32) {
        let y = self.ajusta(i, q, y);
        if q == Que::Tapa && self.cambia { self.deja(); return; }
        if q == Que::Tapa { self.cierra_globos(); if self.pant[i].vivo.is_some() { self.cierra(); } return; }
        let Some((_, a)) = self.zona(i, q, x, y) else { return };
        if b == BTN_LEFT { if let Acc::Desl(k) = a { self.lleva(k, i, q, x); } }
        self.apretado = Some((b, a, x));
        self.pant[i].ensucia(q);
    }
    fn suelta(&mut self, i: usize, q: Que, b: u32, x: f32, y: f32) {
        let y = self.ajusta(i, q, y);
        let Some((b0, a, _)) = self.apretado.take() else { return };
        self.pant[i].ensucia(q);
        if b0 != b { return; }
        if let Some((k, v)) = self.mem.desl.take() {
            if k == "pista" { self.pos = v * self.mus.len; manda!({"do": "seek", "v": self.pos}); }
            self.toca(Que::Isla);
            return;
        }
        if let Some(k) = self.arrastre.take() {
            let n = destino(&k, self.dock.apps.len(), self.tema.esc);
            if n != k.i && k.i < self.dock.apps.len() {
                let app = self.dock.apps.remove(k.i);
                manda!({"do": "move", "id": app.id, "to": n});
                self.dock.apps.insert(n, app); // se ve ya; Quantum lo confirma enseguida
            }
            self.toca(Que::Dock);
            return;
        }
        // solo cuenta si se suelta donde se apretó
        if self.zona(i, q, x, y).map(|z| z.1) != Some(a.clone()) { return; }
        let der = b == BTN_RIGHT;
        match a {
            Acc::Di("cc") if der && q == Que::Barra => if !self.pide(Some(Panel::Centro), true) { orden("wifi") },
            // «mostrar escritorio» con un panel abierto: primero se va el panel
            Acc::Di(k) if b == BTN_LEFT => { if k == "desktop" && self.pant[i].vivo.is_some() { self.cierra(); }
                match k { "launcher" => self.atajo(k), "cc" => self.atajo("controlCenter"), "dash" => self.atajo("dashboard"), "session" => self.atajo(k), _ => orden(k) }
            }
            Acc::Bandeja if b == BTN_LEFT => if self.est.tray_open || !self.pide_bandeja(i) { orden("tray") },
            Acc::Aviso(n) if b == BTN_LEFT => manda!({"do": "notif", "i": n}),
            Acc::Aviso(_) if der => manda!({"do": "notif", "i": -1}),
            Acc::Win(n) => if let Some(Globo::Ventanas(id)) = self.pant[i].que_globo.clone() {
                manda!({"do": if b == BTN_MIDDLE { "winclose" } else { "win" }, "id": id, "i": n});
                if b != BTN_MIDDLE { self.cierra_globos(); }
            },
            Acc::Menu(k) => if let Some(Globo::Menu(id)) = self.pant[i].que_globo.clone() {
                manda!({"do": k, "id": id});
                if k == "launch" { self.abriendo.insert(id, Instant::now()); }
                self.cierra_globos();
            },
            Acc::Cmd(s) => if b == BTN_LEFT { self.cmd(&s) } else if der { if let Some(k) = s.strip_prefix("tile:") { manda!({"do": "mas", "k": k}); } },
            Acc::App(n) => {
                let Some(app) = self.dock.apps.get(n) else { return };
                let (id, vacia, entra) = (app.id.clone(), app.wins.is_empty(), app.entry);
                let cx = self.pant[i].dock.zonas.iter().find(|z| z.1 == Acc::App(n)).map(|z| z.0.cx()).unwrap_or(x);
                if self.pant[i].vivo.is_some() { self.cierra(); }
                if der { self.cierra_globos(); self.pant[i].tapa = None; self.pant[i].vivo = None; self.pant[i].panel = None; self.abre_globo(i, Globo::Menu(id), cx); return; }
                let nueva = b == BTN_MIDDLE || vacia;
                if nueva && !entra { return; }
                if nueva { if self.abriendo.contains_key(&id) { return; } self.abriendo.insert(id.clone(), Instant::now()); }
                manda!({"do": if nueva { "launch" } else { "app" }, "id": id, "x": (cx / self.pant[i].w - 0.5) * 2.0});
            }
            _ => {}
        }
    }
    fn gira(&mut self, i: usize, q: Que, dis: f64, x: f32, y: f32) {
        // lo que se desplaza sigue a la rueda sin escalones
        if q == Que::Panel && self.mem.tope > 0.0 && self.pant[i].abierto() != Some(Panel::Fondos) && !matches!(self.zona(i, q, x, y), Some((_, Acc::Desl(_)))) {
            self.mem.roll = (self.mem.roll + dis as f32 * 104.0).clamp(0.0, self.mem.tope);
            self.pant[i].ensucia(q);
            return;
        }
        self.rueda += dis;
        if self.rueda.abs() < 1.0 { return; }
        let n = -self.rueda.signum() as i32;
        self.rueda = 0.0;
        if q == Que::Panel && self.pant[i].abierto() == Some(Panel::Fondos) { self.pasa_fondo(-n); return; }
        match (q, self.zona(i, q, x, y).map(|z| z.1)) {
            (Que::Barra, Some(Acc::Di("cc"))) => manda!({"do": "vol", "d": n}),
            (Que::Isla, Some(Acc::Desl("pista"))) => manda!({"do": "seekby", "d": n * 5}),
            (Que::Isla, Some(Acc::Desl("mvol"))) => manda!({"do": "desl", "k": "mvol", "v": (self.mus.vol + n as f32 * 0.05).clamp(0.0, 1.0)}),
            (Que::Panel, Some(Acc::Desl("vol"))) => manda!({"do": "vol", "d": n}),
            _ => {}
        }
    }
    fn sale(&mut self, i: usize, q: Que) {
        if self.sobre(i, q) { self.raton = None; }
        let Some(p) = self.pant.get_mut(i) else { return };
        p.ensucia(q);
        let luego = |ms| Some(Instant::now() + Duration::from_millis(ms));
        match q {
            Que::Isla => { p.asoma = false; manda!({"do": "hover", "v": false}); }
            Que::Panel => manda!({"do": "tab_hover", "v": false}),
            Que::Dock => p.dock_hasta = if self.dock.hide { luego(450) } else { None },
            Que::Barra => p.barra_hasta = if self.est.bar_hide { luego(450) } else { None },
            _ => {}
        }
        if matches!(q, Que::Dock | Que::Globo) && matches!(self.pant[i].que_globo, Some(Globo::Ventanas(_))) { self.globo_fin = luego(180); }
    }

    // -------------------------------------------------------------- lo que se toca en un panel
    fn cmd(&mut self, s: &str) {
        let (k, v) = s.split_once(':').unwrap_or((s, ""));
        match k {
            "l" => {
                let m = &mut self.mem;
                match v {
                    "vidrio" => { m.vista = if m.vista == Vista::Vidrio { Vista::Inicio } else { Vista::Vidrio }; m.busca.clear(); }
                    "borra" => m.busca.clear(),
                    "pesta0" => m.pesta = 0,
                    "pesta1" => m.pesta = 1,
                    "pesta2" => m.pesta = 2,
                    "mes-" => m.mes -= 1, "mes+" => m.mes += 1, "mes0" => m.mes = 0,
                    _ => {}
                }
                m.sel = 0; m.roll = 0.0;
                self.acomoda_panel();
                self.toca(Que::Panel);
            }
            "cat" => { let m = &mut self.mem; m.cat = v.parse().unwrap_or(0); m.vista = Vista::Inicio; m.sel = 0; m.roll = 0.0; self.toca(Que::Panel); }
            "pw" => manda!({"do": "perfil", "n": v.parse::<u8>().unwrap_or(1)}),
            "ffil" => manda!({"do": "ffil", "n": v.parse::<u8>().unwrap_or(0)}),
            "franja" => manda!({"do": "franja", "n": v.parse::<u8>().unwrap_or(0)}),
            "lado" => manda!({"do": "lado", "id": v}),
            "abre" => manda!({"do": "abre", "id": v}),
            "preset" => manda!({"do": "preset", "v": v}),
            "blur" => manda!({"do": "blur", "v": v.parse::<u8>().unwrap_or(1)}),
            "tile" | "mas" | "modo" => manda!({"do": k, "k": v}),
            "en" => manda!({"do": "energia", "k": v}),
            "av" => manda!({"do": "aviso", "i": v.parse::<i32>().unwrap_or(-1), "j": 99}),
            "avx" => manda!({"do": "aviso", "i": v.parse::<i32>().unwrap_or(-1), "j": -1}),
            "ava" => if let Some((a, b)) = v.split_once(':') { manda!({"do": "aviso", "i": a.parse::<i32>().unwrap_or(-1), "j": b.parse::<i32>().unwrap_or(-1)}); },
            "red" => if let Some(x) = v.parse::<usize>().ok().and_then(|i| self.red.lista.get(i)) { manda!({"do": "red", "n": x.n}); },
            "red_ok" => self.conecta(),
            "red_ojo" => { self.mem.ve_clave = !self.mem.ve_clave; self.toca(Que::Panel); }
            "copia" => manda!({"do": "copia", "id": v}),
            "vent" => { self.mem.sel = v.parse().unwrap_or(0); self.elige(); }
            "fondo" => { self.mem.vuelta = v.parse().unwrap_or(0); self.mem.fondo = self.mem.vuelta.rem_euclid(self.fondos.lista.len().max(1) as i32) as usize; self.pide_minis(); self.fondo_fin = None; self.pon_fondo(); self.toca(Que::Panel); }
            _ => orden(k),
        }
    }
    fn conecta(&mut self) {
        if self.mem.clave.chars().count() < 8 { return; } // WPA no admite menos
        manda!({"do": "red_clave", "v": self.mem.clave});
        self.mem.clave.clear();
        self.toca(Que::Panel);
    }
    fn pon_fondo(&mut self) { if let Some(f) = self.fondos.lista.get(self.mem.fondo) { if f.p != self.fondos.cur { manda!({"do": "fondo", "p": f.p}); } } }
    fn pasa_fondo(&mut self, d: i32) {
        let n = self.fondos.lista.len() as i32;
        if n == 0 { return; }
        self.mem.vuelta = if n >= 7 { self.mem.vuelta + d } else { (self.mem.vuelta + d).clamp(0, n - 1) };
        self.mem.fondo = self.mem.vuelta.rem_euclid(n) as usize;
        self.pide_minis();
        // se pone solo al detenerse: pasar rápido por muchos no cambia todo el sistema cada vez
        self.fondo_fin = Some(Instant::now() + Duration::from_millis(350));
        self.toca(Que::Panel);
    }
    fn tecla(&mut self, e: KeyEvent) {
        let Some(q) = self.pant.iter().find_map(|p| p.abierto()) else { return };
        let k = e.keysym;
        if q == Panel::Cambia {
            match k {
                Keysym::Escape => self.deja(),
                Keysym::Tab | Keysym::Right | Keysym::Down => self.pasa(1),
                Keysym::ISO_Left_Tab | Keysym::Left | Keysym::Up => self.pasa(-1),
                Keysym::Return | Keysym::KP_Enter | Keysym::space => self.elige(),
                _ => {}
            }
            return;
        }
        let pide = q == Panel::Centro && self.est.wifi && !self.red.pide.is_empty();
        if k == Keysym::Escape {
            if pide { orden("red_no"); return; }
            if q == Panel::Centro && self.est.wifi { orden("wifi_atras"); return; }
            if q == Panel::Copias && !self.mem.busca.is_empty() { self.cmd("l:borra"); return; }
            if q != Panel::Menu { self.cierra(); return; }
        }
        match q {
            Panel::Centro if pide => match k {
                Keysym::Return | Keysym::KP_Enter => { self.conecta(); return; }
                Keysym::BackSpace => { if self.ctrl { self.mem.clave.clear(); } else { self.mem.clave.pop(); } }
                _ => {
                    let Some(t) = e.utf8.filter(|t| !self.ctrl && !t.chars().any(|c| c.is_control())) else { return };
                    if self.mem.clave.chars().count() < 63 { self.mem.clave.push_str(&t); }
                }
            },
            Panel::Copias => {
                let v = copiados(&self.datos(), &self.mem.busca).iter().map(|c| c.id.clone()).collect::<Vec<_>>();
                let m = &mut self.mem;
                match k {
                    Keysym::Return | Keysym::KP_Enter => { if let Some(id) = v.get(m.sel) { manda!({"do": "copia", "id": id}); } return; }
                    Keysym::Up => { if m.con_teclas { m.sel = m.sel.saturating_sub(1); } m.con_teclas = true; }
                    Keysym::Down => { if m.con_teclas { m.sel = (m.sel + 1).min(v.len().max(1) - 1); } m.con_teclas = true; }
                    Keysym::BackSpace => { if self.ctrl { m.busca.clear(); } else { m.busca.pop(); } m.sel = 0; m.roll = 0.0; }
                    _ => {
                        let Some(t) = e.utf8.filter(|t| !self.ctrl && !t.chars().any(|c| c.is_control())) else { return };
                        if m.busca.chars().count() < 60 { m.busca.push_str(&t); }
                        m.sel = 0; m.roll = 0.0; m.con_teclas = true;
                    }
                }
                let alto = self.alto_panel() - 130.0;
                let y = self.mem.sel as f32 * 46.0;
                if y < self.mem.roll { self.mem.roll = y; } else if y + 46.0 > self.mem.roll + alto { self.mem.roll = y + 46.0 - alto; }
            }
            Panel::Menu => {
                let ev = e;
                let (e, r) = (self.menu.forma(), self.pant.iter().find_map(|p| p.vivo.as_ref()).map(|v| v.r).unwrap_or_default());
                let mut m = std::mem::take(&mut self.mem);
                let mut abre = None;
                {
                    let d = self.datos();
                    let p = menus::plano(e, r, &d, &m);
                    // la primera flecha solo muestra dónde estás
                    let mut va = |x: i32, y: i32| { if m.con_teclas { m.sel = menus::vecina(&p, m.sel, x, y); } m.con_teclas = true; menus::a_la_vista(&p, e, r, &mut m); };
                    match k {
                        Keysym::Up => va(0, -1), Keysym::Down => va(0, 1), Keysym::Left => va(-1, 0), Keysym::Right => va(1, 0),
                        Keysym::Return | Keysym::KP_Enter => abre = p.v.get(m.sel).map(|o| o.id.to_string()),
                        _ => {}
                    }
                }
                self.mem = m;
                if let Some(id) = abre { manda!({"do": "abre", "id": id}); return; }
                let m = &mut self.mem;
                match k {
                    Keysym::Up | Keysym::Down | Keysym::Left | Keysym::Right | Keysym::Return | Keysym::KP_Enter => {}
                    Keysym::Escape => { if !m.busca.is_empty() { m.busca.clear(); } else if m.vista != Vista::Inicio { m.vista = Vista::Inicio; } else { self.cierra(); return; } m.sel = 0; m.roll = 0.0; }
                    Keysym::BackSpace => { if self.ctrl { m.busca.clear(); } else { m.busca.pop(); } m.sel = 0; m.roll = 0.0; }
                    Keysym::Tab | Keysym::ISO_Left_Tab => if e == Estilo::Pulsar && m.busca.is_empty() {
                        let n = menus::categorias(&self.datos()).len();
                        let m = &mut self.mem;
                        m.cat = if k == Keysym::Tab { (m.cat + 1) % n } else { (m.cat + n - 1) % n }; m.sel = 0; m.roll = 0.0; m.vista = Vista::Inicio;
                    },
                    _ => {
                        let Some(t) = ev.utf8.clone().filter(|t| !self.ctrl && !t.chars().any(|c| c.is_control())) else { return };
                        if m.busca.chars().count() < 60 { m.busca.push_str(&t); }
                        m.sel = 0; m.roll = 0.0; m.con_teclas = true;
                    }
                }
                self.acomoda_panel(); // el buscador crece con los resultados
            }
            Panel::Energia => match k {
                Keysym::Left | Keysym::Up => self.mem.energia = (self.mem.energia + 4) % 5,
                Keysym::Right | Keysym::Down | Keysym::Tab => self.mem.energia = (self.mem.energia + 1) % 5,
                Keysym::Return | Keysym::KP_Enter => { manda!({"do": "energia", "k": ENERGIA[self.mem.energia].0}); return; }
                _ => return,
            },
            Panel::Fondos => match k {
                Keysym::Left => self.pasa_fondo(-1), Keysym::Right => self.pasa_fondo(1),
                Keysym::Return | Keysym::KP_Enter => { self.fondo_fin = None; self.pon_fondo(); self.cierra(); return; }
                _ => return,
            },
            Panel::Tablero => match k { Keysym::Left => self.mem.pesta = self.mem.pesta.saturating_sub(1), Keysym::Right | Keysym::Tab => self.mem.pesta = (self.mem.pesta + 1).min(2), _ => return },
            Panel::Centro | Panel::Cambia => return,
        }
        self.toca(Que::Panel);
    }
}
fn hueco(p: &mut Pixmap, r: R, radio: f32) {
    use resvg::tiny_skia::{BlendMode, FillRule, Paint, Transform};
    if let Some(k) = camino(r, radio) { let t = Paint { blend_mode: BlendMode::Clear, anti_alias: true, ..Default::default() }; p.fill_path(&k, &t, FillRule::Winding, Transform::identity(), None); }
}
/// Con el estilo Soluz, cuánto doblan la luz los botones
fn gotas(v: Vidrio) -> f32 { if v.soluz { (v.lente * 0.8).clamp(0.3, 1.2) } else { 0.0 } }
/// Marca de un vidrio hecho con una copia de la pantalla: no se guarda para otra vez
const DETRAS: u32 = 0x8000_0000;
/// Baja la opacidad de todo el lienzo
fn apaga(p: &mut Pixmap, a: f32) { if a < 0.999 { let k = (a.max(0.0) * 256.0) as u32; for b in p.data_mut() { *b = ((*b as u32 * k) >> 8) as u8; } } }

// ------------------------------------------------------------------ protocolo
impl CompositorHandler for Cristal {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, s: &wl_surface::WlSurface, _: u32) { if let Some((i, q)) = self.busca(s) { if let Some(s) = self.pant[i].sm(q) { s.espera = None; } } }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}
impl Dispatch<WpViewporter, ()> for Cristal { fn event(_: &mut Self, _: &WpViewporter, _: wp_viewporter::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
impl Dispatch<WpViewport, ()> for Cristal { fn event(_: &mut Self, _: &WpViewport, _: wp_viewport::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
fn nombre(q: Que) -> &'static str { match q { Que::Barra => "barra", Que::Dock => "dock", Que::Isla => "isla", Que::Tapa => "tapa", Que::Globo => "globo", Que::Panel => "panel" } }
impl OutputHandler for Cristal {
    fn output_state(&mut self) -> &mut OutputState { &mut self.salidas }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) { self.nueva(o); }
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) {
        let Some(t) = self.salidas.info(&o).and_then(|i| i.logical_size) else { return };
        if !self.pant.iter().any(|p| p.salida == o) { self.nueva(o); return; }
        let recta = self.salidas.info(&o).is_some_and(|i| i.transform == wl_output::Transform::Normal);
        for p in &mut self.pant { if p.salida == o { p.w = t.0 as f32; p.h = t.1 as f32; p.recta = recta; p.tomas.clear(); p.vistas.clear(); p.pidio.clear(); p.todo_sucio(); } }
        self.ver += 1;
        self.fondos_();
        self.acomoda_panel();
    }
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, o: wl_output::WlOutput) { self.raton = None; self.apretado = None; self.pant.retain(|p| p.salida != o); }
}
impl LayerShellHandler for Cristal {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, l: &LayerSurface) {
        let Some((i, q)) = self.busca(l.wl_surface()) else { return };
        self.raton = None; self.apretado = None;
        match q {
            Que::Globo => self.cierra_globo(i),
            Que::Tapa => self.pant[i].tapa = None,
            Que::Panel => { self.pant[i].panel = None; self.pant[i].vivo = None; self.pant[i].tapa = None; self.cambia = false; self.cambia_fin = None; self.cierra(); }
            // el monitor se fue o se reinició: se quita entero y vuelve cuando avise
            _ => { let o = self.pant.remove(i).salida; if self.salidas.info(&o).is_some() { self.nueva(o); } }
        }
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, l: &LayerSurface, c: LayerSurfaceConfigure, _: u32) {
        let Some((i, q)) = self.busca(l.wl_surface()) else { return };
        let Some(s) = self.pant[i].sm(q) else { return };
        let (w, h) = c.new_size;
        if w > 0 { s.w = w; }
        if h > 0 { s.h = h; }
        s.lista = true; s.sucia = true; s.espera = None;
    }
}
impl SeatHandler for Cristal {
    fn seat_state(&mut self) -> &mut SeatState { &mut self.asientos }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, s: wl_seat::WlSeat, c: Capability) {
        if c == Capability::Pointer && self.puntero.is_none() { self.asiento = Some(s.clone()); self.pon_puntero(); }
        if c == Capability::Keyboard && self.teclado.is_none() {
            self.teclado = self.asientos.get_keyboard(qh, &s, None).map_err(|e| eprintln!("sin teclado: {e}")).ok();
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, c: Capability) {
        if c == Capability::Pointer { self.puntero = None; self.asiento = None; self.raton = None; }
        if c == Capability::Keyboard { self.repite = None; if let Some(k) = self.teclado.take() { k.release(); } }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}
impl KeyboardHandler for Cristal {
    fn enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32, _: &[u32], _: &[Keysym]) {}
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32) { self.ctrl = false; self.repite = None; }
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        let sola = e.keysym.is_modifier_key() || matches!(e.keysym, Keysym::Return | Keysym::KP_Enter | Keysym::Escape);
        self.repite = self.ritmo.filter(|_| !sola).map(|r| (e.clone(), Instant::now() + r.0));
        self.tecla(e);
    }
    fn update_repeat_info(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, i: RepeatInfo) {
        self.ritmo = match i { RepeatInfo::Repeat { rate, delay } => Some((Duration::from_millis(delay.max(100) as u64), Duration::from_millis(1000 / rate.get().max(1) as u64))), _ => None };
    }
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        if self.repite.as_ref().is_some_and(|r| r.0.raw_code == e.raw_code) { self.repite = None; }
        if self.cambia && matches!(e.keysym, Keysym::Alt_L | Keysym::Alt_R | Keysym::Meta_L | Keysym::Meta_R) { self.elige(); }
    }
    fn update_modifiers(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, m: Modifiers, _: u32) {
        if self.cambia {
            let ya = Instant::now();
            if m.alt { self.cambia_alt = true; self.cambia_fin = Some(ya + Duration::from_secs(8)); }
            else if self.cambia_alt { self.elige(); }
            else { self.cambia_fin = Some(ya + Duration::from_millis(70)); } // se soltó antes de que esto apareciera
        }
        self.ctrl = m.ctrl || m.logo || m.alt; }
}
impl PointerHandler for Cristal {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, evs: &[PointerEvent]) {
        for e in evs {
            let Some((i, q)) = self.busca(&e.surface) else { continue };
            let (x, y) = (e.position.0 as f32, e.position.1 as f32);
            match e.kind {
                PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => self.mueve(i, q, x, y),
                PointerEventKind::Leave { .. } => self.sale(i, q),
                PointerEventKind::Press { button, .. } => self.aprieta(i, q, button, x, y),
                PointerEventKind::Release { button, .. } => self.suelta(i, q, button, x, y),
                PointerEventKind::Axis { vertical, .. } => self.gira(i, q, if vertical.discrete != 0 { vertical.discrete as f64 } else { vertical.absolute / 15.0 }, x, y),
            }
        }
    }
}
impl ShmHandler for Cristal { fn shm_state(&mut self) -> &mut Shm { &mut self.shm } }
impl ProvidesRegistryState for Cristal { fn registry(&mut self) -> &mut RegistryState { &mut self.registro } registry_handlers![OutputState, SeatState]; }
delegate_compositor!(Cristal);
delegate_output!(Cristal);
delegate_shm!(Cristal);
delegate_seat!(Cristal);
delegate_pointer!(Cristal);
delegate_keyboard!(Cristal);
delegate_layer!(Cristal);
delegate_registry!(Cristal);
