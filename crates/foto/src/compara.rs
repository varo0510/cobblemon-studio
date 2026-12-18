//! Compara dos fotos SOLO donde hay algo pintado en alguna de las dos: el fondo liso diluiría el error.
use lector::Res;
use lector::fuente::Imagen;
use rayon::prelude::*;
use serde::Serialize;
use std::path::Path;

const MEDIA: f64 = 2.0;
const MUCHO: u8 = 24;
const PARTE: f64 = 0.01;
const MANCHA: usize = 12;

#[derive(Debug, Serialize, Clone)]
pub struct Juicio {
    pub id: String,
    pub vale: bool,
    pub media: f64,
    pub parte: f64,
    pub mancha: usize,
    pub pixeles: usize,
    pub nota: String,
}

/// La mayor mancha de puntos distintos y juntos.
fn mancha(m: &[bool], w: usize) -> usize {
    let mut visto = vec![false; m.len()];
    let mut mayor = 0;
    for i in 0..m.len() {
        if !m[i] || visto[i] {
            continue;
        }
        let (mut cola, mut n) = (vec![i], 0);
        visto[i] = true;
        while let Some(p) = cola.pop() {
            n += 1;
            let x = p % w;
            let vecinos = [(x > 0).then(|| p - 1), (x + 1 < w).then_some(p + 1), p.checked_sub(w), (p + w < m.len()).then_some(p + w)];
            for v in vecinos.into_iter().flatten() {
                if m[v] && !visto[v] {
                    visto[v] = true;
                    cola.push(v);
                }
            }
        }
        mayor = mayor.max(n);
    }
    mayor
}

pub fn dos(id: &str, a: &Imagen, b: &Imagen) -> Juicio {
    let mut j = Juicio { id: id.into(), vale: false, media: 255.0, parte: 1.0, mancha: 0, pixeles: 0, nota: String::new() };
    if (a.w, a.h) != (b.w, b.h) {
        j.nota = "no miden lo mismo".into();
        return j;
    }
    // sobre un gris medio: así cuenta también la opacidad
    let sobre = |p: &[u8]| [0, 1, 2].map(|k| ((p[k] as u32 * p[3] as u32 + 128 * (255 - p[3] as u32) + 127) / 255) as u8);
    let fondo = [&a.rgba[..4], &b.rgba[..4]].map(sobre);
    let lejos = |x: [u8; 3], y: [u8; 3]| [0, 1, 2].map(|k| x[k].abs_diff(y[k]));
    let hay = |x: [u8; 3], f: [u8; 3]| lejos(x, f).into_iter().any(|d| d > 3);
    let (mut suma, mut n, mut muchos) = (0u64, 0usize, 0usize);
    let mut distintos = vec![false; a.rgba.len() / 4];
    for (i, (p, q)) in a.pixeles().zip(b.pixeles()).enumerate() {
        let (p, q) = (sobre(p), sobre(q));
        let d = lejos(p, q);
        let m = d.into_iter().max().unwrap_or(0);
        if !hay(p, fondo[0]) && !hay(q, fondo[1]) && m <= 3 {
            continue;
        }
        n += 1;
        suma += d.into_iter().map(u64::from).sum::<u64>();
        if m > MUCHO {
            muchos += 1;
            distintos[i] = true;
        }
    }
    j.pixeles = n;
    j.media = if n > 0 { suma as f64 / (3 * n) as f64 } else { 0.0 };
    j.parte = if n > 0 { muchos as f64 / n as f64 } else { 0.0 };
    j.mancha = mancha(&distintos, a.w as usize);
    if n == 0 {
        j.nota = "las dos vacías".into();
    }
    j.vale = n > 0 && j.media <= MEDIA && j.parte < PARTE && j.mancha <= MANCHA;
    j
}

pub fn carpetas(antes: &Path, ahora: &Path, informe: Option<&Path>) -> Res<bool> {
    let mut ids: Vec<String> = std::fs::read_dir(antes)
        .map_err(|e| format!("{}: {e}", antes.display()))?
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".png").map(str::to_string))
        .collect();
    ids.sort();
    let abre = |d: &Path, id: &str| std::fs::read(d.join(format!("{id}.png"))).map_err(|e| e.to_string()).and_then(|b| Imagen::lee(&b));
    let mut js: Vec<Juicio> = ids
        .par_iter()
        .map(|id| match (abre(antes, id), abre(ahora, id)) {
            (Ok(a), Ok(b)) => dos(id, &a, &b),
            (_, Err(e)) | (Err(e), _) => Juicio { id: id.clone(), vale: false, media: 255.0, parte: 1.0, mancha: 0, pixeles: 0, nota: e },
        })
        .collect();
    js.sort_by(|a, b| a.vale.cmp(&b.vale).then((b.mancha, b.media).partial_cmp(&(a.mancha, a.media)).unwrap()));
    let bien = js.iter().filter(|j| j.vale).count();
    let media = js.iter().filter(|j| j.vale).map(|j| j.media).sum::<f64>() / bien.max(1) as f64;
    println!("{bien} de {} valen (diferencia media entre las que valen: {media:.3} de 255)", js.len());
    for j in js.iter().filter(|j| !j.vale).take(60) {
        println!("  {}: media {:.2} · {:.2} % · mancha {} · {} px {}", j.id, j.media, 100.0 * j.parte, j.mancha, j.pixeles, j.nota);
    }
    if let Some(p) = informe {
        std::fs::write(p, serde_json::to_vec_pretty(&js).unwrap_or_default()).map_err(|e| e.to_string())?;
    }
    Ok(bien == js.len())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn foto(f: impl Fn(usize, usize) -> [u8; 4]) -> Imagen {
        Imagen { w: 64, h: 64, rgba: (0..64 * 64).flat_map(|i| f(i % 64, i / 64)).collect() }
    }
    #[test]
    fn mide_solo_donde_hay_pokemon() {
        let cubo = |x: usize, y: usize| (16..48).contains(&x) && (16..48).contains(&y);
        let a = foto(|x, y| if cubo(x, y) { [200, 50, 50, 255] } else { [0; 4] });
        assert!(dos("x", &a, &a).vale);
        // un ojo que falta: cuatro por cuatro píxeles
        let ojo = foto(|x, y| {
            if (20..24).contains(&x) && (20..24).contains(&y) {
                [0, 0, 0, 255]
            } else if cubo(x, y) {
                [200, 50, 50, 255]
            } else {
                [0; 4]
            }
        });
        let j = dos("x", &a, &ojo);
        assert_eq!((j.vale, j.mancha, j.pixeles), (false, 16, 1024));
        // una foto vacía no vale, ni contra un Pokémon ni contra otra vacía
        let nada = foto(|_, _| [0; 4]);
        assert!(!dos("x", &a, &nada).vale && !dos("x", &nada, &nada).vale);
    }
}
