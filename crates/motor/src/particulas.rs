//! Las partículas de las skins (formato Snowstorm), como las simula la app de siempre: mismas cuentas, en el mismo orden.
use crate::escena::Actor;
use crate::posa::{Colocado, postura};
use glam::{DMat4, DQuat, DVec3};
use lector::fuente::Imagen;
use lector::molang::{Entorno, Expr, Tabla, compila};
use lector::numero;
use lector::skin::Skin;
use serde_json::Value;
use std::sync::Arc;

/// Un bloque son 16 unidades del modelo.
const U: f64 = 16.0;

/// Azar con semilla: la misma escena da siempre la misma foto.
#[derive(Clone)]
pub struct Azar(u32);
impl Azar {
    pub fn nuevo(semilla: u32) -> Azar {
        Azar(semilla)
    }
    fn de_texto(s: &str) -> Azar {
        Azar(s.encode_utf16().fold(2166136261u32, |h, c| (h ^ c as u32).wrapping_mul(16777619)))
    }
    pub fn uno(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// Lo que una fórmula puede preguntar.
#[derive(Clone, Copy, Default)]
struct Datos {
    r: [f64; 4],
    er: [f64; 4],
    edad: f64,
    vida: f64,
    edad_emisor: f64,
    vida_emisor: f64,
}
struct En<'a> {
    d: &'a Datos,
    curvas: &'a [Curva],
    azar: &'a mut Azar,
}
const CURVA: u16 = 100;
impl Entorno for En<'_> {
    fn var(&mut self, id: u16) -> f64 {
        match id {
            0..4 => self.d.r[id as usize],
            4..8 => self.d.er[id as usize - 4],
            8 => self.d.edad,
            9 => self.d.vida,
            10 => self.d.edad_emisor,
            11 => self.d.vida_emisor,
            _ => self.curvas.get((id - CURVA) as usize).map_or(0.0, |c| c.en(self.d, self.azar)),
        }
    }
    fn azar(&mut self) -> f64 {
        self.azar.uno()
    }
}
fn variable(curvas: &[String], pre: &str, nom: &str) -> Option<u16> {
    if pre != "variable" {
        return None;
    }
    if let Some(i) = curvas.iter().position(|c| c == nom) {
        return Some(CURVA + i as u16);
    }
    Some(match nom {
        "particle_age" => 8,
        "particle_lifetime" => 9,
        "emitter_age" => 10,
        "emitter_lifetime" => 11,
        _ => {
            let (base, n) = nom.strip_prefix("particle_random_").map(|n| (0, n)).or_else(|| nom.strip_prefix("emitter_random_").map(|n| (4, n)))?;
            base + (n.parse::<u16>().ok().filter(|n| (1..=4).contains(n) && nom.len() < 18)? - 1)
        }
    })
}

#[derive(Clone)]
struct F(Expr);
impl F {
    fn lee(v: &Value, curvas: &[String]) -> F {
        F(match v {
            Value::Number(n) => Expr::Num(n.as_f64().unwrap_or(0.0)),
            Value::String(s) => compila(s, Tabla::Particulas, &|p, n| variable(curvas, p, n)).unwrap_or(Expr::Num(0.0)),
            _ => Expr::Num(0.0),
        })
    }
    fn o(v: &Value, si_no: f64, curvas: &[String]) -> F {
        if v.is_null() { F(Expr::Num(si_no)) } else { F::lee(v, curvas) }
    }
}

#[derive(Clone)]
struct Curva {
    tipo: String,
    entrada: F,
    ancho: F,
    nodos: Vec<F>,
}
impl Curva {
    fn en(&self, d: &Datos, azar: &mut Azar) -> f64 {
        let mut v = |f: &F| f.0.valor(&mut En { d, curvas: &[], azar });
        let (x, w) = (v(&self.entrada), v(&self.ancho));
        let u = (x / if w == 0.0 { 1.0 } else { w }).clamp(0.0, 1.0);
        let n = self.nodos.len();
        let mut nodo = |i: usize| v(&self.nodos[i.min(n - 1)]);
        if self.tipo == "bezier" && n == 4 {
            let w = 1.0 - u;
            return w * w * w * nodo(0) + 3.0 * w * w * u * nodo(1) + 3.0 * w * u * u * nodo(2) + u * u * u * nodo(3);
        }
        if self.tipo == "catmull_rom" && n > 3 {
            let s = u * (n - 3) as f64;
            let i = (n - 4).min(s as usize);
            let t = s - i as f64;
            let [a, b, d, e] = [0, 1, 2, 3].map(|j| nodo(i + j));
            return 0.5 * (2.0 * b + (d - a) * t + (2.0 * a - 5.0 * b + 4.0 * d - e) * t * t + (3.0 * b - a - 3.0 * d + e) * t * t * t);
        }
        let s = u * (n - 1) as f64;
        let i = (n - 1).min(s as usize);
        let a = nodo(i);
        a + (nodo(i + 1) - nodo(i)) * (s - i as f64)
    }
}

enum Tinte {
    Fijo([f64; 4]),
    Formulas(Vec<F>),
    Degradado(F, Vec<(f64, [f64; 4])>),
}
struct Tira {
    paso: [F; 2],
    fps: F,
    max: F,
    vida: bool,
    bucle: bool,
}
struct Uv {
    ancho: f64,
    alto: f64,
    base: [F; 2],
    tam: [F; 2],
    tira: Option<Tira>,
}
enum Forma {
    Punto,
    Esfera(F),
    Disco(F, DQuat),
    Caja([F; 3]),
}

/// Un tipo de partícula del pack.
struct Clase {
    id: String,
    textura: Arc<Imagen>,
    aditivo: bool,
    recorte: bool,
    curvas: Vec<Curva>,
    activo: F,
    ritmo: Option<(F, F)>,
    golpe: Option<F>,
    uv: Option<Uv>,
    forma: Forma,
    superficie: bool,
    aparta: [F; 3],
    dir: Option<[F; 3]>,
    adentro: bool,
    ruta: Option<[F; 3]>,
    ruta_giro: Option<F>,
    velocidad: F,
    acel: [F; 3],
    roce: F,
    vida: F,
    tam: [F; 2],
    tinte: Tinte,
    giro: F,
    giro_vel: F,
    local: bool,
    choca: Option<f64>,
    cara: String,
}

fn hex(s: &str) -> [f64; 4] {
    let h = s.trim_start_matches('#');
    let h = if h.len() == 8 { h.to_string() } else { format!("FF{h}") };
    let par = |i: usize| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(255) as f64 / 255.0;
    [par(2), par(4), par(6), par(0)]
}

impl Clase {
    fn lee(skin: &Skin, id: &str, json: &Value) -> Option<Clase> {
        let pe = &json["particle_effect"];
        let c = |k: &str| &pe["components"][format!("minecraft:{k}")];
        let r = &pe["description"]["basic_render_parameters"];
        let ruta = r["texture"].as_str().unwrap_or("");
        let textura = [ruta.replacen("textures/particles/", "textures/particle/", 1), ruta.to_string()].iter().find_map(|t| skin.imagen(&format!("{t}.png")).ok())?;
        let mut nombres = Vec::new();
        let mut curvas = Vec::new();
        for (k, v) in pe["curves"].as_object().into_iter().flatten() {
            let Some(ns) = v["nodes"].as_array().filter(|n| !n.is_empty()) else { continue };
            let k = k.to_lowercase();
            nombres.push(k.strip_prefix("variable.").or(k.strip_prefix("v.")).unwrap_or(&k).to_string());
            curvas.push(Curva {
                tipo: v["type"].as_str().unwrap_or("").into(),
                entrada: F::lee(&v["input"], &[]),
                ancho: F::o(&v["horizontal_range"], 1.0, &[]),
                nodos: ns.iter().map(|n| F::lee(n, &[])).collect(),
            });
        }
        let n = &nombres[..];
        let uno = |v: &Value, d: f64| F::o(v, d, n);
        let tres = |v: &Value| [0, 1, 2].map(|i| F::lee(&v[i], n));
        let dos = |v: &Value, d: [f64; 2]| if v.is_array() { [F::lee(&v[0], n), F::lee(&v[1], n)] } else { d.map(|x| F(Expr::Num(x))) };
        let (esfera, disco, caja, punto) = (c("emitter_shape_sphere"), c("emitter_shape_disc"), c("emitter_shape_box"), c("emitter_shape_point"));
        let suya = [esfera, disco, caja, punto].into_iter().find(|f| f.is_object()).unwrap_or(&Value::Null);
        let forma = if esfera.is_object() {
            Forma::Esfera(uno(&esfera["radius"], 0.0))
        } else if disco.is_object() {
            let p = &disco["plane_normal"];
            let v = if p.is_array() {
                DVec3::from([0, 1, 2].map(|i| numero(&p[i]).unwrap_or(0.0)))
            } else {
                match p.as_str() {
                    Some("x") => DVec3::X,
                    Some("z") => DVec3::Z,
                    _ => DVec3::Y,
                }
            };
            Forma::Disco(uno(&disco["radius"], 0.0), DQuat::from_rotation_arc(DVec3::Y, v.normalize_or(DVec3::Y)))
        } else if caja.is_object() {
            Forma::Caja(tres(&caja["half_dimensions"]))
        } else {
            Forma::Punto
        };
        let (bb, mov, spin, par, fijo, golpe) = (
            c("particle_appearance_billboard"),
            c("particle_motion_dynamic"),
            c("particle_initial_spin"),
            c("particle_motion_parametric"),
            c("emitter_rate_steady"),
            c("emitter_rate_instant"),
        );
        let u = &bb["uv"];
        let uv = u.as_object().and_then(|_| {
            let (ancho, alto) = (numero(&u["texture_width"]).filter(|x| *x != 0.0).unwrap_or(1.0), numero(&u["texture_height"]).filter(|x| *x != 0.0).unwrap_or(1.0));
            let f = &u["flipbook"];
            if f.is_object() {
                let si = |k: &str| f[k].as_bool() == Some(true);
                let tira = Tira {
                    paso: dos(&f["step_UV"], [0.0; 2]),
                    fps: uno(&f["frames_per_second"], 0.0),
                    max: uno(&f["max_frame"], 1.0),
                    vida: si("stretch_to_lifetime"),
                    bucle: si("loop"),
                };
                return Some(Uv { ancho, alto, base: dos(&f["base_UV"], [0.0; 2]), tam: dos(&f["size_UV"], [ancho, alto]), tira: Some(tira) });
            }
            (!u["uv"].is_null() || !u["uv_size"].is_null()).then(|| Uv { ancho, alto, base: dos(&u["uv"], [0.0; 2]), tam: dos(&u["uv_size"], [ancho, alto]), tira: None })
        });
        let col = &c("particle_appearance_tinting")["color"];
        let tinte = match col {
            Value::String(s) => Tinte::Fijo(hex(s)),
            Value::Array(a) => Tinte::Formulas(a.iter().map(|x| F::lee(x, n)).collect()),
            Value::Object(o) if !o.get("gradient").unwrap_or(&Value::Null).is_null() => {
                let g = &col["gradient"];
                let mut p: Vec<(f64, [f64; 4])> = match g.as_array() {
                    Some(a) => a.iter().enumerate().map(|(i, h)| (i as f64 / (a.len().max(2) - 1) as f64, hex(h.as_str().unwrap_or("")))).collect(),
                    None => g.as_object().into_iter().flatten().filter_map(|(k, h)| Some((k.parse().ok()?, hex(h.as_str().unwrap_or(""))))).collect(),
                };
                p.sort_by(|a, b| a.0.total_cmp(&b.0));
                if p.is_empty() { Tinte::Fijo([1.0; 4]) } else { Tinte::Degradado(F::lee(&col["interpolant"], n), p) }
            }
            _ => Tinte::Fijo([1.0; 4]),
        };
        let material = r["material"].as_str().unwrap_or("");
        let choque = c("particle_motion_collision");
        Some(Clase {
            id: id.into(),
            textura,
            aditivo: material.contains("add"),
            recorte: material.contains("alpha"),
            activo: uno(&c("emitter_lifetime_once")["active_time"], 10.0),
            ritmo: fijo.is_object().then(|| (F::lee(&fijo["spawn_rate"], n), F::lee(&fijo["max_particles"], n))),
            golpe: golpe.is_object().then(|| F::lee(&golpe["num_particles"], n)),
            uv,
            forma,
            superficie: suya["surface_only"].as_bool() == Some(true),
            aparta: tres(&suya["offset"]),
            dir: suya["direction"].is_array().then(|| tres(&suya["direction"])),
            adentro: suya["direction"].as_str() == Some("inwards"),
            ruta: (!par["relative_position"].is_null()).then(|| tres(&par["relative_position"])),
            ruta_giro: (!par["rotation"].is_null()).then(|| F::lee(&par["rotation"], n)),
            velocidad: uno(c("particle_initial_speed"), 0.0),
            acel: tres(&mov["linear_acceleration"]),
            roce: uno(&mov["linear_drag_coefficient"], 0.0),
            vida: uno(&c("particle_lifetime_expression")["max_lifetime"], 1.0),
            tam: dos(&bb["size"], [0.1; 2]),
            tinte,
            giro: uno(&spin["rotation"], 0.0),
            giro_vel: uno(&spin["rotation_rate"], 0.0),
            local: c("emitter_local_space")["position"].as_bool() == Some(true),
            choca: choque.is_object().then(|| numero(&choque["collision_radius"]).unwrap_or(0.0) * U),
            cara: bb["facing_camera_mode"].as_str().unwrap_or("rotate_xyz").into(),
            curvas,
        })
    }
}

struct Emisor {
    clase: usize,
    punto: (usize, DMat4),
    t0: f64,
    r: Azar,
    d: Datos,
    acum: f64,
    vivas: i64,
    sale: i64,
    num: u32,
}
struct Viva {
    emisor: u32,
    clase: usize,
    punto: (usize, DMat4),
    d: Datos,
    pos: DVec3,
    vel: DVec3,
    giro: f64,
    giro_vel: f64,
    /// Su sitio respecto al emisor, si lo acompaña; y dónde nació, si su camino lo dice una fórmula.
    rel: Option<DVec3>,
    nace: Option<DVec3>,
}

/// Una partícula lista para pintar: un cuadrado en la escena.
pub struct Cuadro {
    pub textura: Arc<Imagen>,
    pub aditivo: bool,
    pub corte: f32,
    /// [u0, v0, u1, v1], de arriba a abajo.
    pub uv: [f64; 4],
    pub color: [f64; 4],
    pub sitio: DVec3,
    pub lado_x: DVec3,
    pub lado_y: DVec3,
}

pub struct Simulador {
    clases: Vec<Clase>,
    emisores: Vec<Emisor>,
    vivas: Vec<Viva>,
    azar: Azar,
    escala: f64,
    num: u32,
    /// Lo más que puede seguir en el aire algo desde que se suelta: lo que dura su emisor y lo que vive la última.
    pub memoria: f64,
}

fn punto_en(en: &Colocado, p: &(usize, DMat4)) -> (DVec3, DQuat) {
    let (_, q, t) = (en.huesos[p.0] * p.1).to_scale_rotation_translation();
    (t, if q.is_finite() { q } else { DQuat::IDENTITY })
}

/// El trozo de la textura que toca.
fn trozo(c: &Clase, d: &Datos, azar: &mut Azar) -> [f64; 4] {
    let Some(q) = &c.uv else { return [0.0, 0.0, 1.0, 1.0] };
    let mut v = |f: &F| f.0.valor(&mut En { d, curvas: &c.curvas, azar });
    let mut n = 0.0;
    if let Some(t) = &q.tira {
        let max = v(&t.max).floor().max(1.0);
        n = if t.vida { d.edad / if d.vida == 0.0 { 1.0 } else { d.vida } * max } else { d.edad * v(&t.fps) }.floor();
        n = if t.bucle { n % max } else { n.min(max - 1.0) };
    }
    let mut eje = |i: usize| v(&q.base[i]) + q.tira.as_ref().map_or(0.0, |t| n * v(&t.paso[i]));
    let (x, y) = (eje(0), eje(1));
    let (w, h) = (v(&q.tam[0]), v(&q.tam[1]));
    [x / q.ancho, y / q.alto, (x + w) / q.ancho, (y + h) / q.alto]
}

impl Simulador {
    pub fn nuevo(skin: &Skin) -> Simulador {
        let clases: Vec<Clase> = skin.particulas.iter().filter_map(|(id, j)| Clase::lee(skin, id, j)).collect();
        let mut azar = Azar::nuevo(1);
        let mut dura = |c: &Clase| {
            // (puede ser una fórmula con azar: se mira unas cuantas veces)
            let mut uno = |f: &F| {
                (0..8)
                    .map(|_| {
                        f.0.valor(&mut En {
                            d: &Datos { r: std::array::from_fn(|_| azar.uno()), er: [1.0; 4], vida: 1.0, ..Default::default() },
                            curvas: &[],
                            azar: &mut Azar::nuevo(7),
                        })
                    })
                    .fold(0.0, f64::max)
            };
            uno(&c.vida) + if c.ritmo.is_some() { uno(&c.activo) } else { 0.0 }
        };
        let memoria = clases.iter().map(&mut dura).fold(3.0, f64::max).min(15.0);
        Simulador { memoria, clases, emisores: vec![], vivas: vec![], azar: Azar::nuevo(1), escala: 1.0, num: 0 }
    }

    pub fn vacia(&mut self, escala: f64) {
        self.emisores.clear();
        self.vivas.clear();
        self.azar = Azar::nuevo(1);
        self.escala = escala;
        self.num = 0;
    }

    /// De `t0` a `t1`, con el Pokémon ya colocado en `t1`: nacen las que sueltan sus animaciones y avanzan todas.
    pub fn tramo(&mut self, skin: &Skin, a: &Actor, en: &Colocado, t0: f64, t1: f64) {
        let clips: Vec<String> = match &a.anim {
            Some(n) => vec![n.clone()],
            None => postura(skin, a).map(|p| p.clips).unwrap_or_default(),
        };
        let mut salen = Vec::new();
        for n in &clips {
            let Some(c) = skin.clip(n).filter(|c| !c.sueltas.is_empty()) else { continue };
            let largo = if c.dura == 0.0 { 1.0 } else { c.dura };
            let mut vuelta = (t0 / largo).floor() - 1.0;
            while vuelta <= (t1 / largo).ceil() {
                for s in &c.sueltas {
                    let t = vuelta * largo + s.t;
                    if t < t0 || t >= t1 {
                        continue;
                    }
                    // (el último hueso que tenga ese punto)
                    let punto = skin.modelo.huesos.iter().enumerate().flat_map(|(i, h)| h.puntos.iter().map(move |p| (i, p))).rfind(|(_, p)| p.0 == s.sitio);
                    if let Some((i, p)) = punto {
                        salen.push((t, (i, p.1), &s.efecto, format!("{n}:{}:{}", s.orden, s.cual)));
                    }
                }
                vuelta += 1.0;
            }
        }
        salen.sort_by(|x, y| x.0.total_cmp(&y.0));
        for (t, punto, efecto, semilla) in salen {
            self.emite(lector::sin_espacio(efecto), punto, t, &semilla);
        }
        self.avanza(en, t0, t1);
    }

    fn emite(&mut self, id: &str, punto: (usize, DMat4), t: f64, semilla: &str) {
        let Some(clase) = self.clases.iter().rposition(|c| c.id == id) else { return };
        let c = &self.clases[clase];
        let mut r = Azar::de_texto(semilla);
        let er = std::array::from_fn(|_| r.uno());
        let mut d = Datos { er, vida: 1.0, ..Default::default() };
        let mut v = |f: &F, d: &Datos| f.0.valor(&mut En { d, curvas: &c.curvas, azar: &mut self.azar });
        d.vida_emisor = v(&c.activo, &d);
        let sale = c.golpe.as_ref().map_or(0, |f| (v(f, &d) + 0.5).floor().clamp(0.0, 1e4) as i64);
        self.num += 1;
        self.emisores.push(Emisor { clase, punto, t0: t, r, d, acum: 0.0, vivas: 0, sale, num: self.num });
    }

    fn nace(&mut self, e: usize, en: &Colocado, t: f64) {
        let em = &mut self.emisores[e];
        let c = &self.clases[em.clase];
        let r = &mut em.r;
        let mut d = Datos { r: std::array::from_fn(|_| r.uno()), er: em.d.er, edad: 0.0, vida: 1.0, edad_emisor: t - em.t0, vida_emisor: em.d.vida_emisor };
        let azar = &mut self.azar;
        let mut v = |f: &F, d: &Datos| f.0.valor(&mut En { d, curvas: &c.curvas, azar });
        let (centro, q) = punto_en(en, &em.punto);
        let aparta = DVec3::from(c.aparta.each_ref().map(|f| v(f, &d)));
        let mut lp = aparta;
        match &c.forma {
            Forma::Punto => {}
            Forma::Esfera(radio) => {
                let rad = v(radio, &d);
                let mut p;
                loop {
                    p = DVec3::from_array(std::array::from_fn(|_| r.uno() * 2.0 - 1.0));
                    if p.length_squared() <= 1.0 {
                        break;
                    }
                }
                lp += if c.superficie { p.normalize_or_zero() } else { p } * rad;
            }
            Forma::Disco(radio, plano) => {
                let f = r.uno() * 2.0 * std::f64::consts::PI;
                let lejos = if c.superficie { 1.0 } else { r.uno().sqrt() } * v(radio, &d);
                lp += *plano * DVec3::new(f.cos() * lejos, 0.0, f.sin() * lejos);
            }
            Forma::Caja(m) => {
                let mut p: [f64; 3] = std::array::from_fn(|_| r.uno() * 2.0 - 1.0);
                if c.superficie {
                    let k = (r.uno() * 3.0) as usize % 3;
                    p[k] = if p[k] < 0.0 { -1.0 } else { 1.0 };
                }
                lp += DVec3::from_array([0, 1, 2].map(|i| v(&m[i], &d) * p[i]));
            }
        }
        let mut dir = match &c.dir {
            Some(f) => DVec3::from(f.each_ref().map(|f| v(f, &d))),
            None if c.adentro => aparta - lp,
            None => lp - aparta,
        };
        if dir.length_squared() > 1e-9 {
            dir = dir.normalize();
        }
        let vel = dir * v(&c.velocidad, &d);
        d.vida = v(&c.vida, &d);
        // Hacia arriba es la Y positiva: `PosableModel.updateLocators` da media vuelta al modelo y `LocatorAccess.update`, otra a cada punto.
        // La X (que aquí va reflejada): la del sitio la compensan las formas del juego; la de una dirección escrita a mano no la compensa
        // nadie, y sale hacia el otro lado. Y si el punto va girado, todo gira con él
        let a_escena = |p: DVec3, x: f64| q * (DVec3::new(p.x * x, p.y, p.z) * U * self.escala);
        let (o, vel) = (a_escena(lp, -1.0), a_escena(vel, if c.dir.is_some() { 1.0 } else { -1.0 }));
        trozo(c, &d, azar); // (gasta el mismo azar que la app de siempre)
        let mut v = |f: &F| f.0.valor(&mut En { d: &d, curvas: &c.curvas, azar });
        let (giro, giro_vel) = (v(&c.giro), v(&c.giro_vel));
        em.vivas += 1;
        self.vivas.push(Viva {
            emisor: em.num,
            clase: em.clase,
            punto: em.punto,
            d,
            pos: centro + o,
            vel,
            giro,
            giro_vel,
            rel: c.local.then_some(o),
            nace: c.ruta.is_some().then_some(o),
        });
    }

    fn avanza(&mut self, en: &Colocado, t0: f64, t1: f64) {
        let n = ((t1 - t0) / 0.01).ceil().max(1.0);
        let dt = (t1 - t0) / n;
        for k in 1..=n as usize {
            let t = t0 + dt * k as f64;
            for e in 0..self.emisores.len() {
                if t < self.emisores[e].t0 {
                    continue;
                }
                for _ in 0..std::mem::take(&mut self.emisores[e].sale) {
                    self.nace(e, en, t);
                }
                let em = &self.emisores[e];
                let c = &self.clases[em.clase];
                let Some((ritmo, maximo)) = c.ritmo.as_ref().filter(|_| t - em.t0 <= em.d.vida_emisor) else { continue };
                let d = em.d;
                let mut v = |f: &F| f.0.valor(&mut En { d: &d, curvas: &c.curvas, azar: &mut self.azar });
                let (suma, max) = (v(ritmo) * dt, v(maximo));
                self.emisores[e].acum += suma.min(1e4);
                while self.emisores[e].acum >= 1.0 {
                    self.emisores[e].acum -= 1.0;
                    if (self.emisores[e].vivas as f64) < max {
                        self.nace(e, en, t);
                    }
                }
            }
            let (clases, azar, ue) = (&self.clases, &mut self.azar, U * self.escala);
            for p in &mut self.vivas {
                let c = &clases[p.clase];
                p.d.edad += dt;
                let d = p.d;
                let mut v = |f: &F| f.0.valor(&mut En { d: &d, curvas: &c.curvas, azar });
                if let (Some(ruta), Some(nace)) = (&c.ruta, p.nace) {
                    // su sitio lo dice una fórmula, respecto al emisor
                    let w = DVec3::from(ruta.each_ref().map(&mut v));
                    let (centro, q) = punto_en(en, &p.punto);
                    // (como una dirección: `ParametricParticleMotion` no le compensa la X)
                    p.pos = centro + nace + q * (w * ue);
                    if let Some(g) = &c.ruta_giro {
                        p.giro = v(g);
                    }
                    continue;
                }
                let a = DVec3::from(c.acel.each_ref().map(&mut v));
                let roce = v(&c.roce);
                p.vel += (DVec3::new(-a.x, a.y, a.z) * ue - p.vel * roce) * dt;
                match &mut p.rel {
                    Some(r) => {
                        *r += p.vel * dt;
                        p.pos = punto_en(en, &p.punto).0 + *r;
                    }
                    None => p.pos += p.vel * dt,
                }
                if let Some(suelo) = c.choca.filter(|s| p.pos.y <= *s) {
                    p.pos.y = suelo;
                    p.vel.y = 0.0;
                    p.vel *= (1.0 - 30.0 * dt).max(0.0);
                    p.giro_vel = 0.0;
                }
                p.giro += p.giro_vel * dt;
            }
            let emisores = &mut self.emisores;
            self.vivas.retain(|p| {
                let vive = p.d.edad < p.d.vida;
                if !vive && let Some(e) = emisores.iter_mut().find(|e| e.num == p.emisor) {
                    e.vivas -= 1;
                }
                vive
            });
        }
        self.emisores.retain(|e| t1 - e.t0 <= e.d.vida_emisor || e.vivas > 0 || t1 < e.t0);
    }

    /// Las que hay, de cara a una cámara.
    pub fn cuadros(&self, en: &Colocado, ojo: DVec3, giro: DQuat) -> Vec<Cuadro> {
        let mut azar = self.azar.clone();
        let mut uno = |p: &Viva| {
            let c = &self.clases[p.clase];
            let mut v = |f: &F| f.0.valor(&mut En { d: &p.d, curvas: &c.curvas, azar: &mut azar });
            let tam = c.tam.each_ref().map(&mut v);
            let color = match &c.tinte {
                Tinte::Fijo(k) => *k,
                Tinte::Formulas(f) => std::array::from_fn(|i| f.get(i).map_or((i == 3) as u8 as f64, &mut v)),
                Tinte::Degradado(x, ps) => {
                    let x = v(x);
                    let i = ps.iter().position(|q| x <= q.0).unwrap_or(ps.len());
                    if i == 0 {
                        ps[0].1
                    } else if i == ps.len() {
                        ps[i - 1].1
                    } else {
                        let ((x0, a), (x1, b)) = (ps[i - 1], ps[i]);
                        let k = (x - x0) / if x1 == x0 { 1.0 } else { x1 - x0 };
                        std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k)
                    }
                }
            };
            let vuelta = DQuat::from_rotation_z(-p.giro.to_radians());
            let q = match c.cara.as_str() {
                "rotate_y" => DQuat::from_rotation_y((ojo.x - p.pos.x).atan2(ojo.z - p.pos.z)) * vuelta,
                s if s.starts_with("emitter_transform_") => {
                    let q = punto_en(en, &p.punto).1;
                    let q = match s {
                        "emitter_transform_xz" => q * DQuat::from_rotation_x(-std::f64::consts::FRAC_PI_2),
                        "emitter_transform_yz" => q * DQuat::from_rotation_y(std::f64::consts::FRAC_PI_2),
                        _ => q,
                    };
                    q * vuelta
                }
                s if s.contains("direction") && p.vel.length_squared() > 1e-9 => {
                    let w = giro.inverse() * p.vel;
                    giro * DQuat::from_rotation_z(w.y.atan2(w.x) - std::f64::consts::FRAC_PI_2) * vuelta
                }
                _ => giro * vuelta,
            };
            let lado = tam.map(|s| (s * 2.0 * U * self.escala).max(1e-4));
            let l = crate::luz::lineal([color[0], color[1], color[2]]);
            Cuadro {
                textura: c.textura.clone(),
                aditivo: c.aditivo,
                corte: if c.recorte { 0.05 } else { 0.0 },
                uv: trozo(c, &p.d, &mut azar),
                color: [l[0], l[1], l[2], color[3]],
                sitio: p.pos,
                lado_x: q * DVec3::X * lado[0],
                lado_y: q * DVec3::Y * lado[1],
            }
        };
        self.vivas.iter().map(&mut uno).collect()
    }
    pub fn hay(&self) -> bool {
        !self.vivas.is_empty()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn el_azar_es_el_de_siempre() {
        // los mismos números que da el código de la app actual
        let mut a = Azar::nuevo(1);
        assert_eq!([a.uno(), a.uno()].map(|x| (x * 1e9).round()), [627073941.0, 2735721.0]);
    }
    #[test]
    fn variables() {
        let v = |n: &str| variable(&["talla".into()], "variable", n);
        assert_eq!((v("particle_random_4"), v("emitter_random_1"), v("talla"), v("particle_random_5"), v("rara")), (Some(3), Some(4), Some(CURVA), None, None));
    }
}
