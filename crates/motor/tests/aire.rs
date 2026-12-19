//! Las partículas de una foto son las que había en pantalla, con skins de verdad.
//!   SKINS=<carpeta con packs> cargo test -p motor --test aire -- --ignored --nocapture
use glam::{DQuat, DVec3};
use lector::fuente::{Almacen, Carpeta};
use lector::indice::Indice;
use lector::skin::{Biblioteca, Origen, aspectos};
use motor::escena::Actor;
use motor::posa::Figura;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn packs(d: &Path, out: &mut Vec<PathBuf>) {
    if d.join("assets").is_dir() {
        return out.push(d.into());
    }
    std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).for_each(|p| packs(&p, out));
}
#[test]
#[ignore = "necesita las skins"]
fn lo_que_hay_en_el_aire() {
    let b = Biblioteca::nueva(Indice::propio(), Almacen::Carpeta(std::env::var("COBBLEMON_ASSETS").unwrap().into()));
    let mut todos = Vec::new();
    packs(Path::new(&std::env::var("SKINS").unwrap()), &mut todos);
    let (mut miradas, mut mal, mut lento) = (0, 0, 0.0f64);
    for p in &todos {
        for (especie, aspecto) in aspectos(&Carpeta::nueva(p)) {
            let o = Origen::Pack { raiz: p.clone(), especie, aspecto };
            let Ok(s) = b.abre(&o, false) else { continue };
            if s.particulas.is_empty() {
                continue;
            }
            let s = Arc::new(s);
            let cuantas = |f: &Figura| f.particulas.as_ref().map_or(0, |p| p.cuadros(&f.en, DVec3::Z * 100.0, DQuat::IDENTITY).len());
            let mut viva = Figura::nueva(Actor { animado: true, t: 0.0, ..Actor::nuevo(1, o.clone()) }, s.clone());
            for k in 1..=24 {
                let t = k as f64 * 0.5;
                (1..=5).for_each(|i| viva.avanza(t - 0.5 + i as f64 * 0.1));
                if k % 4 != 0 {
                    continue;
                }
                let t0 = std::time::Instant::now();
                let foto = Figura::nueva(Actor { animado: true, t, ..Actor::nuevo(1, o.clone()) }, s.clone());
                lento = lento.max(t0.elapsed().as_secs_f64());
                let (v, f) = (cuantas(&viva), cuantas(&foto));
                miradas += 1;
                if v > 8 && (f as f64) < v as f64 * 0.7 {
                    mal += 1;
                    println!("{o:?} t={t}: {v} en pantalla, {f} en la foto");
                }
            }
        }
    }
    println!("{miradas} instantes, {mal} con menos; la más lenta, {:.0} ms", lento * 1000.0);
    assert_eq!(mal, 0);
}
