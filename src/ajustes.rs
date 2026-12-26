use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

use crate::atajo::*;
use crate::gestor::{MAXIMO, MINIMO};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cual {
    /// La pantalla donde está el ratón.
    Raton,
    /// La pantalla de la ventana que se está usando.
    Ventana,
}

pub const ACCIONES: [&str; 9] = ["Escritorio anterior", "Escritorio siguiente", "Llevar la ventana al anterior", "Llevar la ventana al siguiente", "Ir al escritorio 1", "Ir al escritorio 2", "Ir al escritorio 3", "Ir al escritorio 4", "Mostrar todas las ventanas"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    /// Uno por acción, en el orden de `ACCIONES`.
    pub atajos: [Option<Atajo>; 9],
    pub cual: Cual,
    pub indicador: bool,
    pub cuantos: BTreeMap<String, usize>,
}

impl Default for Ajustes {
    fn default() -> Self {
        // Ctrl + Alt + número no: en un teclado español es AltGr y escribe @ y #.
        let ir = |n: u16| Some(Atajo::de(WIN | CTRL | ALT, 0x30 + n));
        let con = |con, t| Some(Atajo::de(con, t));
        Ajustes {
            atajos: [con(CTRL | ALT, VK_LEFT), con(CTRL | ALT, VK_RIGHT), con(CTRL | ALT | MAYUS, VK_LEFT), con(CTRL | ALT | MAYUS, VK_RIGHT), ir(1), ir(2), ir(3), ir(4), ir(0)],
            cual: Cual::Raton,
            indicador: true,
            cuantos: BTreeMap::new(),
        }
    }
}

/// Las pruebas usan nombres aparte para no mezclarse con la copia del usuario.
pub fn con_sufijo(x: &str) -> String {
    format!("{x}{}", std::env::var("ESCRITORIOS_PRUEBA").unwrap_or_default())
}

/// Donde viven los datos: junto al programa o, si ahí no se puede escribir, en la carpeta del usuario.
pub fn carpeta() -> PathBuf {
    if let Some(c) = std::env::var_os("ESCRITORIOS_CARPETA") {
        let _ = std::fs::create_dir_all(&c);
        return c.into();
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let junto = exe.parent().map(PathBuf::from).unwrap_or_default().join("datos");
    let prueba = junto.join(".escribe");
    if std::fs::create_dir_all(&junto).and_then(|_| std::fs::write(&prueba, "")).is_ok() {
        let _ = std::fs::remove_file(prueba);
        return junto;
    }
    let c = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Escritorios");
    let _ = std::fs::create_dir_all(&c);
    c
}

impl Ajustes {
    fn ruta() -> PathBuf {
        carpeta().join("ajustes.json")
    }

    pub fn leer() -> Ajustes {
        let Ok(t) = std::fs::read(Self::ruta()) else { return Ajustes::default() };
        Self::de(&t).unwrap_or_else(|| {
            // No se pierde un archivo que se estropeó al tocarlo a mano.
            let _ = std::fs::copy(Self::ruta(), Self::ruta().with_extension("json.mal"));
            Ajustes::default()
        })
    }

    fn de(t: &[u8]) -> Option<Ajustes> {
        let mut a: Ajustes = serde_json::from_slice(t).ok()?;
        a.cuantos.values_mut().for_each(|n| *n = (*n).clamp(MINIMO, MAXIMO));
        Some(a)
    }

    pub fn guardar(&self) -> Result<(), String> {
        let nueva = Self::ruta().with_extension("json.nuevo");
        std::fs::write(&nueva, serde_json::to_string_pretty(self).unwrap()).and_then(|_| std::fs::rename(&nueva, Self::ruta())).map_err(|e| format!("No se pudieron guardar los ajustes: {e}"))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn valores() {
        let a = Ajustes::default();
        assert_eq!(Ajustes::de(&serde_json::to_vec(&a).unwrap()).unwrap(), a);
        assert_eq!(Ajustes::de(b"{}").unwrap(), a, "lo que falte toma su valor normal");
        assert_eq!(Ajustes::de(br#"{"cuantos":{"x":99}}"#).unwrap().cuantos["x"], MAXIMO);
        assert!(Ajustes::de(b"{").is_none());
        for (i, x) in a.atajos.iter().enumerate() {
            assert!(x.unwrap().pega().is_none(), "{}", ACCIONES[i]);
            assert!(a.atajos[..i].iter().all(|y| y != x), "atajos repetidos");
        }
    }
}
