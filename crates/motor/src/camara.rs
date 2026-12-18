//! La cámara y los encuadres.
use crate::escena::Camara;
use crate::posa::Figura;
use glam::{DMat4, DQuat, DVec3};

/// Hacia atrás, a la derecha y arriba de una cámara en ese giro y altura. Giro 0 = de frente (los modelos miran a −Z).
pub struct Ejes {
    pub atras: DVec3,
    pub der: DVec3,
    pub arr: DVec3,
}
pub fn ejes(giro: f64, elev: f64) -> Ejes {
    let (az, el) = (giro.to_radians(), elev.to_radians());
    let atras = DVec3::new(az.sin() * el.cos(), el.sin(), -az.cos() * el.cos());
    let der = (-atras).cross(DVec3::Y).normalize();
    Ejes { atras, der, arr: der.cross(-atras).normalize() }
}

/// Mira de `ojo` a `a`, como three.js: da el giro del objeto (su −Z hacia el objetivo).
pub fn mira(ojo: DVec3, a: DVec3) -> DQuat {
    let mut z = (ojo - a).normalize_or(DVec3::Z);
    let mut x = DVec3::Y.cross(z);
    if x.length_squared() == 0.0 {
        z.z += 0.0001;
        z = z.normalize();
        x = DVec3::Y.cross(z);
    }
    let x = x.normalize();
    DQuat::from_mat3(&glam::DMat3::from_cols(x, z.cross(x), z))
}

/// El trozo de la foto que se pinta, con el desplazamiento de esta pasada (en píxeles).
#[derive(Clone, Copy, Debug)]
pub struct Trozo {
    pub ancho: f64,
    pub alto: f64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Trozo {
    pub fn entero(w: u32, h: u32) -> Trozo {
        Trozo { ancho: w as f64, alto: h as f64, x: 0.0, y: 0.0, w: w as f64, h: h as f64 }
    }
}

/// La cámara puesta en la escena.
#[derive(Clone, Copy, Debug)]
pub struct Puesta {
    pub ojo: DVec3,
    pub giro: DQuat,
    pub fov: f64,
    pub cerca: f64,
    pub lejos: f64,
}
impl Puesta {
    /// `medio` y `radio`: los de la escena. La profundidad va ajustada: con mucho margen, las caras casi juntas parpadean.
    pub fn nueva(c: &Camara, medio: DVec3, radio: f64) -> Puesta {
        let e = ejes(c.giro, c.elev.clamp(-89.0, 89.0));
        let o = DVec3::from(c.centro);
        let ojo = o + e.atras * c.dist;
        let d = ojo.distance(medio);
        Puesta { ojo, giro: mira(ojo, o), fov: c.fov, cerca: (c.dist / 200.0).max(d - radio * 2.5), lejos: d + radio * 12.0 }
    }
    /// Hacia dónde mira un punto de la pantalla (−1…1, arriba positivo).
    pub fn rayo(&self, x: f64, y: f64, forma: f64) -> DVec3 {
        let t = (self.fov.to_radians() / 2.0).tan();
        (self.giro * DVec3::new(x * t * forma, y * t, -1.0)).normalize()
    }
    pub fn vista(&self) -> DMat4 {
        DMat4::from_rotation_translation(self.giro, self.ojo).inverse()
    }
    /// Profundidad de 0 a 1, como la quiere la tarjeta.
    pub fn proyeccion(&self, t: &Trozo) -> DMat4 {
        let (n, f) = (self.cerca, self.lejos);
        let alto = 2.0 * n * (self.fov.to_radians() * 0.5).tan();
        let ancho = alto * t.ancho / t.alto;
        let izq = -0.5 * ancho + t.x * ancho / t.ancho;
        let arr = 0.5 * alto - t.y * alto / t.alto;
        let (w, h) = (ancho * t.w / t.ancho, alto * t.h / t.alto);
        let (der, aba) = (izq + w, arr - h);
        DMat4::from_cols_array(&[
            2.0 * n / w,
            0.0,
            0.0,
            0.0, //
            0.0,
            2.0 * n / h,
            0.0,
            0.0, //
            (der + izq) / w,
            (arr + aba) / h,
            -f / (f - n),
            -1.0, //
            0.0,
            0.0,
            -f * n / (f - n),
            0.0,
        ])
    }
}

/// Lo que ocupa la escena.
#[derive(Clone, Copy, Debug)]
pub struct Medida {
    pub min: DVec3,
    pub max: DVec3,
}
impl Medida {
    pub fn de(fs: &[Figura]) -> Medida {
        let mut v = Vec::new();
        fs.iter().for_each(|f| f.esquinas(None, &mut v));
        match v.iter().copied().reduce(DVec3::min) {
            Some(min) => Medida { min, max: v.into_iter().reduce(DVec3::max).unwrap() },
            None => Medida { min: DVec3::new(-8.0, 0.0, -8.0), max: DVec3::new(8.0, 16.0, 8.0) },
        }
    }
    pub fn radio(&self) -> f64 {
        ((self.max - self.min).length() / 2.0).max(1e-3)
    }
    pub fn medio(&self) -> DVec3 {
        (self.min + self.max) * 0.5
    }
    /// El suelo; quien baja de él (Gyarados) lo lleva consigo.
    pub fn piso(&self) -> f64 {
        self.min.y.min(0.0)
    }
    fn esquinas(&self) -> Vec<DVec3> {
        let (a, b) = (self.min, self.max);
        (0..8).map(|i| DVec3::new(if i & 4 == 0 { a.x } else { b.x }, if i & 2 == 0 { a.y } else { b.y }, if i & 1 == 0 { a.z } else { b.z })).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Encuadre {
    pub giro: f64,
    pub elev: f64,
    /// Cuánto del alto llena.
    pub frac: f64,
    pub fov: f64,
    /// Ancho entre alto.
    pub forma: f64,
    /// Solo este Pokémon.
    pub actor: Option<u32>,
    /// Solo la cabeza.
    pub cabeza: bool,
}
impl Default for Encuadre {
    fn default() -> Self {
        Encuadre { giro: -32.0, elev: 6.0, frac: 0.8, fov: 32.0, forma: 1.0, actor: None, cabeza: false }
    }
}

/// Todo el modelo, proyectado, cabe en la fracción pedida del cuadro y la silueta queda centrada.
pub fn encuadra(fs: &[Figura], elegido: Option<u32>, q: &Encuadre) -> Camara {
    let mut ps = Vec::new();
    let este = |id: Option<u32>| fs.iter().find(|f| Some(f.actor.id) == id);
    let cara = q.cabeza.then(|| este(q.actor.or(elegido)).or(fs.first())).flatten().and_then(|f| Some((f, f.skin.modelo.cabeza()?)));
    match cara {
        Some((f, h)) => f.esquinas(Some(h), &mut ps),
        None => fs.iter().filter(|f| q.actor.is_none_or(|a| a == f.actor.id)).for_each(|f| f.esquinas(None, &mut ps)),
    }
    if ps.is_empty() {
        ps = Medida::de(fs).esquinas();
    }
    let e = ejes(q.giro, q.elev);
    let tan = (q.fov.to_radians() / 2.0).tan();
    let ty = tan * q.frac;
    let tx = tan * q.forma * if q.frac > 1.0 { q.frac } else { (q.frac * 1.1).min(0.92) };
    let v: Vec<[f64; 3]> = ps.iter().map(|p| [p.dot(e.der), p.dot(e.arr), p.dot(e.atras)]).collect();
    let medio = |k: usize| v.iter().fold((1e9f64, -1e9f64), |(a, b), p| (a.min(p[k]), b.max(p[k])));
    let mut c = [0, 1, 2].map(|k| (medio(k).0 + medio(k).1) / 2.0);
    let mut d = 0.0f64;
    for _ in 0..12 {
        d = v.iter().fold(0.0, |d: f64, p| d.max((p[0] - c[0]).abs() / tx + p[2] - c[2]).max((p[1] - c[1]).abs() / ty + p[2] - c[2]));
        let (mut x, mut y) = ((1e9f64, -1e9f64), (1e9f64, -1e9f64));
        for p in &v {
            let k = d - (p[2] - c[2]);
            let (a, b) = ((p[0] - c[0]) / k, (p[1] - c[1]) / k);
            x = (x.0.min(a), x.1.max(a));
            y = (y.0.min(b), y.1.max(b));
        }
        c[0] += (x.0 + x.1) / 2.0 * d;
        c[1] += (y.0 + y.1) / 2.0 * d;
        if (x.0 + x.1).abs() + (y.0 + y.1).abs() < 1e-4 {
            break;
        }
    }
    let o = e.der * c[0] + e.arr * c[1] + e.atras * c[2];
    Camara { giro: q.giro, elev: q.elev, dist: d.max(1e-3), centro: o.into(), fov: q.fov }
}

/// Para dar la vuelta: gire como gire, cabe, y el eje queda quieto.
pub fn encuadra_vuelta(fs: &[Figura], q: &Encuadre) -> Camara {
    let c = Medida::de(fs).medio();
    let tan = (q.fov.to_radians() / 2.0).tan();
    let mut ps = Vec::new();
    fs.iter().for_each(|f| f.esquinas(None, &mut ps));
    let mut d = 1e-3f64;
    for g in (0..360).step_by(15) {
        let e = ejes(g as f64, q.elev);
        for p in ps.iter().map(|p| *p - c) {
            d = d.max(p.dot(e.der).abs() / (tan * q.forma * (q.frac * 1.1).min(0.94)) + p.dot(e.atras)).max(p.dot(e.arr).abs() / (tan * q.frac) + p.dot(e.atras));
        }
    }
    Camara { giro: q.giro, elev: q.elev, dist: d, centro: c.into(), fov: q.fov }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn de_frente_mira_al_modelo() {
        let e = ejes(0.0, 0.0);
        assert!((e.atras - DVec3::NEG_Z).length() < 1e-12 && (e.der - DVec3::NEG_X).length() < 1e-12 && (e.arr - DVec3::Y).length() < 1e-12);
    }
    #[test]
    fn los_trozos_juntos_son_la_foto_entera() {
        let p = Puesta { ojo: DVec3::ZERO, giro: DQuat::IDENTITY, fov: 40.0, cerca: 1.0, lejos: 100.0 };
        let todo = p.proyeccion(&Trozo::entero(200, 100));
        let der = p.proyeccion(&Trozo { ancho: 200.0, alto: 100.0, x: 100.0, y: 0.0, w: 100.0, h: 100.0 });
        let v = DVec3::new(0.5, 0.2, -3.0);
        let (a, b) = (todo.project_point3(v), der.project_point3(v));
        assert!((a.x - (b.x * 0.5 + 0.5)).abs() < 1e-12 && (a.y - b.y).abs() < 1e-12 && (a.z - b.z).abs() < 1e-12);
        assert!(todo.project_point3(DVec3::new(0.0, 0.0, -1.0)).z.abs() < 1e-12 && (todo.project_point3(DVec3::new(0.0, 0.0, -100.0)).z - 1.0).abs() < 1e-12);
    }
}
