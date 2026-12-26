//! Ventanas de prueba. Cada argumento es `titulo,x,y,ancho,alto,tipo`.
//! Tipos: normal, min, max, completa, dialogo y paleta (hijas de la anterior normal),
//! colgada (deja de responder), terca (se vuelve a mostrar sola) y llama (se muestra y pide el foco).
//! Escribe `hwnd titulo` por cada una y vive hasta que la cierran.

use std::io::Write;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn ancha(x: &str) -> Vec<u16> {
    x.encode_utf16().chain([0]).collect()
}

static LATIDOS: AtomicIsize = AtomicIsize::new(0);
static OCULTADAS: AtomicIsize = AtomicIsize::new(0);
static TERCA: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn proc(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_TIMER => {
                LATIDOS.fetch_add(1, Relaxed);
                InvalidateRect(v, std::ptr::null(), 1);
                0
            }
            WM_APP => LATIDOS.load(Relaxed),
            _ if m == WM_APP + 1 => OCULTADAS.load(Relaxed),
            // Con WM_APP+2 una ventana se muestra sola; con WM_APP+3, además pide el foco.
            _ if m == WM_APP + 2 => {
                ShowWindow(v, SW_SHOWNA);
                0
            }
            _ if m == WM_APP + 3 => {
                ShowWindow(v, SW_SHOW);
                SetForegroundWindow(v) as isize
            }
            WM_SHOWWINDOW => {
                if w == 0 {
                    OCULTADAS.fetch_add(1, Relaxed);
                    if TERCA.load(Relaxed) == v as isize {
                        PostMessageW(v, WM_APP + 2, 0, 0);
                    }
                }
                DefWindowProcW(v, m, w, l)
            }
            WM_PAINT => {
                let mut p: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(v, &mut p);
                let mut t = [0u16; 128];
                let n = GetWindowTextW(v, t.as_mut_ptr(), 128);
                TextOutW(dc, 20, 20, t.as_ptr(), n);
                let c = ancha(&format!("latido {}", LATIDOS.load(Relaxed)));
                TextOutW(dc, 20, 44, c.as_ptr(), c.len() as i32 - 1);
                EndPaint(v, &p);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(v, m, w, l),
        }
    }
}

fn main() {
    unsafe {
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let modulo = GetModuleHandleW(std::ptr::null());
        let clase = ancha("PruebaEscritorios");
        let c = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: modulo, lpszClassName: clase.as_ptr(), hbrBackground: CreateSolidBrush(0xC8E6FF), hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW), ..std::mem::zeroed() };
        RegisterClassW(&c);
        let mut dueña: HWND = std::ptr::null_mut();
        let mut colgar = false;
        for a in std::env::args().skip(1) {
            let p: Vec<&str> = a.split(',').collect();
            let n: Vec<i32> = p[1..5].iter().map(|x| x.parse().unwrap()).collect();
            let hija = matches!(p[5], "dialogo" | "paleta");
            let ex = if p[5] == "paleta" { WS_EX_TOOLWINDOW } else { 0 };
            let estilo = match p[5] {
                "completa" => WS_POPUP,
                "dialogo" => WS_POPUP | WS_CAPTION | WS_SYSMENU,
                _ => WS_OVERLAPPEDWINDOW,
            };
            let v = CreateWindowExW(ex, clase.as_ptr(), ancha(p[0]).as_ptr(), estilo, n[0], n[1], n[2], n[3], if hija { dueña } else { std::ptr::null_mut() }, std::ptr::null_mut(), modulo, std::ptr::null());
            if !hija {
                dueña = v;
            }
            if p[5] == "terca" {
                TERCA.store(v as isize, Relaxed);
            }
            colgar |= p[5] == "colgada";
            ShowWindow(v, match p[5] { "min" => SW_SHOWMINNOACTIVE, "max" => SW_SHOWMAXIMIZED, _ => SW_SHOWNOACTIVATE });
            SetTimer(v, 1, 100, None);
            println!("{} {}", v as isize, p[0]);
        }
        std::io::stdout().flush().unwrap();
        let mut m: MSG = std::mem::zeroed();
        let nace = std::time::Instant::now();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&m);
            if colgar && nace.elapsed().as_secs() >= 1 {
                std::thread::sleep(std::time::Duration::from_secs(20));
                colgar = false;
            }
        }
    }
}
