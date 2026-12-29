//! `quantum-cristal datos`: junta en Documentos lo que hace falta para terminar el rediseño. Solo lee; no cambia nada.
use std::{env, fs, io::Write, path::{Path, PathBuf}, process::Command};

fn dice(c: &str, a: &[&str]) -> String {
    Command::new(c).args(a).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}
const TOPE: u64 = 1_500_000;
/// Código, estilos, textos y dibujos. Nada de programas compilados ni imágenes pesadas.
fn sirve(p: &Path) -> bool {
    let Ok(m) = fs::symlink_metadata(p) else { return false };
    if !m.is_file() || m.len() == 0 || m.len() > TOPE { return false; }
    let e = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if ["pyc", "mo", "gz", "zst", "so", "o", "a", "exe", "dll", "wav", "ogg", "mp3", "mp4", "webm", "ttf", "otf"].contains(&e.as_str()) { return false; }
    if ["png", "jpg", "jpeg", "webp", "ico"].contains(&e.as_str()) { return m.len() < 120_000; }
    let mut b = [0u8; 4];
    use std::io::Read;
    let _ = fs::File::open(p).and_then(|mut f| f.read(&mut b));
    &b != b"\x7fELF"
}
/// Los ajustes tuyos van sin claves: el valor de cualquier cosa que parezca una contraseña se tapa
fn secreta(n: &str) -> bool { let n = n.to_lowercase(); ["token", "secret", "passw", "api_key", "apikey", "api-key", "clave", "contrase", "cookie"].iter().any(|k| n.contains(k)) }
fn tapa_json(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(m) => for (k, x) in m.iter_mut() { if secreta(k) { *x = "(oculto)".into() } else { tapa_json(x) } },
        serde_json::Value::Array(l) => l.iter_mut().for_each(tapa_json),
        _ => {}
    }
}
fn tapa(t: &str) -> String {
    if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(t) { tapa_json(&mut v); return serde_json::to_string_pretty(&v).unwrap_or_default(); }
    t.lines().map(|l| {
        let n = l.split([':', '=']).next().unwrap_or("").to_lowercase();
        if secreta(&n) { format!("# (oculto) {}\n", n.trim()) } else { format!("{l}\n") }
    }).collect()
}
struct Caja { d: PathBuf, n: usize }
impl Caja {
    fn copia(&mut self, de: &Path, a: &str) -> bool {
        let f = self.d.join(a);
        let _ = fs::create_dir_all(f.parent().unwrap_or(&self.d));
        let ok = fs::read(de).and_then(|b| fs::write(f, b)).is_ok();
        self.n += ok as usize;
        ok
    }
    fn texto(&mut self, a: &str, t: &str) { let f = self.d.join(a); let _ = fs::create_dir_all(f.parent().unwrap_or(&self.d)); if fs::write(f, t).is_ok() { self.n += 1; } }
    fn carpeta(&mut self, de: &Path, a: &str, hondo: u8) -> usize {
        let mut n = 0;
        let Ok(l) = fs::read_dir(de) else { return 0 };
        for e in l.flatten() {
            let (p, nom) = (e.path(), e.file_name().to_string_lossy().into_owned());
            let Ok(t) = e.file_type() else { continue }; // los enlaces no se siguen
            if t.is_dir() { if hondo > 0 && !["target", ".git", "node_modules", "__pycache__"].contains(&nom.as_str()) { n += self.carpeta(&p, &format!("{a}/{nom}"), hondo - 1); } }
            else if t.is_file() && sirve(&p) && self.copia(&p, &format!("{a}/{nom}")) { n += 1; }
        }
        n
    }
}
fn busca(d: &Path, hondo: u8, v: &mut Vec<PathBuf>) {
    let Ok(l) = fs::read_dir(d) else { return };
    for e in l.flatten() {
        let n = e.file_name().to_string_lossy().to_lowercase();
        let Ok(t) = e.file_type() else { continue };
        if n.starts_with("quantum-capture") && (t.is_dir() || n.ends_with(".tar.gz")) { v.push(e.path()); continue; }
        if t.is_dir() && hondo > 0 && !n.starts_with('.') && !["target", "node_modules"].contains(&n.as_str()) { busca(&e.path(), hondo - 1, v); }
    }
}
fn tiene_codigo(d: &Path, hondo: u8) -> bool {
    if d.join("Cargo.toml").is_file() { return true; }
    hondo > 0 && fs::read_dir(d).is_ok_and(|l| l.flatten().any(|e| e.file_type().is_ok_and(|t| t.is_dir()) && tiene_codigo(&e.path(), hondo - 1)))
}
/// «quantum-capture-1.4.0» → [1, 4, 0]
fn version(p: &Path) -> Vec<u32> {
    let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    n.trim_start_matches(|c: char| !c.is_ascii_digit()).split(|c: char| !c.is_ascii_digit()).take(3).filter_map(|x| x.parse().ok()).collect()
}

pub fn junta() -> Result<(), String> {
    let casa = PathBuf::from(env::var("HOME").map_err(|_| "no sé cuál es tu carpeta")?);
    let conf = env::var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or(casa.join(".config"));
    let est = env::var("XDG_STATE_HOME").map(PathBuf::from).unwrap_or(casa.join(".local/state"));
    let docs = Some(PathBuf::from(dice("xdg-user-dir", &["DOCUMENTS"]).trim())).filter(|d| d.is_dir() && *d != casa)
        .or_else(|| ["Documentos", "Documents"].iter().map(|n| casa.join(n)).find(|d| d.is_dir())).unwrap_or(casa.join("Documentos"));
    fs::create_dir_all(&docs).map_err(|e| format!("no pude abrir {}: {e}", docs.display()))?;
    let tmp = env::temp_dir().join(format!("cristal-datos-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let mut c = Caja { d: tmp.join("cristal-datos"), n: 0 };
    fs::create_dir_all(&c.d).map_err(|e| e.to_string())?;
    let mut lista: Vec<(bool, String)> = vec![];

    // 1. el Centro Quantum y las demás apps de Quantum
    let paq = dice("pacman", &["-Qq"]);
    let mut por_app = 0;
    for p in paq.lines().filter(|p| p.starts_with("quantum-") && !["quantum-keyring", "quantum-branding", "quantum-shell"].contains(p)) {
        for f in dice("pacman", &["-Qlq", p]).lines().filter(|f| !f.ends_with('/') && !f.contains("/locale/")) { let f = Path::new(f); if sirve(f) && c.copia(f, &format!("apps/{p}{}", f.display())) { por_app += 1; } }
    }
    let centro = Path::new("/usr/bin/quantum-center");
    if !c.d.join("apps/quantum-center/usr/bin/quantum-center").exists() && centro.exists() { c.copia(centro, "apps/quantum-center/usr/bin/quantum-center"); }
    lista.push((c.d.join("apps/quantum-center/usr/bin/quantum-center").exists(), format!("Centro Quantum y las demás apps ({por_app} archivos)")));

    // 2. Quantum Capture: la versión más nueva que tenga el código
    let mut v = vec![];
    busca(&casa, 3, &mut v);
    busca(&casa.join(".local/share"), 1, &mut v);
    v.sort_by_key(|p| (version(p), p.is_dir()));
    let mut cap = 0;
    while let Some(p) = v.pop() {
        let d = if p.is_dir() { p.clone() } else {
            let d = tmp.join("abierto");
            let _ = fs::remove_dir_all(&d); let _ = fs::create_dir_all(&d);
            if !Command::new("tar").arg("-xzf").arg(&p).arg("-C").arg(&d).status().is_ok_and(|s| s.success()) { continue; }
            d
        };
        if !tiene_codigo(&d, 3) { continue; }
        cap = c.carpeta(&d, "quantum-capture", 9);
        c.texto("quantum-capture/DE-DONDE.txt", &format!("{}\n", p.display()));
        break;
    }
    lista.push((cap > 0, if cap > 0 { format!("Quantum Capture ({cap} archivos)") } else { "Quantum Capture: no encontré su código. Adjunta también quantum-capture-1.4.0-x86_64.tar.gz".into() }));
    if let Ok(t) = fs::read_to_string(conf.join("quantum-capture/config.toml")) { c.texto("ajustes/quantum-capture.toml", &tapa(&t)); }

    // 3. pantalla de inicio de sesión y barras de título
    let s = c.carpeta(Path::new("/usr/share/sddm/themes/quantum"), "inicio-de-sesion", 5);
    lista.push((s > 0, format!("Pantalla de inicio de sesión ({s} archivos)")));
    let x = c.copia(Path::new("/usr/share/wayfire/metadata/quantum-decor.xml"), "ajustes/quantum-decor.xml");
    lista.push((x, "Opciones de las barras de título".into()));

    // 4. los ajustes que cambian colores
    let antes = c.n;
    for (p, a) in [(conf.join("gtk-3.0/gtk.css"), "gtk3.css"), (conf.join("gtk-4.0/gtk.css"), "gtk4.css"), (conf.join("gtk-3.0/settings.ini"), "gtk3.ini"), (conf.join("gtk-4.0/settings.ini"), "gtk4.ini"),
        (conf.join("quantum/settings.json"), "settings.json"), (conf.join("quantum/center.json"), "center.json"), (conf.join("quantum/vidrio.json"), "vidrio.json"), (conf.join("quantum/wayfire-user.ini"), "wayfire-user.ini"), (est.join("quantum/wayfire.ini"), "wayfire.ini"), (est.join("quantum/colors.json"), "colors.json")] {
        if let Ok(t) = fs::read_to_string(&p) { c.texto(&format!("ajustes/{a}"), &tapa(&t)); }
    }
    lista.push((c.n > antes, "Colores y ajustes de Quantum (sin claves)".into()));

    // 5. cómo le va a Cristal en tu equipo
    let log: Vec<String> = dice("qs", &["-c", "quantum", "log", "--no-color"]).lines().filter(|l| ["cristal", "Error", "WARN"].iter().any(|k| l.contains(k))).map(String::from).collect();
    c.texto("cristal.txt", &format!("{}\n\n{}\n{}\n{}\n{}\n", crate::instala::estado(), dice("ps", &["-C", "quantum-cristal,qs,wayfire", "-o", "rss,pcpu,time,etime,comm"]),
        dice("wlr-randr", &[]), dice("sh", &["-c", "pacman -Q | grep -E '^(quantum|wayfire|gtk[34]|libadwaita|python-gobject|quickshell|qt6-base|gtk4-layer-shell|webkit)'"]), log[log.len().saturating_sub(300)..].join("\n")));

    let mut i = String::from("Datos para terminar Quantum Cristal\n\n");
    for (ok, t) in &lista { i.push_str(&format!("{} {t}\n", if *ok { "[x]" } else { "[ ]" })); }
    c.texto("LEEME.txt", &i);
    let fin = docs.join("cristal-datos.tar.gz");
    let medio = docs.join(".cristal-datos.parte");
    let ok = Command::new("tar").args(["--owner=0", "--group=0", "-czf"]).arg(&medio).arg("-C").arg(&tmp).arg("cristal-datos").status().is_ok_and(|s| s.success());
    let _ = fs::remove_dir_all(&tmp);
    if !ok { let _ = fs::remove_file(&medio); return Err("no pude crear el archivo (¿queda espacio en el disco?)".into()); }
    fs::rename(&medio, &fin).map_err(|e| e.to_string())?;
    let mut o = std::io::stdout();
    for (ok, t) in &lista { let _ = writeln!(o, "  {} {t}", if *ok { "✓" } else { "✗" }); }
    let mb = fs::metadata(&fin).map_or(0.0, |m| m.len() as f64 / 1e6);
    println!("\nLISTO: {} ({mb:.1} MB)\nAdjunta ese archivo en el chat.", fin.display());
    Ok(())
}
