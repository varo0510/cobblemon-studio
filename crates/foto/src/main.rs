//! Fotos sin ventana: una escena o una lista, y la comparación con las de referencia.
//!
//!   foto <escena.json> <salida.png> [ancho alto]
//!   foto lista <lista.json> <carpeta>          [{"id": "x", "escena": {…}, "ancho": 512, "alto": 512}, …]
//!   foto datos <lista.json> <id>
//!   foto compara <referencias> <nuevas> [informe.json]
//!
//! Opciones: --clon <carpeta de cobblemon-assets>, --floja (sin tarjeta gráfica), --pasadas <n>, --como-antes (para comparar)
mod compara;

use lector::Res;
use lector::fuente::{Almacen, Imagen};
use lector::indice::Indice;
use lector::paquete::Modelos;
use lector::skin::{Biblioteca, Origen, Skin};
use motor::escena::Escena;
use motor::posa::Figura;
use motor::{Motor, Pedido};
use rayon::prelude::*;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

#[derive(Deserialize)]
struct Caso {
    id: String,
    escena: Escena,
    ancho: u32,
    alto: u32,
}

fn lee<T: for<'a> Deserialize<'a>>(p: &Path) -> Res<T> {
    let b = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_slice(&b).map_err(|e| format!("{}: {e}", p.display()))
}
fn guarda(p: &Path, i: &Imagen) -> Res<()> {
    image::save_buffer(p, &i.rgba, i.w, i.h, image::ColorType::Rgba8).map_err(|e| format!("{}: {e}", p.display()))
}
/// Las últimas que se han abierto: en un GIF son cien fotos de la misma, y abrirla es casi todo el tiempo.
#[derive(Default)]
struct Abiertas(Mutex<Vec<(Origen, bool, Arc<OnceLock<Res<Arc<Skin>>>>)>>);
impl Abiertas {
    fn abre(&self, b: &Biblioteca, fuente: &Origen, shiny: bool) -> Res<Arc<Skin>> {
        // (el turno es solo para buscarla: abrir dos distintas va a la vez; y la misma, una vez)
        let suya = {
            let mut ya = self.0.lock().unwrap_or_else(|e| e.into_inner());
            match ya.iter().position(|x| x.0 == *fuente && x.1 == shiny) {
                Some(i) => ya[i].2.clone(),
                None => {
                    if ya.len() >= 16 {
                        ya.remove(0);
                    }
                    ya.push((fuente.clone(), shiny, Arc::default()));
                    ya[ya.len() - 1].2.clone()
                }
            }
        };
        suya.get_or_init(|| b.abre(fuente, shiny).map(Arc::new)).clone()
    }
}
fn abre(b: &Biblioteca, ya: &Abiertas, e: &Escena) -> Res<Vec<Figura>> {
    e.actores.iter().map(|a| Ok(Figura::nueva(a.clone(), ya.abre(b, &a.fuente, a.shiny)?))).collect()
}

/// Dónde están cada hueso y cada partícula, para compararlo con la app de siempre.
fn datos(fs: &[Figura]) -> serde_json::Value {
    let huesos = fs.iter().flat_map(|f| f.skin.modelo.huesos.iter().zip(&f.en.huesos).map(|(h, m)| (h.nombre.clone(), m.to_cols_array().to_vec().into())));
    let ps = fs.iter().flat_map(|f| f.particulas.iter().flat_map(|s| s.cuadros(&f.en, Default::default(), Default::default())).map(|c| c.sitio.to_array()));
    // de cada cubo, en el orden del esqueleto: una esquina y hacia dónde mira cada cara
    let mut cubos: Vec<(usize, serde_json::Value)> = Vec::new();
    for f in fs {
        for (i, c) in f.skin.modelo.cubos.iter().enumerate() {
            let a = f.en.huesos[c.hueso] * c.base;
            let n = motor::gpu::normal_de(a);
            let caras: Vec<[f64; 3]> = (0..6).map(|k| (n * glam::DVec3::from(c.normal[k * 4].map(f64::from))).normalize_or_zero().to_array()).collect();
            cubos.push((
                f.skin.modelo.puesto[i],
                serde_json::json!({ "p": a.transform_point3(glam::DVec3::from(c.pos[0].map(f64::from))).to_array(), "n": caras, "ve": f.en.visible[c.hueso], "plano": c.plano }),
            ));
        }
    }
    cubos.sort_by_key(|c| c.0);
    let cubos: Vec<_> = cubos.into_iter().map(|c| c.1).collect();
    serde_json::json!({ "cubos": cubos, "huesos": huesos.collect::<serde_json::Map<_, _>>(), "particulas": ps.collect::<Vec<_>>(), "clips": fs.first().and_then(|f| f.skin.postura("standing")).map(|p| p.clips) })
}

fn lista(b: &Biblioteca, motor: &mut Motor, pasadas: u32, casos: Vec<Caso>, dir: &Path) -> Res<()> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (n, t0) = (casos.len(), Instant::now());
    // leer y guardar, entre todos los hilos; pintar, de una en una
    let (manda, llegan) = sync_channel::<(Caso, Res<Vec<Figura>>)>(16);
    let mut mal = Vec::new();
    let ya = &Abiertas::default();
    rayon::scope(|s| {
        s.spawn(move |_| {
            casos.into_par_iter().for_each_with(manda, |m, c| {
                let f = abre(b, ya, &c.escena);
                let _ = m.send((c, f));
            })
        });
        for (c, f) in llegan {
            let foto = f.and_then(|f| motor.foto(&c.escena, &f, &Pedido { pasadas, ..Pedido::nuevo(c.ancho, c.alto) }));
            match foto {
                Ok(i) => {
                    let p = dir.join(format!("{}.png", c.id));
                    s.spawn(move |_| {
                        if let Err(e) = guarda(&p, &i) {
                            eprintln!("{e}");
                        }
                    });
                }
                Err(e) => mal.push(format!("{}: {e}", c.id)),
            }
        }
    });
    println!("{} fotos en {:.1} s, {} no se han podido hacer", n - mal.len(), t0.elapsed().as_secs_f64(), mal.len());
    mal.iter().for_each(|m| println!("  {m}"));
    Ok(())
}

fn todo() -> Res<bool> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut opcion = |n: &str, valor: bool| {
        let i = args.iter().position(|a| a == n)?;
        args.remove(i);
        Some(if valor && i < args.len() { args.remove(i) } else { String::new() })
    };
    let clon = opcion("--clon", true).map(PathBuf::from);
    let floja = opcion("--floja", false).is_some();
    let como_antes = opcion("--como-antes", false).is_some();
    let pasadas: u32 = opcion("--pasadas", true).and_then(|x| x.parse().ok()).unwrap_or(motor::PASADAS);
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    if let ["compara", antes, ahora, ref resto @ ..] = a[..] {
        return compara::carpetas(Path::new(antes), Path::new(ahora), resto.first().map(Path::new));
    }
    let b = match clon {
        Some(c) => Biblioteca::nueva(Indice::propio(), Almacen::Carpeta(c)),
        None => {
            let m = Modelos::nuevo(&std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("cobblemon-fotos"));
            let p = match m.guardado() {
                Some(p) => p,
                None => m.baja(&m.busca(None)?.ok_or("no hay modelos")?, &|_| true)?,
            };
            Biblioteca::nueva(p.indice()?, Almacen::Paquete(p))
        }
    };
    if let ["datos", casos, id] = a[..] {
        let c = lee::<Vec<Caso>>(Path::new(casos))?.into_iter().find(|c| c.id == id).ok_or("no está ese caso")?;
        println!("{}", datos(&abre(&b, &Abiertas::default(), &c.escena)?));
        return Ok(true);
    }
    let mut motor = Motor::nuevo(floja)?;
    motor.como_antes = como_antes;
    println!("{} ({:?})", motor.tarjeta.name, motor.tarjeta.backend);
    match a[..] {
        ["lista", casos, dir] => lista(&b, &mut motor, pasadas, lee(Path::new(casos))?, Path::new(dir))?,
        [escena, salida, ref tam @ ..] => {
            let lado = |i: usize, d: u32| tam.get(i).map_or(Ok(d), |x| x.parse().map_err(|_| format!("«{x}» no es un tamaño")));
            let e: Escena = lee(Path::new(escena))?;
            let i = motor.foto(&e, &abre(&b, &Abiertas::default(), &e)?, &Pedido { pasadas, ..Pedido::nuevo(lado(0, 1600)?, lado(1, 900)?) })?;
            guarda(Path::new(salida), &i)?;
        }
        _ => return Err("uso: foto <escena.json> <salida.png> [ancho alto] · foto lista <lista.json> <carpeta> · foto compara <antes> <ahora>".into()),
    }
    Ok(true)
}

fn main() {
    match todo() {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
