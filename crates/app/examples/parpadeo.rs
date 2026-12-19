//! Saca un GIF de varios casos junto a sus cuadros de antes de comprimir, para medir lo que parpadea: `pruebas/parpadeo.py`.
use app::gif::Gif;
use app::graba::{Mov, graba};
use lector::{fuente::Almacen, indice::Indice, skin::Biblioteca, skin::Origen};
use motor::{Motor, escena::*};
use std::sync::Arc;
fn main() {
    let sale = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let b = Biblioteca::nueva(Indice::propio(), Almacen::Carpeta(std::env::var("COBBLEMON_ASSETS").unwrap().into()));
    let mut m = Motor::nuevo(false).unwrap();
    let cob = |n: &str| {
        let e = b.indice.por_nombre(n).unwrap();
        Origen::Cobblemon { geo: e.geo.clone(), nombre: e.name.clone() }
    };
    let liso = Fondo::default();
    let cielo = Fondo { tipo: TipoFondo::Degradado, color: Some("#6fb1e6".into()), color2: Some("#e6f2fa".into()), imagen: None };
    let foco = Fondo { tipo: TipoFondo::Foco, color: Some("#ffc3d8".into()), color2: Some("#d96fa0".into()), imagen: None };
    let nada = Fondo { tipo: TipoFondo::Transparente, ..Default::default() };
    let casos = [
        ("charizard_vuelta_liso", "charizard", Mov::Vuelta, &liso),
        ("charizard_vuelta_cielo", "charizard", Mov::Vuelta, &cielo),
        ("charizard_mece_foco", "charizard", Mov::Mece, &foco),
        ("charizard_quieto_liso", "charizard", Mov::Nada, &liso),
        ("charizard_quieto_cielo", "charizard", Mov::Nada, &cielo),
        ("blastoise_vuelta_liso", "blastoise", Mov::Vuelta, &liso),
        ("charizard_vuelta_sin", "charizard", Mov::Vuelta, &nada),
    ];
    let solo = std::env::args().nth(2);
    for (n, p, mov, fondo) in casos.into_iter().filter(|c| solo.as_ref().is_none_or(|s| c.0.contains(s.as_str()))) {
        let o = cob(p);
        let s = Arc::new(b.abre(&o, false).unwrap());
        let a = Actor { animado: true, ..Actor::nuevo(1, o) };
        let dura = motor::posa::postura(&s, &a).map_or(0.0, |p| p.clips.iter().filter_map(|c| s.clip(c)).map(|c| c.dura).fold(0.0, f64::max));
        let seg = if dura > 0.2 { (5.0 / dura).round().max(1.0) * dura } else { 5.0 };
        let es = Escena { actores: vec![a.clone()], elegido: Some(1), fondo: fondo.clone(), ..Default::default() };
        let hueco = fondo.tipo == TipoFondo::Transparente;
        let d = sale.join(n);
        std::fs::create_dir_all(&d).unwrap();
        let (mut g, mut k) = (Gif::nuevo(480, 270, 25, hueco), 0);
        graba(&mut m, &es, &vec![(a, s)], mov, (480, 270), 25, seg, true, &|_| true, &mut |i| {
            g.suma(&i)?;
            app::obrero::guarda_imagen(&d.join(format!("{k:03}.png")), &i)?;
            k += 1;
            Ok(())
        })
        .unwrap();
        let t = std::time::Instant::now();
        let gif = g.saca(3_900_000, &|_| true).unwrap();
        println!("{n}: {k} cuadros, {seg:.2} s (anim {dura:.2}), {:.2} MB en {:.1} s", gif.len() as f64 / 1e6, t.elapsed().as_secs_f32());
        std::fs::write(sale.join(format!("{n}.gif")), gif).unwrap();
    }
}
