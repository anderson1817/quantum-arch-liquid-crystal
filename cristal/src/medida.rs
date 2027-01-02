//! Etapa 0: mide cuánto cuesta cada cuadro en el equipo de verdad. Apagada no hace nada: solo se enciende con `quantum-cristal medir`.
use std::{cell::Cell, fs, io::Write, path::PathBuf, sync::atomic::{AtomicBool, Ordering::Relaxed}, thread::sleep, time::Duration};
use smithay_client_toolkit::reexports::{
    client::{globals::GlobalList, protocol::wl_surface, Connection, Dispatch, QueueHandle},
    protocols::wp::presentation_time::client::{wp_presentation::{self, WpPresentation}, wp_presentation_feedback::{self, WpPresentationFeedback}},
};
use crate::escritorio::Cristal;

static ACTIVA: AtomicBool = AtomicBool::new(false);
pub const VIDRIO: usize = 0;
pub const CONTENIDO: usize = 1;
pub const MUEVE: usize = 2;
pub const COLOR: usize = 3;
thread_local! { static PASOS: Cell<[u64; 4]> = const { Cell::new([0; 4]) }; }

fn reloj(c: libc::clockid_t) -> u64 { let mut t: libc::timespec = unsafe { std::mem::zeroed() }; unsafe { libc::clock_gettime(c, &mut t) }; t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64 }
fn cpu() -> u64 { reloj(libc::CLOCK_THREAD_CPUTIME_ID) }

/// Suma lo que tarda `f` al paso `k` del cuadro actual
#[inline]
pub fn cuenta<T>(k: usize, f: impl FnOnce() -> T) -> T {
    if !ACTIVA.load(Relaxed) { return f(); }
    let a = cpu();
    let r = f();
    PASOS.with(|p| { let mut v = p.get(); v[k] += cpu() - a; p.set(v); });
    r
}

struct Cuadro { marca: String, que: &'static str, px: u32, cpu: u64, envio: u64, pasos: [u64; 4], sigue: bool, nueva: bool, tecla: u64, visto: u64, refresco: u32, tirado: bool }
#[derive(Default)]
pub struct Medida { pres: Option<WpPresentation>, reloj_id: Option<libc::clockid_t>, base: usize, n: Vec<Cuadro>, marca: String, tecla: u64, abre: u64, desde: u64, protos: String }
/// Lo que se anota al empezar un cuadro
#[derive(Clone, Copy)]
pub struct Inicio { cpu: u64, t: u64 }

impl Medida {
    pub fn nueva(g: &GlobalList, qh: &QueueHandle<Cristal>) -> Medida {
        let l = g.contents().clone_list();
        let protos = ["wp_viewporter", "wp_single_pixel_buffer_manager_v1", "wp_presentation", "wp_alpha_modifier_v1", "wl_subcompositor"].map(|n| format!("{n}={}", l.iter().find(|x| x.interface == n).map_or("no".into(), |x| format!("v{}", x.version)))).join(" ");
        Medida { pres: g.bind(qh, 1..=1, ()).ok(), protos, ..Default::default() }
    }
    fn ya(&self) -> u64 { reloj(self.reloj_id.unwrap_or(libc::CLOCK_MONOTONIC)) }
    /// Órdenes que llegan por el enchufe. Devuelve true si era para la medición.
    pub fn orden(&mut self, k: &str, abgr: bool) -> bool {
        let Some(k) = k.strip_prefix("medir:") else { if ACTIVA.load(Relaxed) { self.tecla = self.ya(); } return false };
        if k == "on" { self.base += self.n.len(); self.n.clear(); self.marca.clear(); (self.tecla, self.abre) = (0, 0); self.desde = self.ya(); ACTIVA.store(true, Relaxed); }
        else if let Some(m) = k.strip_prefix("marca:") { self.marca = m.replace(',', " "); }
        else if k == "off" {
            ACTIVA.store(false, Relaxed);
            let mut s = format!("# {} ABGR8888={}\nmarca,pieza,px,cpu_ns,envio_ns,vidrio_ns,contenido_ns,mueve_ns,color_ns,sigue,nueva,tecla_ns,visto_ns,refresco_ns,descartado\n", self.protos, if abgr { "si" } else { "no" });
            for c in &self.n { s += &format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n", c.marca, c.que, c.px, c.cpu, c.envio, c.pasos[0], c.pasos[1], c.pasos[2], c.pasos[3], c.sigue as u8, c.nueva as u8, c.tecla, c.visto, c.refresco, c.tirado as u8); }
            let f = salida(); let t = f.with_extension("nuevo");
            if fs::write(&t, s).is_ok() { let _ = fs::rename(&t, &f); }
            self.base += self.n.len(); self.n = vec![];
        }
        true
    }
    /// Se creó un panel: si vino de una tecla, el próximo cuadro del panel dice cuánto tardó
    pub fn abre(&mut self) { self.abre = std::mem::take(&mut self.tecla); }
    pub fn empieza(&self) -> Inicio { if !ACTIVA.load(Relaxed) { return Inicio { cpu: 0, t: 0 }; } PASOS.with(|p| p.set([0; 4])); Inicio { cpu: cpu(), t: self.ya() } }
    /// Se llama justo antes del commit, para pedir también el aviso de cuándo se vio
    pub fn pide(&self, s: &wl_surface::WlSurface, qh: &QueueHandle<Cristal>) { if ACTIVA.load(Relaxed) && let Some(p) = &self.pres { p.feedback(s, qh, self.base + self.n.len()); } }
    pub fn termina(&mut self, i: Inicio, que: &'static str, px: u32, sigue: bool, nueva: bool) {
        // si el comando se canceló, esto se apaga solo a los 5 minutos
        if i.t > 0 && self.ya().saturating_sub(self.desde) > 300_000_000_000 { ACTIVA.store(false, Relaxed); self.base += self.n.len(); self.n = vec![]; return; }
        if i.t == 0 || !ACTIVA.load(Relaxed) || self.n.len() > 60_000 { return; }
        let tecla = if que == "panel" { std::mem::take(&mut self.abre) } else { 0 };
        self.n.push(Cuadro { marca: self.marca.clone(), que, px, cpu: cpu() - i.cpu, envio: self.ya() - i.t, pasos: PASOS.with(|p| p.get()), sigue, nueva, tecla, visto: 0, refresco: 0, tirado: false });
    }
}
impl Dispatch<WpPresentation, ()> for Cristal {
    fn event(c: &mut Self, _: &WpPresentation, e: wp_presentation::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) { if let wp_presentation::Event::ClockId { clk_id } = e { c.med.reloj_id = Some(clk_id as _); } }
}
impl Dispatch<WpPresentationFeedback, usize> for Cristal {
    fn event(c: &mut Self, _: &WpPresentationFeedback, e: wp_presentation_feedback::Event, k: &usize, _: &Connection, _: &QueueHandle<Self>) {
        let Some(q) = k.checked_sub(c.med.base).and_then(|k| c.med.n.get_mut(k)) else { return };
        match e {
            wp_presentation_feedback::Event::Presented { tv_sec_hi, tv_sec_lo, tv_nsec, refresh, .. } => { q.visto = (((tv_sec_hi as u64) << 32) | tv_sec_lo as u64) * 1_000_000_000 + tv_nsec as u64; q.refresco = refresh; }
            wp_presentation_feedback::Event::Discarded => q.tirado = true,
            _ => {}
        }
    }
}

fn salida() -> PathBuf { crate::escritorio::enchufe().with_file_name("quantum-cristal-medida.csv") }

// ------------------------------------------------------------------ el comando
type Rs<T> = Result<T, String>;
fn manda(k: &str) -> Rs<()> {
    let mut s = std::os::unix::net::UnixStream::connect(crate::escritorio::enchufe()).map_err(|_| "Cristal no está encendido.".to_string())?;
    writeln!(s, "{k}").map_err(|e| e.to_string())
}
fn pausa(ms: u64) { sleep(Duration::from_millis(ms)); }
fn procesos(f: impl Fn(&str, &str) -> bool) -> Vec<u32> {
    let yo = std::process::id();
    fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|d| { let p: u32 = d.file_name().to_str()?.parse().ok()?; if p == yo { return None; }
        let c = fs::read_to_string(d.path().join("comm")).ok()?; let a = fs::read_to_string(d.path().join("cmdline")).ok()?.replace('\0', " "); f(c.trim(), &a).then_some(p) }).collect()
}
fn gasto(v: &[u32]) -> u64 { // milisegundos de CPU
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u64;
    v.iter().filter_map(|p| { let s = fs::read_to_string(format!("/proc/{p}/stat")).ok()?; let c: Vec<u64> = s.rsplit(')').next()?.split_whitespace().skip(11).take(2).filter_map(|x| x.parse().ok()).collect(); Some(c.iter().sum::<u64>() * 1000 / hz) }).sum()
}
fn memoria(v: &[u32], k: &str) -> f32 { v.iter().filter_map(|p| fs::read_to_string(format!("/proc/{p}/status")).ok()?.lines().find(|l| l.starts_with(k))?.split_whitespace().nth(1)?.parse::<f32>().ok()).sum::<f32>() / 1024.0 }
fn libre() -> f32 { fs::read_to_string("/proc/meminfo").ok().and_then(|s| s.lines().find(|l| l.starts_with("MemAvailable"))?.split_whitespace().nth(1)?.parse::<f32>().ok()).unwrap_or(9e9) / 1024.0 }
fn temperatura() -> f32 {
    fs::read_dir("/sys/class/thermal").into_iter().flatten().flatten().filter(|d| fs::read_to_string(d.path().join("type")).is_ok_and(|t| { let t = t.trim(); t == "x86_pkg_temp" || t.starts_with("TCPU") || t == "acpitz" }))
        .filter_map(|d| fs::read_to_string(d.path().join("temp")).ok()?.trim().parse::<f32>().ok()).fold(0.0, f32::max) / 1000.0
}
fn sano() -> Rs<()> {
    let (t, m) = (temperatura(), libre());
    if t >= 85.0 { return Err(format!("paré: el procesador está a {t:.0} °C. Deja que se enfríe y repite.")); }
    if m < 700.0 { return Err(format!("paré: solo quedan {m:.0} MB de RAM libres. Cierra algo y repite.")); }
    Ok(())
}
fn pc(v: &mut [f64], k: f64) -> f64 { if v.is_empty() { return 0.0; } v.sort_by(f64::total_cmp); v[((v.len() as f64 * k).ceil() as usize).clamp(1, v.len()) - 1] }

/// Al salir por cualquier motivo, la medición queda apagada y el panel cerrado
struct Apaga;
impl Drop for Apaga { fn drop(&mut self) { let _ = manda("medir:off"); } }

struct Rato { n: String, seg: f64, cristal: u64, qs: u64, way: u64, ram: f32 }
pub fn medir(modo: Option<&str>) -> Rs<()> {
    let juego = match modo { None => false, Some("juego") => true, _ => return Err("se usa así: quantum-cristal medir   o   quantum-cristal medir juego".into()) };
    let yo = procesos(|c, a| c == "quantum-cristal" && a.contains(" barra"));
    if yo.is_empty() { return Err("Cristal no está encendido.".into()); }
    let qs = procesos(|c, _| matches!(c, "qs" | "quickshell") || c.starts_with(".quickshell"));
    let way = procesos(|c, _| c == "wayfire");
    sano()?;
    let _ = fs::remove_file(salida());
    let mut ratos: Vec<Rato> = vec![];
    let apaga = Apaga;
    let mut rato = |n: &str, f: &mut dyn FnMut() -> Rs<()>| -> Rs<()> {
        manda(&format!("medir:marca:{n}"))?; pausa(60);
        let (t, a, b, c) = (std::time::Instant::now(), gasto(&yo), gasto(&qs), gasto(&way));
        f()?;
        let r = Rato { n: n.into(), seg: t.elapsed().as_secs_f64(), cristal: gasto(&yo) - a, qs: gasto(&qs) - b, way: gasto(&way) - c, ram: memoria(&yo, "VmRSS:") };
        ratos.push(r); Ok(())
    };
    if juego {
        println!("Tienes 10 segundos para volver al juego en pantalla completa. Juega normal unos 45 segundos.");
        pausa(10_000);
        manda("medir:on")?;
        rato("Juego", &mut || { for _ in 0..15 { pausa(2000); let t = temperatura(); if t >= 92.0 { return Err(format!("paré: el procesador está a {t:.0} °C. Cierra el juego y deja que se enfríe.")); } } Ok(()) })?;
    } else {
        println!("Dura unos 2 minutos. Los menús se abren y cierran solos: NO toques el teclado ni hagas clic, sobre todo en Energía.");
        println!("Empieza en 5 segundos (Ctrl+C para cancelar).");
        pausa(5_000);
        manda("medir:on")?; pausa(900);
        for (n, k, v) in [("Inicio", "launcher", 20), ("Centro", "controlCenter", 20), ("Dashboard", "dashboard", 20), ("Fondos", "wallpapers", 15), ("Energia", "session", 3)] {
            print!("{n}… "); let _ = std::io::stdout().flush();
            rato(n, &mut || { for _ in 0..v { manda(k)?; pausa(520); manda(k)?; pausa(330); } sano() })?;
            pausa(400);
        }
        println!("\nReposo: 20 segundos sin mover nada.");
        pausa(2500);
        rato("Reposo", &mut || { pausa(20_000); Ok(()) })?;
        println!("Ahora pasa el mouse de lado a lado por el dock durante 10 segundos.");
        rato("Dock", &mut || { pausa(10_000); Ok(()) })?;
        println!("Último: sube y baja el volumen varias veces durante 10 segundos (mueve la isla).");
        rato("Isla", &mut || { pausa(10_000); Ok(()) })?;
    }
    pausa(400);
    drop(apaga);
    let mut csv = String::new();
    for _ in 0..40 { pausa(100); if let Ok(s) = fs::read_to_string(salida()) { csv = s; break; } }
    if csv.is_empty() { return Err("Cristal no entregó los datos. ¿Está puesta la versión de medición? Mira con: final.sh estado".into()); }
    let casa = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let n = if juego { "cristal-medida-juego" } else { "cristal-medida" };
    let inf = informe(&csv, &ratos, memoria(&yo, "VmHWM:"), memoria(&qs, "VmRSS:"));
    println!("\n{inf}");
    fs::write(casa.join(format!("{n}.csv")), &csv).and_then(|_| fs::write(casa.join(format!("{n}.txt")), &inf)).map_err(|e| format!("no pude guardar el resultado: {e}"))?;
    println!("Guardado en ~/{n}.txt y ~/{n}.csv");
    Ok(())
}

fn informe(csv: &str, ratos: &[Rato], pico: f32, qs: f32) -> String {
    let mut o = format!("QUANTUM CRISTAL 5.3\n{}\n", csv.lines().next().unwrap_or("").trim_start_matches("# "));
    o += &format!("RAM maxima de Cristal: {pico:.0} MB | RAM de Quickshell: {:.0} MB | temperatura final: {:.0} C\n", qs.max(0.0), temperatura());
    let f: Vec<Vec<&str>> = csv.lines().skip(2).map(|l| l.split(',').collect()).filter(|v: &Vec<&str>| v.len() == 15 && !v[0].is_empty()).collect();
    let u = |v: &Vec<&str>, i: usize| v[i].parse::<u64>().unwrap_or(0);
    let ms = |x: u64| x as f64 / 1e6;
    o += "\nCUADROS (ms). trabajo = CPU de dibujar; envio = de empezar a entregar\n";
    o += &format!("{:<10} {:<6} {:>6} | {:>6} {:>6} {:>6} | {:>6} | {:>6} {:>6} {:>6} {:>6} | {:>6} {:>5} | {:>5} {:>6}\n", "prueba", "pieza", "envios", "p50", "p95", "p99", "env95", "vidMAX", "con95", "mov95", "col95", "perdid", "tirad", "Kpx50", "iguales");
    let mut vistos: Vec<(&str, &str)> = vec![];
    for v in &f { if !vistos.contains(&(v[0], v[1])) { vistos.push((v[0], v[1])); } }
    for (m, q) in vistos {
        let g: Vec<&Vec<&str>> = f.iter().filter(|v| v[0] == m && v[1] == q).collect();
        let col = |i: usize| g.iter().map(|v| ms(u(v, i))).collect::<Vec<f64>>();
        // perdidos: refrescos que pasaron sin cuadro nuevo mientras la pieza se seguia moviendo
        let (mut per, mut antes): (u64, Option<u64>) = (0, None);
        for v in &g { let t = u(v, 12); if v[10] == "1" || v[2] == "0" { antes = None; } if t == 0 { continue; } let r = match u(v, 13) { 0 => 16_666_667, r => r }; if let Some(a) = antes { per += ((t.saturating_sub(a)) as f64 / r as f64).round().max(1.0) as u64 - 1; } antes = (v[9] == "1").then_some(t); }
        let mut kp: Vec<f64> = g.iter().map(|v| u(v, 2) as f64 / 1000.0).filter(|x| *x > 0.0).collect();
        let mut t = col(3);
        o += &format!("{m:<10} {q:<6} {:>6} | {:>6.2} {:>6.2} {:>6.2} | {:>6.2} | {:>6.2} {:>6.2} {:>6.2} {:>6.2} | {per:>6} {:>5} | {:>5.0} {:>6}\n", kp.len(), pc(&mut t, 0.5), pc(&mut t, 0.95), pc(&mut t, 0.99), pc(&mut col(4), 0.95), pc(&mut col(5), 1.0), pc(&mut col(6), 0.95), pc(&mut col(7), 0.95), pc(&mut col(8), 0.95), g.iter().filter(|v| v[14] == "1").count(), pc(&mut kp.clone(), 0.5), g.len() - kp.len());
        kp.clear();
    }
    let mut l = String::new();
    for r in ratos {
        // el primer cuadro puede no llegar a verse: cuenta el primero que si se vio despues de la tecla
        let g: Vec<&Vec<&str>> = f.iter().filter(|v| v[0] == r.n && v[1] == "panel").collect();
        let mut t: Vec<f64> = (0..g.len()).filter(|i| u(g[*i], 11) > 0).filter_map(|i| { let k = u(g[i], 11); g[i..].iter().enumerate().take_while(|(j, v)| *j == 0 || u(v, 11) == 0).map(|(_, v)| u(v, 12)).find(|x| *x > k).map(|x| ms(x - k)) }).collect();
        if !t.is_empty() { l += &format!("{:<10} {:>3} aperturas | p50 {:>6.1} | p95 {:>6.1} | peor {:>6.1}\n", r.n, t.len(), pc(&mut t, 0.5), pc(&mut t, 0.95), pc(&mut t, 1.0)); }
    }
    if !l.is_empty() { o += &format!("\nDE LA TECLA AL PRIMER CUADRO VISTO (ms, desde que Cristal la recibe)\n{l}"); }
    o += "\nUSO DE CPU (% de un nucleo)\n";
    for r in ratos { let p = |x: u64| x as f64 / 10.0 / r.seg; o += &format!("{:<10} Cristal {:>5.1} | Quickshell {:>5.1} | Wayfire {:>5.1} | RAM Cristal {:>4.0} MB | envios {}\n", r.n, p(r.cristal), p(r.qs), p(r.way), r.ram, f.iter().filter(|v| v[0] == r.n && v[2] != "0").count()); }
    o
}
