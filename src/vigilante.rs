//! Un segundo proceso, mínimo, que espera a que el programa termine. Si deja ventanas ocultas, las muestra.
//! Se lanza a través de un intermediario que acaba enseguida: así no cuelga del programa en el árbol de
//! procesos y «Finalizar árbol de procesos» no se lo lleva por delante.

use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::Duration;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Threading::*;

use crate::ajustes::{carpeta, con_sufijo};
use crate::diario::Diario;
use crate::win::ancha;

const SUELTO: u32 = CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP;

fn yo(args: &[String]) -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap_or_default());
    c.args(args).creation_flags(SUELTO).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    c
}

/// Lanza el vigilante de este proceso y devuelve un identificador para saber si muere.
pub fn lanzar() -> Option<HANDLE> {
    let fin = yo(&["--lanzar-vigilante".into(), std::process::id().to_string()]).status().ok()?;
    let pid = fin.code().filter(|p| *p > 0)? as u32;
    let h = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    // Hasta que no tenga su candado no está vigilando de verdad.
    let nombre = ancha(&con_sufijo("Local\\EscritoriosVigilante"));
    for _ in 0..200 {
        let c = unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, nombre.as_ptr()) };
        if !c.is_null() {
            unsafe { CloseHandle(c) };
            return (!h.is_null()).then_some(h);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    None
}

pub fn intermediario(pid: &str) -> i32 {
    yo(&["--vigilante".into(), pid.into()]).spawn().map_or(-1, |p| p.id() as i32)
}

/// Espera a que no quede ningún vigilante de una copia anterior recuperando ventanas.
pub fn esperar_al_anterior() {
    unsafe {
        let c = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, ancha(&con_sufijo("Local\\EscritoriosVigilante")).as_ptr());
        if !c.is_null() {
            WaitForSingleObject(c, 15_000);
            ReleaseMutex(c);
            CloseHandle(c);
        }
    }
}

pub fn vigilar(pid: u32) {
    unsafe {
        let p = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        let candado = CreateMutexW(std::ptr::null(), 0, ancha(&con_sufijo("Local\\EscritoriosVigilante")).as_ptr());
        WaitForSingleObject(candado, 5000);
        if !p.is_null() {
            WaitForSingleObject(p, INFINITE);
        }
        Diario::en(&carpeta()).recuperar(Duration::from_secs(10));
        ReleaseMutex(candado);
    }
}
