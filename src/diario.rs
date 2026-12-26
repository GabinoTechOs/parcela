//! El diario: qué ventanas están ocultas, escrito en disco antes de ocultarlas.
//! Con él se recuperan todas aunque el programa muera de golpe.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::gestor::Huella;
use crate::win;

pub struct Diario {
    ruta: PathBuf,
    escrito: Option<Vec<Huella>>,
}

impl Diario {
    pub fn en(carpeta: &Path) -> Self {
        Diario { ruta: carpeta.join("ventanas-ocultas.json"), escrito: None }
    }

    pub fn leer(&self) -> Vec<Huella> {
        std::fs::read(&self.ruta).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
    }

    /// Cambia el archivo de una vez: nunca queda a medias.
    pub fn escribir(&mut self, v: &[Huella]) -> bool {
        if self.escrito.as_deref() == Some(v) {
            return true;
        }
        let nueva = self.ruta.with_extension("nuevo");
        let ok = std::fs::write(&nueva, serde_json::to_vec(v).unwrap()).and_then(|_| std::fs::rename(&nueva, &self.ruta)).is_ok();
        self.escrito = ok.then(|| v.to_vec());
        ok
    }

    /// Muestra todo lo apuntado. Insiste hasta `tope` con los programas que no respondan.
    pub fn recuperar(&mut self, tope: Duration) -> usize {
        let faltan = |v: Vec<Huella>| -> Vec<Huella> { v.into_iter().filter(|h| win::existe(h) && !win::se_ve(h.id)).collect() };
        let mut quedan = self.leer();
        quedan.retain(win::existe);
        let total = quedan.len();
        // También las que se ven: puede quedarles en la cola una orden de ocultarse, y esta va detrás.
        quedan.iter().for_each(|h| win::mostrar(h.id));
        let fin = Instant::now() + tope;
        while !quedan.is_empty() && Instant::now() < fin {
            std::thread::sleep(Duration::from_millis(20));
            quedan = faltan(quedan);
        }
        self.leer().iter().filter(|h| win::existe(h)).for_each(|h| win::traer_si_esta_fuera(h.id));
        self.escribir(&quedan);
        total - quedan.len()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let c = std::env::temp_dir().join(format!("diario-{}", std::process::id()));
        std::fs::create_dir_all(&c).unwrap();
        let mut d = Diario::en(&c);
        assert!(d.leer().is_empty());
        let v = vec![Huella { id: 5, pid: 6, nace: u64::MAX }];
        assert!(d.escribir(&v));
        assert_eq!(Diario::en(&c).leer(), v);
        std::fs::write(&d.ruta, "{roto").unwrap();
        assert!(d.leer().is_empty(), "un diario roto no impide arrancar");
        assert!(!Diario::en(&c.join("no-existe")).escribir(&v));
        std::fs::remove_dir_all(&c).unwrap();
    }
}
