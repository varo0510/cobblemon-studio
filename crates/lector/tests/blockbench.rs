//! Los proyectos de Blockbench de Cobblemon frente a lo que su equipo exportó de ellos. Tarda y pide un clon: `-- --ignored --nocapture`.
use lector::anim::Clip;
use lector::geo::{Cubo, Modelo};
use lector::{blockbench, json};
use std::path::{Path, PathBuf};

fn busca(d: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            busca(&p, out);
        } else if p.extension().is_some_and(|x| x == "bbmodel") {
            out.push(p);
        }
    }
}
fn cerca(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.02
}
fn igual_cubo(a: &Cubo, b: &Cubo) -> (bool, bool) {
    let sitio = a.pos.iter().flatten().zip(b.pos.iter().flatten()).all(|(x, y)| cerca(*x as f64, *y as f64))
        && a.base.to_cols_array().iter().zip(b.base.to_cols_array()).all(|(x, y)| cerca(*x, y));
    let uv = a.indices == b.indices && a.indices.iter().all(|i| (0..2).all(|k| (a.uv[*i as usize][k] - b.uv[*i as usize][k]).abs() < 0.002));
    (sitio, uv)
}
#[test]
#[ignore = "pide un clon de cobblemon-assets"]
fn como_los_exportados() {
    let raiz = PathBuf::from(std::env::var("COBBLEMON_ASSETS").unwrap()).join("blockbench/pokemon");
    let (mut v, mut n) = (vec![], [0usize; 10]);
    busca(&raiz, &mut v);
    v.sort();
    let mut raros = vec![];
    for p in &v {
        let nombre = p.file_stem().unwrap().to_str().unwrap();
        let j = json(&std::fs::read(p).unwrap()).unwrap();
        let x = match blockbench::lee(&j, nombre, &|_| Err("no".into())) {
            Ok(x) => x,
            Err(e) => {
                println!("MAL {nombre}: {e}");
                n[0] += 1;
                continue;
            }
        };
        let m = Modelo::lee(&x.geo).unwrap();
        n[1] += x.textura.is_none() as usize;
        let version = j["meta"]["format_version"].as_str().unwrap_or("").to_string();
        let al_lado = |fin: &str| std::fs::read(p.with_file_name(format!("{nombre}{fin}"))).ok().and_then(|b| json(&b).ok());
        if let Some(o) = al_lado(".geo.json").and_then(|g| Modelo::lee(&g).ok()) {
            let hs = o.huesos.iter().all(|h| {
                let Some(i) = m.hueso(&h.nombre) else { return false };
                let q = &m.huesos[i];
                (0..3).all(|k| cerca(h.pivote[k], q.pivote[k]) && cerca(h.giro[k], q.giro[k])) && h.padre.map(|p| &o.huesos[p].nombre) == q.padre.map(|p| &m.huesos[p].nombre)
            });
            let cs: Vec<(bool, bool)> = if o.cubos.len() == m.cubos.len() { o.cubos.iter().zip(&m.cubos).map(|(a, b)| igual_cubo(a, b)).collect() } else { vec![] };
            let (s, u) = (cs.iter().filter(|c| !c.0).count(), cs.iter().filter(|c| !c.1).count());
            n[2] += 1;
            if hs && !cs.is_empty() && s == 0 && u == 0 {
                n[3] += 1;
            } else {
                raros.push(format!("{nombre} v{version}: huesos {hs}, cubos {}/{}, sitio {s}, mapeado {u}", m.cubos.len(), o.cubos.len()));
            }
        }
        if let Some(o) = al_lado(".animation.json") {
            for (a, w) in o["animations"].as_object().into_iter().flatten() {
                let Some(y) = x.animaciones["animations"].get(a) else { continue };
                let (b, c) = (Clip::lee(a, w), Clip::lee(a, y));
                n[4] += 1;
                let mut mal = String::new();
                if !cerca(b.dura, c.dura) || b.bucle != c.bucle || b.sin_fin != c.sin_fin {
                    mal += &format!("dura {}/{} bucle {}/{} sin fin {}/{}; ", c.dura, b.dura, c.bucle, b.bucle, c.sin_fin, b.sin_fin);
                }
                'h: for h in &b.huesos {
                    let Some(q) = c.huesos.iter().find(|q| q.hueso == h.hueso) else {
                        mal += &format!("sin {}", h.hueso);
                        break;
                    };
                    for (cual, r, s) in [("giro", &h.giro, &q.giro), ("sitio", &h.sitio, &q.sitio), ("talla", &h.talla, &q.talla)] {
                        let Some(r) = r else { continue };
                        for t in [0.0, 0.13, 0.4, 0.77, 1.3, 2.1] {
                            let (f, g) = (r.en(t, t), s.as_ref().map_or([f64::NAN; 3], |s| s.en(t, t)));
                            if !(0..3).all(|k| (f[k] - g[k]).abs() < 0.1) {
                                mal += &format!("{} {cual} t{t}: {g:?} y era {f:?}", h.hueso);
                                break 'h;
                            }
                        }
                    }
                }
                if mal.is_empty() {
                    n[5] += 1;
                } else {
                    n[6] += 1;
                    if n[6] % 40 == 1 {
                        println!("{a} v{version}: {mal}");
                    }
                }
            }
        }
    }
    raros.iter().step_by((raros.len() / 25).max(1)).for_each(|r| println!("{r}"));
    println!("{} proyectos: {} no abren, {} sin textura; modelos iguales {}/{}; animaciones iguales {}/{}", v.len(), n[0], n[1], n[3], n[2], n[5], n[4]);
    assert!(n[0] == 0 && n[3] * 10 > n[2] * 8 && n[5] * 10 > n[4] * 8);
}
