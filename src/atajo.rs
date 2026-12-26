//! Una combinación de teclas: cómo se guarda, cómo se lee y cuáles no conviene usar.

use serde::{Deserialize, Serialize};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

pub const CTRL: u8 = 1;
pub const ALT: u8 = 2;
pub const MAYUS: u8 = 4;
pub const WIN: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Atajo {
    pub con: u8,
    pub tecla: u16,
}

impl Atajo {
    pub const fn de(con: u8, tecla: u16) -> Self {
        Atajo { con, tecla }
    }

    /// Como lo quiere `RegisterHotKey`.
    pub fn modificadores(self) -> u32 {
        [(CTRL, MOD_CONTROL), (ALT, MOD_ALT), (MAYUS, MOD_SHIFT), (WIN, MOD_WIN)].iter().filter(|(b, _)| self.con & b != 0).fold(MOD_NOREPEAT, |m, (_, x)| m | x)
    }

    pub fn texto(self) -> String {
        let mut p: Vec<String> = [(WIN, "Win"), (CTRL, "Ctrl"), (ALT, "Alt"), (MAYUS, "Mayús")].iter().filter(|(b, _)| self.con & b != 0).map(|(_, n)| n.to_string()).collect();
        p.push(nombre(self.tecla));
        p.join(" + ")
    }

    /// Por qué no sirve, si no sirve.
    pub fn pega(self) -> Option<String> {
        if self.con & !MAYUS == 0 {
            return Some("Añade Ctrl, Alt o Win: si no, esa tecla dejaría de funcionar en los demás programas.".into());
        }
        if self.con & WIN == 0 && self.con & CTRL != 0 && self.con & ALT != 0 {
            // Ctrl + Alt es lo mismo que AltGr.
            if let Some(c) = escribe(self) {
                return Some(format!("Con AltGr esa tecla escribe «{c}» y dejaría de poder escribirse. Prueba otra."));
            }
        }
        None
    }
}

fn nombre(t: u16) -> String {
    match t {
        VK_LEFT => "←".into(),
        VK_RIGHT => "→".into(),
        VK_UP => "↑".into(),
        VK_DOWN => "↓".into(),
        VK_HOME => "Inicio".into(),
        VK_END => "Fin".into(),
        VK_PRIOR => "Re Pág".into(),
        VK_NEXT => "Av Pág".into(),
        VK_INSERT => "Insert".into(),
        VK_DELETE => "Supr".into(),
        VK_SPACE => "Espacio".into(),
        VK_TAB => "Tab".into(),
        VK_RETURN => "Intro".into(),
        VK_BACK => "Retroceso".into(),
        0x30..=0x39 | 0x41..=0x5A => (t as u8 as char).to_string(),
        0x60..=0x69 => format!("Núm {}", t - 0x60),
        0x70..=0x87 => format!("F{}", t - 0x6F),
        _ => {
            let c = unsafe { MapVirtualKeyW(t as u32, MAPVK_VK_TO_CHAR) } & 0x7FFF;
            char::from_u32(c).filter(|c| !c.is_control()).map_or_else(|| format!("Tecla {t}"), |c| c.to_string())
        }
    }
}

/// Lo que esa tecla escribe con AltGr en alguno de los teclados instalados.
fn escribe(a: Atajo) -> Option<char> {
    unsafe {
        let mut teclados = [std::ptr::null_mut(); 16];
        let n = GetKeyboardLayoutList(16, teclados.as_mut_ptr()).max(0) as usize;
        teclados[..n].iter().find_map(|t| {
            let mut e = [0u8; 256];
            for k in [VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU] {
                e[k as usize] = 0x80;
            }
            if a.con & MAYUS != 0 {
                e[VK_SHIFT as usize] = 0x80;
            }
            let mut b = [0u16; 8];
            // 4: no tocar el estado del teclado.
            let n = ToUnicodeEx(a.tecla as u32, MapVirtualKeyExW(a.tecla as u32, MAPVK_VK_TO_VSC, *t), e.as_ptr(), b.as_mut_ptr(), 8, 4, *t);
            if n == 0 { None } else { char::from_u32(b[0] as u32).filter(|c| !c.is_control()) }
        })
    }
}

/// Teclas que solo acompañan a otra.
pub fn acompana(t: u16) -> bool {
    matches!(t, 0x00..=0x07 | 0x10..=0x12 | 0x14 | 0x5B | 0x5C | 0x90 | 0x91 | 0xA0..=0xA5 | 0xE7 | 0xFF..)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn textos() {
        assert_eq!(Atajo::de(CTRL | ALT, VK_LEFT).texto(), "Ctrl + Alt + ←");
        assert_eq!(Atajo::de(WIN | CTRL | ALT, 0x31).texto(), "Win + Ctrl + Alt + 1");
    }

    #[test]
    fn pegas() {
        assert!(Atajo::de(MAYUS, 0x41).pega().is_some());
        assert!(Atajo::de(CTRL | ALT, VK_LEFT).pega().is_none());
        assert!(Atajo::de(WIN | CTRL | ALT, 0x32).pega().is_none());
        // Depende del teclado: en uno español, AltGr + 2 es la arroba.
        let espanol = unsafe { GetKeyboardLayout(0) } as usize & 0xFFFF == 0x0C0A;
        if espanol {
            assert!(Atajo::de(CTRL | ALT, 0x32).pega().is_some());
        }
    }
}
