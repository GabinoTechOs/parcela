//! El programa residente: icono junto al reloj, atajos, avisos de Windows y órdenes de la ventana de ajustes.

use std::cell::RefCell;
use std::collections::HashSet;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Accessibility::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::ajustes::{ACCIONES, Ajustes, Cual, carpeta, con_sufijo};
use crate::diario::Diario;
use crate::gestor::{Aparicion, Error, Fallo, Gestor, Id, MAXIMO};
use crate::indicador::Indicador;
use crate::win::{self, Windows, ancha};
use crate::{NOMBRE, arranque, vieja, vigilante};

const DEL_ICONO: u32 = WM_APP + 1;
/// Lo que pide la ventana de ajustes u otra copia del programa; `wParam` dice qué.
pub const ORDEN: u32 = WM_APP + 2;
/// `wParam`: pantalla, de izquierda a derecha; `lParam`: escritorio.
const IR: u32 = WM_APP + 3;
const APARECE: u32 = WM_APP + 4;
const SIN_VIGILANTE: u32 = WM_APP + 5;

pub const RECARGAR: usize = 1;
pub const SOLTAR_TECLAS: usize = 2;
pub const COGER_TECLAS: usize = 3;
pub const MOSTRAR_TODAS: usize = 4;
/// Contesta con un bit por cada atajo que otro programa ya tiene.
pub const OCUPADOS: usize = 5;
pub const ENSENAR: usize = 6;
pub const SALIR: usize = 7;

const T_INDICADOR: usize = 1;
const T_CALMA: usize = 2;
const T_REPASO: usize = 3;
const T_TECLAS: usize = 4;
const T_VIGILANTE: usize = 5;
const T_TERCAS: usize = 6;

const M_TODAS: usize = 1;
const M_AJUSTES: usize = 2;
const M_WINDOWS: usize = 3;
const M_SALIR: usize = 4;
const M_IR: usize = 100;

struct Bandeja {
    v: HWND,
    s: Windows,
    g: Gestor,
    a: Ajustes,
    icono: NOTIFYICONDATAW,
    indicador: Indicador,
    ocupados: usize,
    /// Las pantallas han cambiado y se espera a que Windows termine.
    en_calma: bool,
    avisados: HashSet<String>,
    /// Reaparecieron nada más ocultarlas; se miran otra vez enseguida.
    tercas: Vec<Id>,
    vigilante: HANDLE,
}

thread_local! {
    static AQUI: RefCell<Option<Bandeja>> = const { RefCell::new(None) };
    /// Copia de las ventanas ocultas, para descartar deprisa los avisos de Windows que no importan.
    static OCULTAS: RefCell<HashSet<Id>> = RefCell::new(HashSet::new());
}

fn clase() -> String {
    con_sufijo("ParcelaBandeja")
}

/// Manda una orden al programa residente. `None` si no está abierto.
pub fn ordenar(que: usize) -> Option<usize> {
    unsafe {
        let v = FindWindowW(ancha(&clase()).as_ptr(), std::ptr::null());
        let mut r = 0;
        (!v.is_null() && SendMessageTimeoutW(v, ORDEN, que, 0, SMTO_ABORTIFHUNG, 3000, &mut r) != 0).then_some(r)
    }
}

fn copiar(destino: &mut [u16], x: &str) {
    let n = destino.len() - 1;
    destino.iter_mut().zip(x.encode_utf16().take(n).chain([0])).for_each(|(d, c)| *d = c);
}

/// Los nombres de las pantallas, de izquierda a derecha.
pub fn nombres(zonas: &[[i32; 4]]) -> Vec<String> {
    match zonas {
        [a, b] if a[2] <= b[0] => vec!["Pantalla izquierda".into(), "Pantalla derecha".into()],
        _ => (1..=zonas.len()).map(|n| format!("Pantalla {n}")).collect(),
    }
}

pub fn correr() {
    unsafe {
        let candado = CreateMutexW(std::ptr::null(), 1, ancha(&con_sufijo("Local\\Parcela")).as_ptr());
        if candado.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            ordenar(ENSENAR);
            return;
        }
        // Lo primero, lo que dejara oculto una sesión anterior.
        vigilante::esperar_al_anterior("Local\\ParcelaVigilante");
        if !vieja::relevar() {
            return;
        }
        let mut diario = Diario::en(&carpeta());
        diario.recuperar(std::time::Duration::from_secs(3));

        let modulo = GetModuleHandleW(std::ptr::null());
        let clase = ancha(&clase());
        let c = WNDCLASSW { lpfnWndProc: Some(mensaje), hInstance: modulo, lpszClassName: clase.as_ptr(), ..std::mem::zeroed() };
        RegisterClassW(&c);
        let v = CreateWindowExW(WS_EX_TOOLWINDOW, clase.as_ptr(), ancha(NOMBRE).as_ptr(), WS_POPUP, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), modulo, std::ptr::null());
        let mut icono: NOTIFYICONDATAW = std::mem::zeroed();
        icono.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        icono.hWnd = v;
        icono.uID = 1;
        icono.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        icono.uCallbackMessage = DEL_ICONO;
        let bits = crate::icono::imagen(32);
        icono.hIcon = CreateIconFromResourceEx(bits.as_ptr(), bits.len() as u32, 1, 0x30000, 32, 32, 0);
        copiar(&mut icono.szTip, NOMBRE);
        Shell_NotifyIconW(NIM_ADD, &icono);

        let primera = !carpeta().join("ajustes.json").exists();
        let mut b = Bandeja { v, s: Windows::nuevo(diario), g: Gestor::default(), a: Ajustes::leer(), icono, indicador: Indicador::nuevo(), ocupados: 0, en_calma: false, avisados: HashSet::new(), tercas: Vec::new(), vigilante: std::ptr::null_mut() };
        b.vigilar();
        b.g.poner_cuantos(&mut b.s, b.a.cuantos.clone().into_iter().collect());
        b.coger_teclas();
        if primera {
            let _ = b.a.guardar();
            abrir_ajustes();
        } else if b.ocupados != 0 {
            b.globo("Otro programa ya usa alguno de tus atajos. Puedes cambiarlo en Ajustes.");
        }
        AQUI.set(Some(b));
        for e in [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_SHOW] {
            SetWinEventHook(e, e, std::ptr::null_mut(), Some(aviso), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        }
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&m);
        }
        ReleaseMutex(candado);
    }
}

pub fn abrir_ajustes() {
    let _ = std::process::Command::new(std::env::current_exe().unwrap_or_default()).arg("--ajustes").spawn();
}

unsafe extern "system" fn aviso(_: HWINEVENTHOOK, _: u32, v: HWND, objeto: i32, hijo: i32, _: u32, _: u32) {
    if objeto != 0 || hijo != 0 || v.is_null() {
        return;
    }
    let nuestra = OCULTAS.with_borrow(|o| !o.is_empty() && (o.contains(&(v as Id)) || win::duenas(v as Id).iter().any(|d| o.contains(d))));
    if nuestra && let Some(yo) = AQUI.with(|a| a.try_borrow().ok().and_then(|b| b.as_ref().map(|b| b.v))) {
        unsafe { PostMessageW(yo, APARECE, v as WPARAM, 0) };
    }
}

unsafe extern "system" fn sin_vigilante(v: *mut core::ffi::c_void, _: bool) {
    unsafe { PostMessageW(v as HWND, SIN_VIGILANTE, 0, 0) };
}

unsafe extern "system" fn mensaje(v: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            // El menú atiende mensajes mientras está abierto, así que no puede retener nada.
            DEL_ICONO if matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) => {
                menu(v);
                return 0;
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                return 0;
            }
            _ => {}
        }
        let r = AQUI.with(|a| match a.try_borrow_mut() {
            Ok(mut b) => b.as_mut().map(|b| b.atender(m, w, l)),
            Err(_) => {
                // Llega en mitad de un cambio: se atiende justo después.
                if m >= WM_APP || matches!(m, WM_HOTKEY | WM_TIMER | WM_DISPLAYCHANGE) {
                    PostMessageW(v, m, w, l);
                }
                None
            }
        });
        r.flatten().unwrap_or_else(|| DefWindowProcW(v, m, w, l))
    }
}

unsafe fn menu(v: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        let anadir = |x: HMENU, id: usize, t: &str, marcas: u32| AppendMenuW(x, MF_STRING | marcas, id, ancha(t).as_ptr());
        let pantallas = win::pantallas();
        let zonas: Vec<_> = pantallas.iter().map(|p| p.1.zona).collect();
        AQUI.with_borrow_mut(|a| {
            let Some(b) = a.as_mut() else { return };
            for (i, ((_, p), nombre)) in pantallas.iter().zip(nombres(&zonas)).enumerate() {
                let sub = CreatePopupMenu();
                for e in 0..b.g.cuantos(&p.id) {
                    let n = b.g.ocultas_en(&p.id, e);
                    let detalle = match n { 0 => String::new(), 1 => "  (1 ventana)".into(), n => format!("  ({n} ventanas)") };
                    anadir(sub, M_IR + i * MAXIMO + e, &format!("Escritorio {}{detalle}", e + 1), 0);
                }
                let actual = (M_IR + i * MAXIMO + b.g.actual(&p.id)) as u32;
                CheckMenuRadioItem(sub, (M_IR + i * MAXIMO) as u32, (M_IR + i * MAXIMO + MAXIMO - 1) as u32, actual, MF_BYCOMMAND);
                AppendMenuW(menu, MF_POPUP, sub as usize, ancha(&nombre).as_ptr());
            }
        });
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        anadir(menu, M_TODAS, "Mostrar todas las ventanas", 0);
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        anadir(menu, M_AJUSTES, "Ajustes…", 0);
        anadir(menu, M_WINDOWS, "Abrir al encender el PC", if arranque::puesto() { MF_CHECKED } else { 0 });
        anadir(menu, M_SALIR, "Salir", 0);
        let mut raton = POINT { x: 0, y: 0 };
        GetCursorPos(&mut raton);
        SetForegroundWindow(v);
        TrackPopupMenu(menu, TPM_RIGHTBUTTON, raton.x, raton.y, 0, v, std::ptr::null());
        DestroyMenu(menu);
    }
}

impl Bandeja {
    fn atender(&mut self, m: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
        unsafe {
            match m {
                WM_HOTKEY => self.atajo(w),
                IR => self.ir(w, l as usize),
                APARECE => self.aparece(w as Id),
                WM_COMMAND => match w & 0xFFFF {
                    M_TODAS => self.todas(),
                    M_AJUSTES => abrir_ajustes(),
                    M_WINDOWS => {
                        if !arranque::poner(!arranque::puesto()) {
                            self.globo("Windows no ha dejado cambiar el arranque automático.");
                        }
                    }
                    M_SALIR => self.salir(),
                    n if n >= M_IR => self.ir((n - M_IR) / MAXIMO, (n - M_IR) % MAXIMO),
                    _ => {}
                },
                ORDEN => return Some(self.orden(w) as LRESULT),
                WM_TIMER => self.reloj(w),
                WM_DISPLAYCHANGE => self.calma(2500),
                // Al volver de suspender, las pantallas aparecen y desaparecen unos segundos.
                WM_POWERBROADCAST => {
                    self.calma(6000);
                    return Some(1);
                }
                WM_QUERYENDSESSION => {
                    // Que los programas con algo sin guardar puedan preguntar a la vista.
                    self.todas();
                    return Some(1);
                }
                SIN_VIGILANTE => {
                    SetTimer(self.v, T_VIGILANTE, 2000, None);
                }
                _ if m == RegisterWindowMessageW(ancha("TaskbarCreated").as_ptr()) => {
                    Shell_NotifyIconW(NIM_ADD, &self.icono);
                }
                _ => return None,
            }
            Some(0)
        }
    }

    fn orden(&mut self, que: usize) -> usize {
        match que {
            RECARGAR => {
                self.a = Ajustes::leer();
                self.g.poner_cuantos(&mut self.s, self.a.cuantos.clone().into_iter().collect());
                self.despues();
                self.coger_teclas();
            }
            SOLTAR_TECLAS => {
                self.soltar_teclas();
                // Por si la ventana de ajustes se cierra sin devolverlas.
                unsafe { SetTimer(self.v, T_TECLAS, 20_000, None) };
            }
            COGER_TECLAS => self.coger_teclas(),
            MOSTRAR_TODAS => self.todas(),
            OCUPADOS => {}
            ENSENAR => abrir_ajustes(),
            SALIR => self.salir(),
            _ => return 0,
        }
        self.ocupados
    }

    fn reloj(&mut self, cual: usize) {
        unsafe {
            KillTimer(self.v, cual);
            match cual {
                T_INDICADOR => self.indicador.esconder(),
                T_CALMA => self.pantallas(),
                T_REPASO => {
                    self.g.repasar(&mut self.s);
                    self.despues();
                }
                T_TERCAS => {
                    for v in std::mem::take(&mut self.tercas) {
                        self.g.quedarse(&mut self.s, v);
                    }
                    self.despues();
                }
                T_TECLAS => self.coger_teclas(),
                T_VIGILANTE => self.vigilar(),
                _ => {}
            }
        }
    }

    fn vigilar(&mut self) {
        unsafe {
            if !self.vigilante.is_null() {
                CloseHandle(self.vigilante);
            }
            self.vigilante = vigilante::lanzar().unwrap_or(std::ptr::null_mut());
            let mut espera = std::ptr::null_mut();
            if self.vigilante.is_null() || RegisterWaitForSingleObject(&mut espera, self.vigilante, Some(sin_vigilante), self.v, INFINITE, WT_EXECUTEONLYONCE) == 0 {
                self.globo("No se ha podido abrir el vigilante. Si el programa se cierra de golpe, ábrelo otra vez para recuperar las ventanas.");
            }
        }
    }

    fn calma(&mut self, ms: u32) {
        self.en_calma = true;
        unsafe { SetTimer(self.v, T_CALMA, ms, None) };
    }

    fn pantallas(&mut self) {
        self.en_calma = false;
        self.g.pantallas_cambian(&mut self.s);
        self.despues();
    }

    fn preparar(&mut self) {
        if self.en_calma {
            unsafe { KillTimer(self.v, T_CALMA) };
            self.pantallas();
        }
    }

    /// Lo que toca tras cualquier cambio.
    fn despues(&mut self) {
        OCULTAS.set(self.g.ocultas().iter().map(|h| h.id).collect());
        if self.g.pendiente() {
            unsafe { SetTimer(self.v, T_REPASO, 700, None) };
        }
        let r: Vec<_> = self.g.rebeldes.drain(..).filter(|r| r.1 == Fallo::Permiso).map(|r| win::programa(r.0)).collect();
        for p in r {
            if self.avisados.insert(p.clone()) {
                self.globo(&format!("«{}» es un programa de administrador y Windows no deja ocultarlo. Se quedará a la vista en todos los escritorios.", if p.is_empty() { "Una ventana" } else { &p }));
            }
        }
    }

    fn atajo(&mut self, n: usize) {
        if n == ACCIONES.len() - 1 {
            return self.todas();
        }
        self.preparar();
        let r = match n {
            2 | 3 => self.g.llevar(&mut self.s, |g, p| g.vecino(p, if n == 2 { -1 } else { 1 })),
            _ => {
                let Some((m, p)) = self.activa() else { return };
                if en_juego(m) {
                    return;
                }
                let a = match n { 0 => self.g.vecino(&p, -1), 1 => self.g.vecino(&p, 1), n => n - 4 };
                self.g.cambiar(&mut self.s, &p, a).map(|_| Some(p))
            }
        };
        self.acabar(r);
    }

    fn ir(&mut self, pantalla: usize, escritorio: usize) {
        self.preparar();
        if let Some((_, p)) = win::pantallas().into_iter().nth(pantalla) {
            let r = self.g.cambiar(&mut self.s, &p.id, escritorio).map(|_| Some(p.id));
            self.acabar(r);
        }
    }

    fn aparece(&mut self, v: Id) {
        match self.g.aparece(&mut self.s, v, &win::duenas(v)) {
            Aparicion::Nada => {}
            Aparicion::Cambia(p) => self.ensenar(&p),
            Aparicion::Espera => {
                self.tercas.push(v);
                unsafe { SetTimer(self.v, T_TERCAS, 300, None) };
            }
        }
        self.despues();
    }

    fn acabar(&mut self, r: Result<Option<String>, Error>) {
        match r {
            Ok(Some(p)) => self.ensenar(&p),
            Ok(None) => {}
            Err(Error::Diario) => self.globo("No se puede escribir en el disco, así que no se ha ocultado nada. Sin ese apunte podrían perderse ventanas."),
        }
        self.despues();
    }

    fn ensenar(&mut self, pantalla: &str) {
        if self.a.indicador && let Some((m, _)) = win::pantallas().into_iter().find(|p| p.1.id == pantalla) {
            self.indicador.ensenar(m, self.g.actual(pantalla), self.g.cuantos(pantalla));
            unsafe { SetTimer(self.v, T_INDICADOR, 900, None) };
        }
    }

    /// La pantalla sobre la que actúan los atajos.
    fn activa(&self) -> Option<(isize, String)> {
        let m = unsafe {
            let delante = GetForegroundWindow();
            if self.a.cual == Cual::Ventana && !delante.is_null() && delante != GetShellWindow() {
                MonitorFromWindow(delante, MONITOR_DEFAULTTONEAREST)
            } else {
                let mut p = POINT { x: 0, y: 0 };
                GetCursorPos(&mut p);
                MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST)
            }
        } as isize;
        win::pantallas().into_iter().find(|p| p.0 == m).map(|p| (m, p.1.id))
    }

    fn todas(&mut self) {
        self.g.mostrar_todas(&mut self.s);
        self.despues();
    }

    fn salir(&mut self) {
        self.todas();
        self.soltar_teclas();
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.icono);
            // Si alguna no contesta, queda en el diario y la muestra el vigilante.
            PostQuitMessage(0);
        }
    }

    fn soltar_teclas(&self) {
        (0..ACCIONES.len()).for_each(|i| unsafe {
            UnregisterHotKey(self.v, i as i32);
        });
    }

    fn coger_teclas(&mut self) {
        self.soltar_teclas();
        unsafe { KillTimer(self.v, T_TECLAS) };
        self.ocupados = 0;
        for (i, a) in self.a.atajos.iter().enumerate() {
            if let Some(a) = a && unsafe { RegisterHotKey(self.v, i as i32, a.modificadores(), a.tecla as u32) } == 0 {
                self.ocupados |= 1 << i;
            }
        }
    }

    fn globo(&self, texto: &str) {
        let mut i = self.icono;
        i.uFlags = NIF_INFO;
        i.dwInfoFlags = NIIF_NONE;
        copiar(&mut i.szInfo, texto);
        copiar(&mut i.szInfoTitle, NOMBRE);
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &i) };
    }
}

/// Un juego que se ha quedado la pantalla para él solo: ocultarlo podría cerrarlo.
fn en_juego(monitor: isize) -> bool {
    unsafe {
        let mut e = 0;
        SHQueryUserNotificationState(&mut e) == 0 && e == QUNS_RUNNING_D3D_FULL_SCREEN && MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONEAREST) as isize == monitor
    }
}
