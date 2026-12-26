//! Lo que el gestor le pide a Windows, solo con funciones documentadas.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::diario::Diario;
use crate::gestor::*;

pub fn ancha(x: &str) -> Vec<u16> {
    x.encode_utf16().chain([0]).collect()
}

pub fn estrecha(x: &[u16]) -> String {
    String::from_utf16_lossy(&x[..x.iter().position(|c| *c == 0).unwrap_or(x.len())])
}

/// Partes de Windows que nunca son "una ventana del usuario".
const DE_WINDOWS: [&str; 14] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "NotifyIconOverflowWindow",
    "ForegroundStaging",
    "MultitaskingViewFrame",
    "TaskSwitcherWnd",
    "#32768",
    "tooltips_class32",
    "IME",
];

pub fn clase(v: Id) -> String {
    let mut t = [0u16; 256];
    let n = unsafe { GetClassNameW(v as HWND, t.as_mut_ptr(), 256) };
    String::from_utf16_lossy(&t[..n.max(0) as usize])
}

fn tapada(v: Id) -> bool {
    let mut c = 0u32;
    unsafe { DwmGetWindowAttribute(v as HWND, DWMWA_CLOAKED as u32, (&mut c as *mut u32).cast(), 4) == 0 && c != 0 }
}

pub fn proceso_de(v: Id) -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(v as HWND, &mut p) };
    p
}

/// Cuándo arrancó un programa, en unidades de Windows. 0 si no se puede saber.
fn nacimiento(pid: u32) -> u64 {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return 0;
        }
        let mut t: [FILETIME; 4] = std::mem::zeroed();
        let [a, b, c, d] = &mut t;
        let ok = GetProcessTimes(p, a, b, c, d);
        CloseHandle(p);
        if ok == 0 { 0 } else { (t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64 }
    }
}

/// Nombre del programa, sin carpeta: `notepad.exe`.
pub fn programa(v: Id) -> String {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, proceso_de(v));
        if p.is_null() {
            return String::new();
        }
        let mut t = [0u16; 1024];
        let mut n = 1024;
        QueryFullProcessImageNameW(p, 0, t.as_mut_ptr(), &mut n);
        CloseHandle(p);
        estrecha(&t).rsplit('\\').next().unwrap_or_default().to_string()
    }
}

pub fn existe(h: &Huella) -> bool {
    unsafe { IsWindow(h.id as HWND) != 0 && proceso_de(h.id) == h.pid && nacimiento(h.pid) == h.nace }
}

pub fn se_ve(v: Id) -> bool {
    unsafe { IsWindowVisible(v as HWND) != 0 }
}

/// Vuelve a mostrar una ventana como estaba: minimizada, maximizada o normal.
pub fn mostrar(v: Id) {
    unsafe { ShowWindowAsync(v as HWND, SW_SHOWNA) };
}

/// Si una ventana ha quedado donde ya no hay pantalla, la trae a la principal.
pub fn traer_si_esta_fuera(v: Id) {
    unsafe {
        let v = v as HWND;
        if IsIconic(v) != 0 || !MonitorFromWindow(v, MONITOR_DEFAULTTONULL).is_null() {
            return;
        }
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(v, &mut r);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
        GetMonitorInfoW(MonitorFromWindow(v, MONITOR_DEFAULTTOPRIMARY), &mut i);
        let z = i.rcWork;
        let (an, al) = ((r.right - r.left).min(z.right - z.left), (r.bottom - r.top).min(z.bottom - z.top));
        SetWindowPos(v, std::ptr::null_mut(), z.left + (z.right - z.left - an) / 2, z.top + (z.bottom - z.top - al) / 2, an, al, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
    }
}

unsafe extern "system" fn juntar(v: HWND, l: LPARAM) -> i32 {
    unsafe { (*(l as *mut Vec<Id>)).push(v as Id) };
    1
}

unsafe extern "system" fn juntar_pantalla(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> i32 {
    unsafe { (*(l as *mut Vec<isize>)).push(m as isize) };
    1
}

/// Las pantallas de izquierda a derecha, con su identificador de Windows y un nombre que no cambia al reconectarla.
pub fn pantallas() -> Vec<(isize, Pantalla)> {
    unsafe {
        let mut m: Vec<isize> = Vec::new();
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(juntar_pantalla), &mut m as *mut _ as LPARAM);
        let ausente = std::env::var_os("ESCRITORIOS_AUSENTE").and_then(|r| std::fs::read_to_string(r).ok()).unwrap_or_default();
        let mut v: Vec<(isize, Pantalla)> = m
            .into_iter()
            .filter_map(|m| {
                let mut i: MONITORINFOEXW = std::mem::zeroed();
                i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
                if GetMonitorInfoW(m as HMONITOR, (&mut i as *mut MONITORINFOEXW).cast()) == 0 {
                    return None;
                }
                let mut d: DISPLAY_DEVICEW = std::mem::zeroed();
                d.cb = size_of::<DISPLAY_DEVICEW>() as u32;
                // 1: EDD_GET_DEVICE_INTERFACE_NAME
                let id = if EnumDisplayDevicesW(i.szDevice.as_ptr(), 0, &mut d, 1) != 0 { estrecha(&d.DeviceID) } else { String::new() };
                let id = if id.is_empty() { estrecha(&i.szDevice) } else { id };
                let r = i.monitorInfo.rcMonitor;
                Some((m, Pantalla { id, zona: [r.left, r.top, r.right, r.bottom] }))
            })
            .collect();
        v.sort_by_key(|(_, p)| (p.zona[0], p.zona[1]));
        // Dos pantallas nunca comparten nombre, aunque el fabricante las haya hecho iguales.
        for i in 1..v.len() {
            while v[..i].iter().any(|x| x.1.id == v[i].1.id) {
                v[i].1.id.push('+');
            }
        }
        // Solo para pruebas: hacer como que una pantalla se ha desconectado.
        if let Ok(n) = ausente.trim().parse::<usize>() {
            v.remove(n);
        }
        v
    }
}

pub struct Windows {
    pub diario: Diario,
    yo: u32,
}

impl Windows {
    pub fn nuevo(diario: Diario) -> Self {
        Windows { diario, yo: std::process::id() }
    }

    fn vale_principal(&self, v: Id) -> bool {
        unsafe {
            let w = v as HWND;
            let ex = GetWindowLongPtrW(w, GWL_EXSTYLE) as u32;
            let estilo = GetWindowLongPtrW(w, GWL_STYLE) as u32;
            let app = ex & WS_EX_APPWINDOW != 0;
            if !app && ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 {
                return false;
            }
            // Capas transparentes que dibujan encima de todo y no reciben clics.
            if ex & WS_EX_LAYERED != 0 && ex & WS_EX_TRANSPARENT != 0 {
                return false;
            }
            app || estilo & WS_CAPTION == WS_CAPTION || GetWindowTextLengthW(w) > 0
        }
    }

    fn vale(&self, v: Id) -> bool {
        se_ve(v) && !tapada(v) && proceso_de(v) != self.yo && !DE_WINDOWS.contains(&clase(v).as_str())
    }
}

pub fn duenas(v: Id) -> Vec<Id> {
    let mut d = Vec::new();
    let mut x = v;
    loop {
        x = unsafe { GetWindow(x as HWND, GW_OWNER) as Id };
        if x == 0 || d.len() > 16 {
            return d;
        }
        d.push(x);
    }
}

impl Sistema for Windows {
    fn pantallas(&self) -> Vec<Pantalla> {
        pantallas().into_iter().map(|p| p.1).collect()
    }

    fn ventanas(&self) -> Vec<Vista> {
        let mut todas: Vec<Id> = Vec::new();
        unsafe { EnumWindows(Some(juntar), &mut todas as *mut _ as LPARAM) };
        let pantallas = pantallas();
        // Solo para pruebas: no tocar ninguna ventana que no esté en esta lista.
        let solo: Option<HashSet<Id>> = std::env::var_os("ESCRITORIOS_SOLO").map(|r| std::fs::read_to_string(r).unwrap_or_default().split_whitespace().filter_map(|x| x.parse().ok()).collect());
        let mut nacen: HashMap<u32, u64> = HashMap::new();
        todas
            .into_iter()
            .filter(|v| self.vale(*v))
            .filter_map(|v| {
                let duenas = duenas(v);
                // Un diálogo cuenta si cuenta alguna de sus dueñas; si no se ven, se le trata como principal.
                let con_duena = duenas.iter().any(|d| !DE_WINDOWS.contains(&clase(*d).as_str()) && self.vale_principal(*d) && !tapada(*d));
                if !con_duena && !self.vale_principal(v) {
                    return None;
                }
                if solo.as_ref().is_some_and(|s| !s.contains(&v) && !duenas.iter().any(|d| s.contains(d))) {
                    return None;
                }
                let m = unsafe { MonitorFromWindow(v as HWND, MONITOR_DEFAULTTONEAREST) } as isize;
                let pantalla = pantallas.iter().find(|p| p.0 == m).or(pantallas.last())?.1.id.clone();
                let pid = proceso_de(v);
                let nace = *nacen.entry(pid).or_insert_with(|| nacimiento(pid));
                Some(Vista { huella: Huella { id: v, pid, nace }, pantalla, minimizada: unsafe { IsIconic(v as HWND) != 0 }, duenas })
            })
            .collect()
    }

    fn vive(&self, h: &Huella) -> bool {
        existe(h)
    }

    fn visible(&self, id: Id) -> bool {
        se_ve(id)
    }

    fn ocultar(&mut self, id: Id) -> Result<(), Fallo> {
        unsafe {
            if IsHungAppWindow(id as HWND) != 0 {
                return Err(Fallo::Colgada);
            }
            // Windows solo se niega cuando el programa tiene más permisos que este.
            if ShowWindowAsync(id as HWND, SW_HIDE) == 0 { Err(Fallo::Permiso) } else { Ok(()) }
        }
    }

    fn mostrar(&mut self, id: Id) {
        mostrar(id);
        traer_si_esta_fuera(id);
    }

    fn esperar_visibles(&mut self, ids: &[Id]) {
        let tope = Instant::now() + Duration::from_millis(250);
        while Instant::now() < tope && !ids.iter().all(|i| se_ve(*i)) {
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn delante(&self) -> Id {
        unsafe { GetForegroundWindow() as Id }
    }

    fn enfocar(&mut self, id: Option<Id>) {
        unsafe {
            SetForegroundWindow(id.map_or_else(|| GetShellWindow(), |i| i as HWND));
        }
    }

    fn apuntar(&mut self, ocultas: &[Huella]) -> bool {
        self.diario.escribir(ocultas)
    }

    fn ahora(&self) -> u64 {
        unsafe { GetTickCount64() }
    }
}
