//! La app entera, usada con el ratón y el teclado. Hacen falta tarjeta gráfica y una copia de los archivos de Cobblemon; si no, se salta.
use app::datos::Datos;
use app::graba::Mov;
use app::{Apartado, App, DeDonde, Lado, Que, Ventana};
use eframe::egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use lector::fuente::{Imagen, escribe};
use motor::escena::TipoFondo;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

const TOPE: Duration = Duration::from_secs(90);
/// De tres en tres: más a la vez ahogan la tarjeta.
static TURNOS: [Mutex<()>; 3] = [const { Mutex::new(()) }; 3];
static SIGUIENTE: AtomicUsize = AtomicUsize::new(0);

struct Banco {
    h: Harness<'static, Ventana>,
    raiz: PathBuf,
    _turno: MutexGuard<'static, ()>,
}

fn clon() -> Option<PathBuf> {
    let p = std::env::var_os("COBBLEMON_ASSETS").map_or_else(|| PathBuf::from("../../../cobblemon-assets"), PathBuf::from);
    p.is_dir().then_some(p)
}
fn ventana(raiz: &Path) -> Harness<'static, Ventana> {
    ventana_con(raiz, DeDonde::Carpeta(clon().unwrap()))
}
fn ventana_con(raiz: &Path, de: DeDonde) -> Harness<'static, Ventana> {
    let datos = Datos { raiz: raiz.into() };
    let mut s = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    s.power_preference = eframe::wgpu::PowerPreference::HighPerformance;
    Harness::builder()
        .with_size(vec2(1440.0, 900.0))
        .with_step_dt(1.0 / 60.0)
        .wgpu_setup(eframe::egui_wgpu::WgpuSetup::CreateNew(s))
        .build_eframe(move |cc| Ventana(App::nueva(&cc.egui_ctx, cc.wgpu_render_state.clone().unwrap(), datos, de)))
}
fn banco(n: &str) -> Option<Banco> {
    clon()?;
    let _turno = TURNOS[SIGUIENTE.fetch_add(1, Ordering::Relaxed) % 3].lock().unwrap_or_else(|e| e.into_inner());
    let raiz = std::env::temp_dir().join(format!("clics ñ {n} {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    let mut b = Banco { h: ventana(&raiz), raiz, _turno };
    b.al_dia();
    Some(b)
}
impl Drop for Banco {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.raiz);
        }
    }
}
impl Banco {
    fn a(&self) -> &App {
        &self.h.state().0
    }
    #[track_caller]
    fn espera(&mut self, que: &str, f: impl Fn(&Banco) -> bool) {
        let t = Instant::now();
        loop {
            self.h.step();
            if f(self) {
                return;
            }
            if t.elapsed() > TOPE {
                self.retrata("atasco");
                panic!("no llega: {que}");
            }
            std::thread::sleep(Duration::from_millis(3));
        }
    }
    #[track_caller]
    fn al_dia(&mut self) {
        self.espera("la foto al día", |b| b.a().al_dia());
    }
    /// Una captura de la ventana entera en `salida/ventana`.
    fn retrata(&mut self, n: &str) {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../salida/ventana");
        std::fs::create_dir_all(&p).unwrap();
        self.h.step();
        self.h.render().unwrap().save(p.join(format!("{n}.png"))).unwrap();
    }
    #[track_caller]
    fn pulsa(&mut self, n: &str) {
        self.h.get_all_by_label(n).find(|x| x.accesskit_node().role() == eframe::egui::accesskit::Role::Button).unwrap_or_else(|| panic!("no hay botón «{n}»")).click();
        self.h.step();
        self.h.remove_cursor();
        self.h.step();
    }
    #[track_caller]
    fn elige(&mut self, apartado: &str, n: &str) {
        if self.h.query_by_label(n).is_none() {
            self.pulsa(apartado);
        }
        self.h.get_by_label(n).scroll_to_me();
        for _ in 0..40 {
            self.h.step();
        }
        self.pulsa(n);
        self.al_dia();
    }
    fn tecla(&mut self, m: Modifiers, k: Key) {
        self.h.key_press_modifiers(m, k);
        self.h.step();
    }
    fn quieta(&mut self) {
        if self.a().h.estado().actores.iter().any(|a| a.animado) {
            self.pulsa("Parar");
        }
        self.al_dia();
    }
    fn foto(&self) -> Rect {
        self.h.get_all_by_label_contains("La foto.").next().unwrap().rect()
    }
    fn arrastra(&mut self, boton: PointerButton, de: Pos2, a: Pos2) {
        self.h.hover_at(de);
        self.h.event(Event::PointerButton { pos: de, button: boton, pressed: true, modifiers: Modifiers::NONE });
        for i in 1..=8 {
            self.h.hover_at(de + (a - de) * i as f32 / 8.0);
        }
        self.h.event(Event::PointerButton { pos: a, button: boton, pressed: false, modifiers: Modifiers::NONE });
        self.h.remove_cursor();
        self.h.step();
        self.al_dia();
    }
    fn nombres(&self) -> Vec<String> {
        self.a().h.estado().actores.iter().map(|a| format!("{:?}", a.fuente).to_lowercase()).collect()
    }
}
fn lejos(a: &Imagen, b: &Imagen) -> u8 {
    assert_eq!((a.w, a.h), (b.w, b.h));
    a.rgba.iter().zip(&b.rgba).map(|(x, y)| x.abs_diff(*y)).max().unwrap()
}

#[test]
fn buscar_poner_y_deshacer() {
    let Some(mut b) = banco("poner") else { return };
    assert!(b.nombres().len() == 1 && b.nombres()[0].contains("charizard"));
    assert!(b.a().h.deshara().is_none(), "abrir la app no es un paso");
    b.retrata("1 al abrir");
    b.pulsa("Pokémon"); // lo cierra…
    assert_eq!(b.a().abierto, None);
    b.pulsa("Pokémon");
    assert_eq!(b.a().abierto, Some(Apartado::Pokemon));
    let campo = b.h.get_by_role(eframe::egui::accesskit::Role::TextInput);
    campo.click();
    b.h.step();
    b.h.get_by_role(eframe::egui::accesskit::Role::TextInput).type_text("pikachu");
    b.h.step();
    b.pulsa("Pikachu macho");
    b.al_dia();
    assert!(b.nombres()[0].contains("pikachu"));
    // otro a su lado, con mayúsculas
    b.h.get_by_label("Pikachu macho").click_modifiers(Modifiers::SHIFT);
    b.h.step();
    b.espera("el segundo", |b| b.nombres().len() == 2);
    b.al_dia();
    b.retrata("2 dos");
    b.tecla(Modifiers::COMMAND, Key::Z);
    b.tecla(Modifiers::COMMAND, Key::Z);
    b.al_dia();
    assert!(b.nombres().len() == 1 && b.nombres()[0].contains("charizard"), "{:?}", b.nombres());
    b.tecla(Modifiers::COMMAND, Key::Y);
    b.al_dia();
    assert!(b.nombres()[0].contains("pikachu"));
}

#[test]
fn elegir_mirando_miniaturas() {
    let Some(mut b) = banco("tiras") else { return };
    b.quieta();
    for (i, (ap, n)) in [("Pose", "Combate"), ("Luz", "Atardecer"), ("Fondo", "Cielo"), ("Cámara", "De lado")].into_iter().enumerate() {
        b.quieta();
        let antes = b.a().vista().unwrap();
        let estado = b.a().h.estado().clone();
        b.pulsa(ap);
        b.espera("las miniaturas", |b| b.a().tira_lista());
        b.retrata(&format!("3 {} {ap}", i + 1));
        let ops: Vec<String> = b.h.get_all_by_role(eframe::egui::accesskit::Role::Button).filter_map(|x| x.accesskit_node().label()).collect();
        assert!(ops.iter().any(|x| x == n), "«{ap}» no tiene «{n}»: {ops:?}");
        b.elige(ap, n);
        b.quieta();
        assert!(lejos(&antes, &b.a().vista().unwrap()) > 40, "«{n}» no cambia la foto");
        while *b.a().h.estado() != estado {
            assert!(b.a().h.deshara().is_some(), "deshacer no vuelve a lo de antes de «{n}»");
            b.tecla(Modifiers::COMMAND, Key::Z);
            b.al_dia();
        }
        assert!(lejos(&antes, &b.a().vista().unwrap()) <= 1, "deshacer «{n}» no deja la foto como estaba");
        b.elige(ap, n);
    }
    b.retrata("4 todo elegido");
    for (ap, t) in [("Pose", "ajustar pose"), ("Luz", "ajustar luz"), ("Fondo", "ajustar fondo"), ("Cámara", "ajustar camara"), ("Pokémon", "ajustar pokemon")] {
        b.pulsa(ap);
        if b.a().lado != Some(Lado::Ajustes) {
            b.pulsa("Ajustar");
        }
        b.al_dia();
        b.retrata(&format!("5 {t}"));
    }
}

#[test]
fn guardar_lo_que_se_ve() {
    let Some(mut b) = banco("guardar") else { return };
    b.quieta();
    b.pulsa("Guardar");
    assert_eq!(b.a().lado, Some(Lado::Guardar));
    b.al_dia();
    b.retrata("6 guardar");
    let vista = b.a().vista().unwrap();
    let saca = |b: &mut Banco, n: &str| {
        let p = b.raiz.join("mis fotos").join(n);
        b.h.state_mut().0.guarda_en(p.clone());
        b.espera("la foto guardada", |b| b.a().guardar.va.is_none());
        Imagen::lee(&std::fs::read(&p).unwrap()).unwrap()
    };
    b.pulsa("×1");
    let f = saca(&mut b, "uno.png");
    assert!(lejos(&vista, &f) <= 1, "lo guardado no es lo que se ve: {}", lejos(&vista, &f));
    b.pulsa("×2");
    let f = saca(&mut b, "dos.png");
    assert_eq!((f.w, f.h), (vista.w * 2, vista.h * 2));
    // sin fondo: el PNG sale transparente y el JPG no
    b.elige("Fondo", "Sin fondo");
    assert_eq!(b.a().h.estado().fondo.tipo, TipoFondo::Transparente);
    b.retrata("7 sin fondo");
    let f = saca(&mut b, "nada.png");
    assert!(f.rgba[3] == 0 && f.pixeles().any(|p| p[3] == 255));
    b.pulsa("JPG");
    let f = saca(&mut b, "nada.jpg");
    assert!(f.rgba[3] == 255 && f.rgba[..3] != [255, 255, 255]);
    // un tamaño listo cambia la forma de la foto y sale clavado
    b.pulsa("Móvil");
    b.al_dia();
    let f = saca(&mut b, "movil.jpg");
    assert_eq!((f.w, f.h), (1080, 1920));
    b.retrata("8 guardada");
}

#[test]
fn raton_en_la_foto() {
    let Some(mut b) = banco("raton") else { return };
    b.quieta();
    let r = b.foto();
    b.tecla(Modifiers::NONE, Key::F); // (se encuadró en otro instante de la animación)
    let pasos = b.a().h.version;
    b.tecla(Modifiers::NONE, Key::F);
    assert_eq!(b.a().h.version, pasos, "encuadrar lo ya encuadrado no es un paso");
    b.al_dia();
    let c0 = b.a().h.estado().camara.unwrap();
    let esquina = r.min + vec2(60.0, 60.0);
    let cuantos = |b: &Banco| b.a().h.deshara().map(str::to_string);
    b.arrastra(PointerButton::Primary, esquina, esquina + vec2(100.0, 0.0));
    let c1 = b.a().h.estado().camara.unwrap();
    assert!((c1.giro - c0.giro - 35.0).abs() < 0.01 && c1.elev == c0.elev, "{c0:?} {c1:?}");
    assert_eq!(cuantos(&b).as_deref(), Some("girar la cámara"));
    b.tecla(Modifiers::COMMAND, Key::Z);
    assert_eq!(b.a().h.estado().camara.unwrap(), c0, "girar no es un solo paso");
    // coger el Pokémon lo mueve por el suelo, sin tocar la cámara
    b.arrastra(PointerButton::Primary, r.center(), r.center() + vec2(120.0, 0.0));
    let a = b.a().h.estado().actores[0].clone();
    assert!((a.x, a.z) != (0.0, 0.0) && b.a().h.estado().camara.unwrap() == c0, "{} {}", a.x, a.z);
    b.tecla(Modifiers::COMMAND, Key::Z);
    // el derecho desplaza, la rueda acerca, dos clics encuadran
    b.arrastra(PointerButton::Secondary, r.center(), r.center() + vec2(80.0, 30.0));
    assert!(b.a().h.estado().camara.unwrap().centro != c0.centro);
    b.h.hover_at(r.center());
    b.h.event(Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, 120.0), phase: TouchPhase::Move, source: MouseWheelSource::Wheel, modifiers: Modifiers::NONE });
    for _ in 0..30 {
        b.h.step();
    }
    b.al_dia();
    assert!(b.a().h.estado().camara.unwrap().dist < c0.dist);
    for _ in 0..2 {
        for pressed in [true, false] {
            b.h.event(Event::PointerButton { pos: r.center(), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        }
    }
    b.h.step();
    b.al_dia();
    let c = b.a().h.estado().camara.unwrap();
    assert!((c.dist / c0.dist - 1.0).abs() < 1e-6 && !b.a().h.estado().a_mano, "{c:?} {c0:?}");
    // con el teclado también
    b.tecla(Modifiers::NONE, Key::ArrowLeft);
    assert!((b.a().h.estado().camara.unwrap().giro - c0.giro - 5.0).abs() < 1e-6);
    b.tecla(Modifiers::NONE, Key::Space);
    assert!(b.a().h.estado().actores[0].animado);
}

#[test]
fn una_carpeta_de_skins() {
    let Some(mut b) = banco("carpeta") else { return };
    let d = b.raiz.join("mi pack ñ");
    let geo = r#"{"minecraft:geometry":[{"description":{"texture_width":16,"texture_height":16},"bones":[{"name":"body","cubes":[{"origin":[-5,0,-6],"size":[10,16,12],"uv":[0,0]}]}]}]}"#;
    escribe(&d.join("assets/cobblemon/cubito.geo.json"), geo.as_bytes()).unwrap();
    let vacia = b.raiz.join("vacía");
    std::fs::create_dir_all(&vacia).unwrap();
    assert!(!b.h.state_mut().0.abre_carpeta(&vacia));
    b.h.step();
    b.retrata("9 aviso");
    assert!(b.h.state_mut().0.abre_carpeta(&d));
    b.h.step();
    b.pulsa("Cubito modelo");
    b.espera("el cubito", |b| b.nombres()[0].contains("cubito"));
    b.al_dia();
    b.retrata("10 carpeta");
    b.pulsa("Quitar mi pack ñ de la lista");
    b.h.step();
    assert!(b.h.query_by_label("mi pack ñ").is_none() && d.join("assets/cobblemon/cubito.geo.json").exists());
    assert!(b.h.query_by_label("Cubito modelo").is_none(), "tras quitar la carpeta se vuelve a Cobblemon");
}

#[test]
fn las_escenas_se_guardan_solas() {
    let Some(mut b) = banco("escenas") else { return };
    b.elige("Luz", "Atardecer");
    b.espera("que se guarde", |b| Datos { raiz: b.raiz.clone() }.escenas().len() == 1);
    let estado = b.a().h.estado().clone();
    // se cierra y se vuelve a abrir: sigue donde estaba
    b.h.state_mut().0.cierra();
    b.h = ventana(&b.raiz);
    b.al_dia();
    assert_eq!(b.a().h.estado().luz, estado.luz);
    b.pulsa("Charizard. Mis escenas");
    assert_eq!(b.a().lado, Some(Lado::Escenas));
    b.espera("la foto de la escena", |b| Datos { raiz: b.raiz.clone() }.escenas().first().is_some_and(|g| b.raiz.join("escenas").join(&g.id).join("foto.png").exists()));
    b.retrata("11 escenas");
    b.pulsa("Escena nueva");
    b.al_dia();
    assert!(b.a().h.estado().luz != estado.luz);
    // (empieza vacía: antes salía un Charizard, y parecía que se había colado en la escena)
    assert!(b.a().h.estado().actores.is_empty());
    b.pulsa("Abrir Charizard");
    b.al_dia();
    assert_eq!(b.a().h.estado().luz, estado.luz);
    b.pulsa("Borrar");
    b.al_dia();
    assert_eq!(Datos { raiz: b.raiz.clone() }.escenas().len(), 0);
    b.pulsa("Recuperarla");
    assert_eq!(Datos { raiz: b.raiz.clone() }.escenas().len(), 1);
}

#[test]
fn quitar_duplicar_y_quedarse_sin_nadie() {
    let Some(mut b) = banco("vacia") else { return };
    b.pulsa("Duplicar");
    b.al_dia();
    assert_eq!(b.nombres().len(), 2);
    b.pulsa("Shiny");
    b.al_dia();
    assert_eq!(b.a().h.estado().actores.iter().filter(|a| a.shiny).count(), 1);
    b.tecla(Modifiers::NONE, Key::Delete);
    b.al_dia();
    b.tecla(Modifiers::NONE, Key::Delete);
    b.al_dia();
    assert!(b.nombres().is_empty());
    // sin nadie, todo sigue respondiendo
    for ap in ["Pose", "Luz", "Fondo", "Cámara", "Pokémon"] {
        b.pulsa(ap);
        if b.a().lado.is_none() {
            b.pulsa("Ajustar");
        }
        b.al_dia();
    }
    b.tecla(Modifiers::NONE, Key::Space);
    b.tecla(Modifiers::NONE, Key::F);
    b.al_dia();
    b.retrata("12 sin nadie");
    for _ in 0..4 {
        b.tecla(Modifiers::COMMAND, Key::Z);
    }
    b.al_dia();
    assert_eq!(b.nombres().len(), 1);
}

#[test]
fn ventana_pequena_y_deslizadores() {
    let Some(mut b) = banco("pequena") else { return };
    b.quieta();
    b.h.set_size(vec2(960.0, 620.0));
    b.al_dia();
    for ap in ["Pose", "Luz", "Pokémon"] {
        b.pulsa(ap);
        if b.a().lado.is_none() {
            b.pulsa("Ajustar");
        }
        b.al_dia();
        if ap != "Pokémon" {
            b.espera("las miniaturas", |b| b.a().tira_lista());
        }
        b.retrata(&format!("13 pequeña {ap}"));
    }
    let estado = b.a().h.estado().clone();
    let r = b.h.get_by_label("Tamaño").rect();
    b.arrastra(PointerButton::Primary, r.center(), r.center() + vec2(60.0, 0.0));
    assert!(b.a().h.estado().actores[0].escala > 1.5, "{}", b.a().h.estado().actores[0].escala);
    b.tecla(Modifiers::COMMAND, Key::Z);
    b.al_dia();
    assert_eq!(*b.a().h.estado(), estado, "arrastrar un deslizador no es un solo paso");
}

#[test]
fn clics_seguidos_y_cosas_que_no_estan() {
    use lector::skin::Origen;
    let Some(mut b) = banco("seguidos") else { return };
    // gana el último, y los que no llegaron a verse no dejan paso
    for n in ["Bulbasaur macho", "Squirtle", "Wartortle", "Caterpie"] {
        b.pulsa(n);
    }
    b.al_dia();
    assert!(b.nombres()[0].contains("caterpie"), "{:?}", b.nombres());
    // algo que no existe: se dice, y la escena ni se entera
    let estado = b.a().h.estado().clone();
    b.h.state_mut().0.pon(Origen::Suelto { raiz: b.raiz.join("no está"), rel: "nada.geo.json".into() }, false, false);
    b.espera("el aviso", |b| b.h.query_by_label("Reintentar").is_some());
    assert_eq!(*b.a().h.estado(), estado);
    b.retrata("14 no está");
    // una carpeta, una imagen y un modelo, soltados encima
    let d = b.raiz.join("suelto ñ");
    let geo = r#"{"minecraft:geometry":[{"description":{"texture_width":16,"texture_height":16},"bones":[{"name":"body","cubes":[{"origin":[-5,0,-6],"size":[10,16,12],"uv":[0,0]}]}]}]}"#;
    escribe(&d.join("cosa.geo.json"), geo.as_bytes()).unwrap();
    b.h.state_mut().0.abre_modelo(&d.join("cosa.geo.json"));
    b.espera("el modelo", |b| b.nombres()[0].contains("cosa"));
    b.al_dia();
    // un proyecto de Blockbench, y una carpeta con varios, sin nada más
    let bb = r#"{"meta":{"format_version":"4.10","model_format":"bedrock","box_uv":true},"resolution":{"width":16,"height":16},"elements":[{"uuid":"c","from":[-5,0,-6],"to":[5,16,6],"uv_offset":[0,0],"faces":{}}],"outliner":[{"uuid":"g","name":"body","origin":[0,0,0],"children":["c"]}],"textures":[],"animations":[]}"#;
    for n in ["raro ñ.bbmodel", "varios/otro.BBMODEL", "varios/dentro/uno.bbmodel"] {
        escribe(&d.join(n), bb.as_bytes()).unwrap();
    }
    b.h.state_mut().0.abre_modelo(&d.join("raro ñ.bbmodel"));
    b.espera("el proyecto", |b| b.nombres()[0].contains("raro"));
    assert!(b.h.state_mut().0.abre_carpeta(&d.join("varios")));
    b.h.step();
    b.elige("Pokémon", "Uno modelo");
    b.espera("el de la carpeta", |b| b.nombres()[0].contains("uno"));
    b.al_dia();
    std::fs::remove_dir_all(&d).unwrap(); // (la app tiene su copia)
    b.pulsa("Duplicar");
    b.al_dia();
    assert_eq!(b.nombres().len(), 2);
}

/// Un servidor de mentira con paquetes de modelos hechos del clon.
struct Servidor {
    dir: String,
    webs: std::sync::Arc<Mutex<std::collections::HashMap<String, Vec<u8>>>>,
}
impl Servidor {
    fn nuevo() -> Servidor {
        use std::io::{BufRead, BufReader, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let s = Servidor { dir: format!("http://{}", l.local_addr().unwrap()), webs: Default::default() };
        let w = s.webs.clone();
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let (mut r, mut linea, mut x) = (BufReader::new(s.try_clone().unwrap()), String::new(), String::new());
                let _ = r.read_line(&mut linea);
                while r.read_line(&mut x).is_ok_and(|n| n > 2) {
                    x.clear();
                }
                let b = w.lock().unwrap().get(linea.split(' ').nth(1).unwrap_or("")).cloned();
                let _ = write!(s, "HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", if b.is_some() { "200 OK" } else { "404 No" }, b.as_ref().map_or(0, Vec::len));
                let _ = s.write_all(&b.unwrap_or_default());
            }
        });
        s
    }
    /// Con estas especies, y las rutas cambiadas de `de` a `a` (como cuando Cobblemon reordena sus carpetas).
    fn publica(&self, version: &str, especies: &[&str], de: &str, a: &str) {
        self.publica_con(version, especies, de, a, "");
    }
    fn publica_con(&self, version: &str, especies: &[&str], de: &str, a: &str, novedades: &str) {
        use sha2::Digest;
        use std::io::Write;
        fn rutas(v: &serde_json::Value, out: &mut std::collections::BTreeSet<String>) {
            match v {
                serde_json::Value::String(s) if s.starts_with("blockbench/") => _ = out.insert(s.clone()),
                serde_json::Value::Array(l) => l.iter().for_each(|x| rutas(x, out)),
                serde_json::Value::Object(o) => o.values().for_each(|x| rutas(x, out)),
                _ => {}
            }
        }
        let mut i: serde_json::Value = serde_json::from_str(include_str!("../../../datos/indice.json")).unwrap();
        i["models"].as_array_mut().unwrap().retain(|m| especies.contains(&m["name"].as_str().unwrap()));
        let mut rs = Default::default();
        rutas(&i, &mut rs);
        rs.extend(rs.clone().iter().filter(|r| r.ends_with(".geo.json")).map(|r| r.replace(".geo.", ".animation.")));
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let mut mete = |n: &str, b: &[u8]| {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b).unwrap();
        };
        mete("indice.json", i.to_string().replace(de, a).as_bytes());
        for r in rs {
            mete(&r.replace(de, a), &std::fs::read(clon().unwrap().join(&r)).unwrap_or_default());
        }
        if !novedades.is_empty() {
            z.start_file("novedades.json", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(novedades.as_bytes()).unwrap();
        }
        let b = z.finish().unwrap().into_inner();
        let suma: String = sha2::Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect();
        let ficha = format!(r#"{{"formato":1,"version":"{version}","modelos":{},"bytes":{},"sha256":"{suma}"}}"#, especies.len(), b.len());
        let mut w = self.webs.lock().unwrap();
        w.insert(format!("/releases/download/m-{version}/modelos.zip"), b);
        w.insert("/releases/latest/download/modelos.json".into(), ficha.into());
    }
}

/// Lo que Cobblemon ha cambiado, por días: se avisa, se filtra, se busca y se pone en la escena.
#[test]
fn las_novedades() {
    if clon().is_none() {
        return;
    }
    let raiz = std::env::temp_dir().join(format!("clics novedades {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    let s = Servidor::nuevo();
    let abre = |r: &Path| ventana_con(r, DeDonde::Internet(lector::paquete::Modelos::de_sitio(r, &s.dir)));
    let _turno = TURNOS[1].lock().unwrap_or_else(|e| e.into_inner());
    let tres = ["charizard", "squirtle", "wartortle"];
    s.publica("uno", &tres, "", "");
    let mut b = Banco { h: abre(&raiz), raiz, _turno };
    b.espera("los modelos", |b| b.a().hay_modelos);
    b.al_dia();
    assert!(b.h.query_by_label("Novedades").is_none(), "estos modelos no traen novedades");
    b.h.state_mut().0.cierra();
    let i = lector::indice::Indice::propio();
    let geo = |n: &str| i.por_nombre(n).unwrap().geo.clone();
    let lista = serde_json::json!([
        { "fecha": "2026-12-23", "cambios": [{ "geo": geo("squirtle"), "que": ["animaciones"] }] },
        { "fecha": "2026-12-04", "cambios": [{ "geo": geo("squirtle"), "que": ["textura"] }, { "geo": geo("wartortle"), "que": ["modelo"] }] }
    ]);
    s.publica_con("dos", &tres, "", "", &lista.to_string());
    b.h = abre(&b.raiz);
    b.espera("el aviso", |b| b.h.query_by_label("Ver novedades").is_some());
    b.al_dia();
    b.retrata("18 novedades");
    b.pulsa("Ver novedades");
    let cuantos = |b: &Banco, n: &str| b.h.query_all_by_label(n).count();
    assert_eq!((cuantos(&b, "Squirtle"), cuantos(&b, "Wartortle")), (2, 1));
    b.pulsa("Animaciones");
    assert_eq!((cuantos(&b, "Squirtle"), cuantos(&b, "Wartortle")), (1, 0));
    b.pulsa("Modelos");
    assert_eq!((cuantos(&b, "Squirtle"), cuantos(&b, "Wartortle")), (0, 1));
    b.pulsa("Wartortle");
    b.al_dia();
    assert!(b.nombres()[0].contains("wartortle"));
    b.pulsa("Cobblemon");
    assert_eq!(cuantos(&b, "Modelos"), 0, "el filtro es solo de las novedades");
    assert_eq!(cuantos(&b, "Squirtle"), 1);
    b.h.state_mut().0.cierra();
    let p = Datos { raiz: b.raiz.clone() }.preferencias();
    assert_eq!(p.novedades.as_deref(), Some("2026-12-23 1"), "ya vistas: no se avisa otra vez");
}

/// Como quien la estrena, y como quien la abre cuando Cobblemon ha cambiado algo.
#[test]
fn los_modelos_siempre_al_dia() {
    if clon().is_none() {
        return;
    }
    let raiz = std::env::temp_dir().join(format!("clics modelos {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&raiz);
    let s = Servidor::nuevo();
    let abre = |r: &Path| ventana_con(r, DeDonde::Internet(lector::paquete::Modelos::de_sitio(r, &s.dir)));
    let hay = |r: &Path| {
        let mut v: Vec<String> =
            std::fs::read_dir(r).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).filter(|n| n.starts_with("modelos") || n.starts_with("iconos")).collect();
        v.sort();
        v
    };
    let _turno = TURNOS[0].lock().unwrap_or_else(|e| e.into_inner());
    let mut b = Banco { h: abre(&raiz), raiz, _turno };
    // sin internet la primera vez: se dice, y se puede reintentar. Mientras, se ha pedido otro
    b.espera("el aviso", |b| b.h.query_by_label("Reintentar").is_some());
    b.pulsa("Squirtle");
    b.retrata("15 sin internet");
    assert!(!b.a().hay_modelos);
    s.publica("uno", &["charizard", "squirtle"], "", "");
    b.pulsa("Reintentar");
    b.al_dia();
    assert!(b.nombres()[0].contains("squirtle"), "lo pedido mientras no había modelos se pone al llegar: {:?}", b.nombres());
    b.espera("los iconos", |b| std::fs::read_dir(b.raiz.join("iconos-1-uno")).is_ok_and(|d| d.count() == 2));
    b.retrata("16 primera vez");
    b.h.state_mut().0.cierra();
    // otro día: hay una versión nueva, con las carpetas cambiadas. Se baja sola, se quita la vieja y la escena sigue igual
    s.publica("dos", &["charizard", "squirtle", "wartortle"], "gen1/", "kanto/");
    let estado = b.a().h.estado().clone();
    b.h = abre(&b.raiz);
    b.espera("la versión nueva", |b| b.h.query_by_label("Wartortle").is_some());
    b.al_dia();
    b.espera("que se quite la vieja", |b| hay(&b.raiz).iter().all(|n| n.contains("dos")));
    assert!(hay(&b.raiz).contains(&"modelos-dos.zip".to_string()));
    assert_eq!(b.a().h.estado().actores, estado.actores);
    b.retrata("17 versión nueva");
    // sin internet y con modelos: ni una queja
    s.webs.lock().unwrap().clear();
    b.h = abre(&b.raiz);
    b.al_dia();
    for _ in 0..30 {
        b.h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(b.h.query_by_label("Reintentar").is_none() && b.nombres()[0].contains("squirtle"));
}

#[test]
fn texto_y_logo_sobre_la_foto() {
    use eframe::egui::accesskit::Role;
    let Some(mut b) = banco("texto") else { return };
    b.quieta();
    b.pulsa("Guardar");
    b.pulsa("×1");
    b.pulsa("Texto");
    b.al_dia();
    let limpia = b.a().vista().unwrap();
    b.h.get_by_role_and_label(Role::TextInput, "Título").click();
    b.h.step();
    b.h.get_by_role_and_label(Role::TextInput, "Título").type_text("Charizard");
    b.h.step();
    b.h.get_by_role_and_label(Role::TextInput, "Debajo").click();
    b.h.step();
    b.h.get_by_role_and_label(Role::TextInput, "Debajo").type_text("por alguien ñ");
    b.h.step();
    let logo = b.raiz.join("mi logo.png");
    image::RgbaImage::from_fn(200, 100, |x, y| image::Rgba([250, 40, 120, if (x / 20 + y / 20) % 2 == 0 { 255 } else { 0 }])).save(&logo).unwrap();
    b.h.state_mut().0.pon_logo(&logo);
    std::fs::remove_file(&logo).unwrap(); // (la app tiene su copia)
    b.al_dia();
    assert_eq!(b.a().h.estado().texto.titulo, "Charizard");
    b.retrata("18 texto");
    // se arrastran sobre la foto, y cada arrastre es un paso
    let r = b.foto();
    let en = |x: f64, y: f64| r.min + vec2(r.width() * x as f32, r.height() * y as f32);
    let cam = b.a().h.estado().camara;
    b.arrastra(PointerButton::Primary, en(0.5, 0.87), en(0.3, 0.2));
    let t = b.a().h.estado().texto.clone();
    assert!((t.x - 0.3).abs() < 0.01 && (t.y - 0.2).abs() < 0.01 && b.a().h.estado().camara == cam, "{t:?}");
    b.arrastra(PointerButton::Primary, en(0.88, 0.1), en(0.6, 0.8));
    assert!((b.a().h.estado().logo.as_ref().unwrap().x - 0.6).abs() < 0.01);
    b.tecla(Modifiers::COMMAND, Key::Z);
    assert!((b.a().h.estado().logo.as_ref().unwrap().x - 0.88).abs() < 1e-9);
    b.al_dia();
    b.retrata("19 texto arrastrado");
    // en la foto guardada está, donde se ve
    let p = b.raiz.join("con texto.png");
    b.h.state_mut().0.guarda_en(p.clone());
    b.espera("la foto", |b| b.a().guardar.va.is_none());
    let f = Imagen::lee(&std::fs::read(&p).unwrap()).unwrap();
    let cambia = |x: f64, y: f64| {
        let (cx, cy) = ((f.w as f64 * x) as usize, (f.h as f64 * y) as usize);
        (cy - 20..cy + 20).flat_map(|y| (cx - 40..cx + 40).map(move |x| (y * f.w as usize + x) * 4)).filter(|q| f.rgba[*q].abs_diff(limpia.rgba[*q]) > 60).count()
    };
    assert!(cambia(0.3, 0.2) > 300 && cambia(0.88, 0.1) > 300 && cambia(0.5, 0.87) == 0, "{} {} {}", cambia(0.3, 0.2), cambia(0.88, 0.1), cambia(0.5, 0.87));
    // y la ventana enseña los mismos píxeles que se guardan
    b.h.hover_at(Pos2::new(5.0, 5.0));
    b.h.step();
    let v = b.h.render().unwrap();
    let mal = (0..80).flat_map(|i| (0..40).map(move |j| (i, j))).filter(|(i, j)| {
        let (x, y) = ((f.w as f64 * 0.3) as u32 - 40 + i, (f.h as f64 * 0.2) as u32 - 20 + j);
        let (a, c) = (v.get_pixel(r.left() as u32 + x, r.top() as u32 + y), &f.rgba[((y * f.w + x) * 4) as usize..][..3]);
        (0..3).any(|k| a[k].abs_diff(c[k]) > 6)
    });
    assert!(mal.count() < 40, "el texto guardado no es el que se ve");
}

#[test]
fn girar_partes_y_mover_luces() {
    let Some(mut b) = banco("manos") else { return };
    b.quieta();
    b.pulsa("Cámara");
    b.elige("Cámara", "De frente");
    b.pulsa("Pose");
    b.al_dia();
    b.retrata("20 pose sin tocar");
    let r = b.foto();
    let cam = b.a().h.estado().camara;
    // por el centro, hacia arriba, hasta dar con la cabeza
    let mut cabeza = None;
    for k in 0..60 {
        let p = r.center() - vec2(0.0, r.height() * 0.45 * (1.0 - k as f32 / 60.0));
        b.h.hover_at(p);
        b.h.step();
        if b.h.query_by_label_contains("Cabeza").is_some() || b.h.query_by_label("Parte mayor").is_some() {
            break;
        }
        b.arrastra(PointerButton::Primary, p, p + vec2(60.0, 0.0));
        if let Some(h) = b.a().h.estado().actores[0].pose.keys().next() {
            cabeza = Some((p, h.clone()));
            break;
        }
        if b.a().h.estado().camara != cam {
            b.tecla(Modifiers::COMMAND, Key::Z);
        }
    }
    let (p, hueso) = cabeza.expect("no hay ninguna parte que coger");
    assert!(hueso.contains("head") || hueso.contains("horn"), "{hueso}");
    assert!(b.a().h.estado().camara == cam, "girar una parte mueve la cámara");
    assert_eq!((b.a().h.estado().actores[0].x, b.a().h.estado().actores[0].z), (0.0, 0.0));
    b.h.hover_at(p);
    b.h.step();
    b.h.step();
    b.retrata("21 parte girada");
    b.h.remove_cursor();
    b.h.step();
    b.pulsa("Como estaba");
    assert!(b.a().h.estado().actores[0].pose.is_empty());
    b.tecla(Modifiers::COMMAND, Key::Z);
    assert_eq!(b.a().h.estado().actores[0].pose.len(), 1);
    b.tecla(Modifiers::COMMAND, Key::Z);
    assert!(b.a().h.estado().actores[0].pose.is_empty(), "girar no es un solo paso");
    b.al_dia();
    // el sol, al otro lado
    b.pulsa("Luz");
    b.al_dia();
    let antes = b.a().vista().unwrap();
    b.retrata("22 luces");
    let s = b.h.get_by_label_contains("Sol. Arr").rect().center();
    assert!(s.x < r.center().x && s.y < r.center().y, "el sol viene de arriba a la izquierda: {s:?}");
    b.arrastra(PointerButton::Primary, s, Pos2::new(2.0 * r.center().x - s.x, s.y));
    let d = b.a().h.estado().luz.sol.dir.unwrap();
    assert!(d[0] > 0.3 && d[1] > 0.3, "{d:?}");
    assert!(lejos(&antes, &b.a().vista().unwrap()) > 40);
    b.tecla(Modifiers::COMMAND, Key::Z);
    assert_eq!(b.a().h.estado().luz.sol.dir, None);
}

#[test]
fn gif_video_angulos_y_sesion() {
    use image::AnimationDecoder;
    let Some(mut b) = banco("mueve") else { return };
    b.pulsa("Guardar");
    let saca = |b: &mut Banco, que: &str, n: &str| {
        b.pulsa(que);
        b.al_dia();
        b.retrata(&format!("23 guardar {que}"));
        let p = b.raiz.join("salen").join(n);
        let t = Instant::now();
        b.h.state_mut().0.guardar.segundos = 2.0;
        b.h.state_mut().0.guarda_en(p.clone());
        b.espera(que, |b| b.a().guardar.va.is_none());
        println!("{que}: {:.1} s", t.elapsed().as_secs_f32());
        p
    };
    let gif = |p: &Path| {
        let b = std::fs::read(p).unwrap();
        (b.len(), image::codecs::gif::GifDecoder::new(std::io::Cursor::new(b)).unwrap().into_frames().collect_frames().unwrap())
    };
    let p = saca(&mut b, "GIF", "vuelta.gif");
    let (pesa, fs) = gif(&p);
    println!("GIF: {} cuadros, {:.2} MB, {:?}", fs.len(), pesa as f64 / 1e6, fs[0].buffer().dimensions());
    let dura: u32 = fs.iter().map(|f| f.delay().numer_denom_ms().0).sum();
    assert!(pesa < 3_900_000 && fs.len() > 30 && (1900..4200).contains(&dura), "{pesa} {} {dura}", fs.len());
    // a media vuelta se ve la espalda
    let (a, c) = (fs[0].buffer(), fs[fs.len() / 2].buffer());
    assert!(a.as_raw().iter().zip(c.as_raw()).filter(|(x, y)| x.abs_diff(**y) > 30).count() > 20_000);
    let copia = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../salida/ventana");
    std::fs::copy(&p, copia.join("vuelta.gif")).unwrap();
    // en combate su animación dura 40 segundos: se graba lo pedido, no los 40
    let (postura, anim) = (b.a().h.estado().actores[0].postura.clone(), b.a().h.estado().actores[0].anim.clone());
    for (n, suelta) in [("combate.gif", None), ("suelta.gif", Some("animation.charizard.battle_idle".to_string()))] {
        b.h.state_mut().0.h.cambia("postura", None, |e| (e.actores[0].postura, e.actores[0].anim, e.actores[0].animado) = (Some("battle".into()), suelta, true));
        b.al_dia();
        let p = saca(&mut b, "GIF", n);
        let dura: u32 = gif(&p).1.iter().map(|f| f.delay().numer_denom_ms().0).sum();
        assert!((1000..4200).contains(&dura), "{n}: {dura}");
    }
    b.h.state_mut().0.h.cambia("postura", None, |e| (e.actores[0].postura, e.actores[0].anim) = (postura, anim));
    b.al_dia();
    let p = saca(&mut b, "Vídeo", "vuelta.mp4");
    let v = std::fs::read(&p).unwrap();
    assert!(v.len() > 100_000 && &v[4..8] == b"ftyp", "{}", v.len());
    std::fs::copy(&p, copia.join("vuelta.mp4")).unwrap();
    let p = saca(&mut b, "Ángulos", "angulos.png");
    let i = Imagen::lee(&std::fs::read(&p).unwrap()).unwrap();
    assert_eq!((i.w, i.h), (1920, 1280));
    std::fs::copy(&p, copia.join("angulos.png")).unwrap();
    // la sesión, con solo unas cuantas tomas
    b.pulsa("Sesión completa");
    let casilla = eframe::egui::accesskit::Role::CheckBox;
    for n in ["Combate", "De espaldas", "Shiny", "Vuelta (GIF)", "Combate en movimiento (GIF)", "Ataque especial en movimiento (GIF)", "Estado en movimiento (GIF)", "Grito (GIF)"]
    {
        b.h.get_by_role_and_label(casilla, n).scroll_to_me();
        (0..20).for_each(|_| b.h.step());
        b.h.get_by_role_and_label(casilla, n).click();
        b.h.step();
    }
    assert_eq!(b.a().guardar.que, Que::Sesion);
    let d = b.raiz.join("sesión");
    let t = Instant::now();
    b.h.state_mut().0.guarda_en(d.clone());
    b.espera("la sesión", |b| b.a().guardar.va.is_none());
    println!("sesión: {:.1} s", t.elapsed().as_secs_f32());
    let mut hay: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
    hay.sort();
    assert_eq!(hay, ["charizard_01_portada.png", "charizard_02_ataque.png", "charizard_03_cabeza.png", "charizard_04_ataque_en_movimiento.gif"]);
    b.retrata("24 sesión hecha");
    // cancelar no deja nada a medias
    b.pulsa("Vídeo");
    b.h.state_mut().0.guardar.mov = Mov::Mece;
    b.h.state_mut().0.guardar.segundos = 12.0;
    let p = b.raiz.join("cancelado").join("no.mp4");
    b.h.state_mut().0.guarda_en(p.clone());
    b.espera("que empiece", |b| b.a().guardar.va.is_some_and(|v| v > 0.02));
    b.pulsa("Cancelar");
    b.espera("que pare", |b| b.a().guardar.va.is_none());
    b.espera("que limpie", |_| std::fs::read_dir(p.parent().unwrap()).unwrap().count() == 0);
}

/// Una skin inventada en una carpeta que luego se quita y vuelve.
fn pack(d: &Path) {
    let geo = r#"{"minecraft:geometry":[{"description":{"texture_width":16,"texture_height":16},"bones":[{"name":"body","cubes":[{"origin":[-5,0,-6],"size":[10,16,12],"uv":[0,0]}]}]}]}"#;
    escribe(&d.join("assets/cobblemon/cubito.geo.json"), geo.as_bytes()).unwrap();
}
impl Banco {
    fn datos(&self) -> Datos {
        Datos { raiz: self.raiz.clone() }
    }
    fn guardada(&mut self, que: &str, f: impl Fn(&motor::escena::Escena) -> bool) {
        self.espera(que, |b| b.datos().escenas().first().is_some_and(|g| f(&g.estado)));
    }
}

#[test]
fn lo_que_falta_no_se_pierde() {
    let Some(mut b) = banco("falta") else { return };
    let (d, fuera) = (b.raiz.join("pack usb"), b.raiz.join("desenchufado"));
    pack(&d);
    let fondo = b.raiz.join("mar.png");
    image::RgbaImage::from_pixel(64, 36, image::Rgba([20, 90, 160, 255])).save(&fondo).unwrap();
    b.h.state_mut().0.pon(lector::skin::Origen::Suelto { raiz: d.clone(), rel: "cubito.geo.json".into() }, true, false);
    b.espera("el cubito", |b| b.nombres().len() == 2);
    b.h.state_mut().0.suma_fondo(&fondo);
    b.al_dia();
    b.guardada("que se guarde", |e| e.actores.len() == 2 && e.fondo.imagen.is_some());
    let imagen = b.a().h.estado().fondo.imagen.clone().unwrap();
    let ver = b.raiz.join("guardado aparte.png");
    // se van la carpeta y la imagen; se abre y se sigue trabajando
    std::fs::rename(&d, &fuera).unwrap();
    std::fs::rename(&imagen, &ver).unwrap();
    b.h.state_mut().0.cierra();
    b.h = ventana(&b.raiz);
    b.al_dia();
    assert_eq!((b.nombres().len(), b.a().h.deshara()), (2, None), "la escena ha cambiado sola");
    b.retrata("25 falta la carpeta");
    b.elige("Luz", "Atardecer");
    b.guardada("que se guarde la luz", |e| e.luz.estilo == "atardecer");
    let g = b.datos().escenas().remove(0).estado;
    assert!(g.actores.len() == 2 && g.fondo.imagen.as_ref() == Some(&imagen), "se ha perdido lo que faltaba: {g:?}");
    // la foto sale con lo que hay
    let p = b.raiz.join("sin el.png");
    b.h.state_mut().0.guarda_en(p.clone());
    b.espera("la foto", |b| b.a().guardar.va.is_none());
    assert!(p.exists());
    // y al volver, vuelve
    std::fs::rename(&fuera, &d).unwrap();
    assert!(b.h.state_mut().0.abre_carpeta(&d));
    b.al_dia();
    b.espera("el cubito otra vez", |b| b.a().cuantos() == 2);
}

#[test]
fn si_no_se_puede_guardar_se_sigue_intentando() {
    let Some(mut b) = banco("bloqueo") else { return };
    // (un archivo donde tendría que ir la carpeta: no hay manera de escribir)
    let e = b.raiz.join("escenas");
    let _ = std::fs::remove_dir_all(&e);
    std::fs::create_dir_all(&b.raiz).unwrap();
    std::fs::write(&e, "x").unwrap();
    b.elige("Luz", "Atardecer");
    b.espera("el aviso", |b| b.h.query_by_label_contains("Lo sigo intentando").is_some());
    // cambiar de escena no lo tira sin preguntar
    b.pulsa("Charizard. Mis escenas");
    b.pulsa("Escena nueva");
    assert_eq!(b.a().h.estado().luz.estilo, "atardecer");
    assert!(b.h.query_by_label("Cambiar igualmente").is_some());
    std::fs::remove_file(&e).unwrap();
    b.h.state_mut().0.cierra();
    assert_eq!(b.datos().escenas().remove(0).estado.luz.estilo, "atardecer");
}

#[test]
fn mirar_los_ajustes_no_cambia_nada() {
    let Some(mut b) = banco("mirar") else { return };
    b.quieta();
    // más allá de lo que llegan los deslizadores: con el ratón se puede
    b.h.state_mut().0.h.cambia("lejos", None, |e| {
        e.actores[0].x = 260.0;
        e.luz.sol.dir = Some([0.3, -0.9, -0.4]);
    });
    b.al_dia();
    let (estado, pasos) = (b.a().h.estado().clone(), b.a().h.version);
    for ap in ["Pokémon", "Luz", "Cámara", "Fondo", "Pose"] {
        if b.a().abierto != Some(Apartado::Pokemon) || ap != "Pokémon" {
            b.pulsa(ap);
        }
        if b.a().lado.is_none() {
            b.pulsa("Ajustar");
        }
        b.al_dia();
    }
    assert!(b.a().h.version == pasos && b.a().h.estado().actores[0].x == estado.actores[0].x && b.a().h.estado().luz == estado.luz, "abrir «Ajustar» cambia la escena");
    // arrastrar el sol es un paso, también con el panel delante
    b.pulsa("Luz");
    let (n, s) = (b.a().h.version, b.h.get_by_label_contains("Sol. Arr").rect().center());
    b.arrastra(PointerButton::Primary, s, s + vec2(-40.0, -60.0));
    assert!(b.a().h.version > n);
    b.tecla(Modifiers::COMMAND, Key::Z);
    assert_eq!(b.a().h.estado().luz, estado.luz);
}

#[test]
fn papelera_copias_y_sesiones() {
    let Some(mut b) = banco("papelera") else { return };
    b.elige("Luz", "Atardecer");
    b.guardada("que se guarde", |e| e.luz.estilo == "atardecer");
    b.pulsa("Charizard. Mis escenas");
    b.pulsa("Duplicar la escena");
    assert_eq!(b.datos().escenas().len(), 2);
    b.h.get_all_by_label("Borrar").next().unwrap().click();
    b.h.step();
    b.al_dia();
    assert_eq!((b.datos().escenas().len(), b.datos().borradas().len()), (1, 1));
    b.retrata("26 borradas");
    let n = b.h.get_all_by_label_contains("Recuperar ").next().unwrap();
    n.scroll_to_me();
    n.click();
    b.h.step();
    b.h.step();
    assert_eq!((b.datos().escenas().len(), b.datos().borradas().len()), (2, 0));
    // dos sesiones en la misma carpeta no se pisan
    b.pulsa("Guardar");
    b.pulsa("Sesión completa");
    let d = b.raiz.join("sesiones");
    let fuera = [
        "Combate",
        "Ataque",
        "De espaldas",
        "Cabeza",
        "Shiny",
        "Vuelta",
        "Combate en movimiento",
        "Ataque en movimiento",
        "Ataque especial en movimiento",
        "Estado en movimiento",
        "Grito",
    ];
    b.h.state_mut().0.guardar.fuera = fuera.map(String::from).into();
    for n in [1, 2] {
        b.h.state_mut().0.guarda_en(d.clone());
        b.espera("la sesión", |b| b.a().guardar.va.is_none());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), n);
    }
    // quitar un fondo propio lo aparta, y se puede recuperar
    let f = b.raiz.join("mar.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([9, 9, 99, 255])).save(&f).unwrap();
    b.h.state_mut().0.suma_fondo(&f);
    b.pulsa("Fondo");
    b.pulsa("Ajustar");
    b.al_dia();
    b.pulsa("Quitar esta de «Mis fondos»");
    assert_eq!(b.datos().fondos().len(), 0);
    b.pulsa("Recuperarla");
    assert_eq!(b.datos().fondos().len(), 1);
}

/// Una mezcla de colores se guarda en «Mis fondos» y sirve en otra escena, y otro día.
#[test]
fn guardar_colores_de_fondo() {
    let Some(mut b) = banco("colores") else { return };
    b.pulsa("Fondo");
    b.pulsa("Ajustar");
    b.al_dia();
    let hay = |b: &Banco, n: &str| b.h.query_all_by_label(n).count();
    assert_eq!(hay(&b, "Guardar en «Mis fondos»"), 0, "el que va a juego no son unos colores");
    b.elige("Fondo", "Ocaso");
    assert_eq!(hay(&b, "Guardar en «Mis fondos»"), 0, "ese ya está en la lista");
    let pon = |b: &mut Banco, tipo, a: &str, c: Option<&str>| {
        let f = motor::escena::Fondo { tipo, color: Some(a.into()), color2: c.map(String::from), imagen: None };
        b.h.state_mut().0.h.cambia("fondo", None, |e| e.fondo = f);
        b.al_dia();
    };
    pon(&mut b, TipoFondo::Degradado, "#5a0018", None);
    b.pulsa("Guardar en «Mis fondos»");
    b.al_dia();
    pon(&mut b, TipoFondo::Degradado, "#00185a", Some("#ff00aa"));
    b.pulsa("Guardar en «Mis fondos»");
    b.al_dia();
    b.h.get_by_label("Degradado mío 2").scroll_to_me();
    for _ in 0..40 {
        b.h.step();
    }
    b.retrata("19 colores míos");
    // en una escena nueva, y al abrir la app otro día
    b.h.state_mut().0.cierra();
    b.h = ventana(&b.raiz);
    b.al_dia();
    b.h.state_mut().0.lado = Some(Lado::Escenas);
    b.h.step();
    b.pulsa("Escena nueva");
    b.elige("Fondo", "Degradado mío");
    let f = b.a().h.estado().fondo.clone();
    assert_eq!((f.tipo, f.color.as_deref(), f.color2.as_deref()), (TipoFondo::Degradado, Some("#5a0018"), Some("#101218")));
    // quitarlo no cambia la escena, y se puede recuperar en su sitio
    b.pulsa("Ajustar");
    b.pulsa("Quitar este de «Mis fondos»");
    assert!(hay(&b, "Degradado mío") == 1 && hay(&b, "Degradado mío 2") == 0 && b.a().h.estado().fondo == f);
    b.pulsa("Recuperarlo");
    assert_eq!(b.datos().preferencias().colores.iter().map(|c| c.color.as_deref().unwrap()).collect::<Vec<_>>(), ["#5a0018", "#00185a"]);
}

/// Los de otra escena guardada se traen a la abierta con un botón, y se deshace como todo.
#[test]
fn juntar_escenas() {
    let Some(mut b) = banco("juntar") else { return };
    b.elige("Luz", "Atardecer");
    b.guardada("que se guarde", |e| e.luz.estilo == "atardecer");
    b.pulsa("Charizard. Mis escenas");
    b.pulsa("Escena nueva");
    b.al_dia();
    let luz = b.a().h.estado().luz.clone();
    // la abierta no se puede juntar consigo misma: el botón sale solo en la otra
    b.h.step();
    assert_eq!(b.h.get_all_by_label("Juntar con la escena abierta").count(), 1);
    b.pulsa("Juntar con la escena abierta");
    b.al_dia();
    // (la nueva empieza vacía: llegan los de la otra, donde estaban)
    let e = b.a().h.estado();
    assert_eq!((e.actores.len(), e.actores[0].id, e.elegido, &e.luz), (1, 1, Some(1), &luz));
    b.retrata("27 juntas");
    b.tecla(Modifiers::COMMAND, Key::Z);
    b.al_dia();
    assert!(b.a().h.estado().actores.is_empty());
}

/// La barra de arriba es la de la ventana: el nombre, los botones de Windows y se arrastra por lo que queda libre.
#[test]
fn la_barra_de_la_ventana() {
    let Some(mut b) = banco("barra") else { return };
    for n in ["Minimizar", "Maximizar", "Cerrar", "Deshacer", "Guardar"] {
        assert!(b.h.get_all_by_label(n).any(|x| x.accesskit_node().role() == eframe::egui::accesskit::Role::Button), "falta «{n}»");
    }
    assert!(b.h.query_by_label("Cobblemon Studio").is_some());
    // nada se pisa: el nombre, el Pokémon, Guardar y los botones de la ventana, en orden y sin tocarse
    let x = |n: &str| b.h.get_all_by_label(n).next().unwrap().rect();
    let (nombre, quien, guardar, menos, cerrar) = (x("Cobblemon Studio"), x("Charizard. Mis escenas"), x("Guardar"), x("Minimizar"), x("Cerrar"));
    assert!(
        nombre.right() < x("Deshacer").left() && quien.right() < guardar.left() && guardar.right() < menos.left() && cerrar.right() <= 1440.0,
        "{nombre:?} {quien:?} {guardar:?} {menos:?}"
    );
    b.retrata("28 barra");
    // cada botón le pide a Windows lo suyo
    use eframe::egui::{ViewportCommand as V, ViewportId};
    for (n, quiere) in [("Minimizar", V::Minimized(true)), ("Maximizar", V::Maximized(true)), ("Cerrar", V::Close)] {
        b.h.get_all_by_label(n).find(|x| x.accesskit_node().role() == eframe::egui::accesskit::Role::Button).unwrap().click();
        let mut pide = Vec::new();
        for _ in 0..3 {
            b.h.step();
            pide.extend(b.h.output().viewport_output.get(&ViewportId::ROOT).map(|v| v.commands.clone()).unwrap_or_default());
        }
        assert!(pide.contains(&quiere), "{n}: {pide:?}");
        b.h.remove_cursor();
        b.h.step();
    }
}

#[test]
fn el_tamano_al_abrir() {
    let t = app::tamano_inicial;
    assert_eq!(t((2560.0, 1400.0)), (1440.0, 900.0, false));
    // un portátil de 1080p al 125 % y al 175 %: cabe, y se abre entera
    assert!(t((1536.0, 824.0)).1 < 790.0 && !t((1536.0, 824.0)).2);
    assert!(t((1097.0, 570.0)).2 && t((1097.0, 570.0)).1 > 480.0);
}

/// Una textura mayor de lo que admite la tarjeta, o algo que haga fallar un icono, no tumba la app ni impide guardar.
#[test]
fn una_textura_enorme() {
    let Some(mut b) = banco("enorme") else { return };
    let d = b.raiz.join("grande");
    pack(&d);
    image::RgbaImage::from_fn(33000, 16, |x, _| image::Rgba([(x / 130) as u8, 120, 60, 255])).save(d.join("assets/cobblemon/cubito.png")).unwrap();
    assert!(b.h.state_mut().0.abre_carpeta(&d));
    b.h.step();
    b.pulsa("Cubito modelo");
    b.espera("el cubito", |b| b.nombres()[0].contains("cubito"));
    b.al_dia();
    b.retrata("27 textura enorme");
    let p = b.raiz.join("foto.png");
    b.h.state_mut().0.guarda_en(p.clone());
    b.espera("la foto", |b| b.a().guardar.va.is_none());
    assert!(p.exists());
}

/// Animado, en mitad de una vuelta que no es la primera: lo guardado y lo parado son lo que se veía.
#[test]
fn animado_se_guarda_lo_que_se_ve() {
    let Some(mut b) = banco("animado") else { return };
    b.pulsa("Pose");
    b.espera("las poses", |b| b.a().tira_lista());
    b.h.get_by_label("Corriendo").scroll_to_me();
    (0..40).for_each(|_| b.h.step());
    b.pulsa("Corriendo");
    b.espera("que dé más de una vuelta", |b| b.a().instantes()[0] > 2.4);
    b.pulsa("Guardar");
    b.pulsa("×1");
    (0..5).for_each(|_| b.h.step());
    let p = b.raiz.join("corre.png");
    b.h.state_mut().0.guarda_en(p.clone()); // (desde aquí se queda quieta, guardando ese instante)
    let t = b.a().instantes()[0];
    b.espera("la foto", |b| b.a().guardar.va.is_none());
    let f = Imagen::lee(&std::fs::read(&p).unwrap()).unwrap();
    // la misma, parada justo ahí
    b.h.state_mut().0.lleva_a(t);
    b.h.state_mut().0.reproduce();
    b.al_dia();
    let (w, h) = (b.a().vista().unwrap().w, b.a().vista().unwrap().h);
    assert_eq!((f.w, f.h), (w, h));
    let v = b.a().vista().unwrap();
    let mal = v.rgba.iter().zip(&f.rgba).filter(|(a, c)| a.abs_diff(**c) > 24).count();
    assert!(mal * 200 < v.rgba.len(), "la foto no es lo que se veía: {mal} de {}", v.rgba.len());
}

/// Un proyecto de Blockbench con esas texturas lisas, y tan alto como se diga.
fn proyecto(texturas: &[(&str, [u8; 3])], alto: u32) -> String {
    use base64::Engine;
    let png = |c: &[u8; 3]| {
        let mut b = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(64, 64, image::Rgba([c[0], c[1], c[2], 255])).write_to(&mut b, image::ImageFormat::Png).unwrap();
        base64::prelude::BASE64_STANDARD.encode(b.into_inner())
    };
    let ts: Vec<String> = texturas.iter().map(|(n, c)| format!(r#"{{"name":"{n}.png","source":"data:image/png;base64,{}"}}"#, png(c))).collect();
    format!(
        r#"{{"meta":{{"format_version":"4.10","model_format":"bedrock","box_uv":true}},"resolution":{{"width":64,"height":64}},"elements":[{{"uuid":"c","from":[-5,0,-6],"to":[5,{alto},6],"uv_offset":[0,0],"faces":{{}}}}],"outliner":[{{"uuid":"g","name":"body","origin":[0,0,0],"children":["c"]}}],"textures":[{}],"animations":[]}}"#,
        ts.join(",")
    )
}
/// El color que más manda en el centro de una imagen: 0 rojo, 1 verde, 2 azul.
fn manda(i: &Imagen) -> usize {
    let k = ((i.h / 2 * i.w + i.w / 2) * 4) as usize;
    (0..3).max_by_key(|c| i.rgba[k + c]).unwrap()
}

#[test]
fn texturas_recarga_y_varias_a_la_vez() {
    let Some(mut b) = banco("tanda") else { return };
    let d = b.raiz.join("mis skins ñ");
    const R: [u8; 3] = [220, 20, 20];
    const V: [u8; 3] = [20, 220, 20];
    const A: [u8; 3] = [20, 20, 220];
    escribe(&d.join("bicho.bbmodel"), proyecto(&[("bicho", R), ("bicho_hielo", A), ("bicho_shiny", V)], 16).as_bytes()).unwrap();
    escribe(&d.join("otro.bbmodel"), proyecto(&[("otro", V)], 60).as_bytes()).unwrap();
    escribe(&d.join("roto.bbmodel"), b"{no").unwrap();
    assert!(b.h.state_mut().0.abre_carpeta(&d));
    b.h.step();
    // ---- elegir la textura
    b.elige("Pokémon", "Bicho modelo");
    b.espera("el bicho", |b| b.nombres()[0].contains("bicho"));
    b.al_dia();
    b.espera("las miniaturas", |b| b.a().tira_lista());
    assert_eq!(manda(&b.a().vista().unwrap()), 0);
    b.retrata("30 texturas");
    b.pulsa("Textura Hielo");
    b.al_dia();
    assert_eq!(manda(&b.a().vista().unwrap()), 2);
    b.pulsa("Deshacer");
    b.al_dia();
    assert_eq!(manda(&b.a().vista().unwrap()), 0);
    // ---- se guarda en Blockbench: la misma cámara, la textura nueva
    let camara = b.a().h.estado().camara;
    escribe(&d.join("bicho.bbmodel"), proyecto(&[("bicho", A), ("bicho_hielo", R), ("bicho_shiny", V)], 16).as_bytes()).unwrap();
    b.espera("que se recargue", |b| b.h.query_by_label_contains("ha cambiado: ya se ve").is_some());
    b.al_dia();
    assert_eq!((manda(&b.a().vista().unwrap()), b.a().h.estado().camara), (2, camara));
    // a medio guardar no se pierde lo que había, y al acabar se arregla solo
    escribe(&d.join("bicho.bbmodel"), b"{\"meta\":").unwrap();
    b.espera("el aviso", |b| b.h.query_by_label_contains("Se ve como estaba").is_some());
    b.al_dia();
    assert_eq!((manda(&b.a().vista().unwrap()), b.a().cuantos()), (2, 1));
    escribe(&d.join("bicho.bbmodel"), proyecto(&[("bicho", R), ("bicho_hielo", A), ("bicho_shiny", V)], 16).as_bytes()).unwrap();
    b.espera("que vuelva", |b| b.a().al_dia() && manda(&b.a().vista().unwrap()) == 0);
    // lo mismo con uno suelto, editando el original
    let suelto = b.raiz.join("trabajo").join("solo.bbmodel");
    escribe(&suelto, proyecto(&[("solo", R)], 16).as_bytes()).unwrap();
    b.h.state_mut().0.abre_modelo(&suelto);
    b.espera("el suelto", |b| b.nombres()[0].contains("solo"));
    b.al_dia();
    std::thread::sleep(Duration::from_millis(30));
    escribe(&suelto, proyecto(&[("solo", V)], 16).as_bytes()).unwrap();
    b.espera("que se recargue el suelto", |b| b.a().al_dia() && manda(&b.a().vista().unwrap()) == 1);
    // ---- todas de una vez
    b.elige("Pokémon", "Bicho modelo");
    b.espera("el bicho", |b| b.nombres()[0].contains("bicho"));
    b.al_dia();
    b.pulsa("Guardar");
    b.pulsa("Varias skins a la vez");
    b.h.step();
    b.retrata("31 varias");
    assert_eq!(b.a().guardar.tanda.len(), 3);
    b.h.state_mut().0.guardar.tanda_shiny = true;
    b.h.state_mut().0.guardar.tanda_trajes = true;
    b.h.state_mut().0.guardar.tam = 0;
    b.h.state_mut().0.guardar.escala = 1;
    let sale = b.raiz.join("salen");
    let hay = |p: &Path| {
        let mut v: Vec<String> = std::fs::read_dir(p).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        v.sort();
        v
    };
    b.h.state_mut().0.guarda_en(sale.clone());
    b.espera("la tanda", |b| b.a().guardar.va.is_none());
    b.h.step();
    assert!(b.h.query_by_label_contains("No se han podido hacer: Roto").is_some());
    b.retrata("32 varias hechas");
    assert_eq!(hay(&sale), ["bicho_hielo.png", "bicho_normal.png", "bicho_normal_shiny.png", "otro.png"]);
    let color = |n: &str| manda(&Imagen::lee(&std::fs::read(sale.join(n)).unwrap()).unwrap());
    assert_eq!(hay(&sale).iter().map(|n| color(n)).collect::<Vec<_>>(), [2, 0, 1, 1]);
    // otra vez en la misma carpeta: no pisa nada
    b.h.state_mut().0.guardar.tanda_shiny = false;
    b.h.state_mut().0.guardar.tanda_trajes = false;
    b.h.state_mut().0.guarda_en(sale.clone());
    b.espera("otra tanda", |b| b.a().guardar.va.is_none());
    assert_eq!(hay(&sale).len(), 6);
    assert!(hay(&sale).contains(&"otro_2.png".to_string()));
    // y la escena sigue como estaba
    assert!(b.nombres()[0].contains("bicho") && b.a().cuantos() == 1);
}

/// Con skins de verdad: `TANDA` dice la carpeta y `TANDA_CUANTAS`, cuántas. Salen en `salida/tanda`.
#[test]
#[ignore = "pide una carpeta de skins"]
fn tanda_de_verdad() {
    let Some(mut b) = banco("tanda de verdad") else { return };
    let d = PathBuf::from(std::env::var("TANDA").unwrap());
    let cuantas: usize = std::env::var("TANDA_CUANTAS").ok().and_then(|x| x.parse().ok()).unwrap_or(30);
    let sale = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../salida/tanda");
    let _ = std::fs::remove_dir_all(&sale);
    // la cámara movida a mano, y el nombre de título
    b.h.state_mut().0.h.cambia("prueba", None, |e| {
        e.texto.titulo = "Charizard".into();
        e.forma = Some(1.0);
        e.a_mano = true;
        if let Some(c) = &mut e.camara {
            c.giro = 25.0;
            c.dist *= 1.25;
        }
    });
    b.al_dia();
    assert!(b.h.state_mut().0.abre_carpeta(&d));
    b.pulsa("Guardar");
    b.pulsa("Varias skins a la vez");
    b.h.step();
    let g = &mut b.h.state_mut().0.guardar;
    let mut v: Vec<_> = g.tanda.iter().cloned().collect();
    v.sort_by_key(|o| format!("{o:?}"));
    let paso = (v.len() / cuantas).max(1);
    g.tanda = v.iter().step_by(paso).take(cuantas).cloned().collect();
    println!("{} skins en la carpeta, {} elegidas", v.len(), g.tanda.len());
    (g.tam, g.escala, g.tanda_shiny) = (0, 1, true);
    let t = Instant::now();
    b.h.state_mut().0.guarda_en(sale.clone());
    while b.a().guardar.va.is_some() {
        b.h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    let n = std::fs::read_dir(&sale).unwrap().count();
    println!("{n} fotos en {:.1} s", t.elapsed().as_secs_f32());
    b.retrata("33 tanda de verdad");
    assert!(n >= cuantas / 2);
}

/// Si la shiny es otro modelo con sus propios ataques, el elegido pasa a ser el suyo: si no, salía con las partículas de la normal.
#[test]
fn la_shiny_ataca_con_lo_suyo() {
    let Some(mut b) = banco("shiny aparte") else { return };
    let d = b.raiz.join("pack");
    let pon = |r: &str, t: String| escribe(&d.join("assets/cobblemon/bedrock/pokemon").join(r), t.as_bytes()).unwrap();
    for n in ["bicho", "bicho_shiny"] {
        pon(&format!("models/{n}.geo.json"), r#"{"minecraft:geometry":[{"description":{"texture_width":16,"texture_height":16},"bones":[{"name":"body","cubes":[{"origin":[-5,0,-6],"size":[10,16,12],"uv":[0,0]}]}]}]}"#.into());
        let clip = |c: &str| format!(r#""animation.{n}.{c}":{{"loop":true,"animation_length":1,"bones":{{"body":{{"rotation":[0,10,0]}}}}}}"#);
        pon(&format!("animations/{n}.animation.json"), format!(r#"{{"animations":{{{},{}}}}}"#, clip("ground_idle"), clip("special")));
        pon(
            &format!("posers/{n}.json"),
            format!(
                r#"{{"rootBone":"body","animations":{{"special":"q.bedrock_primary('{n}', 'special')"}},"poses":{{"standing":{{"poseTypes":["STAND"],"animations":["q.bedrock('{n}', 'ground_idle')"]}}}}}}"#
            ),
        );
    }
    let v = |a: &str, n: &str| format!(r#"{{"aspects":[{a}],"model":"cobblemon:{n}.geo","poser":"cobblemon:{n}","texture":"cobblemon:textures/no.png"}}"#);
    pon("resolvers/0_bicho.json", format!(r#"{{"species":"cobblemon:bicho","order":0,"variations":[{},{}]}}"#, v("", "bicho"), v("\"shiny\"", "bicho_shiny")));
    b.h.state_mut().0.pon(lector::skin::Origen::Pack { raiz: d, especie: "bicho".into(), aspecto: String::new() }, false, false);
    b.espera("el bicho", |b| b.nombres()[0].contains("bicho"));
    b.al_dia();
    b.elige("Pose", "Ataque especial");
    let anim = |b: &Banco| b.a().h.estado().actores[0].anim.clone().unwrap();
    assert_eq!(anim(&b), "animation.bicho.special");
    b.pulsa("Pokémon");
    b.pulsa("Shiny");
    b.al_dia();
    b.espera("el ataque de la shiny", |b| anim(b) == "animation.bicho_shiny.special");
    b.pulsa("Shiny");
    b.al_dia();
    b.espera("el de la normal", |b| anim(b) == "animation.bicho.special");
}

/// Las animaciones de Cobblemon van solo con el tiempo: andando no sale la barra de la velocidad, que no haría nada (con una skin que va con
/// el paso sí sale: `motor/tests/vivo.rs`, `anda_con_el_paso`).
#[test]
fn sin_barra_de_velocidad_si_no_sirve() {
    let Some(mut b) = banco("andar") else { return };
    b.quieta();
    b.elige("Pose", "Andando");
    if b.a().lado.is_none() {
        b.pulsa("Ajustar");
    }
    b.espera("el panel", |b| b.h.query_by_label("Momento").is_some());
    assert!(b.h.query_by_label("Velocidad").is_none());
}
