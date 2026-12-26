//! Qué ventana está en qué escritorio y qué hay que ocultar. Sin Windows, para poder probarlo.
//!
//! Windows no oculta al momento: deja la orden en la cola de cada programa, que la cumple cuando puede.
//! Por eso ver una ventana recién ocultada no quiere decir que se vaya a quedar a la vista.
//!
//! Tres reglas sostienen todo:
//! 1. Una ventana que se ve pertenece al escritorio que se ve. Nunca se pelea con un programa.
//! 2. Una ventana se apunta en el diario ANTES de ocultarla y se borra cuando se comprueba que se ve.
//! 3. Si el diario no se puede escribir, no se oculta nada.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

pub type Id = isize;
pub const MINIMO: usize = 2;
pub const MAXIMO: usize = 4;
/// Si una ventana vuelve antes de esto, es terca y se deja a la vista. En milisegundos.
const TERCA: u64 = 1000;

/// Identifica una ventana sin confundirla con otra que herede su número.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Huella {
    pub id: Id,
    pub pid: u32,
    /// Cuándo arrancó su programa.
    pub nace: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pantalla {
    pub id: String,
    /// Izquierda, arriba, derecha, abajo.
    pub zona: [i32; 4],
}

/// Una ventana que se ve ahora mismo.
#[derive(Clone, Debug)]
pub struct Vista {
    pub huella: Huella,
    pub pantalla: String,
    pub minimizada: bool,
    /// La ventana de la que es diálogo o paleta, la de esa, etc.
    pub duenas: Vec<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fallo {
    /// Es de un programa de administrador.
    Permiso,
    Colgada,
}

/// Qué ha pasado con una ventana oculta que da señales de vida.
#[derive(Debug, PartialEq)]
pub enum Aparicion {
    Nada,
    /// La pantalla ha cambiado al escritorio de esa ventana.
    Cambia(String),
    /// Demasiado pronto para saberlo: llamar a `quedarse` dentro de un momento.
    Espera,
}

#[derive(Debug, PartialEq)]
pub enum Error {
    /// No se pudo escribir el diario, así que no se ha ocultado nada.
    Diario,
}

/// Lo que el gestor necesita de Windows.
pub trait Sistema {
    fn pantallas(&self) -> Vec<Pantalla>;
    /// Las que se ven y se pueden manejar, de delante a atrás.
    fn ventanas(&self) -> Vec<Vista>;
    fn vive(&self, h: &Huella) -> bool;
    fn visible(&self, id: Id) -> bool;
    fn ocultar(&mut self, id: Id) -> Result<(), Fallo>;
    fn mostrar(&mut self, id: Id);
    /// Espera un poco a que las ventanas se vean; cada una lo hace a su ritmo.
    fn esperar_visibles(&mut self, ids: &[Id]);
    fn delante(&self) -> Id;
    /// Sin ventana, el foco va al fondo de escritorio.
    fn enfocar(&mut self, id: Option<Id>);
    fn apuntar(&mut self, ocultas: &[Huella]) -> bool;
    fn ahora(&self) -> u64;
}

#[derive(Clone, Debug)]
struct Ficha {
    huella: Huella,
    pantalla: String,
    escritorio: usize,
    /// La ventana principal de su grupo; ella misma si no es hija de nadie.
    raiz: Id,
    /// Pedimos ocultarla y aún no hemos comprobado que se vea otra vez.
    oculta: bool,
    cuando: u64,
}

#[derive(Clone, Debug, Default)]
struct Estado {
    actual: usize,
    ultima: [Option<Id>; MAXIMO],
}

#[derive(Default)]
pub struct Gestor {
    pantallas: BTreeMap<String, Estado>,
    fichas: HashMap<Id, Ficha>,
    /// Dónde estaba cada ventana de una pantalla desconectada, por si vuelve.
    ausentes: HashMap<Huella, (String, usize)>,
    retiradas: HashMap<String, Estado>,
    cuantos: HashMap<String, usize>,
    /// Las que no se pudieron ocultar en el último cambio.
    pub rebeldes: Vec<(Id, Fallo)>,
}

impl Gestor {
    pub fn cuantos(&self, pantalla: &str) -> usize {
        self.cuantos.get(pantalla).copied().unwrap_or(3).clamp(MINIMO, MAXIMO)
    }

    pub fn actual(&self, pantalla: &str) -> usize {
        self.pantallas.get(pantalla).map_or(0, |e| e.actual)
    }

    pub fn ocultas(&self) -> Vec<Huella> {
        let mut v: Vec<_> = self.fichas.values().filter(|f| f.oculta).map(|f| f.huella).collect();
        v.sort_by_key(|h| h.id);
        v
    }

    pub fn ocultas_en(&self, pantalla: &str, escritorio: usize) -> usize {
        self.fichas.values().filter(|f| f.oculta && f.raiz == f.huella.id && f.pantalla == pantalla && f.escritorio == escritorio).count()
    }

    /// Hay ventanas que ya deberían verse y no se ven todavía.
    pub fn pendiente(&self) -> bool {
        self.fichas.values().any(|f| f.oculta && f.escritorio == self.actual(&f.pantalla))
    }

    /// Pone al día las fichas con lo que se ve.
    pub fn mirar(&mut self, s: &mut dyn Sistema) {
        // Las que se conecten después las trae `pantallas_cambian`.
        if self.pantallas.is_empty() {
            self.pantallas.extend(s.pantallas().into_iter().map(|p| (p.id, Estado::default())));
        }
        self.fichas.retain(|_, f| s.vive(&f.huella));
        self.ausentes.retain(|h, _| s.vive(h));
        let vistas = s.ventanas();
        let a_la_vista: HashMap<Id, &Vista> = vistas.iter().map(|v| (v.huella.id, v)).collect();
        // Una ventana que dejó de verse sin pedirlo nosotros la escondió o cerró su programa.
        self.fichas.retain(|id, f| f.oculta || a_la_vista.contains_key(id));
        for v in &vistas {
            if self.fichas.get(&v.huella.id).is_some_and(|f| f.oculta) && !self.adoptar(s, v.huella.id) {
                continue;
            }
            let raiz = v.duenas.iter().rev().copied().find(|d| a_la_vista.contains_key(d)).unwrap_or(v.huella.id);
            let pantalla = a_la_vista.get(&raiz).map_or(&v.pantalla, |r| &r.pantalla).clone();
            if !self.pantallas.contains_key(&pantalla) {
                self.fichas.remove(&v.huella.id);
                continue;
            }
            let escritorio = self.actual(&pantalla);
            // Si su dueña está oculta se recuerda, para que vuelvan juntas.
            let raiz = if raiz == v.huella.id { v.duenas.iter().rev().copied().find(|d| self.fichas.contains_key(d)).unwrap_or(raiz) } else { raiz };
            self.fichas.insert(v.huella.id, Ficha { huella: v.huella, pantalla, escritorio, raiz, oculta: false, cuando: 0 });
        }
    }

    /// Una que habíamos ocultado se ve: pasa a ser del escritorio que se ve. Si acabamos de pedirlo, aún no se sabe.
    fn adoptar(&mut self, s: &mut dyn Sistema, id: Id) -> bool {
        let Some(f) = self.fichas.get_mut(&id) else { return false };
        if s.ahora().saturating_sub(f.cuando) < TERCA {
            return false;
        }
        // Si quedaba una orden nuestra de ocultarla sin cumplir, esta va detrás y manda.
        s.mostrar(id);
        f.oculta = false;
        true
    }

    fn apuntar(&self, s: &mut dyn Sistema, ademas: &[Id]) -> bool {
        let mut v = self.ocultas();
        v.extend(ademas.iter().filter_map(|i| self.fichas.get(i)).filter(|f| !f.oculta).map(|f| f.huella));
        s.apuntar(&v)
    }

    /// Muestra y comprueba. Las que tarden quedan apuntadas y `repasar` insiste.
    fn mostrar(&mut self, s: &mut dyn Sistema, ids: &[Id]) {
        ids.iter().for_each(|i| s.mostrar(*i));
        s.esperar_visibles(ids);
        for i in ids {
            if let Some(f) = self.fichas.get_mut(i) {
                f.oculta = !s.visible(*i);
            }
        }
    }

    /// Oculta las que ya están apuntadas en el diario.
    fn ocultar(&mut self, s: &mut dyn Sistema, ids: &[Id], se_ve: usize) {
        for i in ids {
            let r = s.ocultar(*i);
            let Some(f) = self.fichas.get_mut(i) else { continue };
            match r {
                Ok(()) => (f.oculta, f.cuando) = (true, s.ahora()),
                Err(e) => {
                    f.escritorio = se_ve;
                    self.rebeldes.push((*i, e));
                }
            }
        }
    }

    pub fn cambiar(&mut self, s: &mut dyn Sistema, pantalla: &str, a: usize) -> Result<(), Error> {
        self.mirar(s);
        self.pasar(s, pantalla, a, None)
    }

    pub fn vecino(&self, pantalla: &str, paso: isize) -> usize {
        (self.actual(pantalla) as isize + paso).rem_euclid(self.cuantos(pantalla) as isize) as usize
    }

    /// `foco`: la ventana que debe quedar delante, si se sabe.
    fn pasar(&mut self, s: &mut dyn Sistema, pantalla: &str, a: usize, foco: Option<Id>) -> Result<(), Error> {
        self.rebeldes.clear();
        let Some(de) = self.pantallas.get(pantalla).map(|e| e.actual) else { return Ok(()) };
        if de == a || a >= self.cuantos(pantalla) {
            return Ok(());
        }
        let aqui = |f: &&Ficha| f.pantalla == pantalla;
        // Incluye las que debían verse y aún no han contestado: también se van.
        let salen: Vec<Id> = self.fichas.values().filter(aqui).filter(|f| f.escritorio == de).map(|f| f.huella.id).collect();
        let vuelven: HashSet<Id> = self.fichas.values().filter(aqui).filter(|f| f.oculta && f.escritorio == a).map(|f| f.huella.id).collect();
        let entran: Vec<Id> = self.fichas.values().filter(|f| f.oculta && (vuelven.contains(&f.huella.id) || vuelven.contains(&f.raiz))).map(|f| f.huella.id).collect();
        if !self.apuntar(s, &salen) {
            return Err(Error::Diario);
        }
        let delante = s.delante();
        let e = self.pantallas.get_mut(pantalla).unwrap();
        if salen.contains(&delante) {
            e.ultima[de] = Some(delante);
        }
        e.actual = a;
        let ultima = e.ultima[a];
        for i in &entran {
            let f = self.fichas.get_mut(i).unwrap();
            (f.pantalla, f.escritorio) = (pantalla.into(), a);
        }
        // Primero aparece lo nuevo y recibe el foco; así Windows no lo manda a otra pantalla.
        self.mostrar(s, &entran);
        let vale = |i: &Id| self.fichas.get(i).is_some_and(|f| !f.oculta && f.pantalla == pantalla && f.escritorio == a);
        let foco = foco.or(ultima).filter(vale).or_else(|| s.ventanas().iter().filter(|v| !v.minimizada).map(|v| v.huella.id).find(|i| vale(i)));
        s.enfocar(foco);
        self.ocultar(s, &salen, a);
        self.apuntar(s, &[]);
        Ok(())
    }

    /// Lleva la ventana de delante a otro escritorio de su pantalla y va con ella. No llega a ocultarla.
    pub fn llevar(&mut self, s: &mut dyn Sistema, destino: impl Fn(&Self, &str) -> usize) -> Result<Option<String>, Error> {
        self.mirar(s);
        let delante = s.delante();
        let Some(f) = self.fichas.get(&delante) else { return Ok(None) };
        let (raiz, pantalla) = (f.raiz, f.pantalla.clone());
        let a = destino(self, &pantalla);
        if a >= self.cuantos(&pantalla) {
            return Ok(None);
        }
        let de = self.actual(&pantalla);
        let grupo: Vec<Id> = self.fichas.values().filter(|f| !f.oculta && f.raiz == raiz).map(|f| f.huella.id).collect();
        let poner = |g: &mut Self, e| grupo.iter().for_each(|i| g.fichas.get_mut(i).unwrap().escritorio = e);
        poner(self, a);
        if let Err(e) = self.pasar(s, &pantalla, a, Some(delante)) {
            poner(self, de);
            return Err(e);
        }
        Ok(Some(pantalla))
    }

    /// Una ventana se ha mostrado sola o ha recibido el foco.
    pub fn aparece(&mut self, s: &mut dyn Sistema, id: Id, duenas: &[Id]) -> Aparicion {
        let Some(f) = std::iter::once(&id).chain(duenas).filter_map(|i| self.fichas.get(i)).find(|f| f.oculta).cloned() else { return Aparicion::Nada };
        if !s.vive(&f.huella) {
            return Aparicion::Nada;
        }
        if s.ahora().saturating_sub(f.cuando) < TERCA {
            return Aparicion::Espera;
        }
        let actual = self.actual(&f.pantalla);
        self.mirar(s);
        if s.delante() == id && f.escritorio != actual && self.pantallas.contains_key(&f.pantalla) {
            // El usuario la ha llamado (un enlace, el icono junto al reloj): se va a su escritorio.
            // `mirar` la da por vista en el que se va; su sitio es el otro.
            let poner = |g: &mut Self, e| g.fichas.values_mut().filter(|x| !x.oculta && (x.huella.id == id || x.raiz == f.raiz)).for_each(|x| x.escritorio = e);
            poner(self, f.escritorio);
            if self.pasar(s, &f.pantalla, f.escritorio, Some(id)).is_ok() {
                return Aparicion::Cambia(f.pantalla);
            }
            poner(self, actual);
        }
        self.apuntar(s, &[]);
        Aparicion::Nada
    }

    /// Una que reapareció nada más ocultarla. Si sigue a la vista, su programa se empeña: se deja.
    pub fn quedarse(&mut self, s: &mut dyn Sistema, id: Id) {
        if s.visible(id) && let Some(f) = self.fichas.get_mut(&id).filter(|f| f.oculta) {
            f.cuando = 0;
            self.mirar(s);
            self.apuntar(s, &[]);
        }
    }

    pub fn mostrar_todas(&mut self, s: &mut dyn Sistema) {
        self.mirar(s);
        let ids: Vec<Id> = self.fichas.values().filter(|f| f.oculta).map(|f| f.huella.id).collect();
        for i in &ids {
            let e = self.actual(&self.fichas[i].pantalla);
            self.fichas.get_mut(i).unwrap().escritorio = e;
        }
        self.mostrar(s, &ids);
        self.apuntar(s, &[]);
    }

    /// Insiste con las que debían verse y no se veían.
    pub fn repasar(&mut self, s: &mut dyn Sistema) {
        self.fichas.retain(|_, f| s.vive(&f.huella));
        let ids: Vec<Id> = self.fichas.values().filter(|f| f.oculta && f.escritorio == self.actual(&f.pantalla)).map(|f| f.huella.id).collect();
        self.mostrar(s, &ids);
        self.apuntar(s, &[]);
    }

    /// Se ha conectado o desconectado una pantalla. Llamar cuando Windows ya se haya calmado.
    pub fn pantallas_cambian(&mut self, s: &mut dyn Sistema) {
        let hay: HashSet<String> = s.pantallas().into_iter().map(|p| p.id).collect();
        // Al suspender puede no quedar ninguna: no es momento de mover nada.
        if hay.is_empty() {
            return;
        }
        let idas: Vec<String> = self.pantallas.keys().filter(|p| !hay.contains(*p)).cloned().collect();
        let nuevas: Vec<String> = hay.iter().filter(|p| !self.pantallas.contains_key(*p)).cloned().collect();
        let mut sacar = Vec::new();
        for p in idas {
            for f in self.fichas.values().filter(|f| f.pantalla == p) {
                self.ausentes.insert(f.huella, (p.clone(), f.escritorio));
                if f.oculta {
                    sacar.push(f.huella.id);
                }
            }
            self.retiradas.insert(p.clone(), self.pantallas.remove(&p).unwrap());
        }
        for i in &sacar {
            // Sin pantalla: `repasar` insistirá si hoy no contesta.
            self.fichas.get_mut(i).unwrap().escritorio = 0;
        }
        self.mostrar(s, &sacar);
        for p in &nuevas {
            let e = self.retiradas.remove(p).unwrap_or_default();
            self.pantallas.insert(p.clone(), e);
        }
        self.mirar(s);
        for p in nuevas {
            let vuelta: Vec<(Id, usize)> = self.ausentes.iter().filter(|(h, (a, _))| *a == p && self.fichas.get(&h.id).is_some_and(|f| !f.oculta && f.pantalla == p)).map(|(h, (_, e))| (h.id, *e)).collect();
            self.ausentes.retain(|_, (a, _)| *a != p);
            let actual = self.actual(&p);
            let fuera: Vec<Id> = vuelta.iter().filter(|(_, e)| *e != actual).map(|(i, _)| *i).collect();
            if self.apuntar(s, &fuera) {
                vuelta.iter().for_each(|(i, e)| self.fichas.get_mut(i).unwrap().escritorio = *e);
                self.ocultar(s, &fuera, actual);
            }
        }
        self.apuntar(s, &[]);
    }

    /// Cuántos escritorios tiene cada pantalla. Lo que sobre pasa al último que quede.
    pub fn poner_cuantos(&mut self, s: &mut dyn Sistema, cuantos: HashMap<String, usize>) {
        self.mirar(s);
        self.cuantos = cuantos;
        let pantallas: Vec<String> = self.pantallas.keys().cloned().collect();
        for p in pantallas {
            let ultimo = self.cuantos(&p) - 1;
            if self.actual(&p) > ultimo {
                let _ = self.pasar(s, &p, ultimo, None);
            }
            self.fichas.values_mut().filter(|f| f.pantalla == p && f.escritorio > ultimo).for_each(|f| f.escritorio = ultimo);
        }
        self.repasar(s);
    }
}

#[cfg(test)]
#[path = "gestor_pruebas.rs"]
mod pruebas;
