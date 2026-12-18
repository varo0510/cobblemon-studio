//! Una skin lista para pintar: modelo, texturas, capas, animaciones y posturas. Sale de un pack (como la lee Cobblemon:
//! resolver → modelo y capas, poser → posturas), de los modelos de Cobblemon o de archivos sueltos.
use crate::anim::Clip;
use crate::fuente::{Album, Almacen, Carpeta, Imagen};
use crate::geo::Modelo;
use crate::indice::{Entrada, Indice, PoseIndice, PosesIndice};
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
    pub fotogramas: Vec<Arc<Imagen>>,
}
impl Serie {
    fn fija(i: Imagen) -> Serie {
        Serie { fps: 0.0, fotogramas: vec![Arc::new(i)] }
    }
    pub fn en(&self, t: f64) -> &Arc<Imagen> {
        let n = if self.fps > 0.0 { (t.max(0.0) * self.fps) as usize } else { 0 };
        &self.fotogramas[n % self.fotogramas.len()]
    }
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
    /// Opacidad desde la que se ve un píxel: el 10 %, como el juego, salvo que el modelo pida otra cosa.
    pub corte: f32,
    pub particulas: Vec<(String, Value)>,
    /// La shiny de esta skin es otro modelo: hay que leerla aparte.
    pub shiny_aparte: bool,
    pack: Option<Arc<Carpeta>>,
}

static BEDROCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"q\.bedrock(_primary|_stateful)?\(\s*'([^']+)'\s*,\s*'([^']+)'").unwrap());
static GESTO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"q\.bedrock_quirk\(\s*'([^']+)'\s*,\s*'([^']+)'").unwrap());

fn parte_poser(s: &str) -> Option<(String, Junta)> {
    let m = BEDROCK.captures(s)?;
    let j = match m.get(1).map(|x| x.as_str()) {
        Some("_primary") => Junta::Encima,
        Some(_) => Junta::Suma,
        None => Junta::Base,
    };
    Some((format!("animation.{}.{}", &m[2], &m[3]), j))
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
                tipos: textos(&p["poseTypes"]),
                batalla: p["isBattle"].as_bool().unwrap_or(false),
                animaciones: textos(&p["animations"]),
                gestos: textos(&p["quirks"]),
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
        let otras = poses.into_iter().flat_map(|p| p.keys()).filter(|k| *k != "standing" && *k != "battle");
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
        let (nombre, pose) = p.iter().find(|x| x.0 == que).or_else(|| p.iter().find(suya)).or_else(|| p.iter().find(|x| que == "battle" && x.1.batalla))?;
        let clips = pose.animaciones.iter().filter_map(|s| parte_poser(s)).map(|x| x.0).filter(|c| self.clip(c).is_some()).collect();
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
    let (w, h) = (m.ancho.min(1024.0) as u32, m.alto.min(1024.0) as u32);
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
    textura: (f64, Vec<String>),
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

    /// `shiny`: solo cambia algo si esa skin tiene otro modelo para su shiny.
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
        Ok(Serie { fps, fotogramas })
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
        let capas = e.capas.iter().filter_map(|c| {
            Some(Capa {
                nombre: String::new(),
                brilla: c.e == 1,
                translucida: c.tr == 1,
                solo_delante: c.c == 1,
                normal: vale_capa(self.serie(&c.t, c.fps))?,
                shiny: c.s.as_ref().and_then(|s| vale_capa(self.serie(s, c.fps))),
            })
        });
        let capas = capas.collect();
        Ok(sin_pack(e, modelo, clips, avisos, textura, shiny, capas, None))
    }

    fn de_pack(&self, c: Arc<Carpeta>, especie: &str, aspecto: &str, shiny: bool) -> Res<Skin> {
        let todos = c.lista();
        let lee = |r: &str| json(&c.lee(r)?);
        let suyos: Vec<Value> = todos.iter().filter(|r| es_resolver(r)).filter_map(|r| lee(r).ok()).filter(|r| especie_de(r) == especie).collect();
        let mut partes = aspecto.split('+');
        let primero = partes.next().unwrap_or("");
        let extras: Vec<&str> = partes.collect();
        let vale = |v: &Value| {
            let a = aspectos_de(v);
            let es = if primero.is_empty() { a.is_empty() } else { primero != "shiny" && a.iter().any(|x| x == primero) };
            es && (tiene(v, "model") || tiene(v, "texture"))
        };
        let elegido = suyos.iter().find(|r| variaciones(r).iter().any(vale)).ok_or_else(|| {
            let con = if aspecto.is_empty() { String::new() } else { format!(" con el aspecto «{aspecto}»") };
            format!("No encuentro en el pack un resolver de {especie}{con}")
        })?;

        // como Cobblemon: en orden, cada variación cuyos aspectos tenga TODOS el Pokémon; las capas van por nombre
        let junta = |shiny: bool| -> Junto {
            let mut es: HashSet<&str> = extras.iter().copied().chain([primero]).collect();
            if shiny {
                es.insert("shiny");
            }
            let (mut out, mut capas) = (Map::new(), None::<Vec<(String, &Value)>>);
            for v in variaciones(elegido) {
                let a = aspectos_de(v);
                if (a.is_empty() && !primero.is_empty()) || !a.iter().all(|x| es.contains(x.as_str())) {
                    continue;
                }
                for k in ["model", "poser", "texture"] {
                    if tiene(v, k) {
                        out.insert(k.into(), v[k].clone());
                    }
                }
                let Some(ls) = v["layers"].as_array() else { continue };
                let m = capas.get_or_insert_default();
                for (i, l) in ls.iter().enumerate() {
                    let n = l["name"].as_str().filter(|s| !s.is_empty()).map_or_else(|| format!("capa{i}"), str::to_string);
                    match m.iter_mut().find(|x| x.0 == n) {
                        Some(x) => x.1 = l,
                        None => m.push((n, l)),
                    }
                }
            }
            (out, capas)
        };
        let (normal, con) = (junta(false), junta(true));
        let modelo_de = |j: &Junto| j.0.get("model").cloned();
        let shiny_aparte = !shiny && modelo_de(&con).is_some() && modelo_de(&normal).is_some() && modelo_de(&con) != modelo_de(&normal);
        let (mut n, capas_n) = if shiny { con.clone() } else { normal };
        // una skin que solo cambia la textura no dice el modelo: es el de la especie
        if !n.contains_key("model") {
            for v in suyos.iter().flat_map(variaciones).filter(|v| aspectos_de(v).is_empty()) {
                for k in ["model", "poser", "texture"] {
                    if !n.contains_key(k) && tiene(v, k) {
                        n.insert(k.into(), v[k].clone());
                    }
                }
            }
        }
        let texto = |k: &str| n.get(k).and_then(Value::as_str).map(sin_espacio).unwrap_or("");

        // el modelo: por el nombre del archivo, o por su identificador
        let cual = texto("model").trim_end_matches(".geo");
        // lo de Cobblemon: el modelo que se nombra si es suyo (typhlosion_hisuian en un pack de typhlosion), o el de la especie
        let exacto = if cual.is_empty() { None } else { self.indice.por_nombre(cual) };
        let serie = exacto.or_else(|| self.indice.de_especie(especie));
        let geos = || todos.iter().filter(|r| es_de(r, "models") && r.ends_with(".geo.json"));
        let por_nombre = || geos().find(|r| r.ends_with(&format!("/{cual}.geo.json"))).map(|r| lee(r));
        let por_id = || geos().filter_map(|r| lee(r).ok()).find(|g| g["minecraft:geometry"][0]["description"]["identifier"].as_str() == Some(&format!("geometry.{cual}"))).map(Ok);
        let suyo = if cual.is_empty() { None } else { por_nombre().or_else(por_id) };
        let modelo = match (suyo, serie) {
            (Some(g), _) => Modelo::lee(&g?)?,
            (None, Some(e)) if cual.is_empty() || cual == especie || exacto.is_some() => Modelo::lee(&json(&self.almacen.lee(&e.geo)?)?)?,
            _ if cual.is_empty() => return Err(format!("La variación {aspecto} no tiene modelo")),
            _ => return Err(format!("No encuentro {cual}.geo.json: ni en el pack ni entre los modelos de Cobblemon")),
        };

        // texturas y capas
        let rutas = |t: &Value| match t.as_str() {
            Some(s) => (0.0, vec![ruta(s).to_string()]),
            None => (numero(&t["fps"]).filter(|x| *x != 0.0).unwrap_or(8.0), textos(&t["frames"]).iter().map(|f| ruta(f).to_string()).collect()),
        };
        let abre = |t: &(f64, Vec<String>)| -> Res<Serie> {
            let fotogramas = t.1.iter().map(|r| self.imagen_de(&c, r)).collect::<Res<Vec<_>>>()?;
            if fotogramas.is_empty() { Err("no está: sin imágenes".into()) } else { Ok(Serie { fps: t.0, fotogramas }) }
        };
        let capas_de = |ls: &Option<Vec<(String, &Value)>>| -> Vec<CapaPack> {
            let con_textura = ls.iter().flatten().filter(|(_, l)| tiene(l, "texture") && l["enabled"] != Value::Bool(false));
            let capa = |(n, l): &(String, &Value)| {
                let si = |k: &str| l[k] == Value::Bool(true) || l[k].as_str() == Some("true");
                CapaPack { nombre: n.clone(), textura: rutas(&l["texture"]), brilla: si("emissive"), translucida: si("translucent"), solo_delante: si("translucent_cull") }
            };
            con_textura.map(capa).filter(|c| c.textura.1.first().is_some_and(|r| c.brilla || todos.contains(r))).collect()
        };
        let mut avisos = Vec::new();
        let base = n.get("texture").map(&rutas);
        let textura = o_relleno(base.as_ref().map_or(Err("no está".into()), abre), &modelo, &mut avisos);
        let (tex_shiny, capas_shiny) = match con.0.get("texture") {
            Some(t) if Some(t) != n.get("texture") => (Some(rutas(t)), Some(capas_de(if con.1.is_some() { &con.1 } else { &capas_n }))),
            _ => {
                let suya = base.map(|(fps, rs)| (fps, rs.iter().map(|r| nombre_shiny(r)).collect::<Vec<_>>()));
                (suya.filter(|t| t.1.first().is_some_and(|r| todos.contains(r))), None)
            }
        };
        let shiny = tex_shiny.and_then(|t| abre(&t).ok());
        let capas = capas_de(&capas_n).into_iter().filter_map(|x| {
            let otra = capas_shiny.iter().flatten().find(|y| y.nombre == x.nombre && y.textura.1 != x.textura.1);
            Some(Capa {
                normal: vale_capa(abre(&x.textura))?,
                shiny: otra.and_then(|y| vale_capa(abre(&y.textura))),
                nombre: x.nombre,
                brilla: x.brilla,
                translucida: x.translucida,
                solo_delante: x.solo_delante,
            })
        });
        let capas = capas.collect();

        // animaciones: las de todo el pack (las del poser pueden estar en cualquier archivo)
        let mut anims = Map::new();
        let mut une = |v: Value| {
            if let Some(a) = v["animations"].as_object() {
                anims.extend(a.clone());
            }
        };
        for r in todos.iter().filter(|r| es_de(r, "animations") && r.ends_with(".json")) {
            lee(r).into_iter().for_each(&mut une);
        }
        let pos = format!("/{}.json", texto("poser"));
        let poser = todos.iter().find(|r| es_de(r, "posers") && r.ends_with(&pos)).map(|r| lee(r)).transpose()?;
        let suya = |n: &str| n.split('.').nth(1) == Some(especie);
        let (mut poses, mut de_cobblemon) = (None, Vec::new());
        if poser.is_none()
            && !anims.keys().any(|n| suya(n))
            && let Some(e) = serie
        {
            poses = e.poses.as_ref();
            if let Ok(v) = self.animaciones(e)
                && let Some(a) = v["animations"].as_object()
            {
                // (no siempre llevan el nombre de la especie: typhlosion_hisuian)
                de_cobblemon = a.keys().cloned().collect();
                anims.extend(a.clone());
            }
        }
        let clips: Vec<Clip> = anims.iter().map(|(n, a)| Clip::lee(n, a)).collect();
        let poser = poser.map(|p| Poser::lee(&p)).unwrap_or_else(|| {
            let nombres: Vec<&str> = clips.iter().map(|c| c.nombre.as_str()).filter(|n| suya(n) || de_cobblemon.iter().any(|x| x == n)).collect();
            Poser::de_serie(&nombres, poses)
        });
        let particulas = todos.iter().filter(|r| sin_espacio(r).starts_with("bedrock/particles/") && r.ends_with(".json")).filter_map(|r| {
            let p = lee(r).ok()?;
            let id = sin_espacio(p["particle_effect"]["description"]["identifier"].as_str()?).to_string();
            Some((id, p))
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
            corte: 0.1,
            particulas,
            shiny_aparte,
            pack: Some(c.clone()),
        })
    }
}

/// Un modelo de una carpeta al que no apunta ningún resolver: con la textura y la animación que se llamen como él.
fn suelto(c: Arc<Carpeta>, rel: &str) -> Res<Skin> {
    let n = rel.rsplit('/').next().unwrap_or(rel).trim_end_matches(".geo.json");
    let lee = |fin: &str| -> Res<Vec<u8>> {
        let f = format!("{n}{fin}");
        let r = c.lista().iter().find(|r| r.rsplit('/').next() == Some(&f)).ok_or_else(|| format!("no está: {f}"))?;
        c.lee(r)
    };
    let serie = |fin: &str| Imagen::lee(&lee(fin)?).map(Serie::fija);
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
    Skin { especie: e.name.clone(), aspecto: String::new(), avisos, modelo, clips, poser, textura, shiny, capas, corte, particulas: vec![], shiny_aparte: false, pack }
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
        let Ok(r) = c.lee(r).and_then(|b| json(&b)) else { continue };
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
        let Ok(r) = c.lee(r).and_then(|b| json(&b)) else { continue };
        usados.extend(variaciones(&r).iter().filter_map(|v| v["model"].as_str()).map(|m| sin_espacio(m).trim_end_matches(".geo").to_string()));
    }
    let nombre = |r: &str| r.rsplit('/').next().unwrap_or("").trim_end_matches(".geo.json").to_string();
    c.lista().iter().filter(|r| r.ends_with(".geo.json") && !usados.contains(&nombre(r))).cloned().collect()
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
}
