//! Lo que hay detrás de un menú: se le pide a Wayfire una copia de ese trozo de pantalla justo antes de que el menú aparezca.
//! Una sola copia por vez que se abre, en memoria, y se suelta al cerrar. Si el escritorio no la da a tiempo, sirve el fondo de siempre.
use crate::{escritorio::Cristal, pinta::{Captura, Fondo, R}};
use smithay_client_toolkit::{
    reexports::{
        client::{globals::GlobalList, protocol::{wl_output, wl_shm}, Connection, Dispatch, QueueHandle, WEnum},
        protocols_wlr::screencopy::v1::client::{zwlr_screencopy_frame_v1::{self, Flags, ZwlrScreencopyFrameV1}, zwlr_screencopy_manager_v1::{self, ZwlrScreencopyManagerV1}},
    },
    shm::slot::{Buffer, SlotPool},
};
use std::{rc::Rc, time::{Duration, Instant}};

/// Para quién es la copia
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Para { Panel, Globo, Isla, Barra, Dock, Rotulo, Bandeja }
/// Lo más que un menú espera su copia. Normal son uno o dos cuadros
pub const ESPERA: Duration = Duration::from_millis(120);

/// Una copia pedida que todavía no llega
pub struct Toma { pub para: Para, pub desde: Instant, pub lugar: R, marco: ZwlrScreencopyFrameV1, forma: Option<(wl_shm::Format, u32, u32, u32)>, buf: Option<Buffer>, vuelta: bool }
impl Drop for Toma { fn drop(&mut self) { self.marco.destroy(); } }
/// Una copia lista. `id` es distinto en cada una: así ningún vidrio guardado se confunde con otro
pub struct Vista { pub para: Para, pub id: u32, pub lugar: R, pub f: Rc<Fondo> }

pub fn fotografo(g: &GlobalList, qh: &QueueHandle<Cristal>) -> Option<ZwlrScreencopyManagerV1> { g.bind(qh, 3..=3, ()).ok() }

/// El trozo, a múltiplos de 4 y dentro de la pantalla
pub fn recorta(r: R, w: f32, h: f32) -> Option<R> {
    let (x0, y0) = ((r.x.max(0.0) / 4.0).floor() * 4.0, (r.y.max(0.0) / 4.0).floor() * 4.0);
    let (x1, y1) = ((((r.x + r.w) / 4.0).ceil() * 4.0).min(w.floor()), (((r.y + r.h) / 4.0).ceil() * 4.0).min(h.floor()));
    (x1 - x0 >= 16.0 && y1 - y0 >= 16.0).then(|| R::new(x0, y0, x1 - x0, y1 - y0))
}
impl Toma {
    pub fn pide(m: &ZwlrScreencopyManagerV1, o: &wl_output::WlOutput, para: Para, lugar: R, qh: &QueueHandle<Cristal>) -> Toma {
        // sin el puntero: si no, quedaría pintado dentro del vidrio
        let marco = m.capture_output_region(0, o, lugar.x as i32, lugar.y as i32, lugar.w as i32, lugar.h as i32, qh, ());
        Toma { para, desde: Instant::now(), lugar, marco, forma: None, buf: None, vuelta: false }
    }
    pub fn es(&self, m: &ZwlrScreencopyFrameV1) -> bool { self.marco == *m }
    /// Ya dijo cómo entrega los píxeles: se le da dónde ponerlos
    fn copia(&mut self, pool: &mut SlotPool) -> bool {
        let Some((f, w, h, paso)) = self.forma else { return false };
        if w == 0 || h == 0 || w > 16384 || h > 16384 || paso < w * 4 { return false; }
        let Ok((b, _)) = pool.create_buffer(w as i32, h as i32, paso as i32, f) else { return false };
        self.marco.copy(b.wl_buffer());
        self.buf = Some(b);
        true
    }
    pub fn revela(&self, pool: &mut SlotPool, px: u8, oscuro: bool, tapa: &[R], pared: Option<&Fondo>) -> Option<Fondo> {
        use wl_shm::Format::*;
        let ((f, w, h, paso), b) = (self.forma?, self.buf.as_ref()?);
        let d = pool.canvas(b)?;
        let c = Captura { d, w, h, paso: paso as usize, vuelta: self.vuelta, rgb: matches!(f, Abgr8888 | Xbgr8888 | Abgr2101010 | Xbgr2101010), diez: matches!(f, Argb2101010 | Xrgb2101010 | Abgr2101010 | Xbgr2101010) };
        Fondo::de_captura(&c, self.lugar, px, oscuro, tapa, pared)
    }
}

impl Dispatch<ZwlrScreencopyManagerV1, ()> for Cristal { fn event(_: &mut Self, _: &ZwlrScreencopyManagerV1, _: zwlr_screencopy_manager_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {} }
impl Dispatch<ZwlrScreencopyFrameV1, ()> for Cristal {
    fn event(c: &mut Self, m: &ZwlrScreencopyFrameV1, e: zwlr_screencopy_frame_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use zwlr_screencopy_frame_v1::Event::*;
        // las que ya no se esperan (se cerró el menú) no están en la lista
        let Some((pool, t)) = c.toma_de(m) else { return };
        match e {
            Buffer { format: WEnum::Value(f), width, height, stride } => {
                use wl_shm::Format::*;
                if matches!(f, Argb8888 | Xrgb8888 | Abgr8888 | Xbgr8888 | Argb2101010 | Xrgb2101010 | Abgr2101010 | Xbgr2101010) { t.forma = Some((f, width, height, stride)); }
            }
            BufferDone => if !t.copia(pool) { c.sin_vista(m); },
            Flags { flags: WEnum::Value(f) } => t.vuelta = f.contains(self::Flags::YInvert),
            Ready { .. } => c.con_vista(m),
            Failed => c.sin_vista(m),
            _ => {}
        }
    }
}
