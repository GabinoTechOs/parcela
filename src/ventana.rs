//! La ventana de ajustes. Es un proceso aparte que solo existe mientras se mira: así el residente no carga con ella.

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui, vec2};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::ajustes::{ACCIONES, Ajustes, Cual, con_sufijo};
use crate::atajo::{self, ALT, Atajo, CTRL, MAYUS, WIN};
use crate::bandeja::{self, COGER_TECLAS, MOSTRAR_TODAS, OCUPADOS, RECARGAR, SOLTAR_TECLAS};
use crate::gestor::{MAXIMO, MINIMO};
use crate::win::{self, ancha};
use crate::{NOMBRE, arranque};

const fn c(x: u32) -> Color32 {
    Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8)
}
const FONDO: Color32 = c(0xF3F4F9);
const CAMPO: Color32 = c(0xFFFFFF);
const LINEA: Color32 = c(0xD5D8E4);
const TINTA: Color32 = c(0x1F233A);
const TENUE: Color32 = c(0x5A607A);
const AZUL: Color32 = c(0x2A62B8);
const ROJO: Color32 = c(0xB3261E);

struct Ventana {
    a: Ajustes,
    pantallas: Vec<(String, String, [i32; 4])>,
    ocupados: usize,
    abierto: bool,
    con_windows: bool,
    /// Qué atajo se está grabando.
    grabando: Option<usize>,
    /// Para grabar hay que haber soltado antes todas las teclas.
    limpio: bool,
    pega: Option<(usize, String)>,
    error: Option<String>,
    mirado: Instant,
}

pub fn abrir() {
    let titulo = con_sufijo(&format!("{NOMBRE} · Ajustes"));
    unsafe {
        let v = FindWindowW(std::ptr::null(), ancha(&titulo).as_ptr());
        if !v.is_null() {
            ShowWindow(v, if IsIconic(v) != 0 { SW_RESTORE } else { SW_SHOW });
            SetForegroundWindow(v);
            return;
        }
    }
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title(&titulo).with_icon(egui::IconData { rgba: crate::icono::icono(256), width: 256, height: 256 }).with_inner_size([560.0, 720.0]).with_min_inner_size([480.0, 380.0]),
        centered: true,
        ..Default::default()
    };
    let _ = eframe::run_native(
        NOMBRE,
        opciones,
        Box::new(|cc| {
            vestir(&cc.egui_ctx);
            let mut v = Ventana { a: Ajustes::leer(), pantallas: vec![], ocupados: 0, abierto: false, con_windows: false, grabando: None, limpio: false, pega: None, error: None, mirado: Instant::now() };
            v.mirar();
            Ok(Box::new(v))
        }),
    );
    bandeja::ordenar(COGER_TECLAS);
}

fn vestir(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let base = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let fuentes = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    for (nombre, archivo) in [("texto", "segoeui.ttf"), ("negrita", "seguisb.ttf")] {
        let mut lista = base.clone();
        if let Ok(datos) = std::fs::read(fuentes.join(archivo)) {
            f.font_data.insert(nombre.into(), Arc::new(FontData::from_owned(datos)));
            lista.insert(0, nombre.into());
        }
        f.families.insert(if nombre == "texto" { FontFamily::Proportional } else { FontFamily::Name(nombre.into()) }, lista);
    }
    ctx.set_fonts(f);
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        for (e, t) in [(egui::TextStyle::Body, 15.0), (egui::TextStyle::Button, 15.0), (egui::TextStyle::Small, 13.0)] {
            s.text_styles.insert(e, FontId::proportional(t));
        }
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        let v = &mut s.visuals;
        v.panel_fill = FONDO;
        v.extreme_bg_color = CAMPO;
        v.selection.bg_fill = c(0xCFE1FB);
        v.selection.stroke = Stroke::new(1.0, TINTA);
        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0, LINEA);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TINTA);
        for (e, fondo, borde) in [(&mut w.inactive, CAMPO, c(0x9BA1B8)), (&mut w.hovered, c(0xEAF1FC), AZUL), (&mut w.active, c(0xD8E6FB), TINTA), (&mut w.open, CAMPO, TINTA)] {
            e.bg_fill = fondo;
            e.weak_bg_fill = fondo;
            e.bg_stroke = Stroke::new(1.0, borde);
            e.fg_stroke = Stroke::new(1.0, TINTA);
            e.corner_radius = CornerRadius::same(6);
            e.expansion = 0.0;
        }
    });
}

fn fuerte(x: impl Into<String>, t: f32) -> RichText {
    RichText::new(x).font(FontId::new(t, FontFamily::Name("negrita".into())))
}

fn tarjeta(ui: &mut Ui, titulo: &str, dentro: impl FnOnce(&mut Ui)) {
    Frame::new().fill(CAMPO).stroke(Stroke::new(1.0, LINEA)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(fuerte(titulo, 16.0));
        dentro(ui);
    });
    ui.add_space(4.0);
}

fn pulsada(t: u16) -> bool {
    unsafe { GetAsyncKeyState(t as i32) < 0 }
}

impl Ventana {
    fn mirar(&mut self) {
        let p = win::pantallas();
        let zonas: Vec<_> = p.iter().map(|p| p.1.zona).collect();
        self.pantallas = p.into_iter().zip(bandeja::nombres(&zonas)).map(|((_, p), n)| (p.id, n, p.zona)).collect();
        let r = bandeja::ordenar(OCUPADOS);
        self.abierto = r.is_some();
        // Mientras se graba están todas sueltas; el dato no vale.
        if self.grabando.is_none() {
            self.ocupados = r.unwrap_or(0);
        }
        self.con_windows = arranque::puesto();
        self.mirado = Instant::now();
    }

    fn guardar(&mut self) {
        self.error = self.a.guardar().err();
        self.ocupados = bandeja::ordenar(RECARGAR).unwrap_or(0);
    }

    fn dejar_de_grabar(&mut self) {
        self.grabando = None;
        bandeja::ordenar(COGER_TECLAS);
    }

    fn grabar(&mut self, i: usize, con_foco: bool) {
        if !con_foco || pulsada(VK_ESCAPE) {
            return self.dejar_de_grabar();
        }
        let teclas: Vec<u16> = (8..=254).filter(|t| pulsada(*t)).collect();
        if !self.limpio {
            self.limpio = teclas.is_empty();
            return;
        }
        let Some(tecla) = teclas.into_iter().find(|t| !atajo::acompana(*t)) else { return };
        let con = [(CTRL, VK_CONTROL), (ALT, VK_MENU), (MAYUS, VK_SHIFT), (WIN, VK_LWIN), (WIN, VK_RWIN)].iter().filter(|(_, t)| pulsada(*t)).fold(0, |m, (b, _)| m | b);
        let a = Atajo { con, tecla };
        let repetido = self.a.atajos.iter().enumerate().find(|(j, x)| *j != i && **x == Some(a)).map(|(j, _)| format!("Ya lo usa «{}».", ACCIONES[j]));
        self.pega = a.pega().or(repetido).map(|p| (i, format!("{}: {p}", a.texto())));
        if self.pega.is_none() {
            self.a.atajos[i] = Some(a);
            self.guardar();
        }
        self.dejar_de_grabar();
    }

    fn atajos(&mut self, ui: &mut Ui) {
        for (i, accion) in ACCIONES.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(*accion);
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let quitar = ui.add_enabled(self.a.atajos[i].is_some(), egui::Button::new("Quitar"));
                    if quitar.on_hover_text(format!("Dejar «{accion}» sin atajo")).clicked() {
                        self.a.atajos[i] = None;
                        self.pega = None;
                        self.guardar();
                    }
                    let grabando = self.grabando == Some(i);
                    let texto = if grabando { "Pulsa las teclas…".into() } else { self.a.atajos[i].map_or("Sin atajo".into(), |a| a.texto()) };
                    let b = ui.add(egui::Button::new(if grabando { RichText::new(texto).color(AZUL) } else { RichText::new(texto) }).min_size(vec2(190.0, 30.0)));
                    if b.on_hover_text("Clic para cambiarlo. Escape cancela.").clicked() && self.grabando.is_none() {
                        bandeja::ordenar(SOLTAR_TECLAS);
                        (self.grabando, self.limpio, self.pega) = (Some(i), false, None);
                    }
                });
            });
            let aviso = match &self.pega {
                Some((j, p)) if *j == i => Some(p.as_str()),
                _ if self.ocupados >> i & 1 == 1 => Some("Otro programa ya usa estas teclas. Elige otras."),
                _ => None,
            };
            if let Some(t) = aviso {
                ui.label(RichText::new(t).small().color(ROJO));
            }
        }
        if ui.button("Volver a los atajos del principio").clicked() {
            self.a.atajos = Ajustes::default().atajos;
            self.pega = None;
            self.guardar();
        }
    }
}

impl eframe::App for Ventana {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(i) = self.grabando {
            self.grabar(i, ctx.input(|i| i.focused));
            ctx.request_repaint_after(Duration::from_millis(15));
        }
        if self.mirado.elapsed() > Duration::from_secs(2) {
            self.mirar();
        }
        ctx.request_repaint_after(Duration::from_millis(2100));
        egui::CentralPanel::default().frame(Frame::new().fill(FONDO).inner_margin(Margin::same(16))).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                // Sitio para la barra de desplazamiento.
                ui.set_max_width(ui.available_width() - 12.0);
                ui.label(fuerte("Cada pantalla, con sus escritorios", 21.0));
                if self.abierto {
                    ui.label(RichText::new("Cambia el escritorio de una pantalla y las demás se quedan como están.").color(TENUE));
                } else {
                    ui.label(RichText::new("El programa no está abierto: los atajos no funcionarán hasta que lo abras.").color(ROJO));
                }
                if let Some(e) = &self.error {
                    ui.label(RichText::new(e).color(ROJO));
                }
                ui.add_space(4.0);
                tarjeta(ui, "Escritorios de cada pantalla", |ui| {
                    for (id, nombre, z) in self.pantallas.clone() {
                        ui.horizontal(|ui| {
                            ui.label(&nombre).on_hover_text(format!("{} × {}", z[2] - z[0], z[3] - z[1]));
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                let ahora = self.a.cuantos.get(&id).copied().unwrap_or(3);
                                for n in (MINIMO..=MAXIMO).rev() {
                                    if ui.add(egui::Button::new(n.to_string()).selected(n == ahora).min_size(vec2(40.0, 30.0))).clicked() && n != ahora {
                                        self.a.cuantos.insert(id.clone(), n);
                                        self.guardar();
                                    }
                                }
                            });
                        });
                    }
                });
                tarjeta(ui, "Atajos", |ui| self.atajos(ui));
                tarjeta(ui, "Cómo funciona", |ui| {
                    ui.label("Los atajos cambian la pantalla:");
                    let mut a = self.a.clone();
                    ui.radio_value(&mut a.cual, Cual::Raton, "donde está el ratón");
                    ui.radio_value(&mut a.cual, Cual::Ventana, "de la ventana que estoy usando");
                    ui.add_space(4.0);
                    ui.checkbox(&mut a.indicador, "Enseñar un aviso breve al cambiar");
                    if a != self.a {
                        self.a = a;
                        self.guardar();
                    }
                    if ui.checkbox(&mut self.con_windows, "Abrir al encender el PC").changed() && !arranque::poner(self.con_windows) {
                        self.error = Some("Windows no ha dejado cambiar el arranque automático.".into());
                    }
                });
                tarjeta(ui, "¿Te falta alguna ventana?", |ui| {
                    ui.label(RichText::new("Las trae todas al escritorio que estás viendo.").color(TENUE));
                    if ui.add_enabled(self.abierto, egui::Button::new("Mostrar todas las ventanas")).clicked() {
                        bandeja::ordenar(MOSTRAR_TODAS);
                    }
                });
                ui.label(RichText::new(format!("{NOMBRE} {} · No se conecta a internet.", env!("CARGO_PKG_VERSION"))).small().color(TENUE));
            });
        });
    }
}
