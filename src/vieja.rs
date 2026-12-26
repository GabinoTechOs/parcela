//! El relevo de la primera versión, que se llamaba «Escritorios»: que no quede abierta a la vez ni deje ventanas ocultas.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::ajustes::{carpeta, con_sufijo};
use crate::bandeja::{ORDEN, SALIR};
use crate::diario::Diario;
use crate::win::ancha;
use crate::{NOMBRE, vigilante};

/// Dónde guardaba sus datos: en su carpeta, si está al lado de esta, o en la del usuario.
fn carpetas() -> Vec<PathBuf> {
    if let Some(c) = std::env::var_os("PARCELA_VIEJA") {
        return vec![c.into()];
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let al_lado = exe.parent().and_then(|c| c.parent()).map(|c| c.join("Escritorios").join("datos"));
    let del_usuario = std::env::var_os("LOCALAPPDATA").map(|c| PathBuf::from(c).join("Escritorios"));
    al_lado.into_iter().chain(del_usuario).filter(|c| c.is_dir()).collect()
}

/// `false` si la versión anterior sigue abierta: las dos a la vez se pelearían por las ventanas.
pub fn relevar() -> bool {
    unsafe {
        let clase = ancha(&con_sufijo("EscritoriosBandeja"));
        let abierta = || FindWindowW(clase.as_ptr(), std::ptr::null());
        if !abierta().is_null() {
            let t = ancha("La versión anterior, «Escritorios», sigue abierta.\n\nAl aceptar se cerrará, se mostrarán todas sus ventanas y se abrirá Parcela.");
            if MessageBoxW(std::ptr::null_mut(), t.as_ptr(), ancha(NOMBRE).as_ptr(), MB_OKCANCEL | MB_ICONINFORMATION | MB_SETFOREGROUND) != IDOK {
                return false;
            }
            // Las muestra ella misma antes de salir.
            let v = abierta();
            if !v.is_null() {
                PostMessageW(v, ORDEN, SALIR, 0);
            }
            let tope = Instant::now() + Duration::from_secs(5);
            while !abierta().is_null() {
                if Instant::now() > tope {
                    let t = ancha("La versión anterior no responde. Ciérrala desde el Administrador de tareas y abre Parcela otra vez.");
                    MessageBoxW(std::ptr::null_mut(), t.as_ptr(), ancha(NOMBRE).as_ptr(), MB_OK | MB_ICONWARNING | MB_SETFOREGROUND);
                    return false;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
    vigilante::esperar_al_anterior("Local\\EscritoriosVigilante");
    for c in carpetas() {
        if !Diario::en(&c).leer().is_empty() {
            Diario::en(&c).recuperar(Duration::from_secs(3));
        }
        let ajustes = carpeta().join("ajustes.json");
        if !ajustes.exists() {
            let _ = std::fs::copy(c.join("ajustes.json"), ajustes);
        }
    }
    true
}
