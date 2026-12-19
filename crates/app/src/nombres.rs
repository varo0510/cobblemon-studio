//! Nombres legibles, el catálogo y la búsqueda.
use lector::indice::{Entrada, Indice};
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
