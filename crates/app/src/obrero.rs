//! Lo que tarda va aparte, para que la ventana no espere nunca: traer Pokémon, hacer miniaturas, iconos y fotos.
use crate::al_dia::{self, Nueva};
use crate::datos::Datos;
use crate::graba::{Encargo, Listo, hace};
use crate::pulso::Pulso;
use crate::vigia::Vigia;
use eframe::{egui, egui_wgpu::RenderState, wgpu};
use lector::fuente::{Estado, Imagen};
use lector::indice::Indice;
use lector::paquete::{Modelos, Paquete};
use lector::skin::{Biblioteca, Origen, Skin};
use motor::camara::{Encuadre, encuadra};
use motor::escena::{Actor, Escena};
use motor::posa::Figura;
use motor::{Motor, Pedido};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, RwLock};

/// Un Pokémon que la shiny puede cambiar entero: por eso van juntos.
pub type Clave = (Origen, bool);
pub type Reparto = Vec<(Actor, Arc<Skin>)>;

pub struct Mini {
    pub tanda: u64,
    pub cual: usize,
    pub escena: Escena,
    pub reparto: Reparto,
    /// `None`: encuadrada por su silueta, como un icono.
    pub encuadre: Option<Encuadre>,
    pub lado: u32,
}

/// Los modelos de Cobblemon que se están usando, y cuáles son (sus iconos van aparte).
#[derive(Clone)]
pub struct EnUso {
    pub biblioteca: Arc<Biblioteca>,
    pub version: String,
}

pub enum Hecho {
    AvanceModelos(f32),
    /// Hay otra versión de la app, lista para instalar.
    Version(Nueva),
    /// `None`: ya estaban al día.
    Modelos(Box<Result<Option<(Paquete, Indice)>, String>>),
    /// Con la versión de los modelos con que se ha abierto: si entretanto han llegado otros, no vale.
    Skin(Clave, String, Result<Arc<Skin>, String>),
    /// Han cambiado sus archivos: hay que volver a leerla.
    Cambia(Clave),
    Mini {
        tanda: u64,
        cual: usize,
        imagen: Imagen,
    },
    Icono(Origen, String, Result<Imagen, String>),
    Avance(f32),
    Foto(Result<Listo, String>),
    /// Lo elegido en un cuadro de Windows: para qué y qué.
    Elegido(Para, Option<PathBuf>),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Para {
    Carpeta,
    Modelo,
    Fondo,
    Logo,
    Guardar,
}

#[derive(Default)]
struct Cola {
    foto: Option<Encargo>,
    minis: VecDeque<Mini>,
    iconos: VecDeque<Origen>,
    fin: bool,
}
struct Comun {
    cola: Mutex<Cola>,
    hay: Condvar,
    para_foto: AtomicBool,
    vigia: Mutex<Vigia>,
    uso: RwLock<EnUso>,
    datos: Datos,
    manda: Mutex<Sender<Hecho>>,
    ctx: egui::Context,
    pulso: Arc<Pulso>,
}
impl Comun {
    fn en_uso(&self) -> EnUso {
        self.uso.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
    fn dice(&self, h: Hecho) {
        self.pulso.pendientes.fetch_add(1, Ordering::Relaxed);
        let _ = self.manda.lock().unwrap_or_else(|e| e.into_inner()).send(h);
        self.ctx.request_repaint();
    }
    fn en_cola<T>(&self, f: impl FnOnce(&mut Cola) -> T) -> T {
        let r = f(&mut self.cola.lock().unwrap_or_else(|e| e.into_inner()));
        self.hay.notify_all();
        r
    }
}

pub struct Obrero {
    c: Arc<Comun>,
    pub llega: Receiver<Hecho>,
}

impl Obrero {
    pub fn nuevo(ctx: &egui::Context, r: &RenderState, uso: EnUso, datos: Datos, pulso: Arc<Pulso>) -> Obrero {
        let (manda, llega) = channel();
        let c = Arc::new(Comun {
            cola: Mutex::default(),
            hay: Condvar::new(),
            para_foto: AtomicBool::new(false),
            vigia: Mutex::default(),
            uso: RwLock::new(uso),
            datos,
            manda: Mutex::new(manda),
            ctx: ctx.clone(),
            pulso,
        });
        let (tarjeta, suyo) = (r.adapter.clone(), c.clone());
        let _ = std::thread::Builder::new().name("fotos".into()).spawn(move || pinta(&suyo, &tarjeta));
        let suyo = Arc::downgrade(&c);
        let _ = std::thread::Builder::new().name("vigia".into()).spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_millis(400));
                let Some(c) = suyo.upgrade().filter(|c| !c.cola.lock().unwrap_or_else(|e| e.into_inner()).fin) else { return };
                let v = c.vigia.lock().unwrap_or_else(|e| e.into_inner()).mira();
                v.into_iter().for_each(|k| c.dice(Hecho::Cambia(k)));
            }
        });
        Obrero { c, llega }
    }
    /// Sigue los archivos de una skin. `ya`: los que hay no valen; solo interesa si cambian.
    pub fn vigila(&self, k: Clave, archivos: Vec<(PathBuf, Estado)>, ya: bool) {
        let mut v = self.c.vigia.lock().unwrap_or_else(|e| e.into_inner());
        if ya { v.sigue_desde_ahora(k, archivos) } else { v.sigue(k, archivos) }
    }
    pub fn vigila_solo(&self, quedan: impl Fn(&Clave) -> bool) {
        self.c.vigia.lock().unwrap_or_else(|e| e.into_inner()).solo(quedan);
    }
    /// Cambia los modelos por otros más nuevos.
    pub fn usa(&self, u: EnUso) {
        *self.c.uso.write().unwrap_or_else(|e| e.into_inner()) = u;
    }
    /// Mira si hay otra versión de la app. Si algo falla, se calla: ya se mirará la próxima vez.
    pub fn busca_version(&self) {
        let c = self.c.clone();
        std::thread::spawn(move || {
            if let Ok(Some(n)) = al_dia::busca(&c.datos.raiz.join("actualizacion")) {
                c.dice(Hecho::Version(n));
            }
        });
    }
    /// Mira si hay modelos nuevos de Cobblemon y los baja. Llegan como `Hecho::Modelos`.
    pub fn al_dia(&self, m: Modelos, tengo: Option<String>) {
        let c = self.c.clone();
        std::thread::spawn(move || {
            let trae = || {
                let Some(f) = m.busca(tengo.as_deref())? else { return Ok(None) };
                let dicho = AtomicU32::new(u32::MAX);
                let avance = |x: f32| {
                    if dicho.swap((x * 100.0) as u32, Ordering::Relaxed) != (x * 100.0) as u32 {
                        c.dice(Hecho::AvanceModelos(x));
                    }
                    true
                };
                let p = m.baja(&f, &avance)?;
                let indice = p.indice()?;
                Ok(Some((p, indice)))
            };
            c.dice(Hecho::Modelos(Box::new(trae())));
        });
    }
    /// Trae un Pokémon. Llega como `Hecho::Skin`.
    pub fn trae(&self, k: Clave) {
        let c = self.c.clone();
        std::thread::spawn(move || {
            let uso = c.en_uso();
            let r = abre(&uso, &k.0, k.1);
            c.dice(Hecho::Skin(k, uso.version, r));
        });
    }
    /// Una tanda nueva de miniaturas: lo que quedara de la anterior ya no interesa.
    pub fn minis(&self, v: Vec<Mini>) {
        self.c.en_cola(|c| {
            c.minis.retain(|m| m.tanda == 0);
            c.minis.extend(v);
        });
    }
    /// La foto de la escena guardada: va en la tanda 0, y solo interesa la última.
    pub fn mini_suelta(&self, m: Mini) {
        self.c.en_cola(|c| {
            c.minis.retain(|m| m.tanda != 0);
            c.minis.push_back(m);
        });
    }
    /// Los iconos que se están viendo, y solo esos.
    pub fn iconos(&self, v: Vec<Origen>) {
        self.c.en_cola(|c| c.iconos = v.into());
    }
    pub fn foto(&self, f: Encargo) {
        self.c.para_foto.store(false, Ordering::Relaxed);
        self.c.en_cola(|c| c.foto = Some(f));
    }
    pub fn cancela_foto(&self) {
        self.c.para_foto.store(true, Ordering::Relaxed);
    }
    pub fn pregunta(&self, para: Para, f: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        let c = self.c.clone();
        std::thread::spawn(move || c.dice(Hecho::Elegido(para, f())));
    }
}
impl Drop for Obrero {
    fn drop(&mut self) {
        self.cancela_foto();
        self.c.en_cola(|c| c.fin = true);
    }
}

/// (un pack con algo imprevisto no puede dejar la app esperando para siempre, ni llevarse lo que se está guardando)
fn abre(uso: &EnUso, o: &Origen, shiny: bool) -> Result<Arc<Skin>, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| uso.biblioteca.abre(o, shiny)))
        .unwrap_or_else(|_| Err("ese Pokémon tiene algo que la app no sabe leer".into()))
        .map(Arc::new)
}
pub fn figuras(r: &Reparto) -> Vec<Figura> {
    r.iter().map(|(a, s)| Figura::nueva(a.clone(), s.clone())).collect()
}
fn mini(m: &mut Motor, mut e: Escena, fs: &[Figura], encuadre: Option<&Encuadre>, lado: u32) -> Result<Imagen, String> {
    e.camara = Some(match encuadre {
        Some(q) => encuadra(fs, e.elegido, q),
        None => m.encuadra_silueta(&e, fs)?,
    });
    m.foto(&e, fs, &Pedido { pasadas: 6, ..Pedido::nuevo(lado, lado) })
}

/// Si cambia el aspecto de los iconos, se sube, y se rehacen los guardados.
pub const ICONOS: &str = "iconos-1-";
pub const LADO_ICONO: u32 = 96;
fn icono(uso: &EnUso, c: &Comun, m: &mut Motor, o: &Origen) -> Result<Imagen, String> {
    // los de Cobblemon se guardan; los de una carpeta se rehacen, porque la skin puede haber cambiado
    let guardado = if let Origen::Cobblemon { geo, .. } = o {
        Some(c.datos.raiz.join(format!("{ICONOS}{}", uso.version)).join(geo.replace('/', "_").replace(".geo.json", ".png")))
    } else {
        None
    };
    if let Some(i) = guardado.as_ref().and_then(|p| Imagen::lee(&std::fs::read(p).ok()?).ok()) {
        return Ok(i);
    }
    let s = Arc::new(uso.biblioteca.abre(o, false)?);
    let a = Actor { t: 0.6, shiny: s.solo_shiny, particulas: false, ..Actor::nuevo(1, o.clone()) };
    let mut e = Escena { actores: vec![a.clone()], elegido: Some(1), ..Default::default() };
    e.luz.estilo = "suave".into();
    let i = mini(m, e, &[Figura::nueva(a, s)], None, LADO_ICONO)?;
    if let Some(p) = guardado {
        let mut b = std::io::Cursor::new(Vec::new());
        if image::write_buffer_with_format(&mut b, &i.rgba, i.w, i.h, image::ColorType::Rgba8, image::ImageFormat::Png).is_ok() {
            let _ = lector::fuente::escribe(&p, b.get_ref());
        }
    }
    Ok(i)
}

pub fn guarda_imagen(p: &std::path::Path, i: &Imagen) -> Result<(), String> {
    let mal = |e: image::ImageError| e.to_string();
    let mut b = std::io::Cursor::new(Vec::new());
    if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("jpg") || x.eq_ignore_ascii_case("jpeg")) {
        // (un JPG no sabe ir sin fondo: lo que no tape nada, sobre blanco)
        let rgb: Vec<u8> = i.pixeles().flat_map(|p| [0, 1, 2].map(|k| ((p[k] as u32 * p[3] as u32 + 255 * (255 - p[3] as u32) + 127) / 255) as u8)).collect();
        let mut j = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 95);
        j.encode(&rgb, i.w, i.h, image::ExtendedColorType::Rgb8).map_err(mal)?;
    } else {
        image::write_buffer_with_format(&mut b, &i.rgba, i.w, i.h, image::ColorType::Rgba8, image::ImageFormat::Png).map_err(mal)?;
    }
    lector::fuente::escribe(p, b.get_ref()).map_err(|e| e.to_string())
}

/// El hilo de la tarjeta: primero la foto que se guarda, luego las miniaturas y, si no hay nada más, los iconos.
fn pinta(c: &Comun, tarjeta: &wgpu::Adapter) {
    enum Toca {
        Foto(Box<Encargo>),
        Mini(Box<Mini>),
        Icono(Origen),
    }
    let mut m = match Motor::aparte(tarjeta) {
        Ok(m) => m,
        // (sin él no hay iconos ni se puede guardar: que se sepa cada vez que se intente)
        Err(e) => loop {
            let mut g = c.cola.lock().unwrap_or_else(|e| e.into_inner());
            while !g.fin && g.foto.is_none() {
                g = c.hay.wait(g).unwrap_or_else(|e| e.into_inner());
            }
            if g.fin {
                return;
            }
            g.foto = None;
            drop(g);
            c.dice(Hecho::Foto(Err(e.clone())));
        },
    };
    loop {
        let toca = {
            let mut g = c.cola.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if g.fin {
                    return;
                }
                if let Some(f) = g.foto.take() {
                    break Toca::Foto(Box::new(f));
                }
                if let Some(x) = g.minis.pop_front() {
                    break Toca::Mini(Box::new(x));
                }
                if let Some(x) = g.iconos.pop_front() {
                    break Toca::Icono(x);
                }
                g = c.hay.wait(g).unwrap_or_else(|e| e.into_inner());
            }
        };
        // (que algo falle no puede llevarse el hilo por delante: sin él no hay iconos ni se puede guardar)
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let mal = || "algo imprevisto ha fallado".to_string();
        let sana;
        match toca {
            Toca::Foto(f) => {
                let sigue = |x: f32| {
                    c.dice(Hecho::Avance(x));
                    !c.para_foto.load(Ordering::Relaxed)
                };
                let r = catch_unwind(AssertUnwindSafe(|| hace(&mut m, *f, &sigue, &|o, shiny| abre(&c.en_uso(), o, shiny))));
                sana = r.is_ok();
                c.dice(Hecho::Foto(r.unwrap_or_else(|_| Err(mal()))));
            }
            Toca::Mini(x) => {
                let (tanda, cual) = (x.tanda, x.cual);
                let r = catch_unwind(AssertUnwindSafe(|| {
                    let rotulos = if x.tanda == 0 { motor::rotulo::parches(x.lado, x.lado, &x.escena) } else { vec![] };
                    let mut i = mini(&mut m, x.escena, &figuras(&x.reparto), x.encuadre.as_ref(), x.lado)?;
                    motor::rotulo::encima(&mut i, &rotulos, false);
                    Ok::<_, String>(i)
                }));
                sana = r.is_ok();
                if let Ok(Ok(imagen)) = r {
                    c.dice(Hecho::Mini { tanda, cual, imagen });
                }
            }
            Toca::Icono(o) => {
                let uso = c.en_uso();
                let r = catch_unwind(AssertUnwindSafe(|| icono(&uso, c, &mut m, &o)));
                sana = r.is_ok();
                c.dice(Hecho::Icono(o, uso.version, r.unwrap_or_else(|_| Err(mal()))));
            }
        }
        // (tras un fallo, la tarjeta puede haber quedado a medias)
        if !sana && let Ok(otro) = Motor::aparte(tarjeta).or_else(|_| Motor::nuevo(false)) {
            m = otro;
        }
    }
}
