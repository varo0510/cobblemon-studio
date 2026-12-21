//! Las luces. Las intensidades son proporciones: se ajustan solas para que una cara blanca de cara a la luz no se queme.
use crate::escena::{Foco, Luz};
use glam::{DMat4, DVec3};
use lector::fuente::Imagen;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

pub struct Estilo {
    pub id: &'static str,
    pub nombre: &'static str,
    /// Fuerza, color y dirección [derecha, arriba, hacia el fondo] respecto a la cámara.
    pub sol: (f64, &'static str, [f64; 3]),
    pub relleno: (f64, &'static str, [f64; 3]),
    pub contra: (f64, &'static str, [f64; 3]),
    pub cielo: (f64, &'static str, &'static str),
    pub sombra: f64,
    pub propia: bool,
}

#[rustfmt::skip]
pub const ESTILOS: [Estilo; 9] = [
    Estilo { id: "estudio", nombre: "Estudio", sol: (1.1, "#fff4e6", [-0.9, 1.15, -0.8]), relleno: (0.22, "#eef2ff", [1.0, 0.2, -0.5]), contra: (0.4, "#ffffff", [0.5, 0.7, 1.0]), cielo: (0.5, "#fffaf4", "#a39a8c"), sombra: 0.5, propia: true },
    Estilo { id: "suave", nombre: "Suave", sol: (0.6, "#fff3e6", [-0.6, 1.5, -0.9]), relleno: (0.4, "#ffffff", [1.0, 0.5, -0.8]), contra: (0.2, "#ffffff", [0.0, 0.9, 1.0]), cielo: (0.9, "#ffffff", "#c9c2b8"), sombra: 0.3, propia: true },
    Estilo { id: "retrato", nombre: "Retrato", sol: (1.1, "#fff0de", [-0.75, 0.75, -1.0]), relleno: (0.4, "#e6eeff", [1.0, 0.25, -0.6]), contra: (0.7, "#fff6ea", [0.8, 0.7, 0.9]), cielo: (0.35, "#f6f2ff", "#8d8078"), sombra: 0.42, propia: true },
    Estilo { id: "cine", nombre: "Cine", sol: (1.4, "#ffe2bd", [-1.1, 0.85, -0.7]), relleno: (0.22, "#7f9be0", [1.0, 0.15, -0.6]), contra: (1.0, "#9fc0ff", [1.0, 0.5, 0.6]), cielo: (0.3, "#a9bcff", "#3a3446"), sombra: 0.6, propia: true },
    Estilo { id: "dramatico", nombre: "Dramática", sol: (1.8, "#ffffff", [-1.35, 0.75, -0.35]), relleno: (0.08, "#8fa4d8", [1.0, 0.1, -0.6]), contra: (0.9, "#a9c4ff", [0.9, 0.7, 0.7]), cielo: (0.17, "#8b9bd0", "#1d1d2a"), sombra: 0.7, propia: true },
    Estilo { id: "atardecer", nombre: "Atardecer", sol: (1.3, "#ffbe86", [-1.3, 0.5, -0.75]), relleno: (0.32, "#8f96e0", [1.0, 0.4, -0.5]), contra: (0.7, "#ffc98a", [0.6, 0.4, 1.0]), cielo: (0.5, "#cdb4ea", "#8a5f55"), sombra: 0.5, propia: true },
    Estilo { id: "noche", nombre: "Noche", sol: (1.0, "#b4cbff", [0.8, 1.1, -0.85]), relleno: (0.22, "#7f8fe0", [-1.0, 0.2, -0.6]), contra: (0.9, "#86d4ff", [-0.9, 0.6, 0.8]), cielo: (0.4, "#7f93e0", "#2c2c4c"), sombra: 0.6, propia: true },
    Estilo { id: "plano", nombre: "Plana", sol: (0.25, "#ffffff", [-0.5, 1.2, -1.0]), relleno: (0.15, "#ffffff", [1.0, 0.5, -1.0]), contra: (0.0, "#ffffff", [0.0, 1.0, 1.0]), cielo: (1.2, "#ffffff", "#d8d8d8"), sombra: 0.25, propia: false },
    Estilo { id: "envolvente", nombre: "Envolvente", sol: (0.0, "#ffffff", [0.0, 1.0, 0.0]), relleno: (0.0, "#ffffff", [1.0, 0.0, 0.0]), contra: (0.0, "#ffffff", [0.0, 0.0, 1.0]), cielo: (1.0, "#ffffff", "#f2f2f2"), sombra: 0.0, propia: false },
];

/// `#rrggbb` (o `#rgb`) → 0…1. Lo que no sea un color es blanco.
pub fn color(s: &str) -> [f64; 3] {
    let h = s.trim().trim_start_matches('#');
    let par = |i: usize| match h.len() {
        6 => h.get(i * 2..i * 2 + 2).and_then(|x| u8::from_str_radix(x, 16).ok()),
        3 => h.get(i..i + 1).and_then(|x| u8::from_str_radix(x, 16).ok()).map(|x| x * 17),
        _ => None,
    };
    match [par(0), par(1), par(2)] {
        [Some(r), Some(g), Some(b)] => [r, g, b].map(|x| x as f64 / 255.0),
        _ => [1.0; 3],
    }
}
/// sRGB → lineal (las constantes de three.js, para que los colores casen).
pub fn lineal(c: [f64; 3]) -> [f64; 3] {
    c.map(|c| if c < 0.04045 { c * 0.0773993808 } else { (c * 0.9478672986 + 0.0521327014).powf(2.4) })
}

/// Las luces, ya puestas en la escena y con su fuerza.
#[derive(Clone, Debug)]
pub struct Puestas {
    pub cielo: [f64; 3],
    pub tierra: [f64; 3],
    /// Sol, relleno y contraluz: color y hacia dónde están.
    pub focos: [([f64; 3], DVec3); 3],
    pub sombra: f64,
    pub hay_suelo: bool,
    pub propia: bool,
    /// Cuánto resplandece lo que brilla.
    pub brillo: f64,
    medio: DVec3,
    radio: f64,
    suavidad: f64,
}

/// Puntos bien repartidos: el i-ésimo de la serie de base `b`.
pub fn halton(mut i: u32, b: u32) -> f64 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f64;
        r += f * (i % b) as f64;
        i /= b;
    }
    r
}

pub const LADO_SOMBRA: u32 = 2048;
const ANCHO_SOMBRA: f64 = 1.03;
/// Cuánto se difumina el borde de la sombra, en puntos de su mapa: siempre lo mismo respecto al Pokémon.
pub const BORDE_SOMBRA: f64 = 8.0 / ANCHO_SOMBRA;

impl Puestas {
    pub fn nuevas(l: &Luz, giro_camara: f64, medio: DVec3, radio: f64) -> Puestas {
        let e = ESTILOS.iter().find(|e| e.id == l.estilo).unwrap_or(&ESTILOS[0]);
        let cal = l.calidez;
        let tinte = |hex: &str| {
            let c = lineal(color(hex));
            [c[0] * (1.0 + 0.22 * cal), c[1], c[2] * (1.0 - 0.28 * cal)]
        };
        // (con `fija`, las luces no acompañan a la cámara)
        let giro = l.fija.unwrap_or(giro_camara).to_radians();
        let fondo = DVec3::new(-giro.sin(), 0.0, giro.cos());
        let der = DVec3::new(-giro.cos(), 0.0, -giro.sin());
        let foco = |f: &Foco, d: &(f64, &str, [f64; 3])| {
            let v = f.dir.unwrap_or(d.2);
            let n = (DVec3::new(0.0, v[1], 0.0) + der * v[0] + fondo * v[2]).normalize_or(DVec3::Y);
            (f.i.unwrap_or(d.0), tinte(f.color.as_deref().unwrap_or(d.1)), n)
        };
        let fs = [foco(&l.sol, &e.sol), foco(&l.relleno, &e.relleno), foco(&l.contra, &e.contra)];
        let ci = l.cielo.i.unwrap_or(e.cielo.0);
        let arriba = tinte(l.cielo.arriba.as_deref().unwrap_or(e.cielo.1));
        let abajo = tinte(l.cielo.abajo.as_deref().unwrap_or(e.cielo.2));
        // la exposición: lo que recibe la cara mejor orientada, mirando en todas las direcciones. No cambia al girar la cámara
        let mut tope = 1e-4f64;
        for n in 0..220 {
            let y = 1.0 - 2.0 * (n as f64 + 0.5) / 220.0;
            let (r, f) = ((1.0 - y * y).sqrt(), n as f64 * 2.399963 + giro);
            let (v, w) = (DVec3::new(f.cos() * r, y, f.sin() * r), 0.5 * y + 0.5);
            for c in 0..3 {
                let q = ci * (abajo[c] + (arriba[c] - abajo[c]) * w);
                tope = tope.max(fs.iter().fold(q, |q, x| q + x.0 * x.1[c] * v.dot(x.2).max(0.0)));
            }
        }
        let k = 1.3 / tope * l.expo.unwrap_or(1.0);
        let sombra = l.sombra.unwrap_or(e.sombra);
        Puestas {
            cielo: arriba.map(|c| c * ci * k),
            tierra: abajo.map(|c| c * ci * k),
            focos: fs.map(|(i, c, n)| (c.map(|c| c * i * k), n)),
            sombra,
            hay_suelo: sombra > 0.0 && fs[0].0 > 0.0,
            propia: e.propia && l.propia != Some(false),
            brillo: l.brillo.unwrap_or(0.6),
            medio,
            radio,
            suavidad: l.suavidad.unwrap_or(1.0),
        }
    }

    /// El sol en la pasada `k`: es un disco, cada pasada lo mira desde un punto y la sombra sale con su penumbra.
    /// Da hacia dónde está y la matriz de su sombra (profundidad de 0 a 1).
    pub fn sol(&self, k: u32) -> (DVec3, DMat4) {
        let (n, r) = (self.focos[0].1, self.radio);
        let mut sitio = self.medio + n * (r * 8.0);
        if k > 0 {
            let u = n.cross(if n.y.abs() > 0.9 { DVec3::X } else { DVec3::Y }).normalize();
            let v = n.cross(u);
            let lejos = halton(k, 5).sqrt() * 0.06 * r * 8.0 * self.suavidad;
            let f = halton(k, 7) * 2.0 * std::f64::consts::PI;
            sitio += u * (f.cos() * lejos) + v * (f.sin() * lejos);
        }
        let vista = DMat4::from_rotation_translation(crate::camara::mira(sitio, self.medio), sitio).inverse();
        // (lo que da sombra cabe en la esfera, y fuera de ella nada la recibe: con el mapa más ancho salía en dientes de sierra)
        let (x, cerca, lejos) = (r * ANCHO_SOMBRA, r, r * 20.0);
        let plana = DMat4::from_cols_array(&[1.0 / x, 0.0, 0.0, 0.0, 0.0, 1.0 / x, 0.0, 0.0, 0.0, 0.0, -1.0 / (lejos - cerca), 0.0, 0.0, 0.0, -cerca / (lejos - cerca), 1.0]);
        ((sitio - self.medio).normalize(), plana * vista)
    }
    /// Cuánto se aparta la cara al mirar su sombra, para no dársela a sí misma.
    pub fn margen_sombra(&self) -> f64 {
        (self.radio * 0.006).max(0.02)
    }
}

/// El fondo que va a juego: el tono que más ocupa en la skin, apagado y lejos de la claridad del modelo.
/// (Se pregunta en cada cuadro y hay que mirar la textura entera: la respuesta se guarda mientras la imagen exista.)
pub fn color_a_juego(im: &Arc<Imagen>) -> [u8; 3] {
    type Sabidos = HashMap<usize, (Weak<Imagen>, [u8; 3])>;
    static YA: Mutex<Option<Sabidos>> = Mutex::new(None);
    let k = Arc::as_ptr(im) as usize;
    let mut ya = YA.lock().unwrap_or_else(|e| e.into_inner());
    let ya = ya.get_or_insert_default();
    if let Some((w, c)) = ya.get(&k)
        && w.upgrade().is_some_and(|x| Arc::ptr_eq(&x, im))
    {
        return *c;
    }
    ya.retain(|_, x| x.0.strong_count() > 0);
    let c = calcula_a_juego(im);
    ya.insert(k, (Arc::downgrade(im), c));
    c
}
fn calcula_a_juego(im: &Imagen) -> [u8; 3] {
    let mut cubos = [0f64; 36];
    let (mut suma, mut n, mut cr) = (0.0, 0.0, 0.0);
    for p in im.pixeles().filter(|p| p[3] >= 128) {
        let [r, g, b] = [p[0], p[1], p[2]].map(|x| x as f64 / 255.0);
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        let s = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
        suma += mx;
        n += 1.0;
        if s < 0.18 || mx < 0.15 {
            continue;
        }
        cr += 1.0;
        let h = if mx == r {
            (g - b) / (mx - mn)
        } else if mx == g {
            2.0 + (b - r) / (mx - mn)
        } else {
            4.0 + (r - g) / (mx - mn)
        };
        let h = (h * 60.0 + 360.0) % 360.0;
        cubos[(h / 10.0) as usize % 36] += s.sqrt();
    }
    let peso = |k: usize| cubos[k] + 0.5 * (cubos[(k + 35) % 36] + cubos[(k + 1) % 36]);
    let m = (1..36).fold(0, |m, k| if peso(k) > peso(m) { k } else { m });
    let tono = if cr > 0.0 { m as f64 * 10.0 + 5.0 } else { 225.0 };
    let sat = if cr / f64::max(1.0, n) > 0.08 { 0.46 } else { 0.22 };
    let v = if (if n > 0.0 { suma / n } else { 0.5 }) > 0.45 { 0.32 } else { 0.6 };
    [5.0, 3.0, 1.0].map(|k: f64| {
        let w = (k + tono / 60.0) % 6.0;
        ((v - v * sat * w.min(4.0 - w).clamp(0.0, 1.0)) * 255.0).round() as u8
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn colores() {
        assert_eq!((color("#ff0080"), color("#f00"), color("no"), color("ñññ")), ([1.0, 0.0, 128.0 / 255.0], [1.0, 0.0, 0.0], [1.0; 3], [1.0; 3]));
        assert_eq!((halton(1, 2), halton(2, 2), halton(3, 2)), (0.5, 0.25, 0.75));
    }
    #[test]
    fn ninguna_luz_quema() {
        for e in &ESTILOS {
            let p = Puestas::nuevas(&Luz { estilo: e.id.into(), ..Default::default() }, -32.0, DVec3::ZERO, 10.0);
            for i in 0..500 {
                let y = 1.0 - 2.0 * i as f64 / 499.0;
                let (r, f) = ((1.0 - y * y).sqrt(), i as f64 * 2.4);
                let v = DVec3::new(f.cos() * r, y, f.sin() * r);
                let q = p.focos.iter().fold(p.tierra[0] + (p.cielo[0] - p.tierra[0]) * (0.5 * y + 0.5), |q, x| q + x.0[0] * v.dot(x.1).max(0.0));
                assert!(q < 1.32, "{}: {q}", e.id);
            }
        }
    }
    /// El mapa de la sombra cubre lo que da sombra y poco más: lo que sobra sale en dientes de sierra.
    #[test]
    fn el_mapa_de_la_sombra_va_justo() {
        let (medio, r) = (DVec3::new(3.0, 20.0, -5.0), 30.0);
        for e in &ESTILOS {
            let p = Puestas::nuevas(&Luz { estilo: e.id.into(), ..Default::default() }, 50.0, medio, r);
            for k in 0..16 {
                let (n, m) = p.sol(k);
                let u = n.any_orthonormal_vector();
                for f in 0..12 {
                    let d = glam::DQuat::from_axis_angle(n, f as f64 * 0.5) * u;
                    let q = m.project_point3(medio + d * r);
                    let lejos = q.truncate().length();
                    assert!((0.9..0.995).contains(&lejos) && (0.0..1.0).contains(&q.z), "{} {k}: {q}", e.id);
                }
                // (y de fondo llega al suelo, aunque la sombra sea larga)
                assert!(m.project_point3(medio - n * r * 11.0).z < 1.0);
            }
        }
    }
    #[test]
    fn el_fondo_de_una_skin_naranja_es_oscuro_y_anaranjado() {
        let c = calcula_a_juego(&Imagen { w: 1, h: 1, rgba: vec![240, 130, 30, 255] });
        assert!(c[0] > c[1] && c[1] > c[2] && c[0] < 90, "{c:?}");
    }
}
