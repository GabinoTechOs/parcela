#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ajustes;
mod arranque;
mod atajo;
mod bandeja;
mod diario;
mod gestor;
mod icono;
mod indicador;
mod ventana;
mod vigilante;
mod win;

/// Provisional.
pub const NOMBRE: &str = "Escritorios";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    match args[..] {
        ["--vigilante", pid] => vigilante::vigilar(pid.parse().unwrap_or(0)),
        ["--lanzar-vigilante", pid] => std::process::exit(vigilante::intermediario(pid)),
        ["--ajustes"] => ventana::abrir(),
        ["--salir"] => drop(bandeja::ordenar(bandeja::SALIR)),
        ["--mostrar-todas"] => drop(bandeja::ordenar(bandeja::MOSTRAR_TODAS)),
        // Qué ventanas manejaría, sin tocar ninguna ni escribir sus títulos.
        ["--listar"] => listar(),
        _ => {
            unsafe { windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
            bandeja::correr();
        }
    }
}

fn listar() {
    use gestor::Sistema;
    let w = win::Windows::nuevo(diario::Diario::en(&ajustes::carpeta()));
    for v in w.ventanas() {
        println!("{:>9}  {:<28} {:<34} hija={} min={} {}", v.huella.id, win::programa(v.huella.id), win::clase(v.huella.id), !v.duenas.is_empty(), v.minimizada, &v.pantalla[..v.pantalla.len().min(40)]);
    }
}
