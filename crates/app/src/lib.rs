//! La ventana: un estudio de fotos. Aquí, lo que pasa; en `paneles`, lo que se ve.
pub mod al_dia;
pub mod datos;
pub mod gif;
pub mod graba;
pub mod historial;
mod manos;
pub mod nombres;
pub mod obrero;
mod paneles;
pub mod poses;
pub mod pulso;
mod reloj;
pub mod ritmo;
pub mod tema;
#[allow(clippy::approx_constant)]
mod trazos;
#[cfg(windows)]
pub mod unica;
pub mod video;
pub mod vigia;

use al_dia::Nueva;
use datos::{Datos, Guardada, Preferencias, ahora};
use eframe::egui::{self, ColorImage, TextureHandle, TextureId, TextureOptions};
use eframe::egui_wgpu::RenderState;
use eframe::wgpu;
use graba::{Encargo, Mov, Tanda, Toma, Trabajo};
use historial::Historial;
use lector::fuente::{Almacen, Carpeta, Imagen};
use lector::indice::Indice;
use lector::paquete::{Dia, Modelos, Paquete};
use lector::skin::{Biblioteca, Origen, Skin};
use motor::camara::{Encuadre, Medida, Puesta};
use motor::escena::{Actor, Camara, Escena, TipoFondo, Vista};
use motor::posa::{Figura, Toque};
use motor::{Motor, Vivo};
use nombres::{Ficha, Filtro};
use obrero::{Clave, EnUso, Hecho, Mini, Obrero, Para, Reparto};
use pulso::Pulso;
use ritmo::Ritmo;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use tema::Tema;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Apartado {
    Pokemon,
    Pose,
    Luz,
    Fondo,
    Camara,
    Texto,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lado {
    Ajustes,
    Guardar,
    Escenas,
}

/// Los modelos de una carpeta, o ninguno todavía.
const SIN_VERSION: &str = "carpeta";

/// De dónde salen los modelos de Cobblemon.
pub enum DeDonde {
    /// Una copia local de sus archivos (para desarrollar).
    Carpeta(PathBuf),
    Internet(Modelos),
}

/// Lo que se puede hacer desde un aviso.
#[derive(Debug, Clone)]
enum Accion {
    Reintentar(Origen, bool),
    AbreCarpeta(PathBuf),
    Recupera(String),
    /// De dónde está a dónde estaba.
    RecuperaFondo(PathBuf, PathBuf),
    /// Unos colores quitados de «Mis fondos», y qué puesto tenían.
    RecuperaColor(usize, motor::escena::Fondo),
    /// Volver a buscar lo que no estaba.
    Busca,
    /// Cambiar de escena aunque la de ahora no se haya podido guardar. Sin nombre, a una nueva.
    Cambia(Option<String>),
    CierraYa,
    BajaModelos,
    Novedades,
    Actualiza,
}
struct Aviso {
    texto: String,
    mal: bool,
    accion: Option<(&'static str, Accion)>,
    hasta: Instant,
}

/// Algo que se elige mirando su miniatura.
#[derive(Debug, Clone, PartialEq)]
enum Item {
    /// Uno de los diseños de la skin: cuál (ninguno, el de siempre) y cómo se llama.
    Traje(Option<String>, String),
    Pose(poses::Pose),
    Cara(String, &'static str),
    Luz(usize),
    Fondo(usize),
    Mio(PathBuf),
    /// Unos colores guardados, y cómo se llaman.
    Color(motor::escena::Fondo, String),
    Nuevo,
    Vista(usize),
}

#[derive(Debug, Clone)]
enum Arrastre {
    Gira(Camara),
    Desplaza(Camara),
    Rotulo(manos::Cual, f64, f64),
    Parte { id: u32, hueso: String, agarre: motor::posa::Agarre },
    Mueve { id: u32, x: f64, z: f64, u: f64, giro: f64 },
}

struct Poner {
    clave: Clave,
    junto: bool,
    /// Sin crear un paso: el primero, al abrir.
    callado: bool,
    desde: Instant,
}

/// Un icono de la lista: pedido, hecho, o que no se pudo (y cuándo).
enum Icono {
    Hecho(TextureHandle),
    Mal(Instant),
}

#[derive(Default)]
struct Tira {
    clave: String,
    tanda: u64,
    fotos: Vec<Option<TextureHandle>>,
    /// Cuándo rehacerla: mientras se arrastra un deslizador, no.
    cuando: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Que {
    Foto,
    Gif,
    Video,
    Angulos,
    Sesion,
    Tanda,
}
/// (para qué, lado mayor, bytes)
pub const LIMITES: [(&str, u32, usize); 3] = [("Ko-fi: menos de 4 MB", 480, 3_900_000), ("Discord: menos de 10 MB", 600, 9_600_000), ("Sin límite", 720, 0)];
pub struct Guardar {
    pub que: Que,
    pub mov: Mov,
    pub segundos: f64,
    /// Cuál de `LIMITES`.
    pub limite: usize,
    /// Las tomas de la sesión que no se quieren.
    pub fuera: HashSet<String>,
    /// Las skins elegidas para hacerlas todas, y de qué lista son.
    pub tanda: HashSet<Origen>,
    tanda_de: Option<Option<PathBuf>>,
    pub tanda_shiny: bool,
    pub tanda_trajes: bool,
    pub tam: usize,
    pub escala: u32,
    pub jpg: bool,
    /// Cuánto va, si se está guardando.
    pub va: Option<f32>,
}
/// Los tamaños listos.
pub const TAMANOS: [(&str, Option<(u32, u32)>); 5] =
    [("Como lo ves", None), ("Discord", Some((1600, 900))), ("Ko-fi", Some((1200, 1200))), ("Móvil", Some((1080, 1920))), ("Fondo de pantalla", Some((3840, 2160)))];

pub struct App {
    datos: Datos,
    prefs: Preferencias,
    obrero: Obrero,
    pub pulso: Arc<Pulso>,
    /// Otra versión de la app, lista para instalar.
    nueva: Option<Nueva>,
    rs: RenderState,
    /// De dónde se bajan los modelos, si no son los de una carpeta.
    modelos: Option<Modelos>,
    version: Option<String>,
    pub hay_modelos: bool,
    /// Cuánto va la descarga.
    bajando: Option<f32>,

    catalogo: Vec<Ficha>,
    /// La carpeta abierta y sus skins; sin ella, Cobblemon.
    carpeta: Option<PathBuf>,
    de_carpeta: Vec<Ficha>,
    busca: String,
    encontrados: Vec<usize>,
    /// Lo que Cobblemon ha cambiado estos meses, si los modelos lo traen.
    novedades: Vec<Dia>,
    /// La lista enseña las novedades, y de qué clase.
    en_novedades: bool,
    filtro: Filtro,
    /// Las que salen, por días.
    dias: Vec<nombres::Tanda>,
    iconos: HashMap<Origen, Icono>,
    /// El de la barra de arriba.
    logo: Option<TextureHandle>,
    pedidos: Vec<Origen>,

    pub h: Historial,
    skins: HashMap<Clave, Arc<Skin>>,
    trayendo: HashSet<Clave>,
    /// Las que se releen porque han cambiado sus archivos.
    releyendo: HashSet<Clave>,
    poniendo: Option<Poner>,
    /// Lo que la escena nombra y no se puede abrir (una carpeta que ya no está). Se pinta sin ello, pero la escena no se toca.
    ausentes: HashSet<Clave>,
    /// Lo mismo, con la imagen del fondo.
    fondo_mal: Option<PathBuf>,
    /// Hay un cuadro de Windows abierto: de uno en uno.
    preguntando: bool,
    /// Se ha pedido cerrar mientras se guardaba: al acabar, se cierra.
    cerrando: bool,
    /// Ya se ha dicho que la escena no se puede guardar.
    no_guarda: bool,
    delante: bool,
    borradas: Vec<Guardada>,
    rotas: usize,

    motor: Motor,
    vivo: Vivo,
    figuras: Vec<Figura>,
    pintada: Option<Escena>,
    cambio: Instant,
    falta_pintar: bool,
    lienzo: Option<TextureId>,
    /// La imagen que tiene enganchada.
    lienzo_de: Option<wgpu::Texture>,
    ritmo: Ritmo,
    tam_vista: (u32, u32),

    pub abierto: Option<Apartado>,
    pub lado: Option<Lado>,
    tira: Tira,
    mios: Vec<PathBuf>,
    hueso: String,
    /// La parte del cuerpo elegida con el ratón; `parte_fija`: con «Parte mayor».
    parte: Option<(u32, usize)>,
    parte_fija: bool,
    /// La foto se ha cogido con el ratón: el marco de «aquí está el teclado» sobra.
    con_raton: bool,
    rotulos: manos::Rotulos,
    arrastre: Option<Arrastre>,
    avisos: Vec<Aviso>,
    tema: Tema,
    pub guardar: Guardar,

    /// La escena abierta: se guarda sola.
    id: Option<String>,
    nombre: Option<String>,
    guardada: u64,
    toca_guardar: Option<Instant>,
    lista: Vec<Guardada>,
    fotos_escena: HashMap<String, (u64, TextureHandle)>,
    /// La foto de la escena que se está haciendo: su número y de cuál es.
    foto_de: Option<(usize, String)>,
    fotos_hechas: usize,
    falta_foto: bool,
    renombra: Option<(String, String)>,
}

fn textura(ctx: &egui::Context, n: &str, i: &Imagen) -> TextureHandle {
    ctx.load_texture(n, ColorImage::from_rgba_unmultiplied([i.w as usize, i.h as usize], &i.rgba), TextureOptions::LINEAR)
}

impl App {
    pub fn nueva(ctx: &egui::Context, rs: RenderState, datos: Datos, de: DeDonde) -> App {
        tema::prepara(ctx);
        let (modelos, paquete) = match &de {
            DeDonde::Carpeta(_) => (None, None),
            DeDonde::Internet(m) => (Some(m.clone()), m.guardado()),
        };
        // (la lista que va dentro de la app sirve mientras llegan los modelos)
        let indice = paquete.as_ref().and_then(|p| p.indice().ok()).unwrap_or_else(Indice::propio);
        let version = paquete.as_ref().map(|p| p.version.clone());
        let novedades = paquete.as_ref().map(Paquete::novedades).unwrap_or_default();
        let hay_modelos = paquete.is_some() || modelos.is_none();
        let almacen = match (de, paquete) {
            (_, Some(p)) => Almacen::Paquete(p),
            (DeDonde::Carpeta(c), _) => Almacen::Carpeta(c),
            _ => Almacen::Vacio,
        };
        let catalogo = nombres::catalogo(&indice);
        let pulso = Arc::new(Pulso::default());
        let obrero = Obrero::nuevo(
            ctx,
            &rs,
            EnUso { biblioteca: Arc::new(Biblioteca::nueva(indice, almacen)), version: version.clone().unwrap_or(SIN_VERSION.into()) },
            datos.clone(),
            pulso.clone(),
        );
        if let (Some(m), Some(v)) = (&modelos, &version) {
            datos.limpia(m, v);
        }
        let motor = Motor::con(rs.adapter.get_info(), rs.device.clone(), rs.queue.clone());
        let prefs = datos.preferencias();
        let mut a = App {
            encontrados: (0..catalogo.len()).collect(),
            novedades,
            en_novedades: false,
            filtro: Filtro::Todo,
            dias: vec![],
            catalogo,
            mios: datos.fondos(),
            datos,
            obrero,
            pulso,
            nueva: None,
            rs,
            modelos,
            version,
            hay_modelos,
            bajando: None,
            carpeta: None,
            de_carpeta: vec![],
            busca: String::new(),
            iconos: HashMap::new(),
            logo: None,
            pedidos: vec![],
            h: Historial::default(),
            skins: HashMap::new(),
            trayendo: HashSet::new(),
            releyendo: HashSet::new(),
            poniendo: None,
            ausentes: HashSet::new(),
            fondo_mal: None,
            preguntando: false,
            cerrando: false,
            no_guarda: false,
            delante: true,
            borradas: vec![],
            rotas: 0,
            motor,
            vivo: Vivo::default(),
            figuras: vec![],
            pintada: None,
            cambio: Instant::now(),
            falta_pintar: true,
            lienzo: None,
            lienzo_de: None,
            ritmo: Ritmo::nuevo(),
            tam_vista: (1, 1),
            abierto: Some(Apartado::Pokemon),
            lado: None,
            tira: Tira::default(),
            hueso: String::new(),
            parte: None,
            parte_fija: false,
            con_raton: false,
            rotulos: Default::default(),
            arrastre: None,
            avisos: vec![],
            tema: Tema::default(),
            guardar: Guardar {
                que: Que::Foto,
                mov: Mov::Vuelta,
                segundos: 5.0,
                limite: 0,
                fuera: HashSet::new(),
                tanda: HashSet::new(),
                tanda_de: None,
                tanda_shiny: false,
                tanda_trajes: false,
                tam: 0,
                escala: 2,
                jpg: false,
                va: None,
            },
            id: None,
            nombre: None,
            guardada: 0,
            toca_guardar: None,
            lista: vec![],
            fotos_escena: HashMap::new(),
            foto_de: None,
            fotos_hechas: 0,
            falta_foto: false,
            renombra: None,
            prefs,
        };
        let ultima = a.prefs.ultima.clone();
        if ultima.is_none_or(|i| a.abre_escena(&i).is_err()) {
            a.primero();
        }
        a.mira_modelos();
        if al_dia::instalada() {
            a.obrero.busca_version();
        }
        a
    }
    /// Siempre los últimos: se mira cada vez que se abre.
    fn mira_modelos(&mut self) {
        if let Some(m) = &self.modelos {
            self.obrero.al_dia(m.clone(), self.version.clone());
            self.bajando = (!self.hay_modelos).then_some(0.0);
        }
    }
    fn llegan_modelos(&mut self, r: Result<Option<(Paquete, Indice)>, String>) {
        self.bajando = None;
        let (p, indice) = match r {
            Ok(Some(x)) => x,
            Ok(None) => return,
            // (si ya hay unos, se sigue con ellos: sin internet también se hacen fotos)
            Err(e) if !self.hay_modelos => {
                return self.avisa_con(
                    format!("No se han podido bajar los modelos de Cobblemon: {e}. La primera vez hace falta internet."),
                    true,
                    Some(("Reintentar", Accion::BajaModelos)),
                );
            }
            Err(_) => return,
        };
        let version = p.version.clone();
        let primera = !std::mem::replace(&mut self.hay_modelos, true);
        self.catalogo = nombres::catalogo(&indice);
        self.novedades = p.novedades();
        self.en_novedades &= !self.novedades.is_empty();
        let n = self.catalogo.len();
        self.obrero.usa(EnUso { biblioteca: Arc::new(Biblioteca::nueva(indice, Almacen::Paquete(p))), version: version.clone() });
        if let Some(m) = &self.modelos {
            self.datos.limpia(m, &version);
        }
        self.version = Some(version);
        self.iconos.clear();
        self.pedidos.clear();
        self.trayendo.clear();
        self.ausentes.clear();
        self.skins.clear();
        self.pintada = None;
        self.tira = Tira::default();
        self.encuentra();
        if let Some(k) = self.poniendo.as_ref().map(|p| p.clave.clone()) {
            self.trae(k);
        }
        if !primera {
            let ver = self.por_ver().then_some(("Ver novedades", Accion::Novedades));
            self.avisa_con(format!("Cobblemon ha cambiado sus modelos: ya tienes los nuevos ({n})."), false, ver);
        }
    }
    fn version_en_uso(&self) -> &str {
        self.version.as_deref().unwrap_or(SIN_VERSION)
    }
    /// Pide un Pokémon, si no está pedido. Sin modelos todavía, espera a que lleguen.
    fn trae(&mut self, k: Clave) {
        if self.hay_modelos && self.trayendo.insert(k.clone()) {
            self.obrero.trae(k);
        }
    }
    /// La primera vez que se abre la app, algo en escena. (Una escena nueva empieza vacía.)
    fn primero(&mut self) {
        if let Some(f) = self.catalogo.iter().find(|f| f.nombre == "Charizard").map(|f| f.fuente.clone()) {
            self.pon(f, false, true);
        }
    }

    pub fn avisa(&mut self, texto: impl Into<String>, mal: bool) {
        self.avisa_con(texto, mal, None);
    }
    fn avisa_con(&mut self, texto: impl Into<String>, mal: bool, accion: Option<(&'static str, Accion)>) {
        let s = if accion.is_some() {
            12
        } else if mal {
            7
        } else {
            4
        };
        let texto = texto.into();
        // (de los que llevan el mismo botón, el último: tres fotos seguidas no tapan la cuarta)
        self.avisos.retain(|a| a.texto != texto && accion.as_ref().is_none_or(|n| a.accion.as_ref().is_none_or(|x| x.0 != n.0)));
        self.avisos.push(Aviso { texto, mal, accion, hasta: Instant::now() + Duration::from_secs(s) });
        if self.avisos.len() > 3 {
            self.avisos.remove(0);
        }
    }

    // ---------------------------------------------------------------- quién hay
    /// El actor elegido, o el primero.
    fn elegido(&self) -> Option<&Actor> {
        let e = self.h.estado();
        e.actores.iter().find(|a| Some(a.id) == e.elegido).or(e.actores.first())
    }
    /// Cambia el actor elegido.
    fn con_elegido(&mut self, etiqueta: &str, junta: Option<&'static str>, f: impl FnOnce(&mut Actor)) {
        let Some(id) = self.elegido().map(|a| a.id) else { return };
        self.h.cambia(etiqueta, junta, |e| {
            if let Some(a) = e.actores.iter_mut().find(|a| a.id == id) {
                f(a);
            }
        });
    }
    fn figura(&self) -> Option<&Figura> {
        let id = self.elegido()?.id;
        self.figuras.iter().find(|f| f.actor.id == id)
    }
    fn ficha(&self, f: &Origen) -> Ficha {
        self.catalogo.iter().find(|x| x.fuente == *f).cloned().unwrap_or_else(|| nombres::de_fuente(f))
    }
    /// Qué hay que tener abierto para pintar a este actor. (Alguna skin tiene otro modelo para su shiny.)
    fn clave(&self, a: &Actor) -> Clave {
        let aparte = a.shiny && self.skins.get(&(a.fuente.clone(), false)).is_some_and(|s| s.shiny_aparte);
        (a.fuente.clone(), aparte)
    }

    // ---------------------------------------------------------------- poner Pokémon
    /// Primero se trae; si falla, la escena ni se entera. Gana el último clic.
    pub fn pon(&mut self, f: Origen, junto: bool, callado: bool) {
        if self.guardar.va.is_some() {
            return;
        }
        let clave = (f, false);
        // (lo de una carpeta se relee: puede haber cambiado en Blockbench)
        let sabida = matches!(clave.0, Origen::Cobblemon { .. }) && self.skins.contains_key(&clave);
        if !sabida {
            self.trae(clave.clone());
        }
        self.poniendo = Some(Poner { clave, junto, callado, desde: Instant::now() });
        if sabida {
            self.acaba_de_poner();
        }
    }
    fn acaba_de_poner(&mut self) {
        let Some(p) = self.poniendo.take() else { return };
        let Some(s) = self.skins.get(&p.clave).cloned() else { return };
        let ficha = self.ficha(&p.clave.0);
        let medida = Medida::de(&self.figuras);
        // lo que ocupa a lo ancho, para no meter un Pokémon dentro de otro
        let ancho = s.modelo.cubos.iter().flat_map(|c| [c.min[0].abs(), c.max[0].abs()]).fold(4.0f32, f32::max).min(60.0) as f64 + 3.0;
        let pone = |e: &mut Escena| {
            let id = e.actores.iter().map(|a| a.id + 1).max().unwrap_or(1);
            let mut a = Actor { animado: true, shiny: s.solo_shiny, ..Actor::nuevo(id, p.clave.0.clone()) };
            let i = e.actores.iter().position(|x| Some(x.id) == e.elegido).unwrap_or(0);
            if p.junto && !e.actores.is_empty() {
                a.x = if e.actores.len() % 2 == 1 { medida.max.x + ancho } else { medida.min.x - ancho }.round();
                e.actores.push(a);
            } else if let Some(x) = e.actores.get_mut(i) {
                (a.x, a.z) = (x.x, x.z);
                *x = a;
            } else {
                e.actores.push(a);
            }
            e.elegido = Some(id);
            (e.camara, e.a_mano) = (None, false);
        };
        if p.callado {
            self.h.anota(pone);
        } else {
            self.h.cambia(&format!("{} a {}", if p.junto { "añadir" } else { "poner" }, ficha.entero()), None, pone);
        }
        for a in &s.avisos {
            match *a {
                "textura-rota" => self.avisa(format!("La textura de {} no se puede leer: va sin ella.", ficha.entero()), true),
                "poser-roto" => self.avisa(format!("El archivo de posturas de {} está mal escrito: va con las de Cobblemon.", ficha.entero()), false),
                "mallas" => self.avisa(format!("{} lleva mallas, que Cobblemon no tiene: solo se ven sus cubos.", ficha.entero()), false),
                "sin-textura" => self.avisa(format!("{} no trae textura: se ve en gris.", ficha.entero()), false),
                _ => {}
            }
        }
    }

    /// Abre una carpeta de skins o un pack. `false`: no hay nada en ella.
    pub fn abre_carpeta(&mut self, p: &Path) -> bool {
        // (vale la carpeta del pack o la que lo tiene dentro)
        for d in ["", "pack", "resourcepack"] {
            let raiz = if d.is_empty() { p.to_path_buf() } else { p.join(d) };
            let c = Carpeta::nueva(&raiz);
            let mut v: Vec<Ficha> =
                lector::skin::aspectos(&c).into_iter().map(|(especie, aspecto)| nombres::de_fuente(&Origen::Pack { raiz: raiz.clone(), especie, aspecto })).collect();
            v.extend(lector::skin::sueltos(&c).into_iter().map(|rel| nombres::de_fuente(&Origen::Suelto { raiz: raiz.clone(), rel })));
            if v.is_empty() {
                continue;
            }
            self.busca_ausentes();
            self.iconos.retain(|o, _| !v.iter().any(|f| f.fuente == *o));
            self.de_carpeta = v;
            self.carpeta = Some(p.to_path_buf());
            self.en_novedades = false;
            self.prefs.carpetas.retain(|x| x != p);
            self.prefs.carpetas.insert(0, p.to_path_buf());
            self.prefs.carpetas.truncate(8);
            self.datos.guarda_preferencias(&self.prefs);
            self.busca.clear();
            self.encuentra();
            return true;
        }
        self.avisa(format!("En «{}» no hay skins ni modelos de Cobblemon. Elige la que tiene «assets» dentro, o una con archivos .bbmodel.", nombre_carpeta(p)), true);
        false
    }
    fn quita_carpeta(&mut self, p: &Path) {
        self.prefs.carpetas.retain(|x| x != p);
        self.datos.guarda_preferencias(&self.prefs);
        if self.carpeta.as_deref() == Some(p) {
            self.ve_a_cobblemon();
        }
    }
    fn ve_a_cobblemon(&mut self) {
        self.carpeta = None;
        self.en_novedades = false;
        self.busca.clear();
        self.encuentra();
    }
    fn ve_a_novedades(&mut self) {
        self.ve_a_cobblemon();
        self.en_novedades = true;
        self.encuentra();
        if self.por_ver() {
            self.prefs.novedades = self.lo_ultimo();
            self.datos.guarda_preferencias(&self.prefs);
        }
    }
    /// Cuáles son las últimas novedades: el día y cuántas (el mismo día puede haber más).
    fn lo_ultimo(&self) -> Option<String> {
        self.novedades.first().map(|d| format!("{} {}", d.fecha, d.cambios.len()))
    }
    /// Hay novedades que no se han mirado.
    fn por_ver(&self) -> bool {
        let x = self.lo_ultimo();
        x.is_some() && x != self.prefs.novedades
    }
    fn fichas(&self) -> &[Ficha] {
        if self.carpeta.is_some() { &self.de_carpeta } else { &self.catalogo }
    }
    fn encuentra(&mut self) {
        if self.en_novedades {
            self.dias = nombres::novedades(&self.catalogo, &self.novedades, self.filtro, &self.busca);
            let mut ya = HashSet::new();
            self.encontrados = self.dias.iter().flat_map(|d| &d.1).map(|x| x.0).filter(|i| ya.insert(*i)).collect();
        } else {
            self.dias.clear();
            self.encontrados = nombres::encuentra(self.fichas(), &self.busca);
        }
    }
    /// Un modelo suelto: se copia a la carpeta de la app con lo que se llame como él, y así la escena no lo pierde.
    pub fn abre_modelo(&mut self, p: &Path) {
        let hace = || -> Result<Origen, String> {
            let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let base = lector::skin::nombre_de(n);
            if base == n {
                return Err("hace falta el modelo: un archivo .bbmodel o .geo.json".into());
            }
            let raiz = self.datos.raiz.join("sueltos").join(format!("{base}_{}", ahora()));
            vigia::copia(p, &raiz)?;
            Ok(Origen::Suelto { raiz, rel: n.into() })
        };
        match hace() {
            Ok(o) => self.pon(o, false, false),
            Err(e) => self.avisa(format!("No se pudo abrir ese archivo: {e}."), true),
        }
    }

    // ---------------------------------------------------------------- lo que llega de los otros hilos
    fn recibe(&mut self, ctx: &egui::Context) {
        while let Ok(h) = self.obrero.llega.try_recv() {
            self.pulso.pendientes.fetch_sub(1, Relaxed);
            if matches!(h, Hecho::Elegido(..)) {
                self.preguntando = false;
            }
            match h {
                Hecho::Version(n) => {
                    self.avisa_con(format!("Hay una versión nueva de Cobblemon Studio: la {}.", n.version), false, Some(("Actualizar", Accion::Actualiza)));
                    self.nueva = Some(n);
                }
                Hecho::AvanceModelos(x) => self.bajando = Some(x),
                Hecho::Modelos(r) => self.llegan_modelos(*r),
                Hecho::Skin(_, v, _) | Hecho::Icono(_, v, _) if v != self.version_en_uso() => {}
                Hecho::Skin(k, _, r) => {
                    self.trayendo.remove(&k);
                    let suya = self.poniendo.as_ref().is_some_and(|p| p.clave == k);
                    match r {
                        Ok(s) => {
                            self.ausentes.remove(&k);
                            let archivos = s.archivos();
                            if !archivos.is_empty() {
                                self.obrero.vigila(k.clone(), archivos, false);
                            }
                            if self.releyendo.remove(&k) {
                                self.avisa(format!("{} ha cambiado: ya se ve como está ahora.", self.ficha(&k.0).corto()), false);
                                // (las miniaturas también, sin vaciarlas mientras)
                                self.tira.clave.push('*');
                                self.falta_foto = self.id.is_some();
                            }
                            self.skins.insert(k, s);
                            self.pintada = None;
                            if suya {
                                self.acaba_de_poner();
                            }
                        }
                        // (a medio guardar, o roto: se sigue viendo lo que había hasta que se arregle)
                        Err(_) if self.releyendo.remove(&k) && self.skins.contains_key(&k) => {
                            self.obrero.vigila(k.clone(), self.skins[&k].archivos(), true);
                            let n = self.ficha(&k.0).corto();
                            self.avisa(format!("{n} ha cambiado, pero todavía no se puede leer. Se ve como estaba."), true);
                            if suya {
                                self.acaba_de_poner();
                            }
                        }
                        Err(e) => self.no_llega(k, suya, &e),
                    }
                }
                Hecho::Cambia(k) => self.relee(k),
                Hecho::Mini { tanda: 0, cual, imagen } => {
                    // (la foto de la escena guardada)
                    if let Some((_, id)) = self.foto_de.take_if(|f| f.0 == cual) {
                        // (si la acaban de borrar, escribirla la resucitaría a medias)
                        if self.datos.hay_escena(&id) {
                            let _ = obrero::guarda_imagen(&self.datos.foto_escena(&id), &imagen);
                        }
                        self.fotos_escena.insert(id, (ahora(), textura(ctx, "escena", &imagen)));
                    }
                }
                Hecho::Mini { tanda, cual, imagen } => {
                    if tanda == self.tira.tanda
                        && let Some(f) = self.tira.fotos.get_mut(cual)
                    {
                        *f = Some(textura(ctx, "mini", &imagen));
                    }
                }
                Hecho::Icono(o, _, r) => {
                    let i = r.map_or_else(|_| Icono::Mal(Instant::now()), |i| Icono::Hecho(textura(ctx, "icono", &i)));
                    self.iconos.insert(o, i);
                }
                Hecho::Avance(x) => self.guardar.va = self.guardar.va.map(|_| x),
                Hecho::Foto(r) => {
                    self.guardar.va = None;
                    // (si se quería cerrar, ahora; salvo que haya fallado: eso hay que verlo)
                    if std::mem::take(&mut self.cerrando) && r.as_ref().err().is_none_or(|e| e == "cancelado") {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    match r {
                        Ok(l) => {
                            let p = l.archivo;
                            if let Some((van, de)) = l.tomas {
                                let t = if van < de {
                                    format!("Parado. Se han guardado {van} de {de}.")
                                } else {
                                    format!("Guardadas las {van} imágenes en «{}».", p.file_name().unwrap_or_default().to_string_lossy())
                                };
                                let varias = |v: &[String]| v[..v.len().min(4)].join(", ") + &if v.len() > 4 { format!(" y {} más", v.len() - 4) } else { String::new() };
                                let mas = [("No se han podido hacer", &l.fallan), ("Sin textura, en gris", &l.grises)];
                                let t = mas.iter().filter(|x| !x.1.is_empty()).fold(t, |t, (n, v)| format!("{t} {n}: {}.", varias(v)));
                                self.avisa_con(t, !l.fallan.is_empty(), Some(("Abrir carpeta", Accion::AbreCarpeta(p))));
                                continue;
                            }
                            if let Some(b) = l.pesa {
                                self.avisa(
                                    format!(
                                        "El GIF pesa {} MB, más de lo que pedías: no se puede encoger más sin estropearlo. Prueba con menos segundos o un fondo liso.",
                                        (b as f64 / 1e6).round()
                                    ),
                                    true,
                                );
                            }
                            let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                            let d = p.parent().unwrap_or(&p).to_path_buf();
                            self.avisa_con(format!("Guardado: {n}"), false, Some(("Abrir carpeta", Accion::AbreCarpeta(d))));
                        }
                        Err(e) if e == "cancelado" => {}
                        Err(e) => self.avisa(format!("No se ha guardado: {e}"), true),
                    }
                }
                Hecho::Elegido(_, None) => self.preguntando = false,
                Hecho::Elegido(Para::Carpeta, Some(p)) => {
                    self.abre_carpeta(&p);
                }
                Hecho::Elegido(Para::Modelo, Some(p)) => self.abre_modelo(&p),
                Hecho::Elegido(Para::Fondo, Some(p)) => self.suma_fondo(&p),
                Hecho::Elegido(Para::Guardar, Some(p)) => self.guarda_en(p),
                Hecho::Elegido(Para::Logo, Some(p)) => self.pon_logo(&p),
            }
        }
    }
    /// Han cambiado los archivos de una skin: si está en escena se vuelve a leer; si no, se olvida.
    fn relee(&mut self, k: Clave) {
        self.iconos.remove(&k.0);
        self.pedidos.clear();
        if self.skins.contains_key(&k) && self.h.estado().actores.iter().any(|a| a.fuente == k.0) {
            self.releyendo.insert(k.clone());
            self.trae(k);
        } else {
            self.skins.remove(&k);
        }
    }
    fn no_llega(&mut self, k: Clave, suya: bool, e: &str) {
        let n = self.ficha(&k.0).entero();
        let e = e.trim_end_matches('.');
        if suya {
            let junto = self.poniendo.take().is_some_and(|p| p.junto);
            return self.avisa_con(format!("No se pudo abrir {n}: {e}"), true, Some(("Reintentar", Accion::Reintentar(k.0, junto))));
        }
        // (la escena no se toca: se pinta sin él, y si vuelve su carpeta, vuelve él)
        self.avisa_con(format!("{n} no está ({e}). Sigue guardado en la escena: vuelve cuando vuelva su carpeta."), true, Some(("Buscar otra vez", Accion::Busca)));
        self.ausentes.insert(k);
        self.pintada = None;
    }
    fn busca_ausentes(&mut self) {
        if !self.ausentes.is_empty() {
            self.ausentes.clear();
            self.pintada = None;
        }
    }
    /// La escena como se puede pintar: si la imagen del fondo no está, con el que va a juego.
    fn pintable(&self, mut e: Escena) -> Escena {
        if e.fondo.imagen.is_some() && e.fondo.imagen == self.fondo_mal {
            e.fondo = Default::default();
        }
        e
    }
    /// Lo que se mira al volver a la ventana: pueden haber cambiado cosas en las carpetas.
    fn vuelve(&mut self, ctx: &egui::Context) {
        let ya = ctx.input(|i| i.focused);
        if ya && !self.delante {
            self.ritmo.hz = ritmo::hz_de_la_pantalla(); // (puede haberla cambiado)
            self.mios = self.datos.fondos();
            if self.fondo_mal.take().is_some() {
                self.falta_pintar = true;
            }
        }
        self.delante = ya;
    }
    /// Abre un cuadro de Windows, si no hay otro.
    fn pregunta(&mut self, para: Para, f: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        if !std::mem::replace(&mut self.preguntando, true) {
            self.obrero.pregunta(para, f);
        }
    }

    // ---------------------------------------------------------------- del historial a la pantalla
    /// Pone en pantalla la escena de ahora, en cuanto esté todo traído. Mientras tanto sigue la anterior.
    fn sincroniza(&mut self, forma: f64) {
        if self.pintada.as_ref() == Some(self.h.estado()) {
            return;
        }
        let e = self.h.estado().clone();
        let mut faltan = false;
        for a in &e.actores {
            let k = self.clave(a);
            if !self.skins.contains_key(&k) && !self.ausentes.contains(&k) {
                faltan = true;
                self.trae(k);
            }
        }
        if faltan {
            return;
        }
        // (si la shiny es otro modelo, sus ataques pueden ser otros, con sus partículas: el elegido pasa a ser el suyo)
        let cambian: Vec<(u32, String)> = e.actores.iter().filter_map(|a| Some((a.id, self.anim_de_esta(a)?))).collect();
        if !cambian.is_empty() {
            self.h.anota(|e| {
                for (id, n) in cambian {
                    e.actores.iter_mut().filter(|a| a.id == id).for_each(|a| a.anim = Some(n.clone()));
                }
            });
            return self.sincroniza(forma);
        }
        let mut antes = std::mem::take(&mut self.figuras);
        for a in &e.actores {
            let Some(s) = self.skins.get(&self.clave(a)).cloned() else { continue };
            let ya = antes.iter().position(|f| f.actor.id == a.id && Arc::ptr_eq(&f.skin, &s)).map(|i| antes.remove(i));
            let f = match ya {
                Some(f) if f.actor == *a => f,
                Some(mut f) => {
                    // (animado, sigue por donde iba)
                    let t = if a.animado && f.actor.animado && f.actor.anim == a.anim { f.t } else { a.t };
                    f.actor = a.clone();
                    f.lleva(t, a.animado);
                    f
                }
                None => {
                    // (la misma skin, recién releída: sigue por donde iba)
                    let iba = antes.iter().find(|f| f.actor == *a && a.animado).map(|f| f.t);
                    let mut f = Figura::nueva(a.clone(), s);
                    if let Some(t) = iba {
                        f.lleva(t, true);
                    }
                    f
                }
            };
            self.figuras.push(f);
        }
        if e.camara.is_none() {
            let c = Motor::camara(&e, &self.figuras, forma);
            self.h.anota(|e| e.camara = Some(c));
        }
        self.pintada = Some(self.h.estado().clone());
        self.cambio = Instant::now();
        self.falta_pintar = true;
        // (las skins que ya no salen ni se pueden deshacer ocupan memoria: se quedan las últimas)
        if self.skins.len() > 40 {
            let vivas: HashSet<Clave> = e.actores.iter().map(|a| self.clave(a)).collect();
            self.skins.retain(|k, _| vivas.contains(k));
            self.obrero.vigila_solo(|k| vivas.contains(k));
        }
    }

    /// Si lleva un ataque de la otra versión (la normal o la shiny, cuando son modelos distintos), cuál es el de esta.
    fn anim_de_esta(&self, a: &Actor) -> Option<String> {
        let k = self.clave(a);
        let (esta, otra) = (self.skins.get(&k)?, self.skins.get(&(k.0.clone(), !k.1))?);
        poses::la_suya(otra, esta, a.anim.as_ref()?).filter(|n| Some(n) != a.anim.as_ref())
    }

    /// Pinta la vista al tamaño que toca. Da la imagen para la pantalla.
    fn pinta_vista(&mut self, ctx: &egui::Context, w: u32, h: u32) -> Option<TextureId> {
        let forma = w as f64 / h as f64;
        let antes = self.tam_vista.0 as f64 / self.tam_vista.1 as f64;
        if self.tam_vista != (w, h) {
            self.tam_vista = (w, h);
            self.falta_pintar = true;
            if (forma / antes - 1.0).abs() > 0.01 && !self.h.estado().a_mano {
                self.h.anota(|e| e.camara = None); // (la foto tiene otra forma: se encuadra de nuevo)
            }
        }
        self.sincroniza(forma);
        let dt = ctx.input(|i| i.stable_dt).min(0.1) as f64;
        let ahora = Instant::now();
        let anima = self.guardar.va.is_none() && self.figuras.iter().any(|f| f.actor.animado);
        // (la ventana se dibuja también al mover el ratón, y a lo que dé la pantalla: lo que se mueve va a su ritmo)
        let paso = if anima { self.ritmo.toca(ahora, self.delante) } else { None };
        if let Some(paso) = paso {
            for f in self.figuras.iter_mut().filter(|f| f.actor.animado) {
                let t = f.t + paso;
                f.avanza(t);
            }
        }
        if anima {
            ctx.request_repaint_after(self.ritmo.falta(ahora));
        } else {
            self.ritmo.para();
        }
        self.pulso.moviendose.store(anima, Relaxed);
        let cambia = self.falta_pintar || paso.is_some();
        let detalle = if anima { self.ritmo.detalle() } else { 1.0 };
        let (w, h) = ((w as f64 * detalle).round() as u32, (h as f64 * detalle).round() as u32);
        let reposo = Duration::from_millis(140);
        // (quieto un momento, se va afinando hasta ser la foto)
        if cambia || (!anima && self.cambio.elapsed() >= reposo) {
            let e = self.pintable(self.pintada.clone().unwrap_or_default());
            match self.motor.vista(&mut self.vivo, &e, &self.figuras, w, h, cambia) {
                Ok(quedan) => {
                    self.falta_pintar = false;
                    if quedan && !anima {
                        ctx.request_repaint();
                    }
                }
                Err(x) => {
                    self.falta_pintar = e.fondo.imagen.is_some();
                    if self.falta_pintar {
                        self.fondo_mal = e.fondo.imagen;
                        self.avisa(format!("{}. Se ve con el que va a juego; la escena no cambia.", x.trim_end_matches('.')), true);
                        ctx.request_repaint();
                    } else {
                        self.avisa(x, true);
                    }
                }
            }
            if let Some(t) = self.vivo.textura().filter(|t| self.lienzo_de.as_ref() != Some(t)) {
                let v = t.create_view(&Default::default());
                let mut r = self.rs.renderer.write();
                match self.lienzo {
                    Some(id) => r.update_egui_texture_from_wgpu_texture(&self.rs.device, &v, wgpu::FilterMode::Linear, id),
                    None => self.lienzo = Some(r.register_native_texture(&self.rs.device, &v, wgpu::FilterMode::Linear)),
                }
                self.lienzo_de = Some(t.clone());
            }
        }
        if !anima && !self.vivo.acabada() {
            ctx.request_repaint_after(reposo);
        }
        // la interfaz se tiñe del Pokémon
        let meta = Tema::de(Motor::a_juego(self.h.estado(), &self.figuras));
        if !self.figuras.is_empty() && self.tema != meta {
            self.tema = self.tema.hacia(meta, (dt as f32 * 7.0).clamp(0.05, 1.0));
            ctx.request_repaint();
        }
        self.lienzo
    }
    /// ¿Se ve ya la escena de ahora, acabada? (Para las pruebas.)
    pub fn al_dia(&self) -> bool {
        self.poniendo.is_none()
            && self.trayendo.is_empty()
            && self.pintada.as_ref() == Some(self.h.estado())
            && (self.vivo.acabada() || self.figuras.iter().any(|f| f.actor.animado))
    }
    pub fn vista(&self) -> Result<Imagen, String> {
        self.motor.baja_vista(&self.vivo)
    }
    /// Por dónde va cada uno, y llevarlos a otro instante. (Para las pruebas.)
    pub fn instantes(&self) -> Vec<f64> {
        self.figuras.iter().map(|f| f.t).collect()
    }
    pub fn lleva_a(&mut self, t: f64) {
        self.figuras.iter_mut().for_each(|f| f.lleva(t, true));
    }
    /// Cuántos Pokémon se ven. (Para las pruebas.)
    pub fn cuantos(&self) -> usize {
        self.figuras.len()
    }
    /// ¿Están todas las miniaturas del apartado abierto? (Para las pruebas.)
    pub fn tira_lista(&self) -> bool {
        self.tira.cuando.is_none() && !self.tira.fotos.is_empty() && self.items().iter().zip(&self.tira.fotos).all(|(i, f)| *i == Item::Nuevo || f.is_some())
    }

    fn puesta(&self) -> Option<Puesta> {
        let m = Medida::de(&self.figuras);
        Some(Puesta::nueva(self.h.estado().camara.as_ref()?, m.medio(), m.radio()))
    }
    /// Lo que hay bajo un punto de la foto (−1…1, arriba positivo).
    fn toca(&self, x: f64, y: f64) -> Option<Toque> {
        let p = self.puesta()?;
        let r = p.rayo(x, y, self.tam_vista.0 as f64 / self.tam_vista.1 as f64);
        self.figuras.iter().filter_map(|f| f.toca(p.ojo, r)).min_by(|a, b| a.lejos.total_cmp(&b.lejos))
    }

    // ---------------------------------------------------------------- cámara
    fn camara(&mut self, etiqueta: &str, junta: Option<&'static str>, f: impl FnOnce(&mut Camara)) {
        self.h.cambia(etiqueta, junta, |e| {
            if let Some(c) = &mut e.camara {
                f(c);
                e.a_mano = true;
            }
        });
    }
    /// Tras cambiar la pose o la forma: si el usuario no ha movido la cámara, que se encuadre sola.
    fn reencuadra(e: &mut Escena) {
        if !e.a_mano {
            e.camara = None;
        }
    }
    pub fn encuadra(&mut self) {
        if self.figuras.is_empty() {
            return;
        }
        let forma = self.tam_vista.0 as f64 / self.tam_vista.1 as f64;
        let mut n = self.h.estado().clone();
        if let Some(c) = n.camara.take() {
            n.vista = Vista { giro: c.giro, elev: c.elev, fov: c.fov, ..Default::default() };
        }
        // (con la cámara ya puesta: si estaba encuadrada, no hay cambio ni paso que deshacer)
        let c = Motor::camara(&n, &self.figuras, forma);
        self.h.cambia("encuadrar", None, |e| (e.vista, e.camara, e.a_mano) = (n.vista, Some(c), false));
    }
    /// Para o anima. Al parar, cada uno se queda en el instante en que se ve; al animar, sigue desde ahí.
    pub fn reproduce(&mut self) {
        let va = self.h.estado().actores.iter().any(|a| a.animado);
        let ts: HashMap<u32, f64> = self.figuras.iter().map(|f| (f.actor.id, (f.instante() * 1000.0).round() / 1000.0)).collect();
        self.h.cambia(if va { "parar" } else { "animar" }, None, |e| {
            for a in &mut e.actores {
                if a.animado {
                    a.t = ts.get(&a.id).copied().unwrap_or(a.t);
                }
                a.animado = !va;
            }
        });
    }
    fn quita(&mut self, id: u32) {
        let n = self.h.estado().actores.iter().find(|a| a.id == id).map(|a| self.ficha(&a.fuente).entero()).unwrap_or_default();
        self.h.cambia(&format!("quitar a {n}"), None, |e| {
            e.actores.retain(|a| a.id != id);
            if e.elegido == Some(id) {
                e.elegido = e.actores.first().map(|a| a.id);
            }
            App::reencuadra(e);
        });
    }
    fn duplica(&mut self, id: u32) {
        let x = (Medida::de(&self.figuras).max.x + 10.0).round();
        self.h.cambia("duplicar", None, |e| {
            let Some(mut a) = e.actores.iter().find(|a| a.id == id).cloned() else { return };
            a.id = e.actores.iter().map(|a| a.id + 1).max().unwrap_or(1);
            a.x = x;
            e.elegido = Some(a.id);
            e.actores.push(a);
            (e.camara, e.a_mano) = (None, false);
        });
    }
    /// Trae a los de otra escena guardada a la abierta, a la derecha de los que ya hay. Se deshace como todo.
    fn junta_escena(&mut self, g: &Guardada) {
        // con hueco para medio Pokémon de los anchos, que los de la otra aún no se han medido
        let ancho = self.figuras.iter().map(|f| Medida::de(std::slice::from_ref(f))).map(|m| m.max.x - m.min.x).fold(0.0, f64::max);
        let desde = (Medida::de(&self.figuras).max.x + ancho / 2.0 + 4.0).round();
        if self.h.cambia(&format!("juntar con {}", g.titulo()), None, |e| e.junta(&g.estado, desde)) {
            self.avisa(format!("{} está ahora en esta escena. Ctrl+Z lo deshace.", g.titulo()), false);
        }
    }
    pub fn suma_fondo(&mut self, p: &Path) {
        match self.datos.suma_fondo(p) {
            Ok(p) => {
                self.mios = self.datos.fondos();
                self.elige(&Item::Mio(p));
            }
            Err(e) => self.avisa(format!("No se pudo usar esa imagen: {e}."), true),
        }
    }

    // ---------------------------------------------------------------- las tiras de miniaturas
    fn items(&self) -> Vec<Item> {
        match self.abierto {
            Some(Apartado::Pokemon) => self.figura().map_or(vec![], |f| {
                let primero = f.skin.trajes.first().map_or("", |t| t.nombre.as_str());
                let uno = |(i, t): (usize, &lector::skin::Traje)| Item::Traje((i > 0).then(|| t.nombre.clone()), nombres::de_traje(&t.nombre, primero, &f.skin.especie));
                f.skin.trajes.iter().enumerate().map(uno).collect()
            }),
            Some(Apartado::Pose) => self
                .figura()
                .map_or(vec![], |f| poses::poses(&f.skin).into_iter().map(Item::Pose).chain(poses::caras(&f.skin).into_iter().map(|(c, n)| Item::Cara(c, n))).collect()),
            Some(Apartado::Luz) => (0..motor::luz::ESTILOS.len()).map(Item::Luz).collect(),
            Some(Apartado::Fondo) => (0..poses::FONDOS.len()).map(Item::Fondo).chain(self.colores()).chain(self.mios.iter().cloned().map(Item::Mio)).chain([Item::Nuevo]).collect(),
            Some(Apartado::Camara) => {
                let cabeza = self.figura().is_some_and(|f| f.skin.modelo.cabeza().is_some());
                (0..poses::VISTAS.len()).filter(|i| cabeza || !poses::VISTAS[*i].1.cabeza).map(Item::Vista).collect()
            }
            _ => vec![],
        }
    }
    /// Los colores de «Mis fondos», con su nombre: «Degradado mío», «Degradado mío 2»…
    fn colores(&self) -> impl Iterator<Item = Item> {
        let v = &self.prefs.colores;
        v.iter().enumerate().map(|(i, f)| {
            let n = match f.tipo {
                TipoFondo::Degradado => "Degradado mío",
                TipoFondo::Foco => "Foco mío",
                _ => "Color mío",
            };
            let van = v[..=i].iter().filter(|x| x.tipo == f.tipo).count();
            Item::Color(f.clone(), if van > 1 { format!("{n} {van}") } else { n.into() })
        })
    }
    /// Los colores del fondo de ahora, si se han elegido: con los que se ven, también el que no se ha tocado.
    fn color_puesto(&self) -> Option<motor::escena::Fondo> {
        let f = &self.h.estado().fondo;
        let dos = matches!(f.tipo, TipoFondo::Degradado | TipoFondo::Foco);
        (dos || f.tipo == TipoFondo::Liso).then(|| motor::escena::Fondo {
            tipo: f.tipo,
            color: Some(f.color.clone().unwrap_or_else(|| self.a_juego())),
            color2: dos.then(|| f.color2.clone().unwrap_or(poses::BORDE.into())),
            imagen: None,
        })
    }
    fn a_juego(&self) -> String {
        let c = Motor::a_juego(self.h.estado(), &self.figuras);
        format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
    }
    fn nombre_item(i: &Item) -> String {
        match i {
            Item::Traje(_, n) => n.clone(),
            Item::Pose(p) => p.nombre.clone(),
            Item::Cara(_, n) => n.to_string(),
            Item::Luz(i) => motor::luz::ESTILOS[*i].nombre.into(),
            Item::Fondo(i) => poses::FONDOS[*i].0.into(),
            Item::Mio(p) => poses::nombre_fondo(p),
            Item::Color(_, n) => n.clone(),
            Item::Nuevo => "Tu imagen".into(),
            Item::Vista(i) => poses::VISTAS[*i].0.into(),
        }
    }
    fn esta(&self, i: &Item) -> bool {
        let e = self.h.estado();
        let a = self.elegido();
        match i {
            // (uno que ya no está se ve como el de siempre)
            Item::Traje(t, _) => self.figura().is_some_and(|f| f.actor.traje.as_ref().filter(|n| f.skin.trajes.iter().any(|t| t.nombre == **n)) == t.as_ref()),
            Item::Pose(p) => a.is_some_and(|a| a.anim == p.anim && (p.anim.is_some() || (a.postura.as_deref() == Some("battle")) == (p.postura == "battle"))),
            Item::Cara(c, _) => a.is_some_and(|a| a.cara.as_ref() == Some(c)),
            Item::Luz(i) => e.luz.estilo == motor::luz::ESTILOS[*i].id || (e.luz.estilo.is_empty() && *i == 0),
            Item::Fondo(i) => {
                let f = poses::fondo(*i);
                f.tipo == e.fondo.tipo && f.color == e.fondo.color && f.color2 == e.fondo.color2
            }
            Item::Mio(p) => e.fondo.imagen.as_ref() == Some(p),
            Item::Color(c, _) => self.color_puesto().as_ref() == Some(c),
            Item::Nuevo => false,
            Item::Vista(i) => !e.a_mano && (e.vista.giro, e.vista.elev, e.vista.cabeza) == (poses::VISTAS[*i].1.giro, poses::VISTAS[*i].1.elev, poses::VISTAS[*i].1.cabeza),
        }
    }
    /// Lo que cambia en la escena al elegir algo.
    fn aplica(e: &mut Escena, i: &Item) {
        let sel = e.elegido;
        let n = e.actores.iter().position(|a| Some(a.id) == sel).unwrap_or(0);
        match i {
            Item::Traje(t, _) => {
                if let Some(a) = e.actores.get_mut(n) {
                    a.traje = t.clone();
                }
            }
            Item::Pose(p) => {
                if let Some(a) = e.actores.get_mut(n) {
                    (a.postura, a.anim, a.t, a.animado) = (Some(p.postura.into()), p.anim.clone(), p.t, p.bucle);
                    App::reencuadra(e);
                }
            }
            Item::Cara(c, _) => {
                if let Some(a) = e.actores.get_mut(n) {
                    a.cara = if a.cara.as_ref() == Some(c) { None } else { Some(c.clone()) };
                }
            }
            Item::Luz(i) => e.luz = motor::escena::Luz { estilo: motor::luz::ESTILOS[*i].id.into(), ..Default::default() },
            Item::Fondo(i) => e.fondo = poses::fondo(*i),
            Item::Color(c, _) => e.fondo = c.clone(),
            Item::Mio(p) => e.fondo = motor::escena::Fondo { tipo: TipoFondo::Imagen, imagen: Some(p.clone()), ..Default::default() },
            Item::Nuevo => {}
            Item::Vista(i) => (e.vista, e.camara, e.a_mano) = (poses::VISTAS[*i].1, None, false),
        }
    }
    fn elige(&mut self, i: &Item) {
        if *i == Item::Nuevo {
            let pide = || rfd::FileDialog::new().add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"]).pick_file();
            return self.pregunta(Para::Fondo, pide);
        }
        let que = match i {
            Item::Traje(..) => "textura",
            Item::Pose(_) => "pose",
            Item::Cara(..) => "cara",
            Item::Luz(_) => "luz",
            Item::Vista(_) => "vista",
            _ => "fondo",
        };
        self.h.cambia(&format!("{que}: {}", App::nombre_item(i)), None, |e| App::aplica(e, i));
    }
    fn reparto(&self, e: &Escena) -> Option<Reparto> {
        e.actores.iter().filter(|a| !self.ausentes.contains(&self.clave(a))).map(|a| Some((a.clone(), self.skins.get(&self.clave(a))?.clone()))).collect()
    }
    /// Encarga las miniaturas del apartado abierto, si lo que enseñan ha cambiado.
    fn pide_tira(&mut self, ctx: &egui::Context) {
        let Some(ap) = self.abierto.filter(|a| *a != Apartado::Texto) else { return };
        if self.pintada.as_ref() != Some(self.h.estado()) {
            return;
        }
        let items = self.items();
        if items.is_empty() {
            return;
        }
        let mut e = self.h.estado().clone();
        // lo que, si cambia, obliga a rehacerlas (mover la cámara no cambia las poses; parar o animar, nada)
        for a in &mut e.actores {
            a.animado = false;
            if ap == Apartado::Pokemon {
                a.traje = None;
            }
            if ap != Apartado::Pose {
                a.t = if a.anim.is_some() { a.t } else { 0.6 };
            } else {
                (a.t, a.anim, a.postura, a.cara) = (0.0, None, None, None);
            }
        }
        let cam = e.camara.map(|c| (c.giro.round(), c.elev.round()));
        (e.camara, e.vista, e.a_mano, e.forma, e.texto, e.logo) = (None, Default::default(), false, None, Default::default(), None);
        match ap {
            Apartado::Luz => e.luz = Default::default(),
            Apartado::Fondo => e.fondo = Default::default(),
            _ => {}
        }
        let mira = if ap == Apartado::Luz { cam } else { None };
        let clave = format!("{ap:?}{mira:?}{}{}", items.len(), serde_json::to_string(&e).unwrap_or_default());
        let t = &mut self.tira;
        if clave != t.clave {
            let otra = !t.clave.starts_with(&format!("{ap:?}")) || t.fotos.len() != items.len();
            t.clave = clave;
            t.tanda += 1;
            t.cuando = Some(Instant::now() + Duration::from_millis(if otra { 0 } else { 250 }));
            if otra {
                t.fotos = vec![None; items.len()];
            }
        }
        let Some(c) = t.cuando else { return };
        if let Some(falta) = c.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) {
            return ctx.request_repaint_after(falta);
        }
        t.cuando = None;
        let tanda = t.tanda;
        let mut v = Vec::new();
        for (cual, i) in items.iter().enumerate().filter(|x| *x.1 != Item::Nuevo) {
            let mut x = self.h.estado().clone();
            for a in &mut x.actores {
                a.animado = false;
            }
            let mut q = Encuadre::default();
            if let Some((giro, elev)) = mira {
                (q.giro, q.elev) = (giro, elev);
            }
            if matches!(ap, Apartado::Pose | Apartado::Pokemon) {
                // (solo, en su sitio, y con la cara nueva aunque ya la lleve puesta)
                let Some(mut a) = x.actores.iter().find(|a| Some(a.id) == x.elegido).or(x.actores.first()).cloned() else { return };
                (a.x, a.z, a.giro, a.cara) = (0.0, 0.0, 0.0, None);
                x.elegido = Some(a.id);
                x.actores = vec![a];
            }
            App::aplica(&mut x, i);
            match i {
                Item::Cara(..) => q = Encuadre { cabeza: true, giro: -15.0, frac: 0.7, ..q },
                Item::Vista(n) => {
                    let v = &poses::VISTAS[*n].1;
                    q = Encuadre { giro: v.giro, elev: v.elev, cabeza: v.cabeza, frac: if v.cabeza { v.frac } else { 0.84 }, ..q };
                }
                _ => {}
            }
            let Some(reparto) = self.reparto(&x) else { return };
            let x = self.pintable(x);
            v.push(Mini { tanda, cual, escena: x, reparto, encuadre: Some(q), lado: 180 });
        }
        self.obrero.minis(v);
    }

    // ---------------------------------------------------------------- guardar la foto
    /// Lo que medirá.
    fn medida(&self) -> (u32, u32) {
        TAMANOS[self.guardar.tam].1.unwrap_or_else(|| {
            let (w, h) = self.tam_vista;
            // (sin pasarse de lo que cabe)
            let k = (self.guardar.escala as f64).min(16384.0 / w.max(h) as f64);
            ((w as f64 * k).round() as u32, (h as f64 * k).round() as u32)
        })
    }
    fn nombre_archivo(&self) -> String {
        let n = self.elegido().map_or("foto".into(), |a| nombres::llano(&self.ficha(&a.fuente).entero()).replace(' ', "_"));
        match self.guardar.que {
            Que::Foto => format!("{n}.{}", if self.guardar.jpg { "jpg" } else { "png" }),
            Que::Gif => format!("{n}.gif"),
            Que::Video => format!("{n}.mp4"),
            Que::Angulos => format!("{n}_angulos.png"),
            Que::Sesion | Que::Tanda => n,
        }
    }
    fn pide_donde(&mut self) {
        let n = self.nombre_archivo();
        if matches!(self.guardar.que, Que::Sesion | Que::Tanda) {
            return self.pregunta(Para::Guardar, || rfd::FileDialog::new().pick_folder());
        }
        let x = n.rsplit('.').next().unwrap_or("png").to_string();
        let tipo = if x == "mp4" { "Vídeo MP4".to_string() } else { format!("Imagen {}", x.to_uppercase()) };
        self.pregunta(Para::Guardar, move || rfd::FileDialog::new().set_file_name(n).add_filter(tipo, &[x]).save_file());
    }
    /// El tamaño de lo que se mueve, con la forma de la foto y medidas pares (un vídeo no las admite de otra manera).
    fn medida_movil(&self, mayor: f64) -> (u32, u32) {
        let f = self.h.estado().forma.unwrap_or(self.tam_vista.0 as f64 / self.tam_vista.1 as f64);
        let (w, h) = if f >= 1.0 { (mayor, mayor / f) } else { (mayor * f, mayor) };
        let par = |x: f64| ((x / 2.0).round() as u32).max(1) * 2;
        (par(w), par(h))
    }
    /// Lo que va a durar lo que se grabe, según la animación del elegido.
    fn duracion(&self) -> f64 {
        let (pide, anima) = (self.guardar.segundos, self.guardar.mov == Mov::Nada);
        let vale = |a: &Actor| a.animado || (anima && a.anim.is_some());
        let sel = self.elegido().map(|a| a.id);
        let f = self.figuras.iter().find(|f| Some(f.actor.id) == sel && vale(&f.actor)).or(self.figuras.iter().find(|f| vale(&f.actor)));
        let (l, entera) = f.map_or((0.0, false), |f| {
            let dura = |n: &str| f.skin.clip(n).map_or(0.0, |c| c.dura);
            match &f.actor.anim {
                Some(n) => (dura(n), f.skin.clip(n).is_some_and(|c| !c.bucle)),
                None => (motor::posa::postura(&f.skin, &f.actor).map_or(0.0, |p| p.clips.iter().map(|c| dura(c)).fold(0.0, f64::max)), false),
            }
        });
        graba::cuanto(pide, l, entera)
    }
    /// Lo que se enseña de una skin; solo lo que el Pokémon tiene.
    fn tomas(&self) -> Vec<Toma> {
        let Some(f) = self.figura() else { return vec![] };
        let ps = poses::poses(&f.skin);
        let p = |n: &str| ps.iter().find(|p| p.nombre == n).cloned();
        let enc = |giro, elev, frac| Encuadre { giro, elev, frac, ..Default::default() };
        let cara = |frac| Encuadre { cabeza: true, ..enc(-15.0, 4.0, frac) };
        let cabeza = f.skin.modelo.cabeza().is_some();
        // (cada una, lo que dure su animación)
        let largo = |p: &poses::Pose| {
            let d = p.anim.as_deref().and_then(|a| f.skin.clip(a)).map_or(0.0, |c| c.dura);
            Some((Mov::Nada, if d > 0.2 { d.min(12.0) } else { 4.0 }))
        };
        let mut v: Vec<Toma> = Vec::new();
        let mut pon = |nombre: &str, pose: Option<poses::Pose>, encuadre: Encuadre, gif: &dyn Fn(&poses::Pose) -> Option<(Mov, f64)>| {
            if let Some(pose) = pose {
                let gif = gif(&pose);
                v.push(Toma { nombre: nombre.into(), shiny: nombre == "Shiny", encuadre, gif, pose });
            }
        };
        let (pie, normal) = (ps.first().cloned(), enc(-32.0, 6.0, 0.86));
        pon("Portada", pie.clone(), normal, &|_| None);
        pon("Combate", p("Combate"), enc(-35.0, 4.0, 0.86), &|_| None);
        pon("Ataque", p("Ataque"), enc(-35.0, 2.0, 0.84), &|_| None);
        pon("De espaldas", pie.clone(), enc(150.0, 8.0, 0.84), &|_| None);
        pon("Cabeza", pie.clone().filter(|_| cabeza), cara(0.64), &|_| None);
        pon("Shiny", pie.clone().filter(|_| f.skin.shiny.is_some() || f.skin.shiny_aparte), normal, &|_| None);
        pon("Vuelta", pie, normal, &|_| Some((Mov::Vuelta, 6.0)));
        pon("Combate en movimiento", p("Combate"), normal, &|_| Some((Mov::Mece, 4.0)));
        for n in ["Ataque", "Ataque especial", "Estado"] {
            pon(&format!("{n} en movimiento"), p(n), normal, &largo);
        }
        pon("Grito", p("Grito"), if cabeza { cara(0.5) } else { normal }, &largo);
        v
    }
    /// Al cambiar de lista, la tanda empieza de nuevo: de una carpeta, todas; de Cobblemon, la que está puesta.
    fn prepara_tanda(&mut self) {
        if self.guardar.tanda_de.as_ref() != Some(&self.carpeta) {
            let todas = || self.de_carpeta.iter().map(|f| f.fuente.clone()).collect();
            self.guardar.tanda = if self.carpeta.is_some() { todas() } else { self.elegido().map(|a| a.fuente.clone()).into_iter().collect() };
            self.guardar.tanda_de = Some(self.carpeta.clone());
        }
    }
    /// Guarda lo elegido en ese archivo (o, la sesión, en esa carpeta).
    pub fn guarda_en(&mut self, archivo: PathBuf) {
        if self.guardar.va.is_some() || self.figuras.is_empty() {
            return;
        }
        let mut e = self.pintable(self.h.estado().clone());
        for a in &mut e.actores {
            if let Some(f) = self.figuras.iter().find(|f| f.actor.id == a.id) {
                a.t = f.t;
            }
        }
        let g = &self.guardar;
        let (_, lado, limite) = LIMITES[g.limite];
        let segundos = self.duracion();
        let (trabajo, (ancho, alto)) = match g.que {
            Que::Foto => (Trabajo::Foto, self.medida()),
            Que::Gif => (Trabajo::Gif { mov: g.mov, segundos, limite }, self.medida_movil(lado as f64)),
            Que::Video => (Trabajo::Video { mov: g.mov, segundos }, self.medida_movil(1280.0)),
            Que::Angulos => (Trabajo::Angulos, (0, 0)),
            Que::Tanda => {
                let cuales: Vec<Ficha> = self.fichas().iter().filter(|f| g.tanda.contains(&f.fuente)).cloned().collect();
                let Some(ahora) = self.elegido().map(|a| self.ficha(&a.fuente)).filter(|_| !cuales.is_empty()) else {
                    return self.avisa("Marca al menos una skin.", false);
                };
                (Trabajo::Tanda(Tanda { cuales, ahora, shiny: g.tanda_shiny, trajes: g.tanda_trajes, jpg: g.jpg }), self.medida())
            }
            Que::Sesion => {
                let tomas: Vec<Toma> = self.tomas().into_iter().filter(|t| !g.fuera.contains(&t.nombre)).collect();
                if tomas.is_empty() {
                    return self.avisa("Elige al menos una toma.", false);
                }
                // (otra sesión en la misma carpeta no pisa la de antes)
                let hay: Vec<String> = std::fs::read_dir(&archivo).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
                let n = self.nombre_archivo();
                let libre = |b: &String| !hay.iter().any(|h| h.strip_prefix(b.as_str()).is_some_and(|r| r.starts_with("_0") || r.starts_with("_1")));
                let base = (1..).map(|i| if i == 1 { n.clone() } else { format!("{n}_sesion{i}") }).find(libre).unwrap();
                (Trabajo::Sesion { tomas, base, limite }, (0, 0))
            }
        };
        // (ni un JPG ni un vídeo pueden ir sin fondo)
        if e.fondo.tipo == TipoFondo::Transparente && (g.que == Que::Video || (matches!(g.que, Que::Foto | Que::Tanda) && g.jpg)) {
            e.fondo = Default::default();
        }
        let Some(reparto) = self.reparto(&e) else { return };
        self.guardar.va = Some(0.0);
        self.obrero.foto(Encargo { escena: e, reparto, ancho, alto, archivo, trabajo });
    }

    // ---------------------------------------------------------------- escenas
    /// Se guarda sola, un momento después del último cambio.
    /// `false`: hay algo sin guardar.
    fn autoguarda(&mut self, ctx: &egui::Context, ya: bool) -> bool {
        self.pide_foto_escena();
        if self.h.version == self.guardada {
            return true;
        }
        let cuando = *self.toca_guardar.get_or_insert_with(|| Instant::now() + Duration::from_millis(800));
        if !ya && let Some(falta) = cuando.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()) {
            ctx.request_repaint_after(falta);
            return false;
        }
        self.toca_guardar = None;
        let id = self.id.get_or_insert_with(|| self.datos.id_nuevo()).clone();
        let auto = self.elegido().map(|a| self.ficha(&a.fuente).entero()).unwrap_or_default();
        let g = Guardada { id: id.clone(), nombre: self.nombre.clone(), auto, fecha: ahora(), estado: self.h.estado().clone() };
        match self.datos.guarda_escena(&g) {
            Ok(()) => {
                self.guardada = self.h.version;
                if self.prefs.ultima.as_ref() != Some(&id) {
                    self.prefs.ultima = Some(id.clone());
                    self.datos.guarda_preferencias(&self.prefs);
                }
                self.falta_foto = true;
                self.no_guarda = false;
                self.lee_lista();
                true
            }
            Err(e) => {
                // (se sigue intentando, y se dice una vez)
                let luego = Duration::from_secs(15);
                self.toca_guardar = Some(Instant::now() + luego);
                ctx.request_repaint_after(luego);
                if !std::mem::replace(&mut self.no_guarda, true) {
                    self.avisa(format!("La escena no se ha podido guardar: {e}. Lo sigo intentando."), true);
                }
                false
            }
        }
    }
    fn lee_lista(&mut self) {
        (self.lista, self.borradas, self.rotas) = (self.datos.escenas(), self.datos.borradas(), self.datos.rotas());
    }
    /// A otra escena (sin nombre, a una nueva), con la de ahora guardada antes.
    fn cambia_escena(&mut self, ctx: &egui::Context, id: Option<String>, aunque: bool) {
        if !self.autoguarda(ctx, true) && !aunque {
            return self.avisa_con(
                "Lo último que has hecho en esta escena no se ha podido guardar. Si cambias, se pierde.",
                true,
                Some(("Cambiar igualmente", Accion::Cambia(id))),
            );
        }
        match id {
            None => self.escena_nueva(),
            Some(i) => {
                if let Err(e) = self.abre_escena(&i) {
                    self.avisa(format!("No se pudo abrir la escena: {e}"), true);
                }
            }
        }
    }
    /// La foto de la escena abierta, si le falta, en cuanto se vea.
    fn pide_foto_escena(&mut self) {
        if !self.falta_foto || self.pintada.as_ref() != Some(self.h.estado()) {
            return;
        }
        let (Some(id), Some(reparto)) = (self.id.clone(), self.reparto(self.h.estado())) else { return };
        self.falta_foto = false;
        self.fotos_hechas += 1;
        self.foto_de = Some((self.fotos_hechas, id));
        self.obrero.mini_suelta(Mini {
            tanda: 0,
            cual: self.fotos_hechas,
            escena: self.pintable(self.h.estado().clone()),
            reparto,
            encuadre: Some(Encuadre::default()),
            lado: 160,
        });
    }
    fn abre_escena(&mut self, id: &str) -> Result<(), String> {
        let g = self.datos.abre_escena(id)?;
        self.h.carga(g.estado);
        self.guardada = self.h.version;
        (self.id, self.nombre, self.poniendo, self.toca_guardar) = (Some(g.id), g.nombre, None, None);
        (self.fondo_mal, self.no_guarda) = (None, false);
        self.ausentes.clear();
        // (si se cerró la app sin darle tiempo a hacerla)
        self.falta_foto = !self.datos.foto_escena(id).exists();
        self.prefs.ultima = self.id.clone();
        self.datos.guarda_preferencias(&self.prefs);
        Ok(())
    }
    fn escena_nueva(&mut self) {
        self.h.carga(Escena::default());
        self.guardada = self.h.version;
        (self.id, self.nombre, self.falta_foto, self.toca_guardar, self.no_guarda) = (None, None, false, None, false);
        // (vacía: con un Charizard puesto parecía que se había colado en la escena)
        self.poniendo = None;
    }
    fn borra_escena(&mut self, id: &str) {
        if let Err(e) = self.datos.borra_escena(id) {
            return self.avisa(format!("No se pudo borrar: {e}"), true);
        }
        self.lee_lista();
        if self.id.as_deref() == Some(id) {
            self.guardada = self.h.version;
            let otra = self.lista.first().map(|g| g.id.clone());
            if otra.is_none_or(|i| self.abre_escena(&i).is_err()) {
                self.escena_nueva();
            }
        }
        self.avisa_con("Escena borrada.", false, Some(("Recuperarla", Accion::Recupera(id.into()))));
    }
    fn renombra(&mut self, id: &str, n: &str) {
        let n = n.trim().to_string();
        if n.is_empty() {
            return;
        }
        if self.id.as_deref() == Some(id) {
            self.nombre = Some(n.clone());
        }
        let r = self.datos.abre_escena(id).and_then(|mut g| {
            g.nombre = Some(n);
            self.datos.guarda_escena(&g)
        });
        if let Err(e) = r {
            self.avisa(format!("No se pudo cambiar el nombre: {e}"), true);
        }
        self.lee_lista();
    }
    /// Lo último que hace la app al cerrarse.
    pub fn cierra(&mut self) {
        let ctx = egui::Context::default();
        self.autoguarda(&ctx, true);
    }

    /// Guarda lo que haya, lanza el instalador y se cierra; él la vuelve a abrir.
    fn actualiza(&mut self, ctx: &egui::Context) {
        if self.guardar.va.is_some() {
            return self.avisa("Espera a que acabe de guardar.", false);
        }
        let Some(n) = self.nueva.take() else { return };
        match al_dia::instala(&n, true) {
            Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => {
                self.avisa(format!("No se ha podido actualizar: {e}"), true);
                self.nueva = Some(n);
            }
        }
    }
    fn hace(&mut self, ctx: &egui::Context, a: Accion) {
        match a {
            Accion::Actualiza => self.actualiza(ctx),
            Accion::BajaModelos => self.mira_modelos(),
            Accion::Novedades => {
                self.abierto = Some(Apartado::Pokemon);
                self.ve_a_novedades();
            }
            Accion::Reintentar(o, junto) => self.pon(o, junto, false),
            Accion::AbreCarpeta(p) => {
                let _ = std::process::Command::new("explorer").arg(p).spawn();
            }
            Accion::Busca => self.busca_ausentes(),
            Accion::Cambia(id) => self.cambia_escena(ctx, id, true),
            Accion::CierraYa => self.obrero.cancela_foto(),
            Accion::RecuperaFondo(de, a) => {
                if let Err(e) = std::fs::rename(&de, &a) {
                    self.avisa(format!("No se pudo recuperar: {e}"), true);
                }
                self.mios = self.datos.fondos();
                (self.fondo_mal, self.falta_pintar) = (None, true);
            }
            Accion::RecuperaColor(i, f) => {
                let v = &mut self.prefs.colores;
                v.insert(i.min(v.len()), f);
                self.datos.guarda_preferencias(&self.prefs);
            }
            Accion::Recupera(id) => {
                if let Err(e) = self.datos.recupera_escena(&id) {
                    self.avisa(format!("No se pudo recuperar: {e}"), true);
                }
                self.lee_lista();
            }
        }
    }
}

/// El tamaño con que se abre, y si debe abrirse entera: en un portátil con la pantalla ampliada no caben 900 puntos de alto.
pub fn tamano_inicial((w, h): (f32, f32)) -> (f32, f32, bool) {
    const BARRA: f32 = 34.0; // (la del título)
    if w < 700.0 || h < 400.0 {
        return (1440.0, 900.0, false); // (no se sabe)
    }
    (1440.0f32.min(w - 16.0), 900.0f32.min(h - BARRA - 8.0), w < 1300.0 || h < 760.0)
}

/// «pack» no dice nada: mejor la carpeta de la skin.
fn nombre_carpeta(p: &Path) -> String {
    let soso = |n: &str| ["pack", "resourcepack", "assets"].contains(&n.to_lowercase().as_str());
    let ns: Vec<String> = p.components().filter_map(|c| Some(c.as_os_str().to_str()?.to_string())).collect();
    ns.iter().rev().find(|n| !soso(n)).or(ns.last()).cloned().unwrap_or_default()
}

/// La app en su ventana de verdad.
pub struct Ventana(pub App);
impl eframe::App for Ventana {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.0.pulso.pasadas.fetch_add(1, Relaxed);
        // (cerrar mientras se guarda tiraría la foto o el vídeo a medias)
        if ui.input(|i| i.viewport().close_requested()) && self.0.guardar.va.is_some() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.0.cerrando = true;
            self.0.avisa_con("Se está guardando: me cierro en cuanto acabe.", false, Some(("Dejarlo y cerrar", Accion::CierraYa)));
        }
        self.0.ui(ui);
    }
    /// Aunque Windows no deje dibujar (tapada, minimizada), lo que llega de los otros hilos se atiende.
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.0.recibe(ctx);
    }
    fn on_exit(&mut self) {
        self.0.cierra();
        // (a quien no le dio a «Actualizar», al cerrar)
        if let Some(n) = self.0.nueva.take() {
            let _ = al_dia::instala(&n, false);
        }
    }
}
