//! El título, la línea de debajo y el logo. Todo va en proporción al alto de la imagen, así que cae en el mismo sitio a cualquier
//! tamaño; lo que se ve en pantalla y lo que se guarda sale de aquí.
use crate::escena::{Escena, Texto};
use crate::luz::color;
use ab_glyph::{Font, FontVec, GlyphId, PxScale, ScaleFont, VariableFont, point};
use lector::Res;
use lector::fuente::Imagen;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// (identificador, nombre, archivos de Windows por orden, peso). Si falta una, la siguiente.
pub const LETRAS: &[(&str, &str, &[&str], f32)] = &[
    ("din", "Cartel", &["bahnschrift.ttf", "segoeuib.ttf", "arialbd.ttf"], 700.0),
    ("gruesa", "Gruesa", &["seguibl.ttf", "ariblk.ttf", "arialbd.ttf"], 900.0),
    ("clasica", "Clásica", &["georgiab.ttf", "timesbd.ttf", "arialbd.ttf"], 700.0),
    ("mano", "A mano", &["Inkfree.ttf", "segoepr.ttf", "arial.ttf"], 400.0),
    ("pixel", "Máquina", &["consolab.ttf", "courbd.ttf", "arialbd.ttf"], 700.0),
];

/// Un trozo de imagen que va encima de la foto, con su sitio en píxeles.
#[derive(Debug, Clone, PartialEq)]
pub struct Parche {
    pub x: i64,
    pub y: i64,
    pub imagen: Imagen,
}
/// Lo que ocupa algo, en proporción a la foto (0…1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caja {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

fn letra(archivos: &[&str], peso: f32) -> Option<Arc<FontVec>> {
    type Caja = Mutex<HashMap<(String, u32), Option<Arc<FontVec>>>>;
    static YA: OnceLock<Caja> = OnceLock::new();
    let clave = (archivos.join("|"), peso as u32);
    let mut ya = YA.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = ya.get(&clave) {
        return f.clone();
    }
    let dir = std::env::var_os("WINDIR").map_or_else(|| "C:/Windows".into(), PathBuf::from).join("Fonts");
    let abre = |n: &&str| {
        let mut f = FontVec::try_from_vec(std::fs::read(dir.join(n)).ok()?).ok()?;
        f.set_variation(b"wght", peso);
        Some(Arc::new(f))
    };
    let f = archivos.iter().find_map(abre);
    ya.insert(clave, f.clone());
    f
}

struct Linea {
    px: f64,
    ancho: f64,
    sube: f64,
    baja: f64,
    /// Letra, glifo y dónde empieza.
    glifos: Vec<(Arc<FontVec>, GlyphId, f64)>,
}
fn escala(f: &FontVec, px: f64) -> PxScale {
    PxScale::from(px as f32 * f.height_unscaled() / f.units_per_em().unwrap_or(1000.0))
}
fn linea(s: &str, px: f64, f: &Arc<FontVec>, otra: &Option<Arc<FontVec>>) -> Linea {
    let mut l = Linea { px, ancho: 0.0, sube: 0.0, baja: 0.0, glifos: vec![] };
    let mut antes: Option<GlyphId> = None;
    for c in s.chars().filter(|c| !c.is_control()) {
        // (lo que esa letra no tiene, con una que tiene de todo)
        let f = if f.glyph_id(c).0 == 0
            && let Some(o) = otra
        {
            o
        } else {
            f
        };
        let (g, e) = (f.glyph_id(c), f.as_scaled(escala(f, px)));
        l.ancho += antes.map_or(0.0, |a| e.kern(a, g)) as f64;
        if let Some(o) = e.outline_glyph(g.with_scale(e.scale)) {
            let b = o.px_bounds();
            l.sube = l.sube.max(-b.min.y as f64);
            l.baja = l.baja.max(b.max.y as f64);
        }
        l.glifos.push((f.clone(), g, l.ancho));
        l.ancho += e.h_advance(g) as f64;
        antes = Some(g);
    }
    l
}
/// Las líneas con algo escrito. Si no caben a lo ancho, se encogen.
fn lineas(w: f64, h: f64, t: &Texto) -> Vec<Linea> {
    let l = LETRAS.iter().find(|l| l.0 == t.letra).unwrap_or(&LETRAS[0]);
    let otra = letra(&["segoeui.ttf", "arial.ttf"], 400.0);
    let (Some(gorda), Some(fina)) = (letra(l.2, l.3), letra(l.2, 400.0)) else { return vec![] };
    let pon = |k: f64| -> Vec<Linea> {
        [(&t.titulo, 0.1, &gorda), (&t.sub, 0.045, &fina)].into_iter().filter(|x| !x.0.trim().is_empty()).map(|(s, n, f)| linea(s, h * n * k, f, &otra)).collect()
    };
    let ls = pon(t.tam);
    let mayor = ls.iter().map(|l| l.ancho).fold(0.0, f64::max);
    if mayor > w * 0.94 { pon(t.tam * w * 0.94 / mayor) } else { ls }
}
/// La caja del texto en píxeles y el aire entre las dos líneas.
fn caja_texto(w: f64, h: f64, t: &Texto, ls: &[Linea]) -> Option<(Caja, f64)> {
    let ancho = ls.iter().map(|l| l.ancho).reduce(f64::max)?;
    let aire = ls.get(1).map_or(0.0, |l| l.px * 0.55);
    let alto = ls.iter().map(|l| l.sube + l.baja).sum::<f64>() + aire;
    Some((Caja { x: t.x * w - ancho / 2.0, y: t.y * h - alto / 2.0, w: ancho, h: alto }, aire))
}

fn logo(p: &Path) -> Res<Arc<Imagen>> {
    static YA: Mutex<Option<(PathBuf, Arc<Imagen>)>> = Mutex::new(None);
    let mut ya = YA.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((r, i)) = ya.as_ref().filter(|x| x.0 == p) {
        let _ = r;
        return Ok(i.clone());
    }
    let i = std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| Imagen::lee(&b)).map_err(|e| format!("No se pudo abrir el logo: {e}"))?;
    let i = Arc::new(i);
    *ya = Some((p.into(), i.clone()));
    Ok(i)
}
fn caja_logo(w: f64, h: f64, e: &Escena) -> Option<(Caja, Arc<Imagen>)> {
    let l = e.logo.as_ref()?;
    let i = logo(&l.imagen).ok()?;
    let an = l.tam * w.min(h * 1.4);
    let al = an * i.h as f64 / i.w as f64;
    Some((Caja { x: l.x * w - an / 2.0, y: l.y * h - al / 2.0, w: an, h: al }, i))
}

/// Dónde están el texto y el logo, en proporción a la foto.
pub fn cajas(w: u32, h: u32, e: &Escena) -> (Option<Caja>, Option<Caja>) {
    let (w, h) = (w as f64, h as f64);
    let p = |c: Caja| Caja { x: c.x / w, y: c.y / h, w: c.w / w, h: c.h / h };
    (caja_texto(w, h, &e.texto, &lineas(w, h, &e.texto)).map(|x| p(x.0)), caja_logo(w, h, e).map(|x| p(x.0)))
}

/// Lo que hay que poner encima de una foto de ese tamaño: primero el logo y luego el texto.
pub fn parches(w: u32, h: u32, e: &Escena) -> Vec<Parche> {
    let (wf, hf) = (w as f64, h as f64);
    let mut out = Vec::new();
    if let Some((c, i)) = caja_logo(wf, hf, e) {
        out.extend(encoge(&i, &c, e.logo.as_ref().map_or(1.0, |l| l.op), w, h));
    }
    let ls = lineas(wf, hf, &e.texto);
    if let Some((c, aire)) = caja_texto(wf, hf, &e.texto, &ls) {
        out.extend(escrito(&ls, &c, aire, hf, color(&e.texto.color), w, h));
    }
    out
}
/// Los píxeles enteros que ocupa una caja, sin salirse de la foto.
fn dentro(x: f64, y: f64, x1: f64, y1: f64, w: u32, h: u32) -> Option<(i64, i64, usize, usize)> {
    let (x, y) = (x.floor().max(0.0) as i64, y.floor().max(0.0) as i64);
    let (x1, y1) = ((x1.ceil() as i64).min(w as i64), (y1.ceil() as i64).min(h as i64));
    (x1 > x && y1 > y).then(|| (x, y, (x1 - x) as usize, (y1 - y) as usize))
}

/// La imagen, a otro tamaño: cada píxel es la media de los que tapa (o la mezcla de sus vecinos, si crece).
fn encoge(i: &Imagen, c: &Caja, op: f64, w: u32, h: u32) -> Option<Parche> {
    let (x0, y0, an, al) = dentro(c.x, c.y, c.x + c.w, c.y + c.h, w, h)?;
    let (kx, ky) = (i.w as f64 / c.w, i.h as f64 / c.h);
    // por un eje: de qué píxeles sale cada uno y cuánto pesa cada cual
    let pesos = |n: usize, de: i64, en: f64, k: f64, tope: u32| -> Vec<Vec<(usize, f64)>> {
        let r = k.max(1.0);
        let uno = |p: usize| {
            let m = ((de + p as i64) as f64 + 0.5 - en) * k - 0.5;
            (((m - r).ceil() as i64)..=((m + r).floor() as i64))
                .map(|q| (q.clamp(0, tope as i64 - 1) as usize, (1.0 - (q as f64 - m).abs() / r).max(0.0)))
                .filter(|x| x.1 > 0.0)
                .collect()
        };
        (0..n).map(uno).collect()
    };
    let (px, py) = (pesos(an, x0, c.x, kx, i.w), pesos(al, y0, c.y, ky, i.h));
    // (con el color multiplicado por la opacidad: lo transparente no mancha los bordes)
    let lee = |x: usize, y: usize| {
        let q = &i.rgba[(y * i.w as usize + x) * 4..][..4];
        let a = q[3] as f64;
        [q[0] as f64 * a, q[1] as f64 * a, q[2] as f64 * a, a]
    };
    let mezcla = |ps: &[(usize, f64)], f: &dyn Fn(usize) -> [f64; 4]| {
        let t: f64 = ps.iter().map(|p| p.1).sum();
        ps.iter().fold([0.0; 4], |s, (q, p)| {
            let v = f(*q);
            std::array::from_fn(|k| s[k] + v[k] * p / t)
        })
    };
    let usadas: std::collections::BTreeSet<usize> = py.iter().flatten().map(|p| p.0).collect();
    let filas: HashMap<usize, Vec<[f64; 4]>> = usadas.into_iter().map(|y| (y, px.iter().map(|ps| mezcla(ps, &|x| lee(x, y))).collect())).collect();
    let mut rgba = Vec::with_capacity(an * al * 4);
    for ps in &py {
        for x in 0..an {
            let v = mezcla(ps, &|y| filas[&y][x]);
            let d = v[3].max(1e-9);
            rgba.extend([v[0] / d, v[1] / d, v[2] / d, v[3] * op].map(|v| v.round().clamp(0.0, 255.0) as u8));
        }
    }
    Some(Parche { x: x0, y: y0, imagen: Imagen { w: an as u32, h: al as u32, rgba } })
}

/// El texto con su sombra, que lo separa de cualquier fondo.
fn escrito(ls: &[Linea], c: &Caja, aire: f64, h: f64, tinta: [f64; 3], an: u32, al: u32) -> Option<Parche> {
    let (radio, baja) = (h * 0.006, h * 0.002);
    let m = radio * 3.0 + 2.0;
    // (las letras inclinadas y las muy anchas asoman un poco de su caja)
    let lado = ls.iter().map(|l| l.px).fold(0.0, f64::max) * 0.2;
    let (x0, y0, w, hh) = dentro(c.x - m - lado, c.y - m, c.x + c.w + m + lado, c.y + c.h + m + baja, an, al)?;
    let mut tapa = vec![0.0f32; w * hh];
    let mut y = c.y;
    for (n, l) in ls.iter().enumerate() {
        let (x, base) = (c.x + (c.w - l.ancho) / 2.0, y + l.sube);
        for (f, g, dx) in &l.glifos {
            let pos = point((x + dx - x0 as f64) as f32, (base - y0 as f64) as f32);
            let Some(o) = f.outline_glyph(g.with_scale_and_position(escala(f, l.px), pos)) else { continue };
            let b = o.px_bounds();
            o.draw(|i, j, v| {
                let (i, j) = (i as i64 + b.min.x as i64, j as i64 + b.min.y as i64);
                if i >= 0 && j >= 0 && (i as usize) < w && (j as usize) < hh {
                    let t = &mut tapa[j as usize * w + i as usize];
                    *t = (*t + v).min(1.0);
                }
            });
        }
        y += l.sube + l.baja + if n == 0 { aire } else { 0.0 };
    }
    let sombra = borron(&tapa, w, hh, radio);
    let baja = baja.round() as usize;
    let tinta = tinta.map(|c| c * 255.0);
    let mut rgba = vec![0u8; w * hh * 4];
    for j in 0..hh {
        for i in 0..w {
            let t = tapa[j * w + i].clamp(0.0, 1.0) as f64;
            let s = if j >= baja { sombra[(j - baja) * w + i] as f64 * 0.45 } else { 0.0 };
            let a = t + s * (1.0 - t);
            if a > 0.0 {
                let q = &mut rgba[(j * w + i) * 4..][..4];
                (0..3).for_each(|k| q[k] = (tinta[k] * t / a).round() as u8);
                q[3] = (a * 255.0).round() as u8;
            }
        }
    }
    Some(Parche { x: x0, y: y0, imagen: Imagen { w: w as u32, h: hh as u32, rgba } })
}
/// Un desenfoque de campana: tres medias seguidas, que a cualquier tamaño cuestan lo mismo.
fn borron(v: &[f32], w: usize, h: usize, s: f64) -> Vec<f32> {
    let r = (((4.0 * s * s + 1.0).sqrt() - 1.0) / 2.0).round().max(0.0) as usize;
    let mut v = v.to_vec();
    let media = |v: &mut [f32], n: usize, paso: usize, de: usize| {
        let fila: Vec<f32> = (0..n).map(|i| v[de + i * paso]).collect();
        let mut t: f32 = fila.iter().take(r).sum();
        for i in 0..n {
            t += fila.get(i + r).unwrap_or(&0.0);
            v[de + i * paso] = t / (2 * r + 1) as f32;
            if i >= r {
                t -= fila[i - r];
            }
        }
    };
    for _ in 0..if r == 0 { 0 } else { 3 } {
        (0..h).for_each(|j| media(&mut v, w, 1, j * w));
        (0..w).for_each(|i| media(&mut v, h, w, i));
    }
    v
}

/// Pone los parches encima de una foto. `opaco`: donde toca algo, deja de ser fondo (para el GIF).
pub fn encima(i: &mut Imagen, ps: &[Parche], opaco: bool) {
    let ancho = i.w as usize;
    for p in ps {
        for (y, fila) in p.imagen.rgba.chunks_exact(p.imagen.w as usize * 4).enumerate() {
            let d = ((p.y as usize + y) * ancho + p.x as usize) * 4;
            for (q, s) in i.rgba[d..].chunks_exact_mut(4).zip(fila.chunks_exact(4)).filter(|x| x.1[3] > 0) {
                let (a, b) = (s[3] as f64 / 255.0, if opaco { 1.0 } else { q[3] as f64 / 255.0 });
                let t = a + b * (1.0 - a);
                for k in 0..3 {
                    q[k] = ((s[k] as f64 * a + q[k] as f64 * b * (1.0 - a)) / t).round() as u8;
                }
                q[3] = (t * 255.0).round() as u8;
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::escena::Logo;
    fn con(titulo: &str, sub: &str) -> Escena {
        Escena { texto: Texto { titulo: titulo.into(), sub: sub.into(), ..Default::default() }, ..Default::default() }
    }
    #[test]
    fn el_texto_cae_en_el_mismo_sitio_a_cualquier_tamano() {
        let e = con("Charizard", "por alguien ñ");
        let (a, b) = (cajas(800, 450, &e).0.unwrap(), cajas(3200, 1800, &e).0.unwrap());
        assert!((a.w - b.w).abs() < 0.01 && (a.h - b.h).abs() < 0.01 && (a.x + a.w / 2.0 - 0.5).abs() < 1e-9, "{a:?} {b:?}");
        assert_eq!(cajas(800, 450, &con(" ", "")), (None, None));
        // si no cabe, encoge
        let larga = cajas(800, 450, &con(&"muy largo ".repeat(30), "")).0.unwrap();
        assert!(larga.w <= 0.941 && larga.w > 0.9);
    }
    #[test]
    fn se_lee_sobre_la_foto() {
        for l in LETRAS {
            let mut e = con("Ñandú 日", "x");
            (e.texto.letra, e.texto.color) = (l.0.into(), "#ff0000".into());
            let mut i = Imagen { w: 400, h: 300, rgba: [255, 255, 255, 255].repeat(400 * 300) };
            encima(&mut i, &parches(400, 300, &e), false);
            let (rojos, grises) = i.pixeles().fold((0, 0), |(r, g), p| (r + (p[0] > 200 && p[1] < 60) as u32, g + (p[0] < 240 && p[0] == p[1]) as u32));
            assert!(rojos > 300 && grises > 100, "{}: {rojos} {grises}", l.1);
        }
        // pegado a una esquina no se sale ni falla
        let mut e = con("Hola", "");
        (e.texto.x, e.texto.y, e.texto.tam) = (0.0, 1.0, 2.5);
        let mut i = Imagen { w: 60, h: 40, rgba: vec![0; 60 * 40 * 4] };
        encima(&mut i, &parches(60, 40, &e), false);
        assert!(i.pixeles().any(|p| p[3] == 255));
    }
    #[test]
    fn el_logo() {
        let p = std::env::temp_dir().join(format!("logo ñ {}.png", std::process::id()));
        // media imagen azul y media transparente (con basura roja debajo)
        let l = image::RgbaImage::from_fn(64, 32, |x, _| image::Rgba(if x < 32 { [0, 0, 255, 255] } else { [255, 0, 0, 0] }));
        l.save(&p).unwrap();
        let mut e = Escena { logo: Some(Logo { imagen: p.clone(), x: 0.5, y: 0.5, tam: 0.2, op: 1.0 }), ..Default::default() };
        let mut i = Imagen { w: 100, h: 100, rgba: [0, 255, 0, 255].repeat(100 * 100) };
        encima(&mut i, &parches(100, 100, &e), false);
        let en = |i: &Imagen, x: usize, y: usize| i.rgba[(y * 100 + x) * 4..][..4].to_vec();
        assert_eq!((en(&i, 43, 50), en(&i, 57, 50), en(&i, 43, 30)), (vec![0, 0, 255, 255], vec![0, 255, 0, 255], vec![0, 255, 0, 255]));
        assert!(i.pixeles().all(|p| p[0] < 3), "lo transparente del logo mancha");
        e.logo.as_mut().unwrap().imagen = "no está.png".into();
        assert!(parches(100, 100, &e).is_empty());
        std::fs::remove_file(p).unwrap();
    }
}
