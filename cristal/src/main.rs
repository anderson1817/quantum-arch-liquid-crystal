//! Quantum Cristal: la barra, la isla y el dock de Quantum, dibujados en Rust con vidrio que refracta.
mod cursores;
mod escritorio;
mod datos;
mod detras;
mod instala;
mod medida;
mod menus;
mod modelo;
mod paneles;
mod piezas;
mod pinta;

fn main() {
    let r = match std::env::args().nth(1).as_deref() {
        Some("barra") => escritorio::corre(), // lo abre la shell, no hace falta llamarlo a mano
        Some("tecla") => { tecla(&std::env::args().nth(2).unwrap_or_default()); Ok(()) }
        Some("aplicar") => instala::aplicar(),
        Some("restaurar") => instala::restaurar(),
        Some("fondo") => instala::fondo(std::env::args().skip(2).collect()),
        Some("reinicia") => instala::reinicia(),
        Some("centro") => Err(instala::centro(std::env::args().skip(2).collect())),
        Some("acceso") => instala::acceso(std::env::args().nth(2).as_deref() == Some("quitar")),
        Some("cursores") => instala::cursores(),
        Some("medir") => medida::medir(std::env::args().nth(2).as_deref()),
        Some("datos") => datos::junta(),
        Some("estado") => { let e = instala::estado(); println!("{}", if e.is_empty() { "Cristal no está instalado o la shell no contesta." } else { &e }); Ok(()) }
        Some(k @ ("apagar" | "encender")) => { instala::llama(k); Ok(()) }
        _ => { println!("quantum-cristal aplicar | restaurar | estado | apagar | encender | acceso | datos | medir\nversion 5.3"); Ok(()) }
    };
    if let Err(e) = r { eprintln!("quantum-cristal: {e}"); std::process::exit(1) }
}

/// Super y compañía: avisa a Cristal por su enchufe (casi instantáneo). Si no está, lo hace Quickshell como siempre.
fn tecla(k: &str) {
    use std::io::Write;
    if let Ok(mut s) = std::os::unix::net::UnixStream::connect(escritorio::enchufe()) { if writeln!(s, "{k}").is_ok() { return; } }
    use std::os::unix::process::CommandExt;
    if let Some(d) = match k { "alttab" => Some("next"), "alttabr" => Some("prev"), _ => None } {
        // sin Cristal vuelve tu Alt+Tab de siempre
        let _ = std::process::Command::new(format!("{}/.local/bin/alttab", std::env::var("HOME").unwrap_or_default())).arg(d).exec();
        return;
    }
    let _ = std::process::Command::new("qs").args(["-c", "quantum", "ipc", "call", "shell", k]).exec();
}
