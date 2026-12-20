//! Cuánto cuesta cada dibujo de la vista animada, por partes:  mide <carpeta donde dejar unas muestras> [raíz de un pack] [especie] [aspecto]
//! Las muestras sirven para comprobar que una mejora no cambia lo que se ve.
use lector::{fuente::Almacen, indice::Indice, skin::Biblioteca, skin::Origen};
use motor::{Motor, Vivo, escena::*, posa::Figura};
use std::{sync::Arc, time::Instant};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    std::fs::create_dir_all(&a[0]).unwrap();
    let b = Biblioteca::nueva(Indice::propio(), Almacen::Carpeta(std::env::var("COBBLEMON_ASSETS").unwrap().into()));
    let cob = |n: &str| {
        let e = b.indice.por_nombre(n).or(b.indice.models.iter().find(|e| e.name.starts_with(n))).unwrap();
        Origen::Cobblemon { geo: e.geo.clone(), nombre: e.name.clone() }
    };
    let mut casos = vec![("charizard".to_string(), vec![cob("charizard")]), ("tres".into(), vec![cob("venusaur"), cob("charizard"), cob("blastoise")])];
    if a.len() > 3 {
        casos.push(("pack".into(), vec![Origen::Pack { raiz: a[1].clone().into(), especie: a[2].clone(), aspecto: a[3].clone() }]));
    }
    let mut m = Motor::nuevo(false).unwrap();
    for (n, os) in casos {
        let t = Instant::now();
        let skins: Vec<_> = os.iter().map(|o| Arc::new(b.abre(o, false).unwrap())).collect();
        let abre = t.elapsed().as_secs_f64() * 1e3;
        let actor = |i: usize| Actor { animado: true, x: i as f64 * 40.0, ..Actor::nuevo(i as u32 + 1, os[i].clone()) };
        let mut fs: Vec<Figura> = (0..os.len()).map(|i| Figura::nueva(actor(i), skins[i].clone())).collect();
        let mut es = Escena { actores: fs.iter().map(|f| f.actor.clone()).collect(), elegido: Some(1), ..Default::default() };
        es.camara = Some(Motor::camara(&es, &fs, 1412.0 / 600.0));
        for (w, h) in [(1412, 600), (1892, 830)] {
            let (mut v, mut tt) = (Vivo::default(), [0.0f64; 3]);
            const N: usize = 300;
            for i in 0..N + 30 {
                let t = Instant::now();
                fs.iter_mut().for_each(|f| f.avanza(f.t + 1.0 / 60.0));
                let t1 = t.elapsed().as_secs_f64();
                m.vista(&mut v, &es, &fs, w, h, true).unwrap();
                let t2 = t.elapsed().as_secs_f64();
                m.espera();
                let t3 = t.elapsed().as_secs_f64();
                if i >= 30 {
                    (tt[0], tt[1], tt[2]) = (tt[0] + t1, tt[1] + t2 - t1, tt[2] + t3 - t2);
                }
                if i % 110 == 55 {
                    let x = m.baja_vista(&v).unwrap();
                    std::fs::write(format!("{}/{n}_{w}_{i}.rgba", a[0]), &x.rgba).unwrap();
                }
            }
            let x = tt.map(|t| t * 1e3 / N as f64);
            println!(
                "{n:10} {w}x{h}: colocar {:.3} ms, preparar {:.3} ms, tarjeta {:.3} ms   (abrir {abre:.0} ms, {} cubos)",
                x[0],
                x[1],
                x[2],
                skins.iter().map(|s| s.modelo.cubos.len()).sum::<usize>()
            );
        }
    }
}
