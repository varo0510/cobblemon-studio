//! Animaciones de Bedrock (`.animation.json`): canales fijos, con fórmulas o con fotogramas clave.
use crate::molang::{Entorno, Expr, Tabla, compila};
use crate::numero;
use serde_json::{Map, Value};

#[derive(Debug, Clone)]
pub enum Comp {
    Num(f64),
    Expr(Expr),
}

#[derive(Debug, Clone)]
pub struct Fotograma {
    pub t: f64,
    pub sale: [Comp; 3],
    pub llega: [Comp; 3],
    pub suave: bool,
}

#[derive(Debug, Clone)]
pub enum Canal {
    Fijo([Comp; 3]),
    Fotogramas(Vec<Fotograma>),
}

#[derive(Debug, Clone, Default)]
pub struct CanalesHueso {
    pub hueso: String,
    pub giro: Option<Canal>,
    pub sitio: Option<Canal>,
    pub talla: Option<Canal>,
}

/// Una partícula que suelta la animación en un instante.
#[derive(Debug, Clone, PartialEq)]
pub struct Suelta {
    pub t: f64,
    pub orden: usize,
    pub cual: usize,
    pub efecto: String,
    pub sitio: String,
}

#[derive(Debug, Clone, Default)]
pub struct Clip {
    pub nombre: String,
    pub dura: f64,
    pub sin_fin: bool,
    pub bucle: bool,
    pub huesos: Vec<CanalesHueso>,
    pub sueltas: Vec<Suelta>,
    /// Si algo va con lo que anda (`v.limb_swing`): las de Cobblemon van solo con el tiempo.
    pub con_paso: bool,
}

/// El instante y lo que anda (bloques por segundo).
struct Reloj(f64, f64);
impl Entorno for Reloj {
    fn var(&mut self, id: u16) -> f64 {
        match id {
            0 => self.0,
            1 => self.0 * 20.0,
            // como el juego: el paso avanza 4 por bloque, y su fuerza es 0,2 por cada bloque por segundo, hasta 1
            2 => self.0 * self.1 * 4.0,
            _ => (self.1 * 0.2).min(1.0),
        }
    }
}

fn comp(v: Option<&Value>) -> Comp {
    match v {
        Some(Value::Number(n)) => Comp::Num(n.as_f64().unwrap_or(0.0)),
        // (`age_in_ticks` es la edad del Pokémon, 20 por segundo: con 0, lo que gira con ella se quedaba quieto)
        Some(Value::String(s)) => compila(s, Tabla::Animacion, &|p, n| match (p, n) {
            ("query", "anim_time" | "life_time") => Some(0),
            ("variable", "age_in_ticks") => Some(1),
            ("variable", "limb_swing") => Some(2),
            ("variable", "limb_swing_amount") => Some(3),
            _ => None,
        })
        .map_or(Comp::Num(0.0), |e| if let Expr::Num(n) = e { Comp::Num(n) } else { Comp::Expr(e) }),
        _ => Comp::Num(0.0),
    }
}
impl Comp {
    fn en(&self, t: f64, paso: f64) -> f64 {
        match self {
            Comp::Num(n) => *n,
            Comp::Expr(e) => e.valor(&mut Reloj(t, paso)),
        }
    }
}

fn cero() -> [Comp; 3] {
    [const { Comp::Num(0.0) }; 3]
}
fn terna(a: &[Value]) -> [Comp; 3] {
    let hay = |i: usize| a.get(i).filter(|v| !v.is_null());
    [comp(a.first()), comp(hay(1).or(a.first())), comp(hay(2))]
}
fn lado(v: &Value) -> [Comp; 3] {
    match v {
        Value::Array(a) => terna(a),
        Value::Object(o) => o.get("vector").and_then(Value::as_array).map_or_else(cero, |a| terna(a)),
        x => {
            let mut r = cero();
            r[0] = comp(Some(x));
            r
        }
    }
}
/// `"1.5"`, `"1.5s"` → 1.5
fn tiempo(s: &str) -> Option<f64> {
    let s = s.trim();
    let fin = s.char_indices().find(|(i, c)| !(c.is_ascii_digit() || *c == '.' || (*i == 0 && "+-".contains(*c)))).map_or(s.len(), |x| x.0);
    s[..fin].parse().ok()
}

impl Canal {
    pub fn lee(v: &Value) -> Option<Canal> {
        match v {
            Value::Array(a) => Some(Canal::Fijo(terna(a))),
            Value::Number(_) | Value::String(_) => {
                let c = comp(Some(v));
                Some(Canal::Fijo([c.clone(), c.clone(), c]))
            }
            Value::Object(o) => {
                let mut f: Vec<Fotograma> = o
                    .iter()
                    .filter_map(|(k, raw)| {
                        let t = tiempo(k)?;
                        let Value::Object(q) = raw else {
                            let x = lado(raw);
                            return Some(Fotograma { t, sale: x.clone(), llega: x, suave: false });
                        };
                        let hay = |k: &str| q.get(k).filter(|v| !v.is_null() && **v != Value::Bool(false) && v.as_f64() != Some(0.0));
                        let (post, pre) = (hay("post"), hay("pre"));
                        let sale = post.or(pre).or(hay("vector")).map_or_else(cero, lado);
                        let llega = match (pre, post) {
                            (Some(p), Some(_)) => lado(p),
                            _ => sale.clone(),
                        };
                        Some(Fotograma { t, sale, llega, suave: q.get("lerp_mode").and_then(Value::as_str) == Some("catmullrom") })
                    })
                    .collect();
                f.sort_by(|a, b| a.t.total_cmp(&b.t));
                Some(Canal::Fotogramas(f))
            }
            _ => None,
        }
    }
    /// `t`: dentro de la animación (fotogramas). `seguido`: sin cortar en cada vuelta (fórmulas: el seno fluye).
    pub fn en(&self, t: f64, seguido: f64) -> [f64; 3] {
        self.andando(t, seguido, 0.0)
    }
    /// Lo mismo, andando a `paso` bloques por segundo (`v.limb_swing`).
    pub fn andando(&self, t: f64, seguido: f64, paso: f64) -> [f64; 3] {
        let f = match self {
            Canal::Fijo(v) => return v.each_ref().map(|c| c.en(seguido, paso)),
            Canal::Fotogramas(f) => f,
        };
        let (Some(a), Some(z)) = (f.first(), f.last()) else { return [0.0; 3] };
        let mezcla = |x: &[Comp; 3], y: &[Comp; 3], k: f64| {
            std::array::from_fn(|j| {
                let (p, q) = (x[j].en(t, paso), y[j].en(t, paso));
                p + (q - p) * k
            })
        };
        if t <= a.t {
            return if t < a.t { &a.llega } else { &a.sale }.each_ref().map(|c| c.en(t, paso));
        }
        if t >= z.t {
            // (también en un bucle: el juego espera en el último hasta que acaba la vuelta)
            return z.sale.each_ref().map(|c| c.en(t, paso));
        }
        let mut i = 0;
        while i < f.len() - 1 && f[i + 1].t < t {
            i += 1;
        }
        let (a, b) = (&f[i], &f[i + 1]);
        let largo = b.t - a.t;
        let k = (t - a.t) / if largo == 0.0 { 1.0 } else { largo };
        if !(a.suave || b.suave) {
            return mezcla(&a.sale, &b.llega, k);
        }
        let (antes, luego) = (i.checked_sub(1).map(|i| &f[i]), f.get(i + 2));
        std::array::from_fn(|j| {
            let (p1, p2) = (a.sale[j].en(t, paso), b.llega[j].en(t, paso));
            let (p0, p3) = (antes.map_or(p1, |x| x.sale[j].en(t, paso)), luego.map_or(p2, |y| y.llega[j].en(t, paso)));
            let (v0, v1) = ((p2 - p0) / 2.0, (p3 - p1) / 2.0);
            (2.0 * p1 - 2.0 * p2 + v0 + v1) * k * k * k + (-3.0 * p1 + 3.0 * p2 - 2.0 * v0 - v1) * k * k + v0 * k + p1
        })
    }
    fn ultimo(&self) -> f64 {
        match self {
            Canal::Fotogramas(f) => f.last().map_or(0.0, |x| x.t),
            _ => 0.0,
        }
    }
}

impl Clip {
    pub fn lee(nombre: &str, a: &Value) -> Clip {
        let vacio = Map::new();
        let mapa = |k: &str| a.get(k).and_then(Value::as_object).unwrap_or(&vacio);
        let huesos: Vec<CanalesHueso> = mapa("bones")
            .iter()
            .map(|(h, b)| {
                let c = |k: &str| b.get(k).and_then(Canal::lee);
                CanalesHueso { hueso: h.clone(), giro: c("rotation"), sitio: c("position"), talla: c("scale") }
            })
            .collect();
        // como Cobblemon: solo hay bucle si lo dice, y una animación sin duración no se acaba nunca (sus fórmulas siguen)
        let dicha = a.get("animation_length").and_then(numero).filter(|x| *x > 0.0);
        let ultimo = huesos.iter().flat_map(|h| [&h.giro, &h.sitio, &h.talla]).flatten().map(Canal::ultimo).fold(0.0, f64::max);
        let mut sueltas = Vec::new();
        for (orden, (k, v)) in mapa("particle_effects").iter().enumerate() {
            let Some(t) = tiempo(k) else { continue };
            let una = std::slice::from_ref(v);
            for (cual, e) in v.as_array().map_or(una, |a| a).iter().enumerate() {
                let x = |k: &str| e.get(k).and_then(Value::as_str).map(str::to_string);
                if let (Some(efecto), Some(sitio)) = (x("effect"), x("locator")) {
                    sueltas.push(Suelta { t, orden, cual, efecto, sitio });
                }
            }
        }
        // (sin duración dicha, el juego no la repite)
        let bucle = dicha.is_some() && (matches!(a.get("loop"), Some(Value::Bool(true))) || a.get("loop").and_then(Value::as_str) == Some("true"));
        let con_paso = a.get("bones").is_some_and(|b| b.to_string().contains("limb_swing"));
        Clip { nombre: nombre.into(), dura: dicha.unwrap_or(ultimo), sin_fin: dicha.is_none(), bucle, huesos, sueltas, con_paso }
    }
    /// Los dos relojes de un instante. `fijo`: congelado (en un bucle, el último fotograma es el último y no vuelve al primero).
    pub fn relojes(&self, t: f64, fijo: bool) -> (f64, f64, f64) {
        let dura = if self.dura == 0.0 { 1.0 } else { self.dura };
        (if self.bucle && !fijo { t.rem_euclid(dura) } else { t.min(dura) }, if self.bucle || self.sin_fin { t } else { t.min(dura) }, dura)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;
    fn en(v: Value, t: f64) -> [f64; 3] {
        Canal::lee(&v).unwrap().en(t, t)
    }
    #[test]
    fn canales() {
        assert_eq!(en(json!([1, "q.anim_time", 3]), 0.5), [1.0, 0.5, 3.0]);
        assert_eq!(en(json!(2), 0.0), [2.0; 3]);
        assert_eq!(en(json!({"0.0": [0, 0, 0], "1.0": [10, 20, 30]}), 0.5), [5.0, 10.0, 15.0]);
        // al llegar, uno; al salir, otro
        let salto = json!({"0": [0, 0, 0], "1": {"pre": [10, 0, 0], "post": [50, 0, 0]}, "2": [50, 0, 0]});
        assert_eq!((en(salto.clone(), 0.5)[0], en(salto, 1.5)[0]), (5.0, 50.0));
        assert_eq!(en(json!({"1": {"vector": [4, 5, 6]}}), 0.0), [4.0, 5.0, 6.0]);
        assert_eq!(en(json!({}), 0.0), [0.0; 3]);
    }
    /// Andando, `v.limb_swing` avanza 4 por bloque y `v.limb_swing_amount` vale 0,2 por cada bloque por segundo (como en el juego).
    #[test]
    fn el_paso() {
        let c = Canal::lee(&json!(["v.limb_swing", "variable.limb_swing_amount", "v.limb_swing*2"])).unwrap();
        assert_eq!(c.andando(1.0, 1.0, 2.0), [8.0, 0.4, 16.0]);
        assert_eq!(c.andando(1.0, 1.0, 9.0)[1], 1.0);
        assert_eq!(c.en(1.0, 1.0), [0.0; 3]);
        let f = Canal::lee(&json!({"0": ["v.limb_swing", 0, 0], "2": ["v.limb_swing", 0, 0]})).unwrap();
        assert_eq!(f.andando(0.5, 0.5, 2.0)[0], 4.0);
        let con = |b: Value| Clip::lee("x", &json!({"bones": {"a": {"rotation": b}}})).con_paso;
        assert!(con(json!([0, "math.sin(variable.limb_swing*30)", 0])) && !con(json!([0, "math.sin(q.anim_time*30)", 0])));
    }
    #[test]
    fn duraciones() {
        let c = Clip::lee("x", &json!({"bones": {"a": {"rotation": {"0.0": [0, 0, 0], "1.5": [1, 1, 1]}}}}));
        assert_eq!((c.dura, c.sin_fin, c.bucle), (1.5, true, false));
        let c = Clip::lee("x", &json!({"loop": true, "animation_length": 2, "bones": {}}));
        assert_eq!((c.relojes(5.0, false), c.relojes(5.0, true)), ((1.0, 5.0, 2.0), (2.0, 5.0, 2.0)));
    }
    #[test]
    fn un_archivo_raro_no_rompe_nada() {
        for v in [
            json!(null),
            json!(3),
            json!({"bones": 3}),
            json!({"bones": {"a": null}}),
            json!({"bones": {"a": {"rotation": {"x": [1]}}}}),
            json!({"particle_effects": {"0": [1, null]}}),
        ] {
            Clip::lee("x", &v);
        }
    }
}
