//! Una skin lista para pintar: modelo, texturas, capas, animaciones y posturas. Sale de un pack (como la lee Cobblemon:
//! resolver → modelo y capas, poser → posturas), de los modelos de Cobblemon o de archivos sueltos.
use crate::anim::Clip;
use crate::blockbench;
use crate::fuente::{Album, Almacen, Carpeta, Estado, Imagen};
use crate::geo::Modelo;
use crate::indice::{CapaIndice, Entrada, Indice, PoseIndice, PosesIndice};
use crate::molang::{Entorno, Tabla, compila};
use crate::{Res, json, numero, ruta, sin_espacio, trio};
use regex_lite::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};

/// De dónde sale un Pokémon. Es lo que se guarda en una escena.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "lowercase")]
pub enum Origen {
    Cobblemon {
        geo: String,
        #[serde(default)]
        nombre: String,
    },
    Pack {
        raiz: PathBuf,
        especie: String,
        #[serde(default)]
        aspecto: String,
    },
    Suelto {
        raiz: PathBuf,
        rel: String,
    },
}

/// Una textura fija o animada.
#[derive(Debug, Clone, PartialEq)]
pub struct Serie {
    pub fps: f64,
    /// Se queda en el último en vez de volver a empezar.
    pub una: bool,
    pub fotogramas: Vec<Arc<Imagen>>,
}
impl Serie {
    fn fija(i: Imagen) -> Serie {
        Serie { fps: 0.0, una: false, fotogramas: vec![Arc::new(i)] }
    }
    pub fn en(&self, t: f64) -> &Arc<Imagen> {
        let n = if self.fps > 0.0 { (t.max(0.0) * self.fps) as usize } else { 0 };
        let hay = self.fotogramas.len();
        &self.fotogramas[if self.una { n.min(hay - 1) } else { n % hay }]
    }
}

/// Otro diseño para el mismo modelo.
#[derive(Debug, Clone)]
pub struct Traje {
    pub nombre: String,
    pub textura: Serie,
    pub shiny: Option<Serie>,
    pub capas: Vec<Capa>,
}

#[derive(Debug, Clone)]
pub struct Capa {
    pub nombre: String,
    pub brilla: bool,
    pub translucida: bool,
    pub solo_delante: bool,
    pub normal: Serie,
    pub shiny: Option<Serie>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pose {
    pub tipos: Vec<String>,
    pub batalla: bool,
    /// Su condición se cumple para un Pokémon quieto en el suelo.
    pub vale: bool,
    pub animaciones: Vec<String>,
    pub gestos: Vec<String>,
    pub acciones: Vec<(String, String)>,
    pub ocultos: Vec<String>,
    pub giros: Vec<(String, [f64; 3])>,
    /// Lo que en reposo queda suelto y el juego recoge: sale solo cuando algo lo mueve.
    pub sobran: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Poser {
    pub poses: Vec<(String, Pose)>,
    pub acciones: Vec<(String, String)>,
}

/// Cómo se junta una animación: es la base, se suma, o entra y sale sobre la postura.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Junta {
    Base,
    Suma,
    Encima,
}

pub struct Skin {
    pub especie: String,
    pub aspecto: String,
    pub avisos: Vec<&'static str>,
    pub modelo: Modelo,
    pub clips: Vec<Clip>,
    pub poser: Poser,
    pub textura: Serie,
    pub shiny: Option<Serie>,
    pub capas: Vec<Capa>,
    /// Los diseños entre los que elegir, si hay más de uno. El primero es el que va puesto.
    pub trajes: Vec<Traje>,
    /// Opacidad desde la que se ve un píxel: el 10 %, como el juego, salvo que el modelo pida otra cosa.
    pub corte: f32,
    pub particulas: Vec<(String, Value)>,
    /// La shiny de esta skin tiene otro modelo u otras animaciones: hay que leerla aparte.
    pub shiny_aparte: bool,
    /// Solo existe en shiny: se pone ya así.
    pub solo_shiny: bool,
    pack: Option<Arc<Carpeta>>,
}

static BEDROCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*(?:(?:q|query)\.)?bedrock(_primary|_stateful)?\(\s*['"]?([^'",()]+?)['"]?\s*,\s*['"]?([^'",()]+?)['"]?\s*[,)]"#).unwrap());
/// Cualquier forma de nombrar una animación: `q.bedrock('grupo', …)`, `q.bedrock_quirk('grupo', …)`…
static GRUPO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"bedrock\w*\(\s*\\?['"]?([^'",()\\]+?)\\?['"]?\s*,"#).unwrap());
/// Grupo y animación: `q.bedrock_primary('x', 'tajo', …)` → `x`, `tajo`
static NOMBRADA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"bedrock\w*\(\s*\\?['"]?([^'",()\\]+?)\\?['"]?\s*,\s*\\?['"]?([^'",()\\]+?)\\?['"]?\s*[,)]"#).unwrap());
/// El nombre de un archivo, sin carpetas ni terminaciones: `a/farigiraf.animation.json` → `farigiraf`
fn raiz_de(r: &str) -> &str {
    r.rsplit('/').next().unwrap_or(r).split('.').next().unwrap_or("")
}
static GESTO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"bedrock_quirk\(\s*['"]?([^'",()]+?)['"]?\s*,\s*['"]?([^'",()]+?)['"]?\s*[,)]"#).unwrap());

fn parte_poser(s: &str) -> Option<(String, Junta)> {
    let m = BEDROCK.captures(s)?;
    let j = match m.get(1).map(|x| x.as_str()) {
        Some("_primary") => Junta::Encima,
        Some(_) => Junta::Suma,
        None => Junta::Base,
    };
    Some((format!("animation.{}.{}", &m[2], &m[3]), j))
}
/// ¿Se cumple para un Pokémon quieto en el suelo? Lo que no se sabe (montado, en el aire…) es que no; lo que no se entiende, que sí.
fn quieto(v: &Value) -> bool {
    // (ya lleva un rato ahí: lo que solo dura sus primeros segundos, como salir de la Poké Ball, ha pasado)
    let una = |s: &str| compila(s, Tabla::Animacion, &|p, n| (p == "query" && matches!(n, "anim_time" | "life_time")).then_some(1)).is_none_or(|e| e.valor(&mut Quieto) != 0.0);
    match v {
        Value::Bool(b) => *b,
        Value::String(s) => una(s),
        Value::Array(a) => a.iter().all(quieto),
        _ => true,
    }
}
struct Quieto;
impl Entorno for Quieto {
    fn var(&mut self, id: u16) -> f64 {
        if id == 1 { 1000.0 } else { 0.0 }
    }
}
/// Animaciones que suenan ahora: escritas tal cual, o con su condición.
fn ya(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().filter_map(|x| x.as_str().or_else(|| x["animation"].as_str().filter(|_| quieto(&x["condition"])))).map(str::to_string).collect(),
        v => textos(v),
    }
}
/// Una imagen nombrada en un resolver: una, o varias seguidas.
#[derive(Clone)]
struct Dibujo {
    rutas: Vec<String>,
    fps: f64,
    una: bool,
}
fn textos(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        _ => vec![],
    }
}
fn parejas(v: &Value) -> Vec<(String, String)> {
    v.as_object().into_iter().flatten().filter_map(|(k, x)| Some((k.clone(), textos(x).into_iter().next()?))).collect()
}

impl Poser {
    fn lee(v: &Value) -> Poser {
        let pose = |p: &Value| {
            let partes = || p["transformedParts"].as_array().into_iter().flatten().filter_map(|t| Some((t["part"].as_str()?.to_string(), t)));
            Pose {
                tipos: if p["allPoseTypes"] == Value::Bool(true) {
                    ["STAND", "NONE", "WALK", "SLEEP"].map(String::from).to_vec()
                } else {
                    textos(&p["poseTypes"]).iter().map(|t| t.to_uppercase()).collect()
                },
                vale: quieto(&p["condition"]),
                batalla: p["isBattle"].as_bool().unwrap_or(false),
                animaciones: ya(&p["animations"]),
                gestos: ya(&p["quirks"]),
                acciones: parejas(&p["namedAnimations"]),
                ocultos: partes().filter(|t| t.1["isVisible"] == Value::Bool(false)).map(|t| t.0).collect(),
                giros: partes().filter(|t| t.1["rotation"].is_array()).map(|t| (t.0, trio(&t.1["rotation"]))).collect(),
                sobran: vec![],
            }
        };
        let poses = v["poses"].as_object().into_iter().flatten().map(|(n, p)| (n.clone(), pose(p))).collect();
        Poser { poses, acciones: parejas(&v["animations"]) }
    }

    /// Sin el poser de Cobblemon: lo que dice el índice de este modelo y, lo que falte, por el nombre de sus animaciones.
    fn de_serie(nombres: &[&str], poses: Option<&PosesIndice>) -> Poser {
        let acaba = |f: &str| nombres.iter().copied().find(|n| n.ends_with(f));
        let ultima = |fines: &[&str]| nombres.iter().copied().find(|n| n.rsplit_once('.').is_some_and(|(_, f)| fines.contains(&f)));
        let parte = |f: &dyn Fn(&str) -> bool| nombres.iter().copied().find(|n| n.split('.').skip(1).any(f));
        // de más a menos parecido a estar de pie; nunca un parpadeo ni un grito (andando, si es lo único que trae)
        let pie = acaba(".ground_idle")
            .or_else(|| ultima(&["idle", "idle_ground", "stand", "standing"]))
            .or_else(|| parte(&|p| p.starts_with("ground_idle")))
            .or_else(|| parte(&|p| p.starts_with("air_idle")))
            .or_else(|| parte(&|p| p.starts_with("water_idle")))
            .or_else(|| parte(&|p| p.starts_with("surfacewater_idle")))
            .or_else(|| parte(&|p| !p.starts_with("battle") && p.contains("idle")))
            .or_else(|| parte(&|p| p.starts_with("battle_idle")))
            .or_else(|| ultima(&["pose", "render", "demopose"]))
            .or_else(|| acaba("_fetus.sleep"))
            .or_else(|| acaba(".gooping"))
            .or_else(|| acaba(".ground_walk"));
        let de = |k: &str, si: Option<&str>, batalla: bool, tipos: &[&str]| {
            let x: PoseIndice = poses.and_then(|p| p.get(k)).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
            let mut ns: Vec<String> = x.clips.iter().map(|c| format!("animation.{c}")).filter(|c| nombres.contains(&c.as_str())).collect();
            if ns.is_empty() {
                ns.extend(si.map(str::to_string));
            }
            let llama = |n: &String| {
                let mut p = n.splitn(3, '.').skip(1);
                format!("q.bedrock('{}','{}')", p.next().unwrap_or(""), p.next().unwrap_or(""))
            };
            let pose = Pose {
                tipos: tipos.iter().map(|t| t.to_string()).collect(),
                batalla,
                vale: true,
                animaciones: ns.iter().map(llama).collect(),
                ocultos: x.ocultos,
                giros: x.giros.iter().map(|(n, r)| (n.clone(), trio(r))).collect(),
                sobran: x.sobran,
                ..Default::default()
            };
            (k.to_string(), pose)
        };
        let mut v = vec![de("standing", pie, false, &["STAND", "NONE"])];
        let lucha = de("battle", acaba(".battle_idle"), true, &["STAND"]);
        if !lucha.1.animaciones.is_empty() {
            v.push(lucha);
        }
        // (andando: la suya, aunque el índice no diga nada)
        let anda = de("walking", acaba(".ground_walk"), false, &["WALK"]);
        if !anda.1.animaciones.is_empty() || poses.is_some_and(|p| p.contains_key("walking")) {
            v.push(anda);
        }
        let otras = poses.into_iter().flat_map(|p| p.keys()).filter(|k| !["standing", "battle", "walking"].contains(&k.as_str()));
        v.extend(otras.map(|k| de(k, None, false, &[])));
        Poser { poses: v, acciones: vec![] }
    }
}

/// Una postura elegida, con las animaciones que de verdad están.
pub struct Postura<'a> {
    pub nombre: &'a str,
    pub clips: Vec<String>,
    pub pose: &'a Pose,
}

impl Skin {
    /// La textura, la shiny y las capas de un diseño. Sin decir cuál (o si ya no está), las de siempre.
    pub fn viste(&self, traje: Option<&str>) -> (&Serie, Option<&Serie>, &[Capa]) {
        match traje.and_then(|n| self.trajes.iter().find(|t| t.nombre == n)) {
            Some(t) => (&t.textura, t.shiny.as_ref(), &t.capas),
            None => (&self.textura, self.shiny.as_ref(), &self.capas),
        }
    }
    /// Los archivos de los que ha salido, y cómo estaban al leerlos. Vacío en los de Cobblemon.
    pub fn archivos(&self) -> Vec<(PathBuf, Estado)> {
        self.pack.as_ref().map_or(vec![], |p| p.leidos())
    }
    pub fn clip(&self, nombre: &str) -> Option<&Clip> {
        self.clips.iter().find(|c| c.nombre == nombre)
    }

    /// Por nombre del poser o por tipo: `standing`, `battle`, `walking`, `sleep`.
    pub fn postura(&self, que: &str) -> Option<Postura<'_>> {
        let p = &self.poser.poses;
        let tipos: &[&str] = match que {
            "standing" => &["STAND", "NONE"],
            "walking" => &["WALK"],
            "sleep" => &["SLEEP"],
            "battle" => &["STAND"],
            _ => &[],
        };
        let suya = |x: &&(String, Pose)| (que == "battle") == x.1.batalla && x.1.tipos.iter().any(|t| tipos.contains(&t.as_str()));
        let (nombre, pose) = p
            .iter()
            .find(|x| x.0 == que)
            .or_else(|| p.iter().find(|x| x.1.vale && suya(x)))
            .or_else(|| p.iter().find(suya))
            .or_else(|| p.iter().find(|x| que == "battle" && x.1.batalla))?;
        let mut clips: Vec<String> = pose.animaciones.iter().filter_map(|s| parte_poser(s)).map(|x| x.0).filter(|c| self.clip(c).is_some()).collect();
        // (en el juego, la que no es un bucle se acaba y deja de notarse. Si no hay otra se queda: sin ella estaría con los brazos en cruz)
        let sigue = |c: &String| self.clip(c).is_some_and(|c| c.bucle || c.sin_fin);
        if clips.iter().any(sigue) {
            clips.retain(sigue);
        }
        Some(Postura { nombre, clips, pose })
    }

    /// Una acción (`physical`, `cry`…) o una animación por su última palabra.
    pub fn accion(&self, postura: Option<&Postura>, que: &str) -> Option<(String, Junta)> {
        let en = |l: &[(String, String)]| l.iter().find(|x| x.0 == que).and_then(|x| parte_poser(&x.1)).filter(|x| self.clip(&x.0).is_some());
        if let Some(x) = postura.and_then(|p| en(&p.pose.acciones)).or_else(|| en(&self.poser.acciones)) {
            return Some(x);
        }
        // un gesto se suma a su postura, como en el juego
        let gestos = postura.iter().flat_map(|p| &p.pose.gestos).chain(self.poser.poses.iter().flat_map(|p| &p.1.gestos));
        for m in gestos.filter_map(|s| GESTO.captures(s)).filter(|m| &m[2] == que) {
            let c = format!("animation.{}.{}", &m[1], &m[2]);
            if self.clip(&c).is_some() {
                return Some((c, Junta::Suma));
            }
        }
        self.clips.iter().find(|c| c.nombre.rsplit('.').next() == Some(que)).map(|c| (c.nombre.clone(), Junta::Encima))
    }

    /// La pose que manda en qué partes se ven: si suena una animación de otra, esa (volando salen las alas abiertas).
    pub fn partes<'a>(&'a self, postura: Option<&Postura<'a>>, clip: Option<&str>) -> Option<&'a Pose> {
        let tiene = |p: &Pose, c: &str| p.animaciones.iter().any(|s| parte_poser(s).is_some_and(|x| x.0 == c));
        let suya = postura.map(|p| p.pose);
        match clip {
            Some(c) if !suya.is_some_and(|p| tiene(p, c)) => self.poser.poses.iter().map(|p| &p.1).find(|p| tiene(p, c)).or(suya),
            _ => suya,
        }
    }

    /// Una imagen del pack (las de las partículas).
    pub fn imagen(&self, rel: &str) -> Res<Arc<Imagen>> {
        let p = self.pack.as_ref().ok_or("sin pack")?;
        Imagen::lee(&p.lee(rel)?).map(Arc::new)
    }
}

/// La textura gris que se pone cuando falta la buena.
fn relleno(m: &Modelo) -> Serie {
    let (w, h) = (m.ancho.clamp(1.0, 1024.0) as u32, m.alto.clamp(1.0, 1024.0) as u32);
    let color = |x: u32, y: u32| if (x / 4 + y / 4).is_multiple_of(2) { [165, 170, 181, 255] } else { [185, 189, 198, 255] };
    let rgba = (0..h).flat_map(|y| (0..w).flat_map(move |x| color(x, y))).collect();
    Serie::fija(Imagen { w, h, rgba })
}
fn clips(v: &Value) -> Vec<Clip> {
    v["animations"].as_object().into_iter().flatten().map(|(n, a)| Clip::lee(n, a)).collect()
}
/// Las capas que no se pueden abrir se quedan fuera; las vacías no merecen pintarse.
fn vale_capa(s: Res<Serie>) -> Option<Serie> {
    s.ok().filter(|s| s.fotogramas.len() != 1 || !s.fotogramas[0].vacia())
}
/// Sin una textura que valga se ve en gris y se avisa: no es un error.
fn o_relleno(s: Res<Serie>, m: &Modelo, avisos: &mut Vec<&'static str>) -> Serie {
    s.unwrap_or_else(|e| {
        avisos.push(if e.contains("no está") { "sin-textura" } else { "textura-rota" });
        relleno(m)
    })
}

/// Lo que hace falta para leer cualquier origen.
pub struct Biblioteca {
    pub indice: Indice,
    pub almacen: Almacen,
    album: Album,
}

struct CapaPack {
    nombre: String,
    textura: Dibujo,
    brilla: bool,
    translucida: bool,
    solo_delante: bool,
}
/// Lo que queda de juntar las variaciones de un resolver: modelo, poser y textura, y las capas por su nombre.
type Junto<'a> = (Map<String, Value>, Option<Vec<(String, &'a Value)>>);

impl Biblioteca {
    pub fn nueva(indice: Indice, almacen: Almacen) -> Biblioteca {
        Biblioteca { indice, almacen, album: Album::default() }
    }

    /// `shiny`: solo cambia algo si esa skin tiene otro modelo u otras animaciones para su shiny.
    pub fn abre(&self, o: &Origen, shiny: bool) -> Res<Skin> {
        match o {
            Origen::Cobblemon { geo, nombre } => self.de_cobblemon(geo, nombre),
            Origen::Suelto { raiz, rel } => suelto(Arc::new(Carpeta::nueva(raiz)), rel),
            Origen::Pack { raiz, especie, aspecto } => {
                let c = Arc::new(Carpeta::nueva(raiz));
                let s = self.de_pack(c.clone(), especie, aspecto, false)?;
                if shiny && s.shiny_aparte { self.de_pack(c, especie, aspecto, true) } else { Ok(s) }
            }
        }
    }

    /// Una capa de las de Cobblemon.
    fn capa(&self, c: &CapaIndice) -> Option<Capa> {
        Some(Capa {
            nombre: c.n.clone(),
            brilla: c.e == 1,
            translucida: c.tr == 1,
            solo_delante: c.c == 1,
            normal: vale_capa(self.serie(&c.t, c.fps))?,
            shiny: c.s.as_ref().and_then(|s| vale_capa(self.serie(s, c.fps))),
        })
    }
    fn serie(&self, rutas: &[String], fps: f64) -> Res<Serie> {
        let fotogramas = rutas.iter().map(|r| self.album.abre(r, || self.almacen.lee(r))).collect::<Res<Vec<_>>>()?;
        if fotogramas.is_empty() {
            return Err("no está: sin imágenes".into());
        }
        let fps = if rutas.len() < 2 {
            0.0
        } else if fps > 0.0 {
            fps
        } else {
            8.0
        };
        Ok(Serie { fps, una: false, fotogramas })
    }

    /// Una imagen de un pack; o la de Cobblemon, si el pack la nombra y no la trae.
    fn imagen_de(&self, c: &Carpeta, rel: &str) -> Res<Arc<Imagen>> {
        let falta = match c.lee(rel) {
            Ok(b) => return Imagen::lee(&b).map(Arc::new),
            Err(e) => e,
        };
        let nombre = rel.rsplit('/').next().unwrap_or(rel);
        let suya = |r: &&String| r.rsplit('/').next() == Some(nombre);
        let todas = |m: &Entrada| {
            let capas = m.capas.iter().flat_map(|c| c.t.iter().chain(c.s.iter().flatten()));
            m.tex.iter().chain(m.texs.iter().flatten()).chain(m.tex_shiny.iter().flatten()).chain(capas).find(suya).cloned()
        };
        let r = Some(rel).filter(|r| r.starts_with("textures/pokemon/")).and_then(|_| self.indice.models.iter().find_map(todas));
        r.map_or(Err(falta), |r| self.album.abre(&r, || self.almacen.lee(&r)))
    }

    fn animaciones(&self, e: &Entrada) -> Res<Value> {
        if e.anim.as_deref() == Some("") {
            return Err("no está: este modelo no trae animaciones".into()); // (lo dice el índice: no hace falta ni pedirla)
        }
        let suya = e.geo.replace(".geo.json", ".animation.json");
        json(&self.almacen.lee(e.anim.as_deref().unwrap_or(&suya))?)
    }

    fn de_cobblemon(&self, geo: &str, nombre: &str) -> Res<Skin> {
        let nueva = Entrada { name: nombre.into(), geo: geo.into(), tex: Some(geo.replace(".geo.json", ".png")), ..Default::default() };
        // (si Cobblemon lo ha cambiado de carpeta, por su nombre; si lo ha partido en macho y hembra, el de su especie)
        let especie = geo.split('/').rev().find_map(|p| p.split_once('_').filter(|x| !x.0.is_empty() && x.0.bytes().all(|c| c.is_ascii_digit()))).map(|x| x.1);
        let e = self.indice.por_geo(geo).or_else(|| self.indice.por_nombre(nombre)).or_else(|| self.indice.de_especie(especie?)).unwrap_or(&nueva);
        let modelo = Modelo::lee(&json(&self.almacen.lee(&e.geo)?)?)?;
        let clips = self.animaciones(e).map(|v| clips(&v)).unwrap_or_default();
        let mut avisos = Vec::new();
        let rutas = e.texs.clone().unwrap_or_else(|| e.tex.iter().cloned().collect());
        let textura = o_relleno(self.serie(&rutas, e.fps), &modelo, &mut avisos);
        let shiny = e.tex_shiny.as_ref().and_then(|t| self.serie(t, e.fps).ok());
        let capas = e.capas.iter().filter_map(|c| self.capa(c));
        let capas = capas.collect();
        Ok(sin_pack(e, modelo, clips, avisos, textura, shiny, capas, None))
    }

    fn de_pack(&self, c: Arc<Carpeta>, especie: &str, aspecto: &str, shiny: bool) -> Res<Skin> {
        let todos = c.lista();
        let lee = |r: &str| c.json(r);
        // como Cobblemon: se juntan las variaciones de TODOS los archivos de la especie, por su `order`, y en cada cosa manda la
        // última cuyos aspectos tenga todos el Pokémon. Las que no piden ninguno son la base, y también cuentan.
        let mut archivos: Vec<(i64, Arc<Value>)> = todos
            .iter()
            .filter(|r| es_resolver(r))
            .filter_map(|r| lee(r).ok())
            .filter(|r| especie_de(r) == especie)
            .map(|r| (numero(&r["order"]).unwrap_or(0.0) as i64, r))
            .collect();
        archivos.sort_by_key(|x| x.0);
        let todas: Vec<&Value> = archivos.iter().flat_map(|x| variaciones(&x.1)).collect();
        let pedidos: HashSet<&str> = aspecto.split('+').filter(|x| !x.is_empty()).collect();
        // (la que lo distingue: con algún aspecto suyo y ninguno de otro)
        let suya = |v: &Value| {
            let a = aspectos_de(v);
            let sin: Vec<&String> = a.iter().filter(|x| *x != "shiny").collect();
            (tiene(v, "model") || tiene(v, "texture") || tiene(v, "layers")) && sin.iter().all(|x| pedidos.contains(x.as_str())) && (pedidos.is_empty() || !sin.is_empty())
        };
        let suyas: Vec<&&Value> = todas.iter().filter(|v| suya(v)).collect();
        if suyas.is_empty() {
            let con = if aspecto.is_empty() { String::new() } else { format!(" con el aspecto «{aspecto}»") };
            return Err(format!("No encuentro en el pack un resolver de {especie}{con}"));
        }
        // (hay skins que solo existen en shiny: si no, se vería el Pokémon de siempre)
        let solo_shiny = !pedidos.is_empty() && suyas.iter().all(|v| aspectos_de(v).iter().any(|a| a == "shiny"));
        let junta = |shiny: bool| -> Junto {
            let (mut out, mut capas) = (Map::new(), None::<Vec<(String, &Value)>>);
            for v in &todas {
                if !aspectos_de(v).iter().all(|x| pedidos.contains(x.as_str()) || (shiny && x == "shiny")) {
                    continue;
                }
                for k in ["model", "poser", "texture"] {
                    if tiene(v, k) {
                        out.insert(k.into(), v[k].clone());
                    }
                }
                let Some(ls) = v["layers"].as_array() else { continue };
                let m = capas.get_or_insert_default();
                for l in ls {
                    let n = l["name"].as_str().unwrap_or("").to_string();
                    match m.iter_mut().find(|x| x.0 == n) {
                        Some(x) => x.1 = l,
                        None => m.push((n, l)),
                    }
                }
            }
            (out, capas)
        };
        let (normal, con) = (junta(false), junta(true));
        // (otro modelo, o el mismo con otro poser: sus ataques, sus partículas)
        let shiny_aparte = !shiny && ["model", "poser"].iter().any(|k| con.0.get(*k).is_some_and(|x| Some(x) != normal.0.get(*k)));
        let la_shiny = shiny;
        let (n, capas_n) = if la_shiny { con.clone() } else { normal };
        let crudo = |k: &str| n.get(k).and_then(Value::as_str).unwrap_or("");
        let texto = |k: &str| sin_espacio(crudo(k));

        // el modelo: por el nombre del archivo (mejor el del espacio de nombres que dice), o por su identificador
        let cual = texto("model").trim_end_matches(".geo");
        let espacio = crudo("model").split_once(':').map_or("cobblemon", |x| x.0);
        // lo de Cobblemon: el modelo que se nombra si es suyo (typhlosion_hisuian en un pack de typhlosion), o el de la especie
        let exacto = if cual.is_empty() { None } else { self.indice.por_nombre(cual) };
        let de_especie = || self.indice.de_aspectos(especie, &pedidos.iter().copied().collect::<Vec<_>>()).or_else(|| self.indice.de_especie(especie));
        let serie = exacto.or_else(de_especie);
        let geos = || todos.iter().filter(|r| es_de(r, "models") && r.ends_with(".geo.json"));
        let de_aqui = |r: &&String| r.split_once(':').map_or("cobblemon", |x| x.0) == espacio;
        let llama = |r: &&String| r.ends_with(&format!("/{cual}.geo.json"));
        let por_nombre = || geos().filter(llama).find(de_aqui).or_else(|| geos().find(llama)).map(|r| lee(r));
        let por_id = || geos().filter_map(|r| lee(r).ok()).find(|g| g["minecraft:geometry"][0]["description"]["identifier"].as_str() == Some(&format!("geometry.{cual}"))).map(Ok);
        let suyo = if cual.is_empty() { None } else { por_nombre().or_else(por_id) };
        let modelo = match (suyo, serie) {
            (Some(g), _) => Modelo::lee(&*g?)?,
            (None, Some(e)) if cual.is_empty() || cual == especie || exacto.is_some() => Modelo::lee(&json(&self.almacen.lee(&e.geo)?)?)?,
            _ if cual.is_empty() => return Err(format!("La variación {aspecto} no tiene modelo")),
            _ => return Err(format!("No encuentro {cual}.geo.json: ni en el pack ni entre los modelos de Cobblemon")),
        };
        // debajo de lo del pack está lo de Cobblemon, salvo que el pack traiga su propia base
        let base_propia = todas.iter().any(|v| aspectos_de(v).is_empty() && tiene(v, "model"));
        let debajo = serie.filter(|_| !base_propia);

        // texturas y capas
        let rutas = |t: &Value| match t.as_str() {
            Some(s) => Dibujo { rutas: vec![ruta(s).to_string()], fps: 0.0, una: false },
            None => Dibujo {
                rutas: textos(&t["frames"]).iter().map(|f| ruta(f).to_string()).collect(),
                fps: numero(&t["fps"]).filter(|x| *x > 0.0).unwrap_or(1.0),
                una: t["loop"] == Value::Bool(false),
            },
        };
        let abre = |t: &Dibujo| -> Res<Serie> {
            let fotogramas = t.rutas.iter().map(|r| self.imagen_de(&c, r)).collect::<Res<Vec<_>>>()?;
            if fotogramas.is_empty() { Err("no está: sin imágenes".into()) } else { Ok(Serie { fps: t.fps, una: t.una, fotogramas }) }
        };
        let capas_de = |ls: &Option<Vec<(String, &Value)>>| -> Vec<CapaPack> {
            let con_textura = ls.iter().flatten().filter(|(_, l)| tiene(l, "texture") && l["enabled"] != Value::Bool(false));
            let capa = |(n, l): &(String, &Value)| {
                let si = |k: &str| l[k] == Value::Bool(true) || l[k].as_str() == Some("true");
                CapaPack { nombre: n.clone(), textura: rutas(&l["texture"]), brilla: si("emissive"), translucida: si("translucent"), solo_delante: si("translucent_cull") }
            };
            con_textura.map(capa).collect()
        };
        let mut avisos = Vec::new();
        let base = n.get("texture").map(&rutas);
        let de_serie = |e: &Entrada| self.serie(&e.texs.clone().unwrap_or_else(|| e.tex.iter().cloned().collect()), e.fps);
        let textura = base.as_ref().map_or_else(|| serie.map_or(Err("no está".into()), de_serie), abre);
        let textura = o_relleno(textura, &modelo, &mut avisos);
        let (tex_shiny, capas_shiny) = match con.0.get("texture") {
            Some(t) if Some(t) != n.get("texture") => (Some(rutas(t)), Some(capas_de(if con.1.is_some() { &con.1 } else { &capas_n }))),
            _ => {
                let suya = base.clone().map(|d| Dibujo { rutas: d.rutas.iter().map(|r| nombre_shiny(r)).collect(), ..d });
                (suya.filter(|t| t.rutas.first().is_some_and(|r| todos.contains(r))), None)
            }
        };
        let shiny = tex_shiny.and_then(|t| abre(&t).ok()).or_else(|| if base.is_none() { self.serie(serie?.tex_shiny.as_ref()?, serie?.fps).ok() } else { None });
        let capas = capas_de(&capas_n).into_iter().filter_map(|x| {
            let otra = capas_shiny.iter().flatten().find(|y| y.nombre == x.nombre && y.textura.rutas != x.textura.rutas);
            Some(Capa {
                normal: vale_capa(abre(&x.textura))?,
                shiny: otra.and_then(|y| vale_capa(abre(&y.textura))),
                nombre: x.nombre,
                brilla: x.brilla,
                translucida: x.translucida,
                solo_delante: x.solo_delante,
            })
        });
        // las de Cobblemon, debajo; una del pack con el mismo nombre la sustituye (o la quita, si va apagada)
        let del_pack: Vec<&str> = capas_n.iter().flatten().map(|x| x.0.as_str()).collect();
        let suyas = debajo.into_iter().flat_map(|e| &e.capas).filter(|c| if c.n.is_empty() { del_pack.is_empty() } else { !del_pack.contains(&c.n.as_str()) });
        let capas: Vec<Capa> = suyas.filter_map(|c| self.capa(c)).chain(capas).collect();

        let pos = format!("/{}.json", texto("poser"));
        let poser = todos.iter().find(|r| es_de(r, "posers") && r.ends_with(&pos)).and_then(|r| match lee(r) {
            Ok(p) => Some(p),
            // (roto, no impide verlo: con la postura de Cobblemon)
            Err(_) => {
                avisos.push("poser-roto");
                None
            }
        });
        // animaciones: las de los grupos que nombra su poser y las que se llaman como él. En un pack con muchos Pokémon, las de los
        // demás no son suyas: con todas juntas, cada pose salía del primero del abecedario que tuviera una con ese nombre.
        let nombrados: HashSet<String> = poser.iter().flat_map(|p| GRUPO.captures_iter(&p.to_string()).map(|m| m[1].to_string()).collect::<Vec<_>>()).collect();
        let del_grupo = |g: &str| g == especie || g == cual || nombrados.contains(g);
        let mut anims = Map::new();
        for r in todos.iter().filter(|r| es_de(r, "animations") && r.ends_with(".json")) {
            // (el grupo es el nombre del archivo: los demás ni se abren)
            if !del_grupo(raiz_de(r)) {
                continue;
            }
            if let Ok(v) = lee(r)
                && let Some(a) = v["animations"].as_object()
            {
                anims.extend(a.clone());
            }
        }
        // (o en un archivo que se llama de otra manera, si en ninguno se llaman así)
        let sin: Vec<&String> = nombrados.iter().filter(|g| !anims.keys().any(|n| n.split('.').nth(1) == Some(g))).collect();
        if !sin.is_empty() {
            for r in todos.iter().filter(|r| es_de(r, "animations") && r.ends_with(".json") && !del_grupo(raiz_de(r))) {
                if let Ok(v) = lee(r)
                    && let Some(a) = v["animations"].as_object()
                {
                    anims.extend(a.iter().filter(|(n, _)| n.split('.').nth(1).is_some_and(|g| sin.iter().any(|x| *x == g))).map(|(n, a)| (n.clone(), a.clone())));
                }
            }
        }
        // un poser del pack puede usar las de Cobblemon sin traerlas
        for g in &nombrados {
            let ya = anims.keys().any(|n| n.split('.').nth(1) == Some(g));
            let de = |e: &&Entrada| e.anim.as_deref().map_or_else(|| raiz_de(&e.geo) == g, |a| raiz_de(a) == g);
            if !ya
                && let Some(Ok(mut v)) = self.indice.models.iter().find(de).map(|e| self.animaciones(e))
                && let Some(a) = v["animations"].as_object_mut()
            {
                anims.extend(std::mem::take(a));
            }
        }
        let suya = |n: &str| n.split('.').nth(1) == Some(especie);
        let (mut poses, mut de_cobblemon) = (None, Vec::new());
        if poser.is_none() {
            poses = serie.and_then(|e| e.poses.as_ref());
        }
        if poser.is_none()
            && !anims.keys().any(|n| suya(n))
            && let Some(e) = serie
        {
            if let Ok(v) = self.animaciones(e)
                && let Some(a) = v["animations"].as_object()
            {
                // (no siempre llevan el nombre de la especie: typhlosion_hisuian)
                de_cobblemon = a.keys().cloned().collect();
                anims.extend(a.clone());
            }
        }
        let mut clips: Vec<Clip> = anims.iter().map(|(n, a)| Clip::lee(n, a)).collect();
        // en una shiny, de dos que se llaman igual en grupos distintos, antes la que nombra su poser: puede cambiar solo un ataque y
        // tener los demás de la normal
        if let Some(p) = poser.as_ref().filter(|_| la_shiny) {
            let usadas: HashSet<String> = NOMBRADA.captures_iter(&p.to_string()).map(|m| format!("animation.{}.{}", &m[1], &m[2])).collect();
            let corto = |c: &Clip| c.nombre.splitn(3, '.').nth(2).map(str::to_string);
            for i in 0..clips.len() {
                let k = corto(&clips[i]);
                if k.is_some()
                    && !usadas.contains(&clips[i].nombre)
                    && let Some(j) = (i + 1..clips.len()).find(|j| corto(&clips[*j]) == k && usadas.contains(&clips[*j].nombre))
                {
                    clips.swap(i, j);
                }
            }
        }
        let poser = poser.map(|p| Poser::lee(&p)).unwrap_or_else(|| {
            let nombres: Vec<&str> = clips.iter().map(|c| c.nombre.as_str()).filter(|n| suya(n) || de_cobblemon.iter().any(|x| x == n)).collect();
            Poser::de_serie(&nombres, poses)
        });
        let particulas = todos.iter().filter(|r| sin_espacio(r).starts_with("bedrock/particles/") && r.ends_with(".json")).filter_map(|r| {
            let p = lee(r).ok()?;
            let id = sin_espacio(p["particle_effect"]["description"]["identifier"].as_str()?).to_string();
            Some((id, (*p).clone()))
        });
        let particulas = particulas.collect();
        Ok(Skin {
            especie: especie.into(),
            aspecto: aspecto.into(),
            avisos,
            modelo,
            clips,
            poser,
            textura,
            shiny,
            capas,
            trajes: vec![],
            corte: 0.1,
            particulas,
            shiny_aparte,
            solo_shiny,
            pack: Some(c.clone()),
        })
    }
}

/// Un modelo de una carpeta al que no apunta ningún resolver: con la textura y la animación que se llamen como él.
fn suelto(c: Arc<Carpeta>, rel: &str) -> Res<Skin> {
    let n = nombre_de(rel);
    let lee = |fin: &str| -> Res<Vec<u8>> {
        let f = format!("{n}{fin}");
        let r = c.lista().iter().find(|r| r.rsplit('/').next() == Some(&f)).ok_or_else(|| format!("no está: {f}"))?;
        c.lee(r)
    };
    let serie = |fin: &str| Imagen::lee(&lee(fin)?).map(Serie::fija);
    if es_proyecto(rel) {
        return proyecto(&c, rel, &lee);
    }
    let modelo = Modelo::lee(&json(&c.lee(rel)?)?)?;
    let clips = lee(".animation.json").and_then(|b| json(&b)).map(|v| clips(&v)).unwrap_or_default();
    let mut avisos = Vec::new();
    let textura = o_relleno(serie(".png"), &modelo, &mut avisos);
    let brillo = vale_capa(serie("_emissive.png").or_else(|_| serie("_e.png")));
    let capas = brillo.map(|normal| Capa { nombre: "brillo".into(), brilla: true, translucida: true, solo_delante: false, normal, shiny: None });
    let shiny = serie("_shiny.png").ok();
    let e = Entrada { name: n.into(), ..Default::default() };
    Ok(sin_pack(&e, modelo, clips, avisos, textura, shiny, capas.into_iter().collect(), Some(c.clone())))
}

/// Un proyecto de Blockbench: todo va dentro. Lo que le falte se busca al lado, como con un modelo suelto.
fn proyecto(c: &Arc<Carpeta>, rel: &str, lee: &dyn Fn(&str) -> Res<Vec<u8>>) -> Res<Skin> {
    let n = nombre_de(rel);
    let otro = |f: &str| {
        let r = c.lista().iter().find(|r| r.rsplit('/').next() == Some(f)).ok_or("no está")?;
        c.lee(r)
    };
    let p = blockbench::lee(&json(&c.lee(rel)?)?, n, &otro)?;
    let serie = |d: blockbench::Dibujos| Serie { fps: d.fps, una: false, fotogramas: d.fotogramas.into_iter().map(Arc::new).collect() };
    let modelo = Modelo::lee(&p.geo)?;
    let mut cs = clips(&p.animaciones);
    if cs.is_empty() {
        cs = lee(".animation.json").and_then(|b| json(&b)).map(|v| clips(&v)).unwrap_or_default();
    }
    let mut avisos = Vec::new();
    if p.mallas {
        avisos.push("mallas");
    }
    let mut trajes: Vec<Traje> = p
        .trajes
        .into_iter()
        .map(|t| {
            let capa = |normal| Capa {
                nombre: "brillo".into(),
                brilla: true,
                translucida: true,
                solo_delante: false,
                normal,
                shiny: t.brillo_shiny.and_then(|d| vale_capa(Ok(serie(d)))),
            };
            let capas = t.brillo.and_then(|d| vale_capa(Ok(serie(d)))).map(capa).into_iter().collect();
            Traje { nombre: t.nombre, textura: serie(t.textura), shiny: t.shiny.map(serie), capas }
        })
        .collect();
    let (textura, shiny, capas) = match trajes.first() {
        Some(t) => (t.textura.clone(), t.shiny.clone(), t.capas.clone()),
        None => (o_relleno(lee(".png").and_then(|b| Imagen::lee(&b)).map(Serie::fija), &modelo, &mut avisos), None, vec![]),
    };
    if trajes.len() < 2 {
        trajes.clear();
    }
    let e = Entrada { name: n.into(), ..Default::default() };
    Ok(Skin { trajes, ..sin_pack(&e, modelo, cs, avisos, textura, shiny, capas, Some(c.clone())) })
}

#[allow(clippy::too_many_arguments)]
fn sin_pack(
    e: &Entrada,
    modelo: Modelo,
    clips: Vec<Clip>,
    mut avisos: Vec<&'static str>,
    textura: Serie,
    shiny: Option<Serie>,
    capas: Vec<Capa>,
    pack: Option<Arc<Carpeta>>,
) -> Skin {
    let ns: Vec<&str> = clips.iter().map(|c| c.nombre.as_str()).filter(|n| n.split('.').count() > 2).collect();
    if ns.is_empty() {
        avisos.push("sin-animacion");
    }
    let poser = Poser::de_serie(&ns, e.poses.as_ref());
    let corte = e.corte.unwrap_or(0.1) as f32;
    Skin {
        especie: e.name.clone(),
        aspecto: String::new(),
        avisos,
        modelo,
        clips,
        poser,
        textura,
        shiny,
        capas,
        trajes: vec![],
        corte,
        particulas: vec![],
        shiny_aparte: false,
        solo_shiny: false,
        pack,
    }
}

/// ¿Está en una de las carpetas donde el juego busca esto? `bedrock/models/…`, `bedrock/pokemon/models/…`
fn es_de(r: &str, que: &str) -> bool {
    let Some(r) = sin_espacio(r).strip_prefix("bedrock/") else { return false };
    let aqui = |r: &str| r.strip_prefix(que).is_some_and(|x| x.starts_with('/'));
    aqui(r) || r.split_once('/').is_some_and(|x| aqui(x.1))
}
fn es_resolver(r: &str) -> bool {
    let r = sin_espacio(r);
    (r.starts_with("bedrock/pokemon/resolvers/") || r.starts_with("bedrock/species/")) && r.ends_with(".json")
}
fn especie_de(r: &Value) -> &str {
    sin_espacio(r["species"].as_str().unwrap_or(""))
}
fn variaciones(r: &Value) -> &[Value] {
    r["variations"].as_array().map_or(&[], |a| a)
}
fn aspectos_de(v: &Value) -> Vec<String> {
    textos(&v["aspects"])
}
fn tiene(v: &Value, k: &str) -> bool {
    !v[k].is_null()
}
/// `x_2.png` → `x_shiny_2.png`
fn nombre_shiny(r: &str) -> String {
    let s = r.strip_suffix(".png").unwrap_or(r);
    match s.rsplit_once('_') {
        Some((a, n)) if !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) => format!("{a}_shiny_{n}.png"),
        _ => format!("{s}_shiny.png"),
    }
}

/// Las skins de una carpeta, (especie, aspecto); también los Pokémon nuevos, sin aspecto.
pub fn aspectos(c: &Carpeta) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for r in c.lista().iter().filter(|r| es_resolver(r)) {
        let Ok(r) = c.json(r) else { continue };
        for v in variaciones(&r).iter().filter(|v| tiene(v, "model") || tiene(v, "texture")) {
            let a = aspectos_de(v);
            let sin: Vec<String> = a.iter().filter(|x| *x != "shiny").cloned().collect();
            let x = (especie_de(&r).to_string(), sin.join("+"));
            if (!sin.is_empty() || a.is_empty()) && !out.contains(&x) {
                out.push(x);
            }
        }
    }
    out
}

/// Los modelos de una carpeta a los que no apunta ningún resolver.
pub fn sueltos(c: &Carpeta) -> Vec<String> {
    let mut usados = HashSet::new();
    for r in c.lista().iter().filter(|r| es_resolver(r)) {
        let Ok(r) = c.json(r) else { continue };
        usados.extend(variaciones(&r).iter().filter_map(|v| v["model"].as_str()).map(|m| sin_espacio(m).trim_end_matches(".geo").to_string()));
    }
    let nombre = |r: &str| nombre_de(r).to_string();
    let hechos: HashSet<String> = c.lista().iter().filter(|r| r.ends_with(".geo.json")).map(|r| nombre(r)).collect();
    // (de un proyecto que ya está exportado, vale lo exportado)
    let vale = |r: &String| !usados.contains(&nombre(r)) && (r.ends_with(".geo.json") || es_proyecto(r) && !hechos.contains(&nombre(r)));
    c.lista().iter().filter(|r| vale(r)).cloned().collect()
}
/// ¿Es un proyecto de Blockbench?
pub fn es_proyecto(r: &str) -> bool {
    r.len() > 8 && r.as_bytes()[r.len() - 8..].eq_ignore_ascii_case(b".bbmodel")
}
/// El nombre de un modelo, sin carpetas ni terminación.
pub fn nombre_de(r: &str) -> &str {
    let n = r.rsplit('/').next().unwrap_or(r);
    if es_proyecto(n) { &n[..n.len() - 8] } else { n.trim_end_matches(".geo.json") }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::fuente::escribe;
    use serde_json::json as j;

    fn pie(ns: &[&str], poses: Value) -> String {
        let ns: Vec<String> = ns.iter().map(|n| format!("animation.x.{n}")).collect();
        let ns: Vec<&str> = ns.iter().map(String::as_str).collect();
        let p = Poser::de_serie(&ns, poses.as_object());
        let clips: Vec<String> = p.poses[0].1.animaciones.iter().filter_map(|s| parte_poser(s)).map(|x| x.0[12..].to_string()).collect();
        clips.join("+")
    }

    /// Lo que solo dura los primeros segundos (salir de la Poké Ball) no se queda puesto.
    #[test]
    fn lo_del_principio_ya_ha_pasado() {
        assert!(!quieto(&j!("q.anim_time < 3.5")) && quieto(&j!("q.anim_time > 3.5")) && quieto(&j!("!q.in_battle")));
        let sale = j!([{"animation": "q.bedrock('x', 'sale')", "condition": "q.anim_time < 3.5"}, "q.bedrock('x', 'ground_idle')"]);
        assert_eq!(ya(&sale), ["q.bedrock('x', 'ground_idle')"]);
    }

    #[test]
    fn de_pie() {
        assert_eq!(pie(&["ground_idle", "overlay"], j!({"standing": {"clips": ["x.ground_idle", "x.overlay"]}})), "ground_idle+overlay");
        assert_eq!(pie(&["cry", "ground_idle"], j!({"standing": {"clips": ["x.perdida"]}})), "ground_idle");
        let casos = [
            (&["blink", "cry"][..], ""),
            (&["blink", "water_idle", "idle_ground"], "idle_ground"),
            (&["battle_idle", "ground_idle_wip"], "ground_idle_wip"),
            (&["blink", "battle_idle", "air_idle"], "air_idle"),
            (&["cry", "ground_walk"], "ground_walk"),
        ];
        for (ns, r) in casos {
            assert_eq!(pie(ns, j!(null)), r);
        }
    }

    #[test]
    fn nombres() {
        assert_eq!((nombre_shiny("a/x_2.png"), nombre_shiny("a/x.png")), ("a/x_shiny_2.png".into(), "a/x_shiny.png".into()));
        assert_eq!(parte_poser("q.bedrock_primary('a', 'cry', q.curve('one'))"), Some(("animation.a.cry".into(), Junta::Encima)));
        assert_eq!((sin_espacio("cobblemon:a/b"), sin_espacio("a/b"), sin_espacio("C:/x")), ("a/b", "a/b", "C:/x"));
    }

    #[test]
    fn carpetas_del_juego() {
        for r in ["bedrock/models/a.geo.json", "bedrock/pokemon/models/x/a.geo.json", "mipack:bedrock/models/a.geo.json"] {
            assert!(es_de(r, "models"), "{r}");
        }
        assert!(!es_de("bedrock/a/b/models/x", "models") && !es_de("textures/models/a", "models") && !es_de("bedrock/models2/a", "models"));
    }

    /// Un pack inventado, con tildes y espacios en la ruta, un resolver roto y una capa que no existe.
    #[test]
    fn un_pack_entero() {
        let d = std::env::temp_dir().join(format!("lector skin ñ {}", std::process::id()));
        let pon = |r: &str, b: &[u8]| escribe(&d.join("assets/cobblemon").join(r), b).unwrap();
        let png = |c: [u8; 4]| {
            let mut b = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(4, 4, image::Rgba(c)).write_to(&mut b, image::ImageFormat::Png).unwrap();
            b.into_inner()
        };
        let tx = |n: &str| format!("cobblemon:textures/raro/{n}.png");
        pon(
            "bedrock/models/raro.geo.json",
            j!({"minecraft:geometry": [{"bones": [{"name": "body", "cubes": [{"origin": [0, 0, 0], "size": [4, 4, 4], "uv": [0, 0]}]}]}]}).to_string().as_bytes(),
        );
        pon("bedrock/pokemon/resolvers/raro/0_roto.json", b"{no");
        let r = j!({"species": "cobblemon:raro", "variations": [
            {"aspects": ["bruja"], "model": "cobblemon:raro.geo", "poser": "cobblemon:raro", "texture": tx("base"), "layers": [
                {"name": "cristal", "texture": tx("cristal"), "translucent": true}, {"name": "ojos", "texture": tx("vacia"), "emissive": true}, {"name": "perdida", "texture": tx("no")}, {"name": "luz", "texture": tx("luz"), "emissive": true}]},
            {"aspects": ["bruja", "verde"], "layers": [{"name": "luz", "texture": tx("verde"), "emissive": "true"}]},
            {"aspects": ["bruja", "shiny"], "texture": "mipack:raro/shiny.png"}]});
        pon("bedrock/pokemon/resolvers/raro/1_raro.json", &[b"\xef\xbb\xbf", r.to_string().as_bytes()].concat());
        pon("bedrock/pokemon/posers/raro/raro.json", j!({"poses": {"standing": {"poseTypes": ["STAND"], "animations": ["q.look('head')", "q.bedrock('raro', 'ground_idle')"], "transformedParts": [{"part": "ala", "isVisible": false}]}, "volar": {"poseTypes": ["FLY"], "animations": ["q.bedrock('raro', 'air_fly')"]}}}).to_string().as_bytes());
        pon(
            "bedrock/pokemon/animations/raro/raro.animation.json",
            j!({"animations": {"animation.raro.ground_idle": {"loop": true}, "animation.raro.air_fly": {"loop": true}}}).to_string().as_bytes(),
        );
        for (n, c) in [("base", [200, 0, 0, 255]), ("cristal", [0, 0, 200, 90]), ("vacia", [0; 4]), ("luz", [250, 250, 0, 255]), ("verde", [0, 250, 0, 255])] {
            pon(&format!("textures/raro/{n}.png"), &png(c));
        }
        escribe(&d.join("assets/mipack/raro/shiny.png"), &png([0, 200, 200, 255])).unwrap();
        let b = Biblioteca::nueva(Indice::default(), Almacen::Vacio);
        let abre = |a: &str| b.abre(&Origen::Pack { raiz: d.clone(), especie: "raro".into(), aspecto: a.into() }, false);
        let color = |s: &Serie| s.en(0.0).rgba[..4].to_vec();
        let s = abre("bruja").unwrap();
        assert_eq!(s.capas.iter().map(|c| (c.nombre.as_str(), c.brilla, c.translucida)).collect::<Vec<_>>(), [("cristal", false, true), ("luz", true, false)]);
        assert_eq!((color(&s.textura), color(s.shiny.as_ref().unwrap()), s.avisos.len()), (vec![200, 0, 0, 255], vec![0, 200, 200, 255], 0));
        let pie = s.postura("standing").unwrap();
        assert_eq!((pie.clips.clone(), &s.partes(Some(&pie), None).unwrap().ocultos), (vec!["animation.raro.ground_idle".to_string()], &vec!["ala".to_string()]));
        assert!(s.partes(Some(&pie), Some("animation.raro.air_fly")).unwrap().ocultos.is_empty());
        assert_eq!(color(&abre("bruja+verde").unwrap().capas[1].normal), [0, 250, 0, 255]);
        assert!(abre("nada").err().unwrap().contains("nada"));
        let c = Carpeta::nueva(&d);
        assert_eq!((aspectos(&c), sueltos(&c).len()), (vec![("raro".into(), "bruja".into())], 0));
        std::fs::remove_dir_all(&d).unwrap();
    }
    /// Un pack con muchos: a cada uno, sus animaciones; y quien no trae las suyas, las de Cobblemon, no las del vecino.
    #[test]
    fn cada_uno_con_sus_animaciones() {
        let d = std::env::temp_dir().join(format!("skin varios {}", std::process::id()));
        let b = d.join("assets/cobblemon/bedrock/pokemon");
        let geo = r#"{"minecraft:geometry":[{"description":{"identifier":"geometry.x"},"bones":[{"name":"body","cubes":[{"origin":[0,0,0],"size":[1,1,1],"uv":[0,0]}]}]}]}"#;
        for (n, otras) in [("annihilape", vec!["ground_idle", "water_idle"]), ("farigiraf", vec!["ground_idle", "cry"]), ("porygonz", vec![])] {
            escribe(&b.join(format!("models/{n}/{n}_christmas.geo.json")), geo.as_bytes()).unwrap();
            let poser = if n == "porygonz" { "" } else { &format!(r#""poser":"cobblemon:{n}","#) };
            let r = format!(r#"{{"species":"cobblemon:{n}","variations":[{{"aspects":["christmas"],{poser}"model":"cobblemon:{n}_christmas.geo","texture":"cobblemon:t.png"}}]}}"#);
            escribe(&b.join(format!("resolvers/{n}/1_{n}.json")), r.as_bytes()).unwrap();
            if !otras.is_empty() {
                let a: Vec<String> = otras.iter().map(|a| format!(r#""animation.{n}.{a}":{{"loop":true,"animation_length":1}}"#)).collect();
                escribe(&b.join(format!("animations/{n}/{n}.animation.json")), format!(r#"{{"animations":{{{}}}}}"#, a.join(",")).as_bytes()).unwrap();
                let p = format!(r#"{{"poses":{{"standing":{{"poseTypes":["STAND"],"animations":["q.bedrock('{n}','ground_idle')"]}}}}}}"#);
                escribe(&b.join(format!("posers/{n}.json")), p.as_bytes()).unwrap();
            }
        }
        let b = Biblioteca::nueva(Indice::default(), Almacen::Vacio);
        let de = |n: &str| {
            let s = b.abre(&Origen::Pack { raiz: d.clone(), especie: n.into(), aspecto: "christmas".into() }, false).unwrap();
            let pie = s.postura("standing").map(|p| p.clips).unwrap_or_default();
            (s.clips.iter().map(|c| c.nombre.clone()).collect::<Vec<_>>(), pie)
        };
        assert_eq!(de("farigiraf"), (vec!["animation.farigiraf.ground_idle".into(), "animation.farigiraf.cry".into()], vec!["animation.farigiraf.ground_idle".into()]));
        assert_eq!(de("annihilape").0.len(), 2);
        assert_eq!(de("porygonz"), (vec![], vec![]));
        std::fs::remove_dir_all(&d).unwrap();
    }
    /// Una shiny con el modelo de la normal pero con su poser trae sus propias animaciones: hay que leerla aparte.
    #[test]
    fn la_shiny_con_su_propio_poser() {
        let d = std::env::temp_dir().join(format!("skin shiny {}", std::process::id()));
        let b = d.join("assets/cobblemon/bedrock/pokemon");
        let pon = |r: &str, t: &str| escribe(&b.join(r), t.as_bytes()).unwrap();
        pon("models/x.geo.json", r#"{"minecraft:geometry":[{"bones":[{"name":"body","cubes":[{"origin":[0,0,0],"size":[1,1,1],"uv":[0,0]}]}]}]}"#);
        for (n, c) in [("rojo", [200, 0, 0, 255]), ("azul", [0, 0, 200, 255])] {
            let mut p = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(2, 2, image::Rgba(c)).write_to(&mut p, image::ImageFormat::Png).unwrap();
            escribe(&d.join(format!("assets/cobblemon/textures/{n}.png")), p.get_ref()).unwrap();
        }
        for n in ["x", "x_shiny"] {
            pon(&format!("posers/{n}.json"), &format!(r#"{{"poses":{{"standing":{{"poseTypes":["STAND"],"animations":["q.bedrock('{n}','ground_idle')"]}}}}}}"#));
            pon(&format!("animations/{n}.animation.json"), &format!(r#"{{"animations":{{"animation.{n}.ground_idle":{{"loop":true,"animation_length":1}}}}}}"#));
        }
        let textura = |n: &str| format!(r#""texture":"cobblemon:textures/{n}.png""#);
        let r = |poser: &str| {
            let (rojo, azul) = (textura("rojo"), textura("azul"));
            format!(
                r#"{{"species":"cobblemon:x","variations":[{{"aspects":["bruja"],"model":"cobblemon:x.geo","poser":"cobblemon:x",{rojo}}},{{"aspects":["bruja","shiny"],{poser}{azul}}}]}}"#
            )
        };
        let ve = |shiny| {
            let s = Biblioteca::nueva(Indice::default(), Almacen::Vacio).abre(&Origen::Pack { raiz: d.clone(), especie: "x".into(), aspecto: "bruja".into() }, shiny).unwrap();
            (s.shiny_aparte, s.postura("standing").unwrap().clips, s.textura.en(0.0).rgba[2] > 100)
        };
        pon("resolvers/x.json", &r(r#""poser":"cobblemon:x_shiny","#));
        assert_eq!(ve(false), (true, vec!["animation.x.ground_idle".to_string()], false));
        assert_eq!(ve(true).1, ["animation.x_shiny.ground_idle"]);
        assert!(ve(true).2, "no lleva su textura");
        // si solo cambia un ataque y lo demás es de la normal, entre los dos que se llaman igual va antes el que nombra su poser
        pon("animations/x.animation.json", r#"{"animations":{"animation.x.ground_idle":{"loop":true},"animation.x.tajo":{},"animation.x.salto":{}}}"#);
        pon("animations/x_shiny.animation.json", r#"{"animations":{"animation.x_shiny.tajo":{},"animation.x_shiny.salto":{}}}"#);
        pon(
            "posers/x_shiny.json",
            r#"{"animations":{"tajo":"q.bedrock_primary('x_shiny', 'tajo')","salto":"q.bedrock_primary('x', 'salto')"},"poses":{"standing":{"poseTypes":["STAND"],"animations":["q.bedrock('x','ground_idle')"]}}}"#,
        );
        let s = Biblioteca::nueva(Indice::default(), Almacen::Vacio).abre(&Origen::Pack { raiz: d.clone(), especie: "x".into(), aspecto: "bruja".into() }, true).unwrap();
        let primero = |k: &str| s.clips.iter().map(|c| c.nombre.as_str()).find(|n| n.ends_with(k)).unwrap();
        assert_eq!((primero("tajo"), primero("salto"), s.clips.len()), ("animation.x_shiny.tajo", "animation.x.salto", 5));
        // (con el de la normal, basta con cambiarle la textura)
        for poser in ["", r#""poser":"cobblemon:x","#] {
            pon("resolvers/x.json", &r(poser));
            assert_eq!(ve(true), (false, vec!["animation.x.ground_idle".to_string()], false));
        }
        std::fs::remove_dir_all(&d).unwrap();
    }
    /// Lo que hace el juego con varios archivos de la misma especie, la base, el orden y lo mal escrito.
    #[test]
    fn se_resuelve_como_en_el_juego() {
        let d = std::env::temp_dir().join(format!("skin resuelve {}", std::process::id()));
        let b = d.join("assets/cobblemon/bedrock/pokemon");
        let pon = |r: &str, t: &str| escribe(&b.join(r), t.as_bytes()).unwrap();
        let geo = |n: usize| {
            format!(
                r#"{{"minecraft:geometry":[{{"description":{{"identifier":"geometry.x"}},"bones":[{{"name":"body","cubes":[{}]}}]}}]}}"#,
                vec![r#"{"origin":[0,0,0],"size":[1,1,1],"uv":[0,0]}"#; n].join(",")
            )
        };
        (1..=3).for_each(|n| pon(&format!("models/x{n}.geo.json"), &geo(n)));
        for (n, c) in [("rojo", [200, 0, 0, 255]), ("azul", [0, 0, 200, 255])] {
            let mut p = std::io::Cursor::new(Vec::new());
            image::RgbaImage::from_pixel(2, 2, image::Rgba(c)).write_to(&mut p, image::ImageFormat::Png).unwrap();
            escribe(&d.join(format!("assets/cobblemon/textures/{n}.png")), p.get_ref()).unwrap();
        }
        let r = |orden: i32, v: &str| format!(r#"{{"species":"cobblemon:x","order":{orden},"variations":[{v}]}}"#);
        // la base, con su capa; y la misma skin en dos archivos: manda el de más `order`, aunque se lea antes
        pon(
            "resolvers/x/z_base.json",
            &r(
                0,
                r#"{"aspects":[],"poser":"cobblemon:x","model":"cobblemon:x1.geo","texture":"cobblemon:textures/rojo.png","layers":[{"name":"fuego","texture":"cobblemon:textures/rojo.png","emissive":true}]}"#,
            ),
        );
        pon("resolvers/x/a.json", &r(5, r#"{"aspects":["bruja"],"model":"cobblemon:x2.geo","texture":"cobblemon:textures/azul.png"}"#));
        pon("resolvers/x/b.json", &r(1, r#"{"aspects":["bruja"],"model":"cobblemon:x1.geo","texture":"cobblemon:textures/rojo.png"}"#));
        // dos megas, cada una en su archivo; y una que solo existe en shiny
        pon("resolvers/x/c.json", &r(6, r#"{"aspects":["mega","bruja"],"model":"cobblemon:x3.geo"}"#));
        pon("resolvers/x/d.json", &r(6, r#"{"aspects":["mega","mago"],"model":"cobblemon:x2.geo"}, {"aspects":["shiny","radiante"],"texture":"cobblemon:textures/azul.png"}"#));
        // un poser escrito a la antigua, con comentarios y condiciones
        pon(
            "posers/x.json",
            r#"{ // nota
            "poses": {"aire": {"poseTypes": ["STAND"], "condition": "q.in_air", "animations": ["bedrock(x, volar)"]},
                      "suelo": {"poseTypes": ["stand"], "animations": ["bedrock(x, ground_idle)", {"animation": "q.bedrock('x', 'siesta')", "condition": "!q.is_ridden"}, {"animation": "q.bedrock('x', 'montado')", "condition": "q.is_ridden"}]}},
            "scale": .5 }"#,
        );
        let a = |n: &str| format!(r#""animation.x.{n}":{{"loop":true,"animation_length":1}}"#);
        pon("animations/x/x.animation.json", &format!(r#"{{"animations":{{{}}}}}"#, ["ground_idle", "siesta", "montado", "volar"].map(a).join(",")));
        let b = Biblioteca::nueva(Indice::default(), Almacen::Vacio);
        let abre = |a: &str| b.abre(&Origen::Pack { raiz: d.clone(), especie: "x".into(), aspecto: a.into() }, false).unwrap();
        let color = |s: &Serie| if s.en(0.0).rgba[0] > 100 { "rojo" } else { "azul" };
        let ve = |a: &str| {
            let s = abre(a);
            (s.modelo.cubos.len(), color(&s.textura), s.capas.len(), s.solo_shiny)
        };
        assert_eq!((ve(""), ve("bruja"), ve("mega+bruja"), ve("mega+mago")), ((1, "rojo", 1, false), (2, "azul", 1, false), (3, "azul", 1, false), (2, "rojo", 1, false)));
        assert_eq!(ve("radiante"), (1, "rojo", 1, true));
        assert_eq!(color(abre("radiante").shiny.as_ref().unwrap()), "azul");
        assert_eq!(abre("bruja").postura("standing").unwrap().clips, ["animation.x.ground_idle", "animation.x.siesta"]);
        assert!(b.abre(&Origen::Pack { raiz: d.clone(), especie: "x".into(), aspecto: "nada".into() }, false).is_err());
        // un poser que no hay quien lo lea no impide verla
        escribe(&d.join("assets/cobblemon/bedrock/pokemon/posers/x.json"), b"{\"poses\": roto").unwrap();
        assert!(abre("bruja").avisos.contains(&"poser-roto"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
