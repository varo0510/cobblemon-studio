//! Hace una lista de encargos (fotos, GIF y vídeos) sin abrir la ventana:  encarga <lista.json> <carpeta>   ·   encarga clips <raíz del pack> <especie> <aspecto>
//! Cada uno: {"archivo", "escena", "ancho", "alto", y si se mueve: "mov": "vuelta|mece|nada", "segundos", "limite"}
use app::graba::{Encargo, Mov, Trabajo, hace};
use lector::{fuente::Almacen, indice::Indice, skin::Biblioteca, skin::Origen};
use std::sync::Arc;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let b = Biblioteca::nueva(Indice::propio(), Almacen::Carpeta(std::env::var("COBBLEMON_ASSETS").unwrap().into()));
    if a[0] == "clips" {
        let s = b.abre(&Origen::Pack { raiz: a[1].clone().into(), especie: a[2].clone(), aspecto: a[3].clone() }, false).unwrap();
        println!("avisos {:?}, shiny {} aparte {}, capas {:?}", s.avisos, s.shiny.is_some(), s.shiny_aparte, s.capas.iter().map(|c| &c.nombre).collect::<Vec<_>>());
        s.clips.iter().for_each(|c| println!("{} {:.2} bucle {} partículas {}", c.nombre, c.dura, c.bucle, c.sueltas.len()));
        println!("posturas {:?}", s.poser.poses.iter().map(|p| &p.0).collect::<Vec<_>>());
        return;
    }
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&a[0]).unwrap()).unwrap();
    let mut m = motor::Motor::nuevo(false).unwrap();
    for q in v.as_array().unwrap() {
        let mut escena: motor::escena::Escena = serde_json::from_value(q["escena"].clone()).unwrap();
        let reparto: app::obrero::Reparto = escena.actores.iter().map(|x| (x.clone(), Arc::new(b.abre(&x.fuente, x.shiny).unwrap()))).collect();
        let n = |k: &str, d: f64| q[k].as_f64().unwrap_or(d);
        // «corre»: cuánto se aparta del centro, en partes del alto de la foto (derecha, arriba)
        if let Some(d) = q["corre"].as_array() {
            let mut c = motor::Motor::camara(&escena, &app::obrero::figuras(&reparto), n("ancho", 600.0) / n("alto", 600.0));
            let (e, alto) = (motor::camara::ejes(c.giro, c.elev), 2.0 * c.dist * (c.fov.to_radians() / 2.0).tan());
            let k = e.der * (-d[0].as_f64().unwrap() * alto) - e.arr * (d[1].as_f64().unwrap() * alto);
            c.centro = [c.centro[0] + k.x, c.centro[1] + k.y, c.centro[2] + k.z];
            (escena.camara, escena.a_mano) = (Some(c), true);
        }
        let mov = match q["mov"].as_str() {
            Some("vuelta") => Some(Mov::Vuelta),
            Some("mece") => Some(Mov::Mece),
            Some(_) => Some(Mov::Nada),
            None => None,
        };
        let archivo = std::path::Path::new(&a[1]).join(q["archivo"].as_str().unwrap());
        let trabajo = match mov {
            None => Trabajo::Foto,
            Some(mov) if archivo.extension().is_some_and(|x| x == "mp4") => Trabajo::Video { mov, segundos: n("segundos", 4.0) },
            Some(mov) => Trabajo::Gif { mov, segundos: n("segundos", 4.0), limite: n("limite", 9.6e6) as usize },
        };
        let e = Encargo { escena, reparto, ancho: n("ancho", 600.0) as u32, alto: n("alto", 600.0) as u32, archivo, trabajo };
        // (cuándo pasa de dibujar a comprimir: el 60 % en un GIF, el 97 % en una foto)
        let (t, corte) = (std::time::Instant::now(), if mov.is_some() { 0.6 } else { 0.965 });
        let dibuja = std::sync::Mutex::new(0.0f32);
        let mira = |x: f32| {
            let mut d = dibuja.lock().unwrap();
            if *d == 0.0 && x >= corte {
                *d = t.elapsed().as_secs_f32();
            }
            true
        };
        match hace(&mut m, e, &mira, &|o, s| b.abre(o, s).map(Arc::new)) {
            Ok(l) => {
                let d = *dibuja.lock().unwrap();
                println!(
                    "{} {:.2} MB: dibujar {d:.2} s, comprimir {:.2} s",
                    l.archivo.display(),
                    std::fs::metadata(&l.archivo).unwrap().len() as f64 / 1e6,
                    t.elapsed().as_secs_f32() - d
                )
            }
            Err(x) => println!("FALLA {}: {x}", q["archivo"]),
        }
    }
}
