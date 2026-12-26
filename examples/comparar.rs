//! Prototipo: las cuatro formas de quitar de la vista una ventana ajena, para compararlas.
//! `comparar <hwnd> <hide|cloak|dwm|fuera|nada> <si|no>`. Solo para ventanas de prueba.

use std::ffi::c_void;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::GUID;

type P = *mut c_void;

/// La función número `n` de un objeto COM.
unsafe fn ranura(o: P, n: usize) -> P {
    unsafe { *(*(o as *mut *mut P)).add(n) }
}

/// Lo que usan los escritorios de Windows por dentro. Microsoft no lo documenta.
unsafe fn cloak(v: HWND, si: bool) -> Result<(), String> {
    unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32);
        let shell = GUID::from_u128(0xC2F03A33_21F5_47FA_B4BB_156362A2F239);
        let servicios = GUID::from_u128(0x6D5140C1_7436_11CE_8034_00AA006009FA);
        let vistas = GUID::from_u128(0x1841C6D7_4F9D_42C0_AF41_8747538F10E5);
        let vista = GUID::from_u128(0x372E1D3B_38D3_42E4_A15B_8AB2B178F513);
        let mut s: P = std::ptr::null_mut();
        let mal = |que: &str, r: i32| Err(format!("{que}: {r:#x}"));
        let r = CoCreateInstance(&shell, std::ptr::null_mut(), CLSCTX_LOCAL_SERVER, &servicios, &mut s);
        if r < 0 { return mal("shell", r); }
        let pedir: unsafe extern "system" fn(P, *const GUID, *const GUID, *mut P) -> i32 = std::mem::transmute(ranura(s, 3));
        let mut c: P = std::ptr::null_mut();
        let r = pedir(s, &vistas, &vistas, &mut c);
        if r < 0 { return mal("colección", r); }
        let de: unsafe extern "system" fn(P, HWND, *mut P) -> i32 = std::mem::transmute(ranura(c, 6));
        let mut a: P = std::ptr::null_mut();
        let r = de(c, v, &mut a);
        if r < 0 { return mal("vista", r); }
        // Antes de llamar a nada por posición, comprobar que el objeto es el que se conoce.
        let es: unsafe extern "system" fn(P, *const GUID, *mut P) -> i32 = std::mem::transmute(ranura(a, 0));
        let mut b: P = std::ptr::null_mut();
        let r = es(a, &vista, &mut b);
        if r < 0 { return mal("la vista ha cambiado", r); }
        let tapar: unsafe extern "system" fn(P, u32, i32) -> i32 = std::mem::transmute(ranura(b, 12));
        let r = tapar(b, 1, if si { 2 } else { 0 });
        if r < 0 { return mal("SetCloak", r); }
        Ok(())
    }
}

/// Lo que Windows le cuenta a la barra de tareas al ocultar y mostrar `v` de cada forma.
unsafe fn barra(v: HWND) {
    unsafe {
        let clase: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let yo = CreateWindowExW(0, clase.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        RegisterShellHookWindow(yo);
        let gancho: Vec<u16> = "SHELLHOOK\0".encode_utf16().collect();
        let aviso = RegisterWindowMessageW(gancho.as_ptr());
        for m in ["hide", "cloak", "fuera"] {
            for si in ["si", "no"] {
                let mut p = std::process::Command::new(std::env::current_exe().unwrap()).args([&(v as isize).to_string(), m, si]).stdout(std::process::Stdio::null()).spawn().unwrap();
                p.wait().unwrap();
                let mut s: MSG = std::mem::zeroed();
                let mut visto = Vec::new();
                while PeekMessageW(&mut s, yo, 0, 0, PM_REMOVE) != 0 {
                    if s.message == aviso && s.lParam == v as isize {
                        visto.push(match s.wParam { 1 => "poner botón".into(), 2 => "quitar botón".into(), n => format!("aviso {n}") });
                    }
                }
                println!("{m} {si}: {visto:?}");
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[2] == "barra" {
        return unsafe { barra(a[1].parse::<isize>().unwrap() as HWND) };
    }
    let v = a[1].parse::<isize>().unwrap() as HWND;
    let si = a[3] == "si";
    unsafe {
        let r = match a[2].as_str() {
            "hide" => {
                ShowWindowAsync(v, if si { SW_HIDE } else { SW_SHOWNA });
                match GetLastError() { 0 => Ok(()), e => Err(format!("error {e}")) }
            }
            "cloak" => cloak(v, si),
            "dwm" => {
                let x = si as i32;
                match DwmSetWindowAttribute(v, DWMWA_CLOAK as u32, (&x as *const i32).cast(), 4) { r if r < 0 => Err(format!("{r:#x}")), _ => Ok(()) }
            }
            "fuera" => {
                let mut r: RECT = std::mem::zeroed();
                GetWindowRect(v, &mut r);
                let dx = if si { 20000 } else { -20000 };
                match SetWindowPos(v, std::ptr::null_mut(), r.left + dx, r.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) { 0 => Err(format!("error {}", GetLastError())), _ => Ok(()) }
            }
            _ => Ok(()),
        };
        std::thread::sleep(std::time::Duration::from_millis(400));
        let mut c = 0u32;
        DwmGetWindowAttribute(v, DWMWA_CLOAKED as u32, (&mut c as *mut u32).cast(), 4);
        let mut z: RECT = std::mem::zeroed();
        GetWindowRect(v, &mut z);
        println!("{} {}: {:?} visible={} cloaked={} min={} max={} rect={},{},{},{}", a[2], a[3], r, IsWindowVisible(v), c, IsIconic(v), IsZoomed(v), z.left, z.top, z.right, z.bottom);
    }
}
