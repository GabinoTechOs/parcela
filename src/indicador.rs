//! El aviso breve al cambiar: «Escritorio 2» y un punto por cada uno. No quita el foco ni recibe clics.

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::win::ancha;

const ANCHO: f32 = 168.0;
const ALTO: f32 = 58.0;

pub struct Indicador(HWND);

impl Indicador {
    pub fn nuevo() -> Self {
        let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW;
        Indicador(unsafe { CreateWindowExW(ex, ancha("STATIC").as_ptr(), std::ptr::null(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null()) })
    }

    pub fn esconder(&self) {
        unsafe { ShowWindow(self.0, SW_HIDE) };
    }

    pub fn ensenar(&self, monitor: isize, actual: usize, cuantos: usize) {
        unsafe {
            let m = monitor as HMONITOR;
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
            if GetMonitorInfoW(m, &mut info) == 0 {
                return;
            }
            let (mut ppp, mut y) = (96, 96);
            GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut ppp, &mut y);
            let e = (ppp as f32 / 96.0).clamp(1.0, 4.0);
            let (an, al) = ((ANCHO * e) as i32, (ALTO * e) as i32);
            let pantalla = GetDC(std::ptr::null_mut());
            let dc = CreateCompatibleDC(pantalla);
            let bmi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: an, biHeight: -al, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() }, ..std::mem::zeroed() };
            let mut memoria = std::ptr::null_mut();
            let mapa = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut memoria, std::ptr::null_mut(), 0);
            if !mapa.is_null() {
                let viejo = SelectObject(dc, mapa);
                // El texto, blanco sobre negro: su brillo dice cuánto cubre cada punto.
                let letra = CreateFontW(-(17.0 * e) as i32, 0, 0, 0, FW_SEMIBOLD as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, ANTIALIASED_QUALITY as u32, 0, ancha("Segoe UI").as_ptr());
                let otra = SelectObject(dc, letra);
                SetBkMode(dc, TRANSPARENT as i32);
                SetTextColor(dc, 0xFFFFFF);
                let mut r = RECT { left: 0, top: (8.0 * e) as i32, right: an, bottom: (34.0 * e) as i32 };
                let t = ancha(&format!("Escritorio {}", actual + 1));
                DrawTextW(dc, t.as_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                GdiFlush();
                let puntos = std::slice::from_raw_parts_mut(memoria as *mut u8, (an * al * 4) as usize);
                vestir(puntos, an as usize, e, actual, cuantos);
                let z = info.rcMonitor;
                let sitio = POINT { x: (z.left + z.right - an) / 2, y: z.bottom - al - (96.0 * e) as i32 };
                let mezcla = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
                UpdateLayeredWindow(self.0, pantalla, &sitio, &SIZE { cx: an, cy: al }, dc, &POINT { x: 0, y: 0 }, 0, &mezcla, ULW_ALPHA);
                SelectObject(dc, otra);
                DeleteObject(letra);
                SelectObject(dc, viejo);
                DeleteObject(mapa);
            }
            DeleteDC(dc);
            ReleaseDC(std::ptr::null_mut(), pantalla);
            SetWindowPos(self.0, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }
}

/// Pone fondo, texto y puntos, en BGRA con el color ya multiplicado por la opacidad.
fn vestir(p: &mut [u8], an: usize, e: f32, actual: usize, cuantos: usize) {
    let tapa = |d: f32| (0.5 - d * e).clamp(0.0, 1.0);
    for (i, c) in p.chunks_exact_mut(4).enumerate() {
        let (x, y) = (((i % an) as f32 + 0.5) / e, ((i / an) as f32 + 0.5) / e);
        let texto = c[1] as f32 / 255.0;
        let mut color = [31.0f32, 35.0, 58.0];
        let mut poner = |k: [f32; 3], a: f32| (0..3).for_each(|i| color[i] += (k[i] - color[i]) * a);
        poner([255.0; 3], texto);
        for n in 0..cuantos {
            let cx = ANCHO / 2.0 + (n as f32 - (cuantos as f32 - 1.0) / 2.0) * 20.0;
            let largo = if n == actual { 5.0 } else { 0.0 };
            let d = ((x - cx).abs() - largo).max(0.0).hypot(y - 43.0) - 3.5;
            poner(if n == actual { [255.0, 196.0, 87.0] } else { [120.0, 128.0, 158.0] }, tapa(d));
        }
        let (dx, dy) = ((x - ANCHO / 2.0).abs() - ANCHO / 2.0 + 15.0, (y - ALTO / 2.0).abs() - ALTO / 2.0 + 15.0);
        let a = tapa(dx.max(0.0).hypot(dy.max(0.0)) - 14.0) * 0.95;
        c.copy_from_slice(&[color[2] * a, color[1] * a, color[0] * a, a * 255.0].map(|v| v as u8));
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn dibujo() {
        let (an, al) = (super::ANCHO as usize, super::ALTO as usize);
        let mut p = vec![0u8; an * al * 4];
        super::vestir(&mut p, an, 1.0, 1, 3);
        assert_eq!(p[3], 0, "la esquina es transparente");
        assert!(p.chunks(4).all(|c| c[0] <= c[3] && c[1] <= c[3] && c[2] <= c[3]));
        assert!(p.chunks(4).any(|c| c[2] > 220 && c[0] < 110), "se ve el punto del actual");
    }
}
