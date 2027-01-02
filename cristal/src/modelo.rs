//! Lo que Quantum le cuenta a la barra: una línea de JSON por cambio.
use serde::Deserialize;

#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Aspecto {
    pub wall: String, pub blur: u8, pub tint: String, pub panel: String, pub ink: String, pub accent: String, pub accent_ink: String,
    pub dark: bool, pub icons: String, pub scale: f32, pub anim: f32, pub dir: String, pub cursor: String, pub cursor_t: u32,
}
/// Cómo se ve y se mueve una pieza. Los valores de fábrica son los del diseño original.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Modo { pub px: u8, /* -1: lo justo para que se lea */ pub tinte: f32, pub borde: f32, pub lente: f32, /* la lente ancha del mod Soluz */ pub soluz: bool, pub estilo: String, pub vel: f32 }
impl Default for Modo { fn default() -> Self { Modo { px: 18, tinte: -1.0, borde: 0.85, lente: 1.0, soluz: false, estilo: "rebote".into(), vel: 1.0 } } }
/// Lo que se elige en Personalizar › Cristal, ya resuelto para cada menú
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Ajuste { pub z: std::collections::HashMap<String, Modo>, pub fps: u32, /* la isla con música dice la hora o la canción */ pub cancion: bool, /* íconos sobre una ficha de su color */ pub fichas: bool, /* el vidrio muestra lo que haya detrás, no solo tu fondo */ pub detras: bool }
impl Default for Ajuste { fn default() -> Self { Ajuste { z: Default::default(), fps: 60, cancion: false, fichas: true, detras: true } } }
impl Ajuste { pub fn de(&self, k: &str) -> Modo { self.z.get(k).or_else(|| self.z.get("todo")).cloned().unwrap_or_default() } }

#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Estado {
    pub net: String, pub bt: bool, pub vol: String, pub bat: bool, pub plugged: bool, pub bat_text: String,
    pub updates: u32, pub reboot: bool, pub notifs: u32, pub dnd: bool, pub game: bool, pub cc: bool, pub launcher: bool, pub dash: bool, pub session: bool, pub ai: bool,
    pub tray: bool, pub tray_open: bool, pub island: bool, pub hide_max: bool, pub bienvenida: bool,
    pub wall: bool, pub dash_hover: bool, pub pant: String, pub bar_hide: bool, pub bar_flat: bool, pub bar_op: Option<f32>, pub wifi: bool, pub clip: bool,
    /// el último cambio de panel pedido por Cristal que Quickshell ya aplicó. Sin él, la shell es de una versión anterior
    pub serie: Option<u64>,
}
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Reloj { pub h24: bool, pub seg: bool, pub dias: Vec<String>, pub meses: Vec<String> }

#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Ventana { pub t: String, pub a: bool, pub m: bool }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct App { pub id: String, pub name: String, pub icon: String, pub pinned: bool, pub entry: bool, pub wins: Vec<Ventana> }
impl App {
    pub fn activa(&self) -> bool { self.wins.iter().any(|w| w.a && !w.m) }
}
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Dock { pub order: Vec<String>, pub apps: Vec<App>, pub forma: String, pub left: bool, pub hide: bool, pub op: Option<f32> }

#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Musica {
    pub has: bool, pub playing: bool, pub lately: bool, pub title: String, pub artist: String, pub from: String, pub art: String, pub icon: String,
    pub tone_a: String, pub tone_b: String, pub len: f32, pub seek: bool, pub vol: f32, pub muted: bool, pub vol_ready: bool,
    pub prev: bool, pub next: bool, pub ctl: bool, pub many: bool, pub changing: bool, pub browser: bool,
}
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Aviso { pub title: String, pub body: String, pub app: String, pub icon: String, pub acts: Vec<String> }

/// Una app instalada, para el menú
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Entrada { pub id: String, pub name: String, pub icon: String, pub sub: String, pub cat: String, pub key: String, #[serde(skip)] pub norm: String, #[serde(skip)] pub extra: String }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Menu { pub apps: Vec<Entrada>, pub on: bool, pub estilo: String }
impl Menu { pub fn forma(&self) -> crate::menus::Estilo { crate::menus::Estilo::de(&self.estilo) } }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Preset { pub v: String, pub n: String, pub tint: String, pub ink: String }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Cfg { pub saved: String, pub fuerza: f32, pub blur: u8, pub presets: Vec<Preset>, pub wall: String }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Boton { pub k: String, pub ic: String, pub n: String, pub s: String, pub on: bool, pub mas: bool }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Centro { pub user: String, pub fotos: Vec<String>, pub bat: String, pub bri: bool, /* perfil de energía elegido (-1: no hay) y si existe el máximo */ pub pow: i32, pub powm: bool, pub tiles: Vec<Boton>, pub avisos: Vec<Aviso> }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Pared { pub p: String, pub s: String }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Fondos { pub lista: Vec<Pared>, pub cur: String, pub dark: bool, pub dinam: bool,
    /// cuáles se ven (todos, tuyos, Quantum), desenfocar al abrir ventanas, cambiar según la hora
    pub fil: u8, pub borr: bool, pub hora: bool, /* el fondo de cada franja y cuál es la de ahora */ pub franjas: Vec<String>, pub ahora: u8, pub vivo: bool }
/// La letra de lo que suena. «est»: apagada, busca, ok, plana (sin tiempos), nada
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Letra { pub est: String, pub i: i32, pub l: Vec<String> }

/// Una ventana abierta, para Alt+Tab (la última usada primero)
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Vent { pub t: String, pub n: String, pub icon: String, pub a: bool, pub m: bool }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Wifi { pub n: String, pub s: f32, pub h: String, pub c: bool, pub llave: bool }
/// La página de redes. «pide» es la red que espera su contraseña.
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Red { pub hay: bool, pub on: bool, pub sub: String, pub pide: String, pub msj: String, pub mal: bool, pub lista: Vec<Wifi> }
#[derive(Deserialize, Default, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Copia { pub id: String, pub t: String, pub img: bool }

/// Sin tildes y en minúsculas, para buscar
pub fn normal(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ä' | 'â' | 'ã' => 'a', 'é' | 'è' | 'ë' | 'ê' => 'e', 'í' | 'ì' | 'ï' | 'î' => 'i', 'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o', 'ú' | 'ù' | 'ü' | 'û' => 'u', 'ñ' => 'n', 'ç' => 'c', _ => c }).collect()
}

#[derive(Deserialize, Debug)]
#[serde(tag = "t")]
pub enum Msj {
    #[serde(rename = "look")] Look(Aspecto),
    #[serde(rename = "ajuste")] Ajuste(Ajuste),
    #[serde(rename = "est")] Est(Estado),
    #[serde(rename = "reloj")] Reloj(Reloj),
    #[serde(rename = "vent")] Vent { l: Vec<Vent> },
    #[serde(rename = "red")] Red(Red),
    #[serde(rename = "clip")] Clip { l: Vec<Copia> },
    #[serde(rename = "dock")] Dock(Dock),
    #[serde(rename = "mus")] Mus(Musica),
    #[serde(rename = "pos")] Pos { pos: f32 },
    #[serde(rename = "letra")] Letra(Letra),
    #[serde(rename = "aviso")] Aviso { n: Option<Aviso> },
    #[serde(rename = "flash")] Flash { k: String },
    #[serde(rename = "nivel")] Nivel { vol: f32, bri: f32 },
    #[serde(rename = "job")] Job { txt: String },
    #[serde(rename = "menu")] Menu(Menu),
    #[serde(rename = "rec")] Rec { ids: Vec<String> },
    #[serde(rename = "cfg")] Cfg(Cfg),
    #[serde(rename = "cc")] Centro(Centro),
    #[serde(rename = "fondos")] Fondos(Fondos),
    #[serde(rename = "fs")] Fs { full: Vec<String>, quiet: Vec<String>, max: Vec<String> },
}

pub fn tiempo(s: f32) -> String {
    let t = s.max(0.0) as u32;
    if t >= 3600 { format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) } else { format!("{}:{:02}", t / 60, t % 60) }
}
