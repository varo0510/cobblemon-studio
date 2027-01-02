//! Coloca un Pokémon en un instante: las animaciones de su postura sumadas, la expresión, lo girado a mano y qué partes se ven.
use crate::escena::Actor;
use crate::particulas::Simulador;
use glam::{DMat4, DQuat, DVec3, EulerRot};
use lector::geo::{Modelo, giro_zyx};
use lector::skin::{Junta, Postura, Skin};
use std::sync::Arc;

/// Giro, sitio y talla que una animación añade a un hueso.
#[derive(Clone, Copy)]
struct Cambio {
    giro: [f64; 3],
    sitio: [f64; 3],
    talla: [f64; 3],
}
const NADA: Cambio = Cambio { giro: [0.0; 3], sitio: [0.0; 3], talla: [1.0; 3] };
type Cambios = Vec<Option<Cambio>>;

/// Cada hueso, colocado en la escena.
#[derive(Clone, Default)]
pub struct Colocado {
    pub huesos: Vec<DMat4>,
    pub visible: Vec<bool>,
    /// El giro de cada hueso sin lo girado a mano.
    pub base: Vec<[f64; 3]>,
}

/// Un Pokémon de la escena, con su skin abierta.
pub struct Figura {
    pub actor: Actor,
    pub skin: Arc<Skin>,
    pub en: Colocado,
    /// El instante en el que está, que animado no es el del actor.
    pub t: f64,
    pub particulas: Option<Simulador>,
}

/// Lo que hay bajo el ratón.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Toque {
    pub actor: u32,
    pub hueso: usize,
    pub punto: DVec3,
    pub lejos: f64,
}

/// Una parte del cuerpo cogida con el ratón: gira como una bola que se empuja. De lado, alrededor de la vertical; arriba y abajo,
/// alrededor del eje horizontal de la cámara.
#[derive(Debug, Clone, PartialEq)]
pub struct Agarre {
    mundo: DQuat,
    padre: DQuat,
    base: [f64; 3],
    der: DVec3,
}
impl Agarre {
    /// Los grados que le quedan tras arrastrarla esos píxeles.
    pub fn gira(&self, dx: f64, dy: f64) -> [f64; 3] {
        let q = DQuat::from_rotation_y(dx * 0.01) * DQuat::from_axis_angle(self.der, dy * 0.01);
        let (z, y, x) = (self.padre.inverse() * q * self.mundo).normalize().to_euler(EulerRot::ZYX);
        // (el mismo giro se puede escribir de dos maneras: la de números más pequeños, para que los deslizadores no den saltos)
        let corto = |v: f64| (v + 180.0).rem_euclid(360.0) - 180.0;
        let pi = std::f64::consts::PI;
        [[x, y, z], [x + pi, pi - y, z + pi]]
            .map(|v| [0, 1, 2].map(|k| (corto((v[k] - self.base[k]).to_degrees()) * 10.0).round() / 10.0))
            .into_iter()
            .filter(|v| v.iter().all(|x| x.is_finite()))
            .min_by(|a, b| a.iter().map(|x| x.abs()).sum::<f64>().total_cmp(&b.iter().map(|x| x.abs()).sum()))
            .unwrap_or_default()
    }
}

/// El giro de algo colocado, aunque la animación lo haya aplastado: lo que falte se saca de los otros ejes.
fn giro_de(m: &DMat4) -> DQuat {
    let mut e = [m.x_axis, m.y_axis, m.z_axis].map(|c| c.truncate().normalize_or_zero());
    for i in 0..3 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        if e[i] == DVec3::ZERO {
            e[i] = e[j].cross(e[k]).normalize_or_zero();
        }
    }
    let q = DQuat::from_mat3(&glam::DMat3::from_cols(e[0], e[1], e[2]));
    if q.is_finite() && q.length_squared() > 0.5 { q.normalize() } else { DQuat::IDENTITY }
}

fn suma(skin: &Skin, lista: &[(&str, f64, bool)], paso: f64) -> Cambios {
    let mut d: Cambios = vec![None; skin.modelo.huesos.len()];
    for (nombre, t, fijo) in lista {
        let Some(c) = skin.clip(nombre) else { continue };
        let largo = if c.dura == 0.0 { 1.0 } else { c.dura };
        // lo que no es un bucle se repite desde el principio (una postura hecha con una animación que acaba)
        let t = if !fijo && !c.bucle && !c.sin_fin { t.rem_euclid(largo) } else { *t };
        let (dentro, seguido, _) = c.relojes(t, *fijo);
        for h in &c.huesos {
            let Some(i) = skin.modelo.hueso(&h.hueso) else { continue };
            let x = d[i].get_or_insert(NADA);
            let en = |x: &Option<lector::anim::Canal>, nada: f64| x.as_ref().map_or([nada; 3], |k| k.andando(dentro, seguido, paso));
            let (r, p, s) = (en(&h.giro, 0.0), en(&h.sitio, 0.0), en(&h.talla, 1.0));
            let (r, p) = ([-r[0].to_radians(), -r[1].to_radians(), r[2].to_radians()], [-p[0], p[1], p[2]]);
            for k in 0..3 {
                x.giro[k] += r[k];
                x.sitio[k] += p[k];
                x.talla[k] *= if s[k].is_finite() { s[k] } else { 1.0 };
            }
        }
    }
    d
}

/// Ritmos del juego, en bloques por segundo: a su aire, detrás de su entrenador y huyendo.
pub const PASEA: f64 = 2.0;
pub const SIGUE: f64 = 2.6;
pub const HUYE: f64 = 4.0;

/// Si está andando (por su animación o, sin ella, por su postura) y lo que suena va con el paso, lo que anda de serie en bloques por
/// segundo: corriendo, como uno que huye; si no, como uno que pasea.
pub fn anda(skin: &Skin, a: &Actor) -> Option<f64> {
    let de = |n: &str, mueve: bool| mueve.then_some(if n.contains("run") { HUYE } else { PASEA });
    let con_paso = |n: &str| skin.clip(n).is_some_and(|c| c.con_paso);
    if let Some(n) = a.anim.as_deref().filter(|n| skin.clip(n).is_some()) {
        let c = n.splitn(3, '.').nth(2).unwrap_or(n);
        return de(c, con_paso(n) && ["walk", "run", "swim", "fly", "glide"].iter().any(|k| c.contains(k)));
    }
    let p = postura(skin, a)?;
    let mueve = p.nombre.contains("run") || p.pose.tipos.iter().any(|x| ["WALK", "SWIM", "FLY"].contains(&x.as_str()));
    de(p.nombre, mueve && p.clips.iter().any(|c| con_paso(c)))
}

/// La postura que toca, o la de pie, o la de combate.
pub fn postura<'a>(skin: &'a Skin, a: &Actor) -> Option<Postura<'a>> {
    let pide = a.postura.as_deref().unwrap_or("standing");
    skin.postura(pide).or_else(|| skin.postura("standing")).or_else(|| skin.postura("battle"))
}

pub fn coloca(skin: &Skin, a: &Actor, t: f64, corre: bool) -> Colocado {
    let m = &skin.modelo;
    let p = postura(skin, a);
    let hay = |c: &Option<String>| c.as_deref().filter(|n| skin.clip(n).is_some()).map(str::to_string);
    let anim = hay(&a.anim);
    let paso = anda(skin, a).map_or(0.0, |d| a.paso.unwrap_or(d));
    let gesto = a.anim.as_deref().is_some_and(|n| skin.accion(p.as_ref(), n.rsplit('.').next().unwrap_or("")).is_some_and(|x| x.1 == Junta::Suma));
    let mut d = match &anim {
        Some(n) if !gesto => suma(skin, &[(n, t, !corre)], paso),
        _ => {
            let clips = p.iter().flat_map(|p| &p.clips).map(|c| (c.as_str(), t + 1000.0, false));
            suma(skin, &clips.chain(anim.iter().map(|n| (n.as_str(), t, false))).collect::<Vec<_>>(), paso)
        }
    };
    // la base, congelada y por debajo: se nota en lo que la otra no mueve
    if let Some(b) = hay(&a.base) {
        let debajo = suma(skin, &[(&b, a.base_t, true)], 0.0);
        d.iter_mut().zip(debajo).for_each(|(x, y)| *x = x.or(y));
    }
    if let Some(c) = hay(&a.cara) {
        let medio = skin.clip(&c).map_or(0.0, |c| c.dura * 0.5);
        let encima = suma(skin, &[(&c, medio, true)], 0.0);
        d.iter_mut().zip(encima).for_each(|(x, y)| *x = y.or(*x));
    }
    let partes = skin.partes(p.as_ref(), a.anim.as_deref().filter(|_| !gesto));
    for (n, r) in partes.iter().flat_map(|p| &p.giros) {
        if let Some(i) = m.hueso(n) {
            let x = d[i].get_or_insert(NADA);
            x.giro[0] -= r[0].to_radians();
            x.giro[1] -= r[1].to_radians();
            x.giro[2] += r[2].to_radians();
        }
    }
    // lo que esta postura esconde; y lo que «sobra» (las lianas recogidas de Bulbasaur), mientras nada lo mueva
    let mueve = |h: usize| (0..d.len()).any(|i| (d[i].is_some() || a.pose.contains_key(&m.huesos[i].nombre)) && m.dentro(i, h));
    let mut oculto = vec![false; m.huesos.len()];
    for p in partes.iter() {
        p.ocultos.iter().filter_map(|n| m.hueso(n)).for_each(|i| oculto[i] = true);
        p.sobran.iter().filter_map(|n| m.hueso(n)).filter(|i| !mueve(*i)).for_each(|i| oculto[i] = true);
    }

    let grupo = DMat4::from_translation(DVec3::new(a.x, a.y, a.z)) * DMat4::from_rotation_y(a.giro.to_radians()) * DMat4::from_scale(DVec3::splat(a.escala));
    let local = |i: usize| {
        let (h, x) = (&m.huesos[i], d[i].unwrap_or(NADA));
        let mano = a.pose.get(&h.nombre).copied().unwrap_or([0.0; 3]);
        let giro = [0, 1, 2].map(|k| h.giro[k] + x.giro[k] + mano[k].to_radians());
        DMat4::from_scale_rotation_translation(DVec3::from(x.talla), giro_zyx(giro), h.sitio + DVec3::from(x.sitio))
    };
    let mut huesos: Vec<Option<(DMat4, bool)>> = vec![None; m.huesos.len()];
    fn sube(i: usize, m: &Modelo, hechos: &mut Vec<Option<(DMat4, bool)>>, local: &dyn Fn(usize) -> DMat4, oculto: &[bool], grupo: DMat4) -> (DMat4, bool) {
        if let Some(x) = hechos[i] {
            return x;
        }
        let (padre, v) = m.huesos[i].padre.map_or((grupo, true), |p| sube(p, m, hechos, local, oculto, grupo));
        let x = (padre * local(i), v && !oculto[i]);
        hechos[i] = Some(x);
        x
    }
    let (huesos, visible) = (0..m.huesos.len()).map(|i| sube(i, m, &mut huesos, &local, &oculto, grupo)).unzip();
    let base = (0..m.huesos.len()).map(|i| [0, 1, 2].map(|k| m.huesos[i].giro[k] + d[i].unwrap_or(NADA).giro[k])).collect();
    Colocado { huesos, visible, base }
}

/// Cuánto se diferencian dos posturas del mismo Pokémon, en unidades del modelo.
fn distancia(a: &Colocado, b: &Colocado) -> f64 {
    let uno = |(a, b): (&DMat4, &DMat4)| (a.w_axis - b.w_axis).length() + 8.0 * ((a.x_axis - b.x_axis).length() + (a.y_axis - b.y_axis).length() + (a.z_axis - b.z_axis).length());
    let n = a.huesos.len().max(1) as f64;
    a.huesos.iter().zip(&b.huesos).map(uno).sum::<f64>() / n + 4.0 * a.visible.iter().zip(&b.visible).filter(|x| x.0 != x.1).count() as f64 / n
}
/// Cuánto se puede apartar de lo pedido para que el final enlace: más ya no es lo que se pidió.
pub fn margen(pide: f64) -> f64 {
    (pide * 0.25).max(1.0)
}
/// Cuántos segundos grabar para que el final enlace con el principio: lo más parecido a lo pedido en que todo vuelve a su sitio. Muchos
/// respiran con fórmulas que no dicen cuánto duran, y con una duración cualquiera el bucle daba un tirón.
pub fn bucle(fs: &[Figura], pide: f64, fps: f64) -> f64 {
    let vivos: Vec<&Figura> = fs.iter().filter(|f| f.actor.animado && f.actor.anim.is_none()).collect();
    if vivos.is_empty() {
        return pide;
    }
    let paso = 1.0 / fps;
    let en = |f: &Figura, t: f64| coloca(&f.skin, &f.actor, t, true);
    // (el principio y hacia dónde va: la misma postura yendo al revés también sería un tirón)
    let inicio: Vec<(Colocado, Colocado)> = vivos.iter().map(|f| (en(f, f.actor.t), en(f, f.actor.t + 2.0 * paso))).collect();
    let coste = |l: f64| {
        let uno = |(f, i): (&&Figura, &(Colocado, Colocado))| {
            let t = f.actor.t + l;
            // (y las texturas animadas, por el mismo cuadro)
            let series = f.viste().2.iter().map(|c| &c.normal).chain([f.textura()]);
            let cuadro = |s: &lector::skin::Serie, t: f64| Arc::as_ptr(s.en(t));
            let cambian = series.filter(|s| cuadro(s, f.actor.t + 0.25 * paso) != cuadro(s, t + 0.25 * paso)).count() as f64;
            distancia(&i.0, &en(f, t)) + distancia(&i.1, &en(f, t + 2.0 * paso)) + 0.02 * cambian
        };
        vivos.iter().zip(&inicio).map(uno).sum::<f64>() + 0.01 * (l - pide).abs()
    };
    let (a, b) = ((pide - margen(pide)).max(1.0), (pide + margen(pide)).min(12.0));
    let n = |s: f64| (s * fps).round() as usize;
    (n(a)..=n(b)).map(|k| k as f64 * paso).map(|l| (coste(l), l)).min_by(|x, y| x.0.total_cmp(&y.0)).map_or(pide, |x| x.1)
}

impl Figura {
    /// Textura, shiny y capas del diseño que lleva.
    pub fn viste(&self) -> (&lector::skin::Serie, Option<&lector::skin::Serie>, &[lector::skin::Capa]) {
        self.skin.viste(self.actor.traje.as_deref())
    }
    /// La que se ve: la shiny, si la lleva y la tiene.
    pub fn textura(&self) -> &lector::skin::Serie {
        let (t, s, _) = self.viste();
        s.filter(|_| self.actor.shiny).unwrap_or(t)
    }
    /// Cerca del final de un bucle de `largo` segundos, se va fundiendo con cómo empezó: `k` de 0 a 1.
    pub fn funde(&mut self, largo: f64, k: f64) {
        let b = coloca(&self.skin, &self.actor, self.t - largo, true);
        self.en.huesos.iter_mut().zip(b.huesos).for_each(|(a, b)| *a = *a * (1.0 - k) + b * k);
    }
    /// La parte que se quiere girar al tocar un hueso: un párpado o la boca llevan a la cabeza.
    pub fn parte(&self, mut hueso: usize) -> usize {
        const DETALLE: [&str; 13] = ["eye", "pupil", "lid", "iris", "brow", "teeth", "tooth", "fang", "tongue", "mouth", "cheek", "nostril", "expression"];
        let hs = &self.skin.modelo.huesos;
        while let Some(p) = hs[hueso].padre {
            let n = hs[hueso].nombre.to_lowercase();
            if !DETALLE.iter().any(|d| n.contains(d)) && !n.trim_end_matches(|c: char| c.is_ascii_digit()).ends_with("_ai") {
                break;
            }
            hueso = p;
        }
        hueso
    }
    pub fn agarra(&self, hueso: usize, giro_camara: f64) -> Agarre {
        let a = &self.actor;
        let gira = giro_de;
        let padre = self.skin.modelo.huesos[hueso].padre.map_or_else(|| DQuat::from_rotation_y(a.giro.to_radians()), |p| gira(&self.en.huesos[p]));
        Agarre { mundo: gira(&self.en.huesos[hueso]), padre, base: self.en.base[hueso], der: crate::camara::ejes(giro_camara, 0.0).der }
    }

    pub fn nueva(actor: Actor, skin: Arc<Skin>) -> Figura {
        let particulas = (!skin.particulas.is_empty()).then(|| Simulador::nuevo(&skin));
        let mut f = Figura { actor, skin, en: Colocado::default(), t: 0.0, particulas };
        // (animado se coloca como corre en pantalla: si no, lo guardado salía en otra pose)
        let (t, corre) = (f.actor.t, f.actor.animado);
        f.lleva(t, corre);
        f
    }
    /// El instante en que está, dentro de su animación: parado ahí se ve lo mismo que pasaba por la pantalla.
    pub fn instante(&self) -> f64 {
        let c = self.actor.anim.as_deref().and_then(|n| self.skin.clip(n)).filter(|c| c.dura > 0.0 && !c.sin_fin);
        c.map_or(self.t, |c| self.t.rem_euclid(c.dura))
    }

    /// El Pokémon y sus partículas, al instante `t`: se rehace lo de antes, desde donde aún puede quedar algo en el aire.
    pub fn lleva(&mut self, t: f64, corre: bool) {
        self.en = coloca(&self.skin, &self.actor, t, corre);
        self.t = t;
        let Some(mut s) = self.particulas.take() else { return };
        s.vacia(self.actor.escala);
        if self.actor.particulas {
            for i in (1..=(s.memoria * 10.0).ceil() as usize).rev() {
                let (t0, t1) = (t - i as f64 / 10.0, t - (i - 1) as f64 / 10.0);
                let en = coloca(&self.skin, &self.actor, t1, corre);
                s.tramo(&self.skin, &self.actor, &en, t0, t1);
            }
        }
        self.particulas = Some(s);
    }

    /// Un paso adelante, animado: las partículas siguen su camino en vez de rehacerse.
    pub fn avanza(&mut self, t: f64) {
        let t0 = self.t;
        if t <= t0 || t - t0 >= 0.5 {
            return self.lleva(t, true);
        }
        self.en = coloca(&self.skin, &self.actor, t, true);
        self.t = t;
        if let Some(s) = self.particulas.as_mut().filter(|_| self.actor.particulas) {
            s.tramo(&self.skin, &self.actor, &self.en, t0, t);
        }
    }

    /// Lo primero que toca un rayo, sin contar los huecos de la textura ni las caras vistas por detrás.
    pub fn toca(&self, ojo: DVec3, hacia: DVec3) -> Option<Toque> {
        let mut cerca: Option<Toque> = None;
        let tex = self.textura().en(self.t);
        for c in self.skin.modelo.cubos.iter().filter(|c| self.en.visible[c.hueso]) {
            let a = self.en.huesos[c.hueso] * c.base;
            let p = c.pos.map(|p| a.transform_point3(DVec3::from(p.map(f64::from))));
            for t in c.indices.chunks_exact(3) {
                let [i, j, k] = [t[0], t[1], t[2]].map(usize::from);
                let (e1, e2) = (p[j] - p[i], p[k] - p[i]);
                let q = hacia.cross(e2);
                let det = e1.dot(q);
                if det < 1e-12 {
                    continue; // (de lado o por detrás)
                }
                let s = ojo - p[i];
                let u = s.dot(q) / det;
                let r = s.cross(e1);
                let (v, lejos) = (hacia.dot(r) / det, e2.dot(r) / det);
                if u < 0.0 || v < 0.0 || u + v > 1.0 || lejos <= 0.0 || cerca.is_some_and(|c| c.lejos <= lejos) {
                    continue;
                }
                let en = |x: usize| c.uv[i][x] as f64 * (1.0 - u - v) + c.uv[j][x] as f64 * u + c.uv[k][x] as f64 * v;
                let px = |x: usize, n: u32| ((en(x) * n as f64).max(0.0) as u32).min(n - 1) as usize;
                if tex.rgba[(px(1, tex.h) * tex.w as usize + px(0, tex.w)) * 4 + 3] > 127 {
                    cerca = Some(Toque { actor: self.actor.id, hueso: c.hueso, punto: ojo + hacia * lejos, lejos });
                }
            }
        }
        cerca
    }

    /// Las ocho esquinas de cada cubo que se ve; con `hueso`, solo lo que cuelga de él.
    pub fn esquinas(&self, hueso: Option<usize>, out: &mut Vec<DVec3>) {
        let m = &self.skin.modelo;
        for c in &m.cubos {
            if !self.en.visible[c.hueso] || hueso.is_some_and(|h| !m.dentro(c.hueso, h)) {
                continue;
            }
            let a = self.en.huesos[c.hueso] * c.base;
            let de = |i: usize| {
                a.transform_point3(DVec3::new(
                    if i & 4 == 0 { c.min[0] } else { c.max[0] } as f64,
                    if i & 2 == 0 { c.min[1] } else { c.max[1] } as f64,
                    if i & 1 == 0 { c.min[2] } else { c.max[2] } as f64,
                ))
            };
            let v: [DVec3; 8] = std::array::from_fn(de);
            if v[0].distance_squared(v[7]) > 1e-6 {
                out.extend(v); // (lo que la animación esconde con talla 0 no cuenta)
            }
        }
    }
}
