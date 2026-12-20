//! Modelos de Bedrock (`.geo.json`): huesos y cubos, con las reglas de Minecraft (`ModelPart.Cuboid`).
//! La X va reflejada (Bedrock y la escena miran al revés); las caras salen en el orden este, oeste, arriba, abajo, sur, norte.
use crate::{Res, numero, trio};
use glam::{DMat4, DQuat, DVec3};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Cubo {
    pub hueso: usize,
    pub pos: [[f32; 3]; 24],
    pub uv: [[f32; 2]; 24],
    pub normal: [[f32; 3]; 24],
    pub indices: Vec<u8>,
    /// Del cubo a su hueso.
    pub base: DMat4,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// Una lámina (una aleta, un ala): no recibe sombra propia, que a ras de ella sale a manchas.
    pub plano: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hueso {
    pub nombre: String,
    pub padre: Option<usize>,
    pub pivote: [f64; 3],
    /// Sitio y giro (radianes) en reposo, respecto al padre.
    pub sitio: DVec3,
    pub giro: [f64; 3],
    /// Los puntos con nombre del hueso: de ellos salen las partículas.
    pub puntos: Vec<(String, DMat4)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Modelo {
    pub ancho: f64,
    pub alto: f64,
    pub huesos: Vec<Hueso>,
    pub cubos: Vec<Cubo>,
    /// El puesto de cada cubo recorriendo el esqueleto de padres a hijos: desempata las capas que están a la misma distancia.
    pub puesto: Vec<usize>,
    por_nombre: HashMap<String, usize>,
}

/// El giro de los huesos: primero X, luego Y, luego Z.
pub fn giro_zyx(r: [f64; 3]) -> DQuat {
    DQuat::from_rotation_z(r[2]) * DQuat::from_rotation_y(r[1]) * DQuat::from_rotation_x(r[0])
}

/// Margen del mapeado hacia dentro de la cara, en píxeles de la textura: en el borde justo se leía a veces el de al lado.
const MARGEN: f64 = 0.02;
/// Los ejes que mide cada cara.
const EJES: [(usize, usize); 6] = [(1, 2), (1, 2), (0, 2), (0, 2), (0, 1), (0, 1)];
const CARAS: [&str; 6] = ["east", "west", "up", "down", "south", "north"];

#[rustfmt::skip]
fn esquinas([a, b, c]: [f64; 3], [x, y, z]: [f64; 3]) -> [[f64; 3]; 24] {
    [
        [x, y, z], [x, y, c], [x, b, z], [x, b, c],
        [a, y, c], [a, y, z], [a, b, c], [a, b, z],
        [a, y, c], [x, y, c], [a, y, z], [x, y, z],
        [a, b, z], [x, b, z], [a, b, c], [x, b, c],
        [a, y, z], [x, y, z], [a, b, z], [x, b, z],
        [x, y, c], [a, y, c], [x, b, c], [a, b, c],
    ]
}

/// El mapeado de caja: el tamaño tal cual, con decimales y con signo (en negativo se lee hacia atrás).
fn caja_uv(u: f64, v: f64, [w, h, d]: [f64; 3]) -> [[f64; 4]; 6] {
    let r = |fx: f64, fy: f64, sx: f64, sy: f64| [u + fx, v + fy, u + fx + sx, v + fy + sy];
    [r(0.0, d, d, h), r(d + w, d, d, h), r(d + w, d, -w, -d), r(d + 2.0 * w, 0.0, -w, d), r(2.0 * d + w, d, w, h), r(d, d, w, h)]
}

/// Grados de un pack → radianes de la escena (X e Y van al revés por el reflejo).
fn radianes(r: [f64; 3]) -> [f64; 3] {
    [-r[0].to_radians(), -r[1].to_radians(), r[2].to_radians()]
}

fn cubo(q: &Value, hueso: usize, pivote: [f64; 3], tam_tex: [f64; 2]) -> Cubo {
    let (tam, org) = (trio(&q["size"]), trio(&q["origin"]));
    let infla = numero(&q["inflate"]).unwrap_or(0.0);
    let mut de = [-(org[0] + tam[0]), org[1], org[2]];
    let mut a = [0, 1, 2].map(|i| de[i] + tam[i]);
    // (una lámina no tiene cantos. Ni grosor: uno de mentira, por poco que fuera, tapaba la pupila de uno de los dos ojos)
    let fino = tam.map(|x| x == 0.0 && infla == 0.0);
    for i in 0..3 {
        de[i] -= infla;
        a[i] += infla;
    }
    let por_caras = q["uv"].as_object();
    let cara = |c: usize| por_caras.and_then(|u| u.get(CARAS[c])).filter(|f| !f["uv"].is_null());
    let mut indices = Vec::with_capacity(36);
    for c in 0..6 {
        if fino[EJES[c].0] || fino[EJES[c].1] || (por_caras.is_some() && cara(c).is_none()) {
            continue;
        }
        let b = c as u8 * 4;
        indices.extend([b, b + 2, b + 1, b + 2, b + 3, b + 1]);
    }
    let pos = esquinas(de, a).map(|p| p.map(|x| x as f32));
    // las normales, de las esquinas ordenadas: un cubo de tamaño negativo tiene las caras hacia dentro, pero la luz le da por fuera
    let orden = esquinas([0, 1, 2].map(|i| de[i].min(a[i])), [0, 1, 2].map(|i| de[i].max(a[i])));
    let mut normal = [[0f32; 3]; 24];
    for t in indices.chunks(3) {
        let [x, y, z] = [t[0], t[1], t[2]].map(|i| DVec3::from(orden[i as usize].map(|v| v as f32 as f64)));
        let n = (z - y).cross(x - y).normalize_or_zero();
        for i in t {
            normal[*i as usize] = n.as_vec3().into();
        }
    }
    let rectos: [([f64; 4], i64); 6] = if por_caras.is_some() {
        std::array::from_fn(|c| {
            let Some(f) = cara(c) else { return ([0.0; 4], 0) };
            let (o, t) = (trio(&f["uv"]), trio(&f["uv_size"]));
            let r = [o[0], o[1], o[0] + t[0], o[1] + t[1]];
            let r = if c == 2 || c == 3 { [r[0], r[3], r[2], r[1]] } else { r };
            (r, numero(&f["uv_rotation"]).unwrap_or(0.0) as i64)
        })
    } else {
        let o = trio(&q["uv"]);
        let mut r = caja_uv(o[0], o[1], tam);
        // espejo: cada cara al revés y los dos lados cambiados
        if q["mirror"].as_bool() == Some(true) {
            r.swap(0, 1);
            for x in &mut r {
                x.swap(0, 2);
            }
        }
        r.map(|x| (x, 0))
    };
    let mut uv = [[0f32; 2]; 24];
    for (c, (mut r, vuelta)) in rectos.into_iter().enumerate() {
        for (i, j) in [(0, 2), (1, 3)] {
            if r[i] != r[j] {
                let s = (r[j] - r[i]).signum() * MARGEN;
                r[i] += s;
                r[j] -= s;
            }
        }
        let [x0, y0, x1, y1] = [r[0] / tam_tex[0], r[1] / tam_tex[1], r[2] / tam_tex[0], r[3] / tam_tex[1]];
        let mut e = [[x0, y0], [x1, y0], [x0, y1], [x1, y1]];
        let mut queda = vuelta.rem_euclid(360);
        while queda > 0 {
            e = [e[2], e[0], e[3], e[1]];
            queda -= 90;
        }
        for k in 0..4 {
            uv[c * 4 + k] = e[k].map(|v| v as f32);
        }
    }
    let piv = DVec3::from(pivote);
    let base = if q["rotation"].is_array() {
        // (sin pivote propio, gira alrededor del de su hueso)
        let p = if q["pivot"].is_array() { DVec3::from(trio(&q["pivot"])) * DVec3::new(-1.0, 1.0, 1.0) } else { piv };
        DMat4::from_rotation_translation(giro_zyx(radianes(trio(&q["rotation"]))), p - piv) * DMat4::from_translation(-p)
    } else {
        DMat4::from_translation(-piv)
    };
    let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &pos {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    let plano = (0..3).any(|i| max[i] as f64 - (min[i] as f64) < 0.06);
    Cubo { hueso, pos, uv, normal, indices, base, min, max, plano }
}

impl Modelo {
    pub fn lee(v: &Value) -> Res<Modelo> {
        let g = &v["minecraft:geometry"][0];
        let Some(bs) = g["bones"].as_array() else {
            return Err("El archivo no es un modelo de Cobblemon (.geo.json)".into());
        };
        let lado = |k: &str| numero(&g["description"][k]).filter(|x| *x > 0.0).unwrap_or(16.0);
        let tam_tex = [lado("texture_width"), lado("texture_height")];
        let nombre = |b: &Value| b["name"].as_str().unwrap_or("").to_string();
        let piv = |b: &Value| {
            let p = trio(&b["pivot"]);
            [-p[0], p[1], p[2]]
        };
        let mut num: HashMap<String, usize> = HashMap::new();
        let mut de: Vec<&Value> = Vec::new(); // (dos huesos con el mismo nombre son uno: manda el último)
        for b in bs {
            match num.get(&nombre(b)) {
                Some(i) => de[*i] = b,
                None => {
                    num.insert(nombre(b), de.len());
                    de.push(b);
                }
            }
        }
        let padres: Vec<Option<usize>> = de.iter().map(|b| b["parent"].as_str().and_then(|p| num.get(p).copied())).collect();
        let huesos = de.iter().enumerate().map(|(i, b)| {
            // un hueso que acaba siendo su propio abuelo se queda suelto
            let (mut p, mut pasos) = (padres[i], 0);
            while let Some(x) = p {
                if x == i || pasos > de.len() {
                    break;
                }
                p = padres[x];
                pasos += 1;
            }
            let padre = if p.is_some() { None } else { padres[i] };
            let pivote = piv(b);
            let suyo = DVec3::from(padre.map_or([0.0; 3], |x| piv(de[x])));
            let q = trio(&b["pivot"]);
            let puntos = b["locators"].as_object().into_iter().flatten().map(|(n, l)| {
                let (o, g) = if l.is_array() { (trio(l), [0.0; 3]) } else { (trio(&l["offset"]), trio(&l["rotation"])) };
                let sitio = DVec3::new(-o[0] + q[0], o[1] - q[1], o[2] - q[2]);
                (n.clone(), DMat4::from_rotation_translation(giro_zyx(radianes(g)), sitio))
            });
            Hueso { nombre: nombre(b), padre, pivote, sitio: DVec3::from(pivote) - suyo, giro: radianes(trio(&b["rotation"])), puntos: puntos.collect() }
        });
        let huesos = huesos.collect();
        let mut cubos = Vec::new();
        for b in bs {
            let i = num[&nombre(b)];
            let suyos = b["cubes"].as_array().into_iter().flatten().filter(|q| q.is_object());
            cubos.extend(suyos.map(|q| cubo(q, i, piv(b), tam_tex)));
        }
        let mut m = Modelo { ancho: tam_tex[0], alto: tam_tex[1], huesos, cubos, puesto: vec![], por_nombre: num };
        m.puesto = m.puestos();
        Ok(m)
    }

    fn puestos(&self) -> Vec<usize> {
        // lo que cuelga de cada hueso, en el orden en que aparece: sus cubos y los huesos hijos
        let n = self.huesos.len();
        let mut cuelga: Vec<Vec<Result<usize, usize>>> = vec![vec![]; n + 1];
        for (i, h) in self.huesos.iter().enumerate() {
            cuelga[h.padre.unwrap_or(n)].push(Err(i));
            cuelga[i].extend(self.cubos.iter().enumerate().filter(|c| c.1.hueso == i).map(|c| Ok(c.0)));
        }
        let (mut puesto, mut sigue, mut pila) = (vec![0; self.cubos.len()], 0, vec![Err(n)]);
        while let Some(x) = pila.pop() {
            match x {
                Err(h) => pila.extend(cuelga[h].iter().rev()),
                Ok(c) => {
                    puesto[c] = sigue;
                    sigue += 1;
                }
            }
        }
        puesto
    }

    pub fn hueso(&self, nombre: &str) -> Option<usize> {
        self.por_nombre.get(nombre).copied()
    }

    /// ¿Está `h` dentro de `mayor` (o es él)?
    pub fn dentro(&self, h: usize, mayor: usize) -> bool {
        let mut o = Some(h);
        while let Some(i) = o {
            if i == mayor {
                return true;
            }
            o = self.huesos[i].padre;
        }
        false
    }

    /// `head`, o si no `head_ai`, `head2`…
    pub fn cabeza(&self) -> Option<usize> {
        let vale = |n: &str| n.strip_prefix("head").is_some_and(|r| r.strip_prefix("_ai").unwrap_or(r).bytes().all(|c| c.is_ascii_digit()));
        self.hueso("head").or_else(|| self.huesos.iter().position(|h| vale(&h.nombre)))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn uno(q: Value) -> Cubo {
        let g = json!({"minecraft:geometry": [{"description": {"texture_width": 32, "texture_height": 32}, "bones": [{"name": "b", "cubes": [q]}]}]});
        Modelo::lee(&g).unwrap().cubos.remove(0)
    }
    /// El rectángulo de una cara en la textura, en píxeles.
    fn cara(c: &Cubo, i: usize) -> [f64; 4] {
        let p = |k: usize| c.uv[i * 4 + k].map(|v| (v as f64 * 320.0).round() / 10.0);
        let (a, b) = (p(0), p(3));
        [a[0], a[1], b[0], b[1]]
    }

    #[test]
    fn mapeado_de_caja() {
        let c = uno(json!({"origin": [0, 0, 0], "size": [4, 6, 2], "uv": [0, 0]}));
        assert_eq!([cara(&c, 5), cara(&c, 4), cara(&c, 0), cara(&c, 1)], [[2.0, 2.0, 6.0, 8.0], [8.0, 2.0, 12.0, 8.0], [0.0, 2.0, 2.0, 8.0], [6.0, 2.0, 8.0, 8.0]]);
        let e = uno(json!({"origin": [0, 0, 0], "size": [4, 6, 2], "uv": [0, 0], "mirror": true}));
        assert_eq!([cara(&e, 5), cara(&e, 0), cara(&e, 1)], [[6.0, 2.0, 2.0, 8.0], [8.0, 2.0, 6.0, 8.0], [2.0, 2.0, 0.0, 8.0]]);
        let n = uno(json!({"origin": [4, 6, 2], "size": [-4, -6, -2], "uv": [20, 20]}));
        assert_eq!(cara(&n, 5), [18.0, 18.0, 14.0, 12.0]);
        let d = uno(json!({"origin": [0, 0, 0], "size": [4.5, 3.5, 1.5], "uv": [0, 0]}));
        assert_eq!(cara(&d, 5), [1.5, 1.5, 6.0, 5.0]);
    }

    #[test]
    fn laminas_y_caras_que_faltan() {
        let l = uno(json!({"origin": [0, 0, 0], "size": [4, 4, 0], "uv": [0, 0]}));
        assert_eq!((l.indices.len(), l.plano), (12, true));
        let f = uno(json!({"origin": [0, 0, 0], "size": [4, 4, 4], "uv": {"north": {"uv": [0, 0], "uv_size": [4, 4]}}}));
        assert_eq!(f.indices, [20, 22, 21, 22, 23, 21]);
        // por dentro, pero iluminado por fuera
        let n = uno(json!({"origin": [4, 4, 4], "size": [-4, -4, -4], "uv": [8, 8]}));
        assert_eq!(n.normal[0], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn de_padres_a_hijos() {
        let c = json!([{"origin": [0, 0, 0], "size": [1, 1, 1], "uv": [0, 0]}]);
        let m = json!({"minecraft:geometry": [{"bones": [{"name": "a", "cubes": c}, {"name": "b", "cubes": c}, {"name": "a2", "parent": "a", "cubes": c}]}]});
        assert_eq!(Modelo::lee(&m).unwrap().puesto, [0, 2, 1]);
    }

    #[test]
    fn archivos_rotos() {
        assert!(Modelo::lee(&json!({})).is_err() && Modelo::lee(&json!({"minecraft:geometry": [{"bones": 3}]})).is_err());
        let m =
            json!({"minecraft:geometry": [{"bones": [{"name": "a", "parent": "b"}, {"name": "b", "parent": "a"}, {"name": "c", "parent": "no", "cubes": [3, {"size": "x"}]}]}]});
        let m = Modelo::lee(&m).unwrap();
        assert!(m.huesos.iter().all(|h| h.padre.is_none()) && !m.dentro(0, 2));
        assert_eq!(m.cubos.len(), 1);
    }
    /// Una pupila va a 0,01 por delante de la lámina del ojo: con cualquier grosor de mentira, uno de los dos ojos la tapaba.
    #[test]
    fn una_lamina_no_tiene_grosor() {
        for x in [7.52, -7.52] {
            let c = uno(json!({"origin": [x, 0, 0], "size": [0, 5, 3], "uv": [0, 0]}));
            assert!(c.pos.iter().all(|p| p[0] == -x as f32) && c.plano && c.indices.len() == 12, "{:?}", c.pos);
            assert!(c.normal[0][0] == 1.0 && c.normal[4][0] == -1.0, "{:?}", c.normal);
        }
    }
}
