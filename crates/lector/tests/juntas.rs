//! Muchas skins de verdad en un solo pack: cada una tiene que quedar igual que sola.
//!   SKINS=<carpeta con packs> cargo test -p lector --test juntas -- --ignored --nocapture
use lector::fuente::{Almacen, Carpeta};
use lector::indice::Indice;
use lector::skin::{Biblioteca, Origen, Skin, aspectos};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn packs(d: &Path, out: &mut Vec<PathBuf>) {
    if d.join("assets").is_dir() {
        return out.push(d.into());
    }
    let mut v: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    v.sort();
    v.iter().for_each(|p| packs(p, out));
}
fn copia(de: &Path, a: &Path) {
    std::fs::create_dir_all(a).unwrap();
    for e in std::fs::read_dir(de).unwrap().flatten() {
        let (p, q) = (e.path(), a.join(e.file_name()));
        if p.is_dir() {
            copia(&p, &q);
        } else if std::fs::hard_link(&p, &q).is_err() {
            std::fs::copy(&p, &q).unwrap();
        }
    }
}
/// Lo que se ve de sus animaciones.
fn resumen(s: &Skin) -> String {
    let mut c: Vec<&str> = s.clips.iter().map(|c| c.nombre.as_str()).collect();
    c.sort();
    let p = |q| s.postura(q).map(|p| (p.nombre.to_string(), p.clips));
    format!("{:?} {:?} {:?} capas {}", p("standing"), p("battle"), c, s.capas.len())
}

#[test]
#[ignore = "necesita las skins"]
fn juntas_como_por_separado() {
    let (dir, clon) = (std::env::var("SKINS").unwrap(), std::env::var("COBBLEMON_ASSETS").unwrap());
    let b = Biblioteca::nueva(Indice::propio(), Almacen::Carpeta(clon.into()));
    let mut todos = Vec::new();
    packs(Path::new(&dir), &mut todos);
    // (una por especie: dos packs de la misma especie sí se pisan, también en el juego)
    let mut por_especie: BTreeMap<String, (PathBuf, String)> = BTreeMap::new();
    for p in &todos {
        for (e, a) in aspectos(&Carpeta::nueva(p)) {
            por_especie.entry(e).or_insert((p.clone(), a));
        }
    }
    let juntas = std::env::temp_dir().join(format!("juntas_{}", std::process::id()));
    let mut puestos: Vec<&PathBuf> = por_especie.values().map(|x| &x.0).collect();
    puestos.sort();
    puestos.dedup();
    puestos.iter().for_each(|p| copia(&p.join("assets"), &juntas.join("assets")));
    let abre = |raiz: &Path, e: &str, a: &str| b.abre(&Origen::Pack { raiz: raiz.into(), especie: e.into(), aspecto: a.into() }, false).map(|s| resumen(&s));
    let mut mal = 0;
    for (e, (p, a)) in &por_especie {
        let (sola, junta) = (abre(p, e, a), abre(&juntas, e, a));
        if sola != junta {
            mal += 1;
            println!("{e} {a}:\n   sola  {:.700}\n   junta {:.700}", format!("{sola:?}"), format!("{junta:?}"));
        }
    }
    println!("{} especies de {} packs, {mal} distintas", por_especie.len(), puestos.len());
    std::fs::remove_dir_all(&juntas).unwrap();
    assert_eq!(mal, 0);
}

/// Cómo sale cada una, para comparar antes y después de un cambio: `SALE=<archivo>`.
#[test]
#[ignore = "necesita las skins"]
fn radiografia() {
    let (dir, clon) = (std::env::var("SKINS").unwrap(), std::env::var("COBBLEMON_ASSETS").unwrap());
    let b = Biblioteca::nueva(Indice::propio(), Almacen::Carpeta(clon.into()));
    let (mut todos, mut out, t) = (Vec::new(), Vec::new(), std::time::Instant::now());
    packs(Path::new(&dir), &mut todos);
    for p in &todos {
        for (e, a) in aspectos(&Carpeta::nueva(p)) {
            let s = b.abre(&Origen::Pack { raiz: p.clone(), especie: e.clone(), aspecto: a.clone() }, false);
            let r = s.map(|s| {
                let capas: Vec<&str> = s.capas.iter().map(|c| c.nombre.as_str()).collect();
                format!("{} avisos {:?} cubos {} capas {capas:?} shiny {} {}", resumen(&s), s.avisos, s.modelo.cubos.len(), s.shiny.is_some(), s.shiny_aparte)
            });
            out.push(format!("{} {e} {a}: {r:?}", p.strip_prefix(&dir).unwrap().display()));
        }
    }
    println!("{} skins en {:.1} s", out.len(), t.elapsed().as_secs_f32());
    std::fs::write(std::env::var("SALE").unwrap(), out.join("\n")).unwrap();
}
