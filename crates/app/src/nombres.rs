//! Nombres legibles, el catálogo y la búsqueda.
use lector::indice::{Entrada, Indice};
use lector::paquete::Dia;
use lector::skin::Origen;

/// Lo que se puede poner en escena: una ficha de la lista.
#[derive(Debug, Clone, PartialEq)]
pub struct Ficha {
    pub num: Option<u32>,
    pub nombre: String,
    pub forma: String,
    /// El texto donde se busca.
    pub busca: String,
    pub fuente: Origen,
}
impl Ficha {
    /// Como en un aviso o en un archivo: lo de «modelo» no dice nada.
    pub fn corto(&self) -> String {
        if matches!(self.fuente, Origen::Suelto { .. }) { self.nombre.clone() } else { self.entero() }
    }
    pub fn entero(&self) -> String {
        if self.forma.is_empty() { self.nombre.clone() } else { format!("{} {}", self.nombre, self.forma) }
    }
}

const FORMAS: &[(&str, &str)] = &[
    ("male", "macho"),
    ("female", "hembra"),
    ("alolan", "Alola"),
    ("alola", "Alola"),
    ("galarian", "Galar"),
    ("galar", "Galar"),
    ("hisuian", "Hisui"),
    ("paldean", "Paldea"),
    ("mega", "Mega"),
    ("gmax", "Gigamax"),
    ("x", "X"),
    ("y", "Y"),
];
const ESPECIALES: &[(&str, &str)] = &[
    ("mr_mime", "Mr. Mime"),
    ("mr_rime", "Mr. Rime"),
    ("mime_jr", "Mime Jr."),
    ("ho_oh", "Ho-Oh"),
    ("porygon_z", "Porygon-Z"),
    ("type_null", "Código Cero"),
    ("farfetchd", "Farfetch'd"),
    ("sirfetchd", "Sirfetch'd"),
    ("nidoranf", "Nidoran ♀"),
    ("nidoranm", "Nidoran ♂"),
    ("jangmoo", "Jangmo-o"),
    ("hakamoo", "Hakamo-o"),
    ("kommoo", "Kommo-o"),
];
fn en<'a>(t: &'a [(&str, &str)], k: &str) -> Option<&'a str> {
    t.iter().find(|x| x.0 == k).map(|x| x.1)
}

/// `venusaur_bruja` → `Venusaur Bruja`
pub fn bonito(s: &str) -> String {
    if let Some(x) = en(ESPECIALES, s) {
        return x.into();
    }
    let alto = |p: &str| {
        let mut c = p.chars();
        c.next().map_or_else(String::new, |a| a.to_uppercase().chain(c).collect())
    };
    s.split(['_', '-', ' ']).filter(|p| !p.is_empty()).map(alto).collect::<Vec<_>>().join(" ")
}
/// Sin tildes, en minúsculas y solo letras y números: para buscar.
pub fn llano(s: &str) -> String {
    let sin = |c: char| match c {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        c if c.is_ascii_alphanumeric() => c,
        _ => ' ',
    };
    s.to_lowercase().chars().map(sin).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `0037_vulpix/vulpix_alolan` → 37, Vulpix, Alola. La carpeta dice la especie pero pegada (`0122_mrmime/mr_mime_galarian`): las
/// palabras buenas son las del archivo.
fn de_indice(m: &Entrada) -> Ficha {
    let numerada = |c: &'_ str| c.split_once('_').and_then(|(n, e)| Some((n.parse().ok()?, e.to_string())));
    let (num, especie) = m.geo.rsplit('/').skip(1).find_map(numerada).map_or((None, String::new()), |(n, e)| (Some(n), e));
    con_especie(m, num, &especie)
}
fn con_especie(m: &Entrada, num: Option<u32>, especie: &str) -> Ficha {
    let ps: Vec<&str> = m.name.split('_').collect();
    let junta = |s: &str| s.replace(['_', '-'], "").to_lowercase();
    let n = if especie.is_empty() { ps.len() } else { (1..=ps.len()).rev().find(|i| junta(&ps[..*i].concat()) == junta(especie)).unwrap_or(0) };
    let nombre = bonito(&if n > 0 { ps[..n].join("_").to_lowercase() } else { especie.to_string() });
    let forma = ps[n..].iter().map(|p| en(FORMAS, p).unwrap_or(p)).collect::<Vec<_>>().join(" ");
    let busca = llano(&format!("{nombre} {forma} {}", m.name));
    Ficha { num, nombre, forma, busca, fuente: Origen::Cobblemon { geo: m.geo.clone(), nombre: m.name.clone() } }
}
pub fn catalogo(i: &Indice) -> Vec<Ficha> {
    let mut v: Vec<Ficha> = i.models.iter().map(de_indice).collect();
    // los que no dicen su número en ninguna carpeta (`goomy_hisuian`): el de quien se llama igual
    for k in 0..v.len() {
        let primera = i.models[k].name.split('_').next().unwrap_or("");
        if v[k].num.is_none()
            && let Some(n) = v.iter().find(|f| f.num.is_some() && f.nombre == bonito(primera)).and_then(|f| f.num)
        {
            v[k] = con_especie(&i.models[k], Some(n), primera);
        }
    }
    v.sort_by_key(|f| (f.num.unwrap_or(9999), f.forma.chars().count()));
    v
}
/// La ficha de algo que no está en el catálogo.
pub fn de_fuente(f: &Origen) -> Ficha {
    let (nombre, forma) = match f {
        Origen::Pack { especie, aspecto, .. } => {
            (bonito(especie), aspecto.split('+').filter(|x| !x.is_empty()).map(|x| en(FORMAS, x).map_or_else(|| bonito(x), str::to_string)).collect::<Vec<_>>().join(" + "))
        }
        Origen::Suelto { rel, .. } => (bonito(lector::skin::nombre_de(rel)), "modelo".into()),
        Origen::Cobblemon { geo, nombre } => return de_indice(&Entrada { name: nombre.clone(), geo: geo.clone(), ..Default::default() }),
    };
    Ficha { num: None, busca: llano(&format!("{nombre} {forma}")), nombre, forma, fuente: f.clone() }
}

/// Cómo se llama un diseño, sin repetir el nombre del Pokémon: `raichu_cap_unova` → «Cap unova».
pub fn de_traje(n: &str, primero: &str, especie: &str) -> String {
    let resto = |base: &str| n.strip_prefix(base).filter(|_| !base.is_empty()).map(|r| r.trim_matches(['_', '-', ' ', '.']).to_string());
    let r = resto(primero).or_else(|| resto(&especie.to_lowercase())).unwrap_or(n.into());
    if r.is_empty() { "Normal".into() } else { bonito(&r) }
}

/// Primero lo que se llama así; luego lo que empieza así; luego lo que lo contiene. Un número busca en la Pokédex.
pub fn encuentra(v: &[Ficha], q: &str) -> Vec<usize> {
    let q = llano(q);
    if q.is_empty() {
        return (0..v.len()).collect();
    }
    let ps: Vec<&str> = q.split(' ').collect();
    let numero = q.bytes().all(|c| c.is_ascii_digit());
    let puesto = |f: &Ficha| {
        if numero {
            let n = f.num?;
            return if q.parse() == Ok(n) { Some(0) } else { n.to_string().starts_with(&q).then_some(1) };
        }
        if !ps.iter().all(|p| f.busca.contains(p)) {
            return None;
        }
        let n = llano(&f.nombre);
        Some(if n == q {
            u32::from(!f.forma.is_empty())
        } else if n.starts_with(&q) {
            2
        } else if f.busca.starts_with(ps[0]) {
            3
        } else {
            4
        })
    };
    let mut r: Vec<(u32, usize)> = v.iter().enumerate().filter_map(|(i, f)| Some((puesto(f)?, i))).collect();
    r.sort();
    r.into_iter().map(|x| x.1).collect()
}

/// Qué novedades se quieren ver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filtro {
    #[default]
    Todo,
    Modelos,
    Animaciones,
    Texturas,
}
pub const FILTROS: [(Filtro, &str); 4] = [(Filtro::Todo, "Todo"), (Filtro::Modelos, "Modelos"), (Filtro::Animaciones, "Animaciones"), (Filtro::Texturas, "Texturas")];
impl Filtro {
    fn deja(self, que: &[String]) -> bool {
        let hay = |v: &[&str]| que.iter().any(|q| v.contains(&q.as_str()));
        match self {
            Filtro::Todo => true,
            Filtro::Modelos => hay(&["nuevo", "modelo"]),
            Filtro::Animaciones => hay(&["animaciones", "movimiento"]),
            Filtro::Texturas => hay(&["textura"]),
        }
    }
}
/// Un día de novedades: su título, y cuáles de la lista son y qué ha cambiado en cada uno.
pub type Tanda = (String, Vec<(usize, String)>);
/// Las novedades que hay que enseñar, buscadas como en la lista entera. Lo que ya no está en ella no sale.
pub fn novedades(v: &[Ficha], dias: &[Dia], filtro: Filtro, q: &str) -> Vec<Tanda> {
    let salen: Vec<usize> = encuentra(v, q);
    let donde: std::collections::HashMap<&str, (usize, usize)> = salen
        .iter()
        .enumerate()
        .filter_map(|(puesto, i)| match &v[*i].fuente {
            Origen::Cobblemon { geo, .. } => Some((geo.as_str(), (puesto, *i))),
            _ => None,
        })
        .collect();
    dias.iter()
        .filter_map(|d| {
            let mut c: Vec<_> = d.cambios.iter().filter(|c| filtro.deja(&c.que)).filter_map(|c| donde.get(c.geo.as_str()).map(|x| (*x, que_cambia(&c.que)))).collect();
            c.sort();
            (!c.is_empty()).then(|| (fecha(&d.fecha), c.into_iter().map(|((_, i), t)| (i, t)).collect()))
        })
        .collect()
}
fn que_cambia(que: &[String]) -> String {
    let hay = |x: &str| que.iter().any(|q| q == x);
    if hay("nuevo") {
        return "nuevo".into();
    }
    let v: Vec<(&str, &str)> = [
        (hay("modelo"), ("modelo", "modelo cambiado")),
        (hay("animaciones"), ("animaciones", "animaciones nuevas")),
        (hay("movimiento") && !hay("animaciones"), ("animaciones", "animaciones retocadas")),
        (hay("textura"), ("textura", "textura cambiada")),
    ]
    .into_iter()
    .filter_map(|(si, t)| si.then_some(t))
    .collect();
    match &v[..] {
        [] => "cambiado".into(),
        [x] => x.1.into(),
        [antes @ .., fin] => format!("{} y {}", antes.iter().map(|x| x.0).collect::<Vec<_>>().join(", "), fin.0),
    }
}
/// `2026-12-03` → «3 de diciembre»
fn fecha(f: &str) -> String {
    const MESES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
    let mut p = f.split('-').skip(1).map(|x| x.parse::<usize>().unwrap_or(0));
    match (p.next().and_then(|m| MESES.get(m.wrapping_sub(1))), p.next()) {
        (Some(m), Some(d)) => format!("{d} de {m}"),
        _ => f.into(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn f(geo: &str, name: &str) -> (Option<u32>, String, String) {
        let x = de_indice(&Entrada { name: name.into(), geo: geo.into(), ..Default::default() });
        (x.num, x.nombre, x.forma)
    }
    #[test]
    fn nombres() {
        assert_eq!(f("a/0037_vulpix/vulpix_alolan.geo.json", "vulpix_alolan"), (Some(37), "Vulpix".into(), "Alola".into()));
        assert_eq!(f("a/0122_mrmime/mr_mime_galarian.geo.json", "mr_mime_galarian"), (Some(122), "Mr. Mime".into(), "Galar".into()));
        // (el número puede estar más arriba, o no estar)
        assert_eq!(f("a/0026_raichu/alolan/raichu_alolan_cap.geo.json", "raichu_alolan_cap"), (Some(26), "Raichu".into(), "Alola cap".into()));
        let p = de_fuente(&Origen::Pack { raiz: "x".into(), especie: "venusaur".into(), aspecto: "bruja+mega".into() });
        assert_eq!(p.entero(), "Venusaur Bruja + Mega");
    }
    #[test]
    fn las_novedades() {
        let c = catalogo(&Indice::propio());
        let geo = |n: &str| Indice::propio().por_nombre(n).unwrap().geo.clone();
        let dias: Vec<Dia> = serde_json::from_value(serde_json::json!([
            { "fecha": "2026-12-23", "cambios": [
                { "geo": geo("pinsir"), "que": ["animaciones", "movimiento"] },
                { "geo": geo("miltank"), "que": ["modelo", "animaciones", "movimiento", "textura"] },
                { "geo": "uno/que/ya/no/esta.geo.json", "que": ["nuevo"] } ] },
            { "fecha": "2026-11-03", "cambios": [{ "geo": geo("xerneas_neutral"), "que": ["nuevo"] }, { "geo": geo("pinsir"), "que": ["movimiento"] }, { "geo": geo("blastoise"), "que": ["textura", "raro"] }] }
        ]))
        .unwrap();
        let ve = |f, q: &str| {
            let v = novedades(&c, &dias, f, q);
            v.iter().map(|(d, l)| format!("{d}: {}", l.iter().map(|(i, t)| format!("{} {t}", c[*i].entero())).collect::<Vec<_>>().join("; "))).collect::<Vec<_>>()
        };
        assert_eq!(
            ve(Filtro::Todo, ""),
            [
                "23 de diciembre: Pinsir animaciones nuevas; Miltank modelo, animaciones y textura",
                "3 de noviembre: Blastoise textura cambiada; Pinsir animaciones retocadas; Xerneas neutral nuevo"
            ]
        );
        assert_eq!(ve(Filtro::Modelos, ""), ["23 de diciembre: Miltank modelo, animaciones y textura", "3 de noviembre: Xerneas neutral nuevo"]);
        assert_eq!(ve(Filtro::Texturas, "blas"), ["3 de noviembre: Blastoise textura cambiada"]);
        assert_eq!(ve(Filtro::Animaciones, "pinsir").len(), 2);
        assert!(ve(Filtro::Animaciones, "xerneas").is_empty());
        assert_eq!((fecha("2027-01-09"), fecha("rara")), ("9 de enero".into(), "rara".into()));
    }
    #[test]
    fn buscar() {
        let c = catalogo(&Indice::propio());
        let primero = |q: &str| encuentra(&c, q).first().map(|i| c[*i].entero());
        assert_eq!((primero("char"), primero("6"), primero("PIKACHU"), primero("zzz")), (Some("Charmander".into()), Some("Charizard".into()), Some("Pikachu macho".into()), None));
        let goomy = c.iter().find(|f| f.busca.contains("goomy hisuian")).unwrap();
        assert_eq!((goomy.num, goomy.entero()), (Some(704), "Goomy Hisui".into()));
        assert_eq!(
            c.iter().filter(|f| f.num.is_none()).map(|f| f.nombre.as_str()).collect::<Vec<_>>(),
            ["Embryo Stage1", "Embryo Stage2", "Embryo Stage3", "Substitute", "Substitute Fetus"]
        );
        assert_eq!(encuentra(&c, "vulpix alola").len(), 1);
        assert_eq!(encuentra(&c, "").len(), 1207);
    }
}
