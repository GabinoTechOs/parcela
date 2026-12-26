//! Prueba con el programa de verdad y las pantallas de verdad, pero solo con ventanas propias.
//! `cargo build --examples && cargo test --test real -- --ignored --nocapture`

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const IR: u32 = WM_APP + 3;
const ORDEN: u32 = WM_APP + 2;

fn ancha(x: &str) -> Vec<u16> {
    x.encode_utf16().chain([0]).collect()
}
fn espera(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
/// Espera hasta 3 s a que se cumpla y dice cuánto tardó.
fn hasta(que: &str, f: impl Fn() -> bool) -> Duration {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(3), "no se cumple: {que}");
        espera(1);
    }
    t.elapsed()
}
fn ve(v: isize) -> bool {
    unsafe { IsWindowVisible(v as HWND) != 0 }
}

struct Prueba {
    carpeta: PathBuf,
    sufijo: String,
    hijos: Vec<Child>,
    ventanas: Vec<isize>,
    app: Option<Child>,
}

impl Prueba {
    fn nueva(nombre: &str) -> Self {
        let sufijo = format!("{nombre}{}", std::process::id());
        let carpeta = std::env::temp_dir().join(format!("parcela-{sufijo}"));
        std::fs::create_dir_all(&carpeta).unwrap();
        std::fs::write(carpeta.join("ajustes.json"), r#"{"atajos":[null,null,null,null,null,null,null,null,null]}"#).unwrap();
        Prueba { carpeta, sufijo, hijos: vec![], ventanas: vec![], app: None }
    }
    fn lista(&self) {
        std::fs::write(self.carpeta.join("solo.txt"), self.ventanas.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")).unwrap();
    }
    fn abrir(&mut self, v: &[&str]) -> Vec<isize> {
        let exe = PathBuf::from(env!("CARGO_BIN_EXE_parcela")).with_file_name("examples").join("ventanas.exe");
        let mut h = Command::new(exe).args(v).stdout(Stdio::piped()).spawn().unwrap();
        let mut l = BufReader::new(h.stdout.take().unwrap()).lines();
        let ids: Vec<isize> = v.iter().map(|_| l.next().unwrap().unwrap().split(' ').next().unwrap().parse().unwrap()).collect();
        self.hijos.push(h);
        self.ventanas.extend(&ids);
        self.lista();
        ids
    }
    fn arrancar(&mut self) {
        let c = Command::new(env!("CARGO_BIN_EXE_parcela"))
            .env("PARCELA_PRUEBA", &self.sufijo)
            .env("PARCELA_CARPETA", &self.carpeta)
            .env("PARCELA_SOLO", self.carpeta.join("solo.txt"))
            .env("PARCELA_VIEJA", self.carpeta.join("vieja"))
            .env("PARCELA_AUSENTE", self.carpeta.join("ausente.txt"))
            .spawn()
            .unwrap();
        self.app = Some(c);
        // Contesta cuando ya está listo.
        hasta("arranca", || !self.casa().is_null() && self.orden(5) == 0);
    }
    fn casa(&self) -> HWND {
        unsafe { FindWindowW(ancha(&format!("ParcelaBandeja{}", self.sufijo)).as_ptr(), std::ptr::null()) }
    }
    fn orden(&self, n: usize) -> isize {
        unsafe { SendMessageW(self.casa(), ORDEN, n, 0) }
    }
    fn ir(&self, pantalla: usize, escritorio: isize) {
        unsafe { SendMessageW(self.casa(), IR, pantalla, escritorio) };
    }
    fn vigilante(&self) -> bool {
        unsafe {
            let m = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, ancha(&format!("Local\\ParcelaVigilante{}", self.sufijo)).as_ptr());
            if !m.is_null() {
                CloseHandle(m);
            }
            !m.is_null()
        }
    }
    fn matar_vigilante(&self) {
        // Solo el vigilante de esta copia: lleva el pid de nuestro programa en su línea de órdenes.
        let pid = self.app.as_ref().unwrap().id();
        let o = format!("Get-CimInstance Win32_Process -Filter \"Name='parcela.exe'\" | Where-Object CommandLine -match '--vigilante {pid}$' | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force }}");
        assert!(Command::new("powershell").args(["-NoProfile", "-Command", &o]).status().unwrap().success());
    }
    fn matar(&mut self) {
        let mut a = self.app.take().unwrap();
        a.kill().unwrap();
        a.wait().unwrap();
    }
}

impl Drop for Prueba {
    fn drop(&mut self) {
        if let Some(mut a) = self.app.take() {
            self.orden(7);
            espera(300);
            let _ = a.kill();
            let _ = a.wait();
        }
        espera(200);
        self.hijos.iter_mut().for_each(|h| {
            let _ = h.kill();
            let _ = h.wait();
        });
        let _ = std::fs::remove_dir_all(&self.carpeta);
    }
}

unsafe extern "system" fn juntar(v: HWND, l: LPARAM) -> i32 {
    unsafe {
        let mut c = 0u32;
        windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute(v, 14, (&mut c as *mut u32).cast(), 4);
        // 14: tapada por Windows, como las apps de la Tienda dormidas.
        if IsWindowVisible(v) != 0 && c == 0 && GetWindowTextLengthW(v) > 0 {
            (*(l as *mut Vec<isize>)).push(v as isize);
        }
    }
    1
}
fn visibles() -> Vec<isize> {
    let mut v = Vec::new();
    unsafe { EnumWindows(Some(juntar), &mut v as *mut _ as LPARAM) };
    v
}
fn clase(v: isize) -> String {
    let mut t = [0u16; 200];
    let n = unsafe { GetClassNameW(v as HWND, t.as_mut_ptr(), 200) };
    String::from_utf16_lossy(&t[..n as usize])
}
fn pid_de(v: isize) -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(v as HWND, &mut p) };
    p
}
fn titulo(v: isize) -> String {
    let mut t = [0u16; 300];
    let n = unsafe { GetWindowTextW(v as HWND, t.as_mut_ptr(), 300) };
    String::from_utf16_lossy(&t[..n as usize])
}

const IZQ: [&str; 4] = ["Izq normal,-1700,250,420,180,normal", "Izq dialogo,-1500,350,260,120,dialogo", "Izq minimizada,-1600,300,420,180,min", "Izq maximizada,-1550,350,420,180,max"];
const DER: [&str; 2] = ["Der normal,300,300,420,180,normal", "Der paleta,500,400,260,120,paleta"];

#[test]
#[ignore = "abre ventanas de verdad"]
fn cambia_solo_su_pantalla_y_vuelven_igual() {
    let mut p = Prueba::nueva("a");
    let (i, d) = (p.abrir(&IZQ), p.abrir(&DER));
    p.arrancar();
    let mut t = Instant::now();
    p.ir(0, 1);
    println!("cambio de ida: {:?}", t.elapsed());
    hasta("se ocultan las cuatro de la izquierda", || i.iter().all(|v| !ve(*v)));
    assert!(d.iter().all(|v| ve(*v)), "la derecha no se toca");
    let nueva = p.abrir(&["Izq nueva,-1000,300,300,150,normal"])[0];
    t = Instant::now();
    p.ir(0, 0);
    println!("cambio de vuelta: {:?}", t.elapsed());
    hasta("vuelven", || i.iter().all(|v| ve(*v)) && !ve(nueva));
    unsafe {
        assert!(IsIconic(i[2] as HWND) != 0 && IsZoomed(i[3] as HWND) != 0 && IsZoomed(i[0] as HWND) == 0, "vuelven minimizada y maximizada");
    }
    p.ir(1, 2);
    hasta("la derecha, con su paleta", || d.iter().all(|v| !ve(*v)) && i.iter().all(|v| ve(*v)));
    p.orden(7);
    hasta("al salir se ven todas", || p.ventanas.iter().all(|v| ve(*v)));
}

#[test]
#[ignore = "abre ventanas de verdad"]
fn cierre_forzado() {
    let mut p = Prueba::nueva("b");
    let i = p.abrir(&IZQ);
    let d = p.abrir(&DER);
    let ocultas = |p: &Prueba| {
        p.ir(0, 1);
        p.ir(1, 1);
        hasta("todas ocultas", || i.iter().chain(&d).all(|v| !ve(*v)));
    };
    p.arrancar();
    ocultas(&p);
    p.matar();
    println!("tras matarlo, recuperadas en {:?}", hasta("las muestra el vigilante", || p.ventanas.iter().all(|v| ve(*v))));
    unsafe { assert!(IsIconic(i[2] as HWND) != 0 && IsZoomed(i[3] as HWND) != 0) };
    hasta("el vigilante acaba", || !p.vigilante());

    // «Finalizar árbol de procesos».
    p.arrancar();
    ocultas(&p);
    let pid = p.app.as_ref().unwrap().id().to_string();
    assert!(Command::new("taskkill").args(["/F", "/T", "/PID", &pid]).stdout(Stdio::null()).status().unwrap().success());
    p.app.take().unwrap().wait().unwrap();
    println!("tras matar el árbol, en {:?}", hasta("también con el árbol", || p.ventanas.iter().all(|v| ve(*v))));
    hasta("el vigilante acaba", || !p.vigilante());

    // Mueren los dos: se recuperan al abrirlo otra vez.
    p.arrancar();
    ocultas(&p);
    p.matar_vigilante();
    p.matar();
    espera(500);
    assert!(i.iter().all(|v| !ve(*v)), "sin nadie, siguen ocultas");
    p.arrancar();
    println!("al volver a abrir, en {:?}", hasta("al abrir vuelven", || p.ventanas.iter().all(|v| ve(*v))));

    // Si solo muere el vigilante, se lanza otro.
    p.matar_vigilante();
    hasta("murió", || !p.vigilante());
    espera(2200);
    hasta("hay otro", || p.vigilante());
}

#[test]
#[ignore = "abre ventanas de verdad"]
fn programas_dificiles() {
    let mut p = Prueba::nueva("c");
    let n = p.abrir(&["Normal,300,300,300,150,normal"])[0];
    let terca = p.abrir(&["Terca,650,300,300,150,terca"])[0];
    let completa = p.abrir(&["Completa,0,0,1920,1080,completa"])[0];
    let colgada = p.abrir(&["Colgada,1000,300,300,150,colgada"])[0];
    p.arrancar();
    espera(6500);
    unsafe { assert!(IsHungAppWindow(colgada as HWND) != 0) };
    let t = Instant::now();
    p.ir(1, 1);
    assert!(t.elapsed() < Duration::from_millis(600), "una colgada no frena el cambio: {:?}", t.elapsed());
    hasta("se ocultan las que obedecen", || !ve(n) && !ve(completa));
    assert!(ve(colgada));
    espera(600);
    assert!(ve(terca), "la que se empeña se deja a la vista");
    p.ir(1, 0);
    hasta("vuelven", || ve(n) && ve(completa));

    // Un programa oculto que se muestra solo.
    p.ir(1, 1);
    hasta("oculta", || !ve(n));
    espera(1200);
    unsafe { PostMessageW(n as HWND, WM_APP + 2, 0, 0) };
    hasta("se ve", || ve(n));
    espera(300);
    p.ir(1, 0);
    hasta("ahora es del escritorio 2", || !ve(n));
    // Y otro que además pide el foco: se va a su escritorio.
    espera(1200);
    unsafe {
        PostMessageW(n as HWND, WM_APP + 3, 0, 0);
        espera(500);
        let foco = GetForegroundWindow() as isize == n;
        println!("pidió el foco y {} lo dio", if foco { "Windows se" } else { "Windows no se" });
        if foco {
            assert!(ve(n) && !ve(completa), "cambia al escritorio de quien llama");
        }
    }
    p.orden(4);
    hasta("mostrar todas", || p.ventanas.iter().all(|v| ve(*v)));
}

#[test]
#[ignore = "abre ventanas de verdad"]
fn pantalla_que_se_va_y_explorador_que_reinicia() {
    let mut p = Prueba::nueva("d");
    let (i, d) = (p.abrir(&IZQ[..1]), p.abrir(&DER[..1]));
    p.arrancar();
    p.ir(0, 1);
    p.ir(1, 1);
    hasta("ocultas", || !ve(i[0]) && !ve(d[0]));
    let reinicio = unsafe { RegisterWindowMessageW(ancha("TaskbarCreated").as_ptr()) };
    unsafe { SendMessageW(p.casa(), reinicio, 0, 0) };
    assert!(!ve(i[0]) && !ve(d[0]), "la barra nueva no cambia nada");
    std::fs::write(p.carpeta.join("ausente.txt"), "0").unwrap();
    unsafe { SendMessageW(p.casa(), WM_DISPLAYCHANGE, 32, 0) };
    espera(1000);
    assert!(!ve(i[0]), "espera a que Windows se calme");
    espera(2000);
    assert!(ve(i[0]) && !ve(d[0]), "salen las de la pantalla que se fue, y solo esas");
    std::fs::write(p.carpeta.join("ausente.txt"), "").unwrap();
    unsafe {
        SendMessageW(p.casa(), WM_POWERBROADCAST, 18, 0);
        SendMessageW(p.casa(), WM_DISPLAYCHANGE, 32, 0);
    }
    espera(3000);
    assert!(!ve(i[0]), "al volver la pantalla, cada una a su escritorio");
    p.ir(0, 0);
    hasta("sigue ahí", || ve(i[0]));
}

/// Programas de verdad abiertos para la prueba: clásico, de la Tienda y navegador con vídeo.
#[test]
#[ignore = "abre ventanas de verdad"]
fn programas_reales() {
    let mut p = Prueba::nueva("e");
    let perfil = p.carpeta.join("edge");
    let video = format!("file:///{}/pruebas/video.html", env!("CARGO_MANIFEST_DIR").replace('\\', "/"));
    let edge = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
    let ordenes: [(&str, Vec<String>, &str); 3] = [
        ("charmap.exe", vec![], ""),
        ("calc.exe", vec![], "ApplicationFrameWindow"),
        (edge, vec![format!("--user-data-dir={}", perfil.display()), "--no-first-run".into(), "--autoplay-policy=no-user-gesture-required".into(), "--window-position=300,300".into(), "--window-size=500,400".into(), format!("--app={video}")], "Chrome_WidgetWin_1"),
    ];
    let mut mias: Vec<isize> = Vec::new();
    for (exe, args, c) in &ordenes {
        let antes = visibles();
        let pid = Command::new(exe).args(args).spawn().unwrap().id();
        let t = Instant::now();
        let v = loop {
            if let Some(v) = visibles().into_iter().find(|v| !antes.contains(v) && !mias.contains(v) && if c.is_empty() { pid_de(*v) == pid } else { clase(*v) == *c }) {
                break v;
            }
            if t.elapsed().as_secs() > 12 {
                mias.iter().for_each(|v| unsafe {
                    PostMessageW(*v as HWND, WM_CLOSE, 0, 0);
                });
                panic!("no se abre {exe}");
            }
            espera(50);
        };
        mias.push(v);
    }
    espera(2500);
    p.ventanas = mias.clone();
    p.lista();
    p.arrancar();
    // Donde haya abierto cada una: se cambian las dos pantallas.
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for vuelta in 0..3 {
            p.ir(0, 1);
            p.ir(1, 1);
            for (v, o) in mias.iter().zip(&ordenes) {
                hasta(&format!("oculta {}", o.2), || !ve(*v));
            }
            let antes = titulo(mias[2]);
            espera(1200);
            if vuelta == 0 {
                println!("oculto: {antes}\n        {}", titulo(mias[2]));
            }
            assert!(mias.iter().all(|v| !ve(*v)), "ninguna vuelve sola");
            p.ir(0, 0);
            p.ir(1, 0);
            for (v, o) in mias.iter().zip(&ordenes) {
                let t = Instant::now();
                while !ve(*v) && t.elapsed().as_secs() < 3 {
                    espera(5);
                }
                assert!(ve(*v), "vuelta {vuelta}, no vuelve {} ({v}): existe={} colgada={} diario={}", o.2, unsafe { IsWindow(*v as HWND) }, unsafe { IsHungAppWindow(*v as HWND) }, std::fs::read_to_string(p.carpeta.join("ventanas-ocultas.json")).unwrap());
            }
        }
        p.ir(0, 1);
        p.ir(1, 1);
        p.matar();
        hasta("todas vuelven tras matarlo", || mias.iter().all(|v| ve(*v)));
        espera(500);
        println!("al volver: {}", titulo(mias[2]));
    }));
    mias.iter().for_each(|v| unsafe {
        PostMessageW(*v as HWND, WM_CLOSE, 0, 0);
    });
    espera(1500);
    r.unwrap();
}

/// De la versión llamada «Escritorios» a esta. Necesita aquel programa en `target/vieja/escritorios.exe`.
#[test]
#[ignore = "abre ventanas de verdad"]
fn relevo_de_la_version_anterior() {
    let exe = concat!(env!("CARGO_MANIFEST_DIR"), "/target/vieja/escritorios.exe");
    assert!(std::path::Path::new(exe).exists(), "falta {exe}");
    let mut p = Prueba::nueva("h");
    p.abrir(&IZQ);
    p.abrir(&DER);
    let vieja = p.carpeta.join("vieja");
    std::fs::create_dir_all(&vieja).unwrap();
    let suyos = r#"{"atajos":[null,null,null,null,null,null,null,null,null],"indicador":false}"#;
    std::fs::write(vieja.join("ajustes.json"), suyos).unwrap();
    std::fs::remove_file(p.carpeta.join("ajustes.json")).unwrap();
    let clase = ancha(&format!("EscritoriosBandeja{}", p.sufijo));
    let casa = || unsafe { FindWindowW(clase.as_ptr(), std::ptr::null()) };
    let ocultar = |p: &Prueba| {
        let h = Command::new(exe).env("ESCRITORIOS_PRUEBA", &p.sufijo).env("ESCRITORIOS_CARPETA", &vieja).env("ESCRITORIOS_SOLO", p.carpeta.join("solo.txt")).spawn().unwrap();
        hasta("arranca la vieja", || !casa().is_null() && unsafe { SendMessageW(casa(), ORDEN, 5, 0) } == 0);
        unsafe {
            SendMessageW(casa(), IR, 0, 1);
            SendMessageW(casa(), IR, 1, 1);
        }
        hasta("la vieja las oculta", || p.ventanas.iter().all(|v| !ve(*v)));
        h
    };

    // Sigue abierta: pregunta, la cierra y salen todas.
    let mut h = ocultar(&p);
    std::thread::scope(|s| {
        s.spawn(|| {
            let (c, t) = (ancha("#32770"), ancha("Parcela"));
            let aviso = || unsafe { FindWindowW(c.as_ptr(), t.as_ptr()) };
            hasta("pregunta", || !aviso().is_null());
            assert!(!casa().is_null(), "no la cierra sin permiso");
            unsafe { PostMessageW(aviso(), WM_COMMAND, 1, 0) };
        });
        p.arrancar();
    });
    h.wait().unwrap();
    hasta("salen todas", || p.ventanas.iter().all(|v| ve(*v)));
    assert!(casa().is_null());
    assert_eq!(std::fs::read_to_string(p.carpeta.join("ajustes.json")).unwrap(), suyos, "conserva los ajustes");
    p.matar();
    hasta("acaba el vigilante", || !p.vigilante());

    // Murió con su vigilante y dejó ventanas ocultas y apuntadas.
    let mut h = ocultar(&p);
    let o = format!("Get-CimInstance Win32_Process -Filter \"Name='escritorios.exe'\" | Where-Object CommandLine -match '--vigilante {}$' | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force }}", h.id());
    assert!(Command::new("powershell").args(["-NoProfile", "-Command", &o]).status().unwrap().success());
    h.kill().unwrap();
    h.wait().unwrap();
    espera(500);
    assert!(p.ventanas.iter().all(|v| !ve(*v)));
    p.arrancar();
    hasta("la nueva recupera las de la vieja", || p.ventanas.iter().all(|v| ve(*v)));
}

fn pulsar(teclas: &[u16]) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    let una = |t: u16, f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: t, wScan: 0, dwFlags: f, time: 0, dwExtraInfo: 0 } } };
    let v: Vec<INPUT> = teclas.iter().map(|t| una(*t, 0)).chain(teclas.iter().rev().map(|t| una(*t, KEYEVENTF_KEYUP))).collect();
    unsafe { SendInput(v.len() as u32, v.as_ptr(), size_of::<INPUT>() as i32) };
}

/// Con el teclado de verdad, y los atajos de fábrica.
#[test]
#[ignore = "abre ventanas y pulsa teclas de verdad"]
fn atajos_de_verdad() {
    const CTRL: u16 = 0x11;
    const ALT: u16 = 0x12;
    const MAYUS: u16 = 0x10;
    let mut p = Prueba::nueva("g");
    std::fs::write(p.carpeta.join("ajustes.json"), "{}").unwrap();
    let d = p.abrir(&DER[..1])[0];
    let otra = p.abrir(&["Der otra,800,300,300,150,normal"])[0];
    let i = p.abrir(&IZQ[..1])[0];
    p.arrancar();
    pulsar(&[CTRL, ALT, 0x27]);
    hasta("cambia la del ratón y solo esa", || (ve(i) && !ve(d) && !ve(otra)) || (!ve(i) && ve(d) && ve(otra)));
    espera(100);
    pulsar(&[CTRL, ALT, 0x25]);
    hasta("y vuelve", || ve(i) && ve(d) && ve(otra));
    unsafe {
        SetForegroundWindow(d as HWND);
        espera(300);
        if GetForegroundWindow() as isize != d {
            println!("Windows no dio el foco: sin probar llevar");
            return;
        }
    }
    pulsar(&[CTRL, ALT, MAYUS, 0x27]);
    hasta("se lleva una y se va con ella", || ve(d) && !ve(otra) && ve(i));
    assert_eq!(unsafe { GetForegroundWindow() } as isize, d);
    pulsar(&[0x5B, CTRL, ALT, 0x30]);
    hasta("mostrar todas", || ve(otra));
}

/// Cambios sin parar y muerte en un instante cualquiera, muchas veces.
#[test]
#[ignore = "abre ventanas de verdad"]
fn a_golpes() {
    let mut p = Prueba::nueva("f");
    p.abrir(&IZQ);
    p.abrir(&DER);
    let mut azar = std::process::id() as u64 * 2654435761 + 1;
    let mut n = |k: u64| {
        azar ^= azar << 13;
        azar ^= azar >> 7;
        azar ^= azar << 17;
        azar % k
    };
    for vuelta in 0..25 {
        p.arrancar();
        for _ in 0..n(12) + 3 {
            unsafe { PostMessageW(p.casa(), IR, n(2) as usize, n(3) as isize) };
            espera(n(12));
        }
        p.matar();
        hasta(&format!("vuelta {vuelta}"), || p.ventanas.iter().all(|v| ve(*v)));
        hasta("acaba el vigilante", || !p.vigilante());
        // Una orden de ocultar que siguiera en camino la escondería ahora.
        espera(60);
        assert!(p.ventanas.iter().all(|v| ve(*v)), "vuelta {vuelta}");
    }
}
