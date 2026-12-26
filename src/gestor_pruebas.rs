use super::*;
use std::cell::Cell;

#[derive(Clone)]
struct V {
    pantalla: String,
    visible: bool,
    viva: bool,
    duena: Option<Id>,
    admin: bool,
    /// No obedece hasta que se le pase.
    colgada: bool,
    /// Órdenes sin cumplir, en orden: ocultar (false) o mostrar (true).
    cola: Vec<bool>,
}

/// Un Windows de mentira que puede "morirse" en cualquier paso.
struct Falso {
    v: Vec<V>,
    pantallas: Vec<String>,
    delante: Id,
    diario: Vec<Huella>,
    disco: bool,
    /// Las órdenes tardan en cumplirse.
    lento: bool,
    reloj: u64,
    cuerda: Cell<u32>,
}

struct Muerte;

impl Falso {
    fn nuevo(pantallas: &[&str], v: &[&str]) -> Self {
        let v = v.iter().map(|p| V { pantalla: p.to_string(), visible: true, viva: true, duena: None, admin: false, colgada: false, cola: vec![] }).collect();
        Falso { v, pantallas: pantallas.iter().map(|p| p.to_string()).collect(), delante: 0, diario: vec![], disco: true, lento: false, reloj: 10_000, cuerda: Cell::new(u32::MAX) }
    }
    fn paso(&self) {
        let n = self.cuerda.get();
        if n == 0 {
            std::panic::resume_unwind(Box::new(Muerte));
        }
        self.cuerda.set(n.saturating_sub(1));
    }
    fn se_ven(&self) -> Vec<Id> {
        (0..self.v.len()).filter(|i| self.v[*i].visible).map(|i| i as Id + 1).collect()
    }
    fn de(&mut self, i: Id) -> &mut V {
        &mut self.v[i as usize - 1]
    }
    /// Cada programa cumple lo que tenga pendiente.
    fn cumplir(&mut self) {
        for v in self.v.iter_mut().filter(|v| !v.colgada) {
            if let Some(u) = std::mem::take(&mut v.cola).pop() {
                v.visible = u;
            }
        }
    }
    fn huella(i: Id) -> Huella {
        Huella { id: i, pid: 7, nace: 1 }
    }
    /// Toda ventana viva que no se ve, o que dejará de verse, tiene que estar en el diario.
    fn comprobar(&self) {
        for (i, v) in self.v.iter().enumerate().filter(|(_, v)| v.viva && !*v.cola.last().unwrap_or(&v.visible)) {
            assert!(self.diario.contains(&Self::huella(i as Id + 1)), "la ventana {} se perdería ({})", i + 1, v.pantalla);
        }
    }
}

impl Sistema for Falso {
    fn pantallas(&self) -> Vec<Pantalla> {
        self.pantallas.iter().map(|p| Pantalla { id: p.clone(), zona: [0; 4] }).collect()
    }
    fn ventanas(&self) -> Vec<Vista> {
        self.v
            .iter()
            .enumerate()
            .filter(|(_, v)| v.visible && v.viva)
            .map(|(i, v)| Vista {
                huella: Self::huella(i as Id + 1),
                // Windows lleva a la principal lo que se queda sin pantalla.
                pantalla: if self.pantallas.contains(&v.pantalla) { v.pantalla.clone() } else { self.pantallas[0].clone() },
                minimizada: false,
                duenas: v.duena.into_iter().collect(),
            })
            .collect()
    }
    fn vive(&self, h: &Huella) -> bool {
        self.v[h.id as usize - 1].viva
    }
    fn visible(&self, id: Id) -> bool {
        self.v[id as usize - 1].visible
    }
    fn ocultar(&mut self, id: Id) -> Result<(), Fallo> {
        self.paso();
        if self.de(id).admin {
            return Err(Fallo::Permiso);
        }
        self.de(id).cola.push(false);
        self.comprobar();
        if !self.lento {
            self.cumplir();
        }
        Ok(())
    }
    fn mostrar(&mut self, id: Id) {
        self.paso();
        self.de(id).cola.push(true);
        if !self.lento {
            self.cumplir();
        }
    }
    fn esperar_visibles(&mut self, _: &[Id]) {
        self.cumplir();
    }
    fn delante(&self) -> Id {
        self.delante
    }
    fn enfocar(&mut self, id: Option<Id>) {
        self.paso();
        self.delante = id.unwrap_or(0);
    }
    fn apuntar(&mut self, o: &[Huella]) -> bool {
        self.paso();
        if self.disco {
            self.diario = o.to_vec();
        }
        self.disco
    }
    fn ahora(&self) -> u64 {
        self.reloj
    }
}

#[test]
fn solo_cambia_su_pantalla() {
    let mut s = Falso::nuevo(&["A", "B"], &["A", "A", "B"]);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    assert_eq!(s.se_ven(), [3]);
    g.cambiar(&mut s, "B", 2).unwrap();
    assert!(s.se_ven().is_empty());
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.se_ven(), [1, 2]);
    g.mostrar_todas(&mut s);
    assert_eq!(s.se_ven(), [1, 2, 3]);
    assert!(s.diario.is_empty());
}

#[test]
fn vuelve_el_foco() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    let mut g = Gestor::default();
    s.delante = 2;
    g.cambiar(&mut s, "A", 1).unwrap();
    assert_eq!(s.delante, 0, "sin ventanas, el foco no salta a otra pantalla");
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.delante, 2);
}

#[test]
fn llevar_una_ventana_con_su_dialogo() {
    let mut s = Falso::nuevo(&["A"], &["A", "A", "A"]);
    s.de(2).duena = Some(1);
    s.delante = 2;
    let mut g = Gestor::default();
    assert_eq!(g.llevar(&mut s, |g, p| g.vecino(p, 1)).unwrap().as_deref(), Some("A"));
    assert_eq!(s.se_ven(), [1, 2]);
    assert_eq!(s.delante, 2);
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.se_ven(), [3]);
}

#[test]
fn dialogo_en_otra_pantalla_va_con_su_duena() {
    let mut s = Falso::nuevo(&["A", "B"], &["A", "B", "B"]);
    s.de(2).duena = Some(1);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    assert_eq!(s.se_ven(), [3]);
}

#[test]
fn dialogo_que_sale_con_la_duena_oculta_vuelve_con_ella() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    s.de(2).viva = false;
    s.de(2).duena = Some(1);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    s.de(2).viva = true;
    g.cambiar(&mut s, "A", 2).unwrap();
    assert!(s.se_ven().is_empty());
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.se_ven(), [1, 2]);
}

#[test]
fn administrador_se_avisa_y_se_queda() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    s.de(1).admin = true;
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    assert_eq!(g.rebeldes, [(1, Fallo::Permiso)]);
    assert_eq!(s.se_ven(), [1]);
    assert_eq!(s.diario.len(), 1);
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.se_ven(), [1, 2]);
}

#[test]
fn sin_disco_no_oculta_nada() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    s.disco = false;
    s.delante = 1;
    let mut g = Gestor::default();
    assert_eq!(g.cambiar(&mut s, "A", 1), Err(Error::Diario));
    assert_eq!(g.llevar(&mut s, |_, _| 1), Err(Error::Diario));
    assert_eq!((s.se_ven(), g.actual("A")), (vec![1, 2], 0));
    s.disco = true;
    g.cambiar(&mut s, "A", 1).unwrap();
    assert!(s.se_ven().is_empty(), "tras el fallo sigue sabiendo dónde está cada una");
}

#[test]
fn colgada_al_volver_se_sigue_buscando() {
    let mut s = Falso::nuevo(&["A"], &["A"]);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    s.de(1).colgada = true;
    g.cambiar(&mut s, "A", 0).unwrap();
    assert!(g.pendiente());
    assert_eq!(s.diario.len(), 1, "no se borra del diario hasta verla");
    s.de(1).colgada = false;
    g.repasar(&mut s);
    assert!(!g.pendiente() && s.diario.is_empty());
    assert_eq!(s.se_ven(), [1]);
}

#[test]
fn si_la_llaman_se_va_con_ella() {
    let mut s = Falso::nuevo(&["A", "B"], &["A", "A", "B"]);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    s.reloj += 5000;
    // Al foco sin llegar a mostrarse, como hacen algunos programas.
    s.delante = 1;
    assert_eq!(g.aparece(&mut s, 1, &[]), Aparicion::Cambia("A".into()));
    assert_eq!((g.actual("A"), s.se_ven(), s.delante), (0, vec![1, 2, 3], 1));
    // Y mostrándose ella sola.
    g.cambiar(&mut s, "A", 2).unwrap();
    s.reloj += 5000;
    s.de(2).visible = true;
    s.delante = 2;
    g.aparece(&mut s, 2, &[]);
    assert_eq!((g.actual("A"), s.se_ven()), (0, vec![1, 2, 3]));
}

#[test]
fn si_sale_sola_sin_foco_se_queda_donde_se_ve() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    s.reloj += 5000;
    s.de(1).visible = true;
    assert_eq!(g.aparece(&mut s, 1, &[]), Aparicion::Nada);
    assert_eq!(g.actual("A"), 1);
    assert_eq!(s.diario.len(), 1);
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.se_ven(), [2]);
}

#[test]
fn con_una_terca_no_se_pelea() {
    let mut s = Falso::nuevo(&["A"], &["A"]);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    s.de(1).visible = true;
    s.delante = 1;
    assert_eq!(g.aparece(&mut s, 1, &[]), Aparicion::Espera, "no devuelve al usuario al escritorio que acaba de dejar");
    g.quedarse(&mut s, 1);
    assert!(s.diario.is_empty());
    assert_eq!((g.actual("A"), s.se_ven()), (1, vec![1]));
}

#[test]
fn desconectar_y_volver_a_conectar() {
    let mut s = Falso::nuevo(&["A", "B"], &["A", "B", "B"]);
    let mut g = Gestor::default();
    s.delante = 2;
    g.llevar(&mut s, |_, _| 1).unwrap();
    assert_eq!(s.se_ven(), [1, 2]);
    s.pantallas.pop();
    g.pantallas_cambian(&mut s);
    assert_eq!(s.se_ven(), [1, 2, 3], "nada se queda en la pantalla que ya no está");
    assert!(s.diario.is_empty());
    s.pantallas.push("B".into());
    g.pantallas_cambian(&mut s);
    assert_eq!((g.actual("B"), s.se_ven()), (1, vec![1, 2]), "cada una vuelve a su escritorio");
    g.cambiar(&mut s, "B", 0).unwrap();
    assert_eq!(s.se_ven(), [1, 3]);
}

#[test]
fn suspender_sin_pantallas_no_toca_nada() {
    let mut s = Falso::nuevo(&["A", "B"], &["A", "B"]);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "B", 1).unwrap();
    let p = std::mem::take(&mut s.pantallas);
    g.pantallas_cambian(&mut s);
    s.pantallas = p;
    g.pantallas_cambian(&mut s);
    assert_eq!((g.actual("B"), s.se_ven()), (1, vec![1]));
}

#[test]
fn con_menos_escritorios_no_sobra_ninguna() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    let mut g = Gestor::default();
    s.delante = 1;
    g.llevar(&mut s, |_, _| 2).unwrap();
    g.cambiar(&mut s, "A", 0).unwrap();
    g.poner_cuantos(&mut s, HashMap::from([("A".into(), 2)]));
    assert_eq!(s.se_ven(), [2]);
    g.cambiar(&mut s, "A", 1).unwrap();
    assert_eq!(s.se_ven(), [1]);
}

#[test]
fn numero_heredado_no_se_confunde() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    s.de(1).viva = false;
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.se_ven(), [2]);
}

#[test]
fn mirar_con_una_orden_sin_cumplir_no_la_olvida() {
    let mut s = Falso::nuevo(&["A"], &["A", "A"]);
    s.lento = true;
    let mut g = Gestor::default();
    g.cambiar(&mut s, "A", 1).unwrap();
    assert_eq!(s.se_ven(), [1, 2], "aún no la han cumplido");
    assert_eq!(g.aparece(&mut s, 1, &[]), Aparicion::Espera);
    g.cambiar(&mut s, "A", 2).unwrap();
    s.comprobar();
    s.cumplir();
    s.comprobar();
    assert!(s.se_ven().is_empty());
    g.cambiar(&mut s, "A", 0).unwrap();
    assert_eq!(s.se_ven(), [1, 2]);
}

/// Azar repetible.
struct Azar(u64);
impl Azar {
    fn hasta(&mut self, n: u64) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n) as usize
    }
}

fn enredar(s: &mut Falso, g: &mut Gestor, r: &mut Azar) {
    let p = ["A", "B"][r.hasta(2)];
    let i = r.hasta(s.v.len() as u64) as Id + 1;
    s.reloj += r.hasta(3000) as u64;
    match r.hasta(14) {
        12 => s.lento ^= true,
        13 => s.cumplir(),
        0..=3 => drop(g.cambiar(s, p, r.hasta(5))),
        4 | 5 => {
            s.delante = if s.de(i).visible { i } else { 0 };
            let a = r.hasta(4);
            drop(g.llevar(s, |_, _| a));
        }
        6 => {
            let foco = r.hasta(2) == 0;
            s.de(i).visible |= !foco || r.hasta(2) == 0;
            if foco {
                s.delante = i;
            }
            if g.aparece(s, i, &[]) == Aparicion::Espera && r.hasta(2) == 0 {
                g.quedarse(s, i);
            }
        }
        7 => {
            if s.pantallas.len() == 2 { s.pantallas.pop(); } else { s.pantallas.push("B".into()); }
            g.pantallas_cambian(s);
        }
        8 => s.de(i).colgada ^= true,
        9 => s.disco = r.hasta(4) != 0,
        10 => {
            // El usuario arrastra una ventana a otra pantalla.
            if s.de(i).visible {
                s.de(i).pantalla = p.into();
            }
        }
        _ => g.repasar(s),
    }
}

/// Miles de sesiones al azar, cortadas de golpe en un paso cualquiera: el diario debe bastar para recuperarlo todo.
#[test]
fn muera_cuando_muera_no_se_pierde_ninguna() {
    let mut cortes = 0;
    for semilla in 1..6000u64 {
        let mut r = Azar(semilla.wrapping_mul(0x9E3779B97F4A7C15));
        let mut s = Falso::nuevo(&["A", "B"], &["A", "A", "A", "B", "B", "B"]);
        s.de(2).duena = Some(1);
        s.de(5).admin = true;
        s.cuerda.set(r.hasta(120) as u32);
        let mut g = Gestor::default();
        let fin = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for _ in 0..40 {
                enredar(&mut s, &mut g, &mut r);
                s.comprobar();
            }
        }));
        if let Err(e) = fin {
            assert!(e.is::<Muerte>(), "semilla {semilla}");
            cortes += 1;
        }
        s.comprobar();
    }
    assert!(cortes > 1000, "solo {cortes} cortes");
}

/// Pase lo que pase, «Mostrar todas» las enseña todas.
#[test]
fn mostrar_todas_siempre() {
    for semilla in 1..3000u64 {
        let mut r = Azar(semilla.wrapping_mul(0x9E3779B97F4A7C15));
        let mut s = Falso::nuevo(&["A", "B"], &["A", "A", "A", "B", "B", "B"]);
        s.de(2).duena = Some(1);
        let mut g = Gestor::default();
        (0..30).for_each(|_| enredar(&mut s, &mut g, &mut r));
        s.v.iter_mut().for_each(|v| v.colgada = false);
        s.disco = true;
        g.mostrar_todas(&mut s);
        s.cumplir();
        assert_eq!(s.se_ven(), [1, 2, 3, 4, 5, 6], "semilla {semilla}");
        assert!(s.diario.is_empty());
    }
}
