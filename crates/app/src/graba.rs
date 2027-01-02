//! Todo lo que se guarda: foto, GIF, vídeo, hoja de ángulos y sesión completa. Corre en el hilo de la tarjeta.
use crate::gif::Gif;
use crate::nombres::{Ficha, de_traje, llano};
use crate::obrero::{Reparto, figuras, guarda_imagen};
use crate::poses::{Pose, VISTAS};
use crate::video::Video;
use lector::fuente::{Imagen, escribe};
use lector::skin::{Origen, Skin};
use motor::camara::{Encuadre, encuadra, encuadra_vuelta};
use motor::escena::{Actor, Escena, Vista};
use motor::rotulo::{encima, parches};
use motor::{Motor, Pedido};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mov {
    /// Una vuelta entera alrededor.
    Vuelta,
    /// Un vaivén suave.
    Mece,
    /// La cámara quieta: solo la animación.
    Nada,
}
/// Una de las tomas de la sesión.
#[derive(Debug, Clone, PartialEq)]
pub struct Toma {
    pub nombre: String,
    pub pose: Pose,
    pub shiny: bool,
    pub encuadre: Encuadre,
    /// Cómo se mueve y cuánto dura, si es un GIF.
    pub gif: Option<(Mov, f64)>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Trabajo {
    Foto,
    Gif {
        mov: Mov,
        segundos: f64,
        limite: usize,
    },
    Video {
        mov: Mov,
        segundos: f64,
    },
    Angulos,
    /// En `archivo` va la carpeta; aquí, el nombre por el que empiezan.
    Sesion {
        tomas: Vec<Toma>,
        base: String,
        limite: usize,
    },
    /// La misma foto con otras skins. En `archivo` va la carpeta.
    Tanda(Tanda),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Tanda {
    pub cuales: Vec<Ficha>,
    /// La que hay puesta: si el título es su nombre, en cada foto va el de cada una.
    pub ahora: Ficha,
    /// También la shiny de las que tengan.
    pub shiny: bool,
    /// Una con cada textura de las que traigan varias.
    pub trajes: bool,
    pub jpg: bool,
}
pub struct Encargo {
    pub escena: Escena,
    pub reparto: Reparto,
    pub ancho: u32,
    pub alto: u32,
    pub archivo: PathBuf,
    pub trabajo: Trabajo,
}
/// Lo que ha quedado guardado.
#[derive(Debug, Clone, PartialEq)]
pub struct Listo {
    pub archivo: PathBuf,
    /// En una sesión: cuántas de cuántas.
    pub tomas: Option<(usize, usize)>,
    /// Cuánto pesa, si no se ha podido bajar del límite.
    pub pesa: Option<usize>,
    /// En una tanda: las que no se han podido hacer, y las que salen en gris por no traer textura.
    pub fallan: Vec<String>,
    pub grises: Vec<String>,
}
type Abre<'a> = &'a dyn Fn(&Origen, bool) -> Result<Arc<Skin>, String>;
type Sigue<'a> = &'a (dyn Fn(f32) -> bool + Sync);
const FPS_GIF: u32 = 25;
const FPS_VIDEO: u32 = 30;

/// `abre`: la skin de otro Pokémon (la shiny, cuando es otro modelo).
pub fn hace(m: &mut Motor, e: Encargo, sigue: Sigue, abre: Abre) -> Result<Listo, String> {
    let mut pesa = None;
    let (w, h) = (e.ancho, e.alto);
    match &e.trabajo {
        Trabajo::Foto => {
            let mut i = m.foto(&e.escena, &figuras(&e.reparto), &Pedido { sigue: &|x| sigue(x * 0.97), ..Pedido::nuevo(w, h) })?;
            encima(&mut i, &parches(w, h, &e.escena), false);
            guarda_imagen(&e.archivo, &i)?;
        }
        Trabajo::Gif { mov, segundos, limite } => {
            let b = gif(m, &e.escena, &e.reparto, *mov, (w, h), *segundos, *limite, sigue)?;
            pesa = (*limite > 0 && b.len() > *limite).then_some(b.len());
            escribe(&e.archivo, &b).map_err(|e| e.to_string())?;
        }
        Trabajo::Video { mov, segundos } => {
            let mut v = Video::nuevo(&e.archivo, w, h, FPS_VIDEO)?;
            graba(m, &e.escena, &e.reparto, *mov, (w, h), FPS_VIDEO, *segundos, false, &|x| sigue(x * 0.98), &mut |i| v.suma(&i))?;
            v.acaba()?;
        }
        Trabajo::Angulos => guarda_imagen(&e.archivo, &angulos(m, &e, sigue)?)?,
        Trabajo::Sesion { tomas, base, limite } => return sesion(m, &e, tomas, base, *limite, sigue, abre),
        Trabajo::Tanda(t) => return tanda(m, &e, t, sigue, abre),
    }
    Ok(Listo { archivo: e.archivo, tomas: None, pesa, fallan: vec![], grises: vec![] })
}

#[allow(clippy::too_many_arguments)]
fn gif(m: &mut Motor, es: &Escena, r: &Reparto, mov: Mov, (w, h): (u32, u32), segundos: f64, limite: usize, sigue: Sigue) -> Result<Vec<u8>, String> {
    let mut g = Gif::nuevo(w, h, FPS_GIF, es.fondo.tipo == motor::escena::TipoFondo::Transparente);
    graba(m, es, r, mov, (w, h), FPS_GIF, segundos, true, &|x| sigue(x * 0.6), &mut |i| g.suma(&i))?;
    g.saca(limite, &|x| sigue(0.6 + x * 0.4))
}

/// Las pasadas de cada cuadro. Con pocas, la sombra y los bordes van a escalones que bailan al moverse.
const PASADAS: u32 = 12;
/// Lo que tarda el final en fundirse con el principio.
const FUNDE: f64 = 0.32;

/// Cuadro a cuadro, a su ritmo exacto, no al de la pantalla. La vuelta gira la cámara con sus luces: es como girar al Pokémon.
#[allow(clippy::too_many_arguments)]
pub fn graba(
    m: &mut Motor,
    es: &Escena,
    r: &Reparto,
    mov: Mov,
    (w, h): (u32, u32),
    fps: u32,
    segundos: f64,
    marca: bool,
    sigue: &dyn Fn(f32) -> bool,
    cada: &mut dyn FnMut(Imagen) -> Result<(), String>,
) -> Result<(), String> {
    let mut fs = figuras(r);
    let forma = w as f64 / h as f64;
    let mut cam = Motor::camara(es, &fs, forma);
    if mov == Mov::Vuelta && !es.a_mano {
        cam = encuadra_vuelta(&fs, &Encuadre { giro: cam.giro, elev: cam.elev, fov: cam.fov, frac: 0.84, forma, ..Default::default() }); // (que quepa en toda la vuelta)
    }
    let segundos = motor::posa::bucle(&fs, segundos, fps as f64);
    let n = (segundos * fps as f64).round().max(1.0) as u32;
    let ps = parches(w, h, es);
    let hueco = es.fondo.tipo == motor::escena::TipoFondo::Transparente;
    for i in 0..n {
        let va = i as f64 / fps as f64;
        for f in &mut fs {
            // (un ataque parado se graba entero, desde el principio)
            let quieto = !f.actor.animado;
            if mov != Mov::Nada && quieto {
                continue;
            }
            let t = if quieto && f.actor.anim.is_some() { va } else { f.actor.t + va };
            if i == 0 {
                f.lleva(t, true)
            } else {
                f.avanza(t)
            }
            let k = 1.0 - (segundos - va) / FUNDE;
            // (también una suelta que se repite: puede no dar tiempo a que acabe)
            let repite = f.actor.anim.as_deref().and_then(|n| f.skin.clip(n)).is_some_and(|c| c.bucle);
            if k > 0.0 && (repite || f.actor.animado && f.actor.anim.is_none()) {
                f.funde(segundos, k * k * (3.0 - 2.0 * k));
            }
        }
        let parte = i as f64 / n as f64;
        let giro = match mov {
            Mov::Vuelta => 360.0 * parte,
            Mov::Mece => 14.0 * (std::f64::consts::TAU * parte).sin(),
            Mov::Nada => 0.0,
        };
        let e = Escena { camara: Some(motor::escena::Camara { giro: cam.giro + giro, ..cam }), ..es.clone() };
        let mut im = m.foto(&e, &fs, &Pedido { pasadas: PASADAS, marca: marca && !hueco, ..Pedido::nuevo(w, h) })?;
        encima(&mut im, &ps, marca && !hueco);
        cada(im)?;
        if !sigue((i + 1) as f32 / n as f32) {
            return Err("cancelado".into());
        }
    }
    Ok(())
}

/// Cuántos segundos grabar. `dura`: su animación; `entera`: un ataque suelto, que no se corta. Una que se repite va en ciclos enteros, para
/// que no dé un salto, salvo que se pase mucho de lo pedido: entonces manda lo pedido.
pub fn cuanto(pide: f64, dura: f64, entera: bool) -> f64 {
    if dura <= 0.2 {
        return pide;
    }
    let ciclos = dura.max(((pide / dura).round() * dura).min(12.0));
    if entera || (ciclos - pide).abs() <= motor::posa::margen(pide) { ciclos } else { pide }
}

/// Seis ángulos en una sola imagen.
fn angulos(m: &mut Motor, e: &Encargo, sigue: Sigue) -> Result<Imagen, String> {
    const L: u32 = 640;
    let fs = figuras(&e.reparto);
    let mut rgba = vec![0u8; (L * 3 * L * 2 * 4) as usize];
    for (n, v) in [0, 1, 3, 4, 5, 6].into_iter().enumerate() {
        let v = &VISTAS[v].1;
        let q = Encuadre { giro: v.giro, elev: v.elev, frac: 0.8, forma: 1.0, ..Default::default() };
        let es = Escena { camara: Some(encuadra(&fs, e.escena.elegido, &q)), ..e.escena.clone() };
        let i = m.foto(&es, &fs, &Pedido { pasadas: 24, sigue: &|x| sigue((n as f32 + x) / 6.0), ..Pedido::nuevo(L, L) })?;
        for (y, f) in i.rgba.chunks_exact(L as usize * 4).enumerate() {
            let d = ((n / 3 * L as usize + y) * 3 * L as usize + n % 3 * L as usize) * 4;
            rgba[d..d + f.len()].copy_from_slice(f);
        }
    }
    let mut i = Imagen { w: L * 3, h: L * 2, rgba };
    let ps = parches(i.w, i.h, &e.escena);
    encima(&mut i, &ps, false);
    Ok(i)
}

/// Fotos y GIF de presentación del Pokémon elegido, él solo, con su luz y su fondo.
fn sesion(m: &mut Motor, e: &Encargo, tomas: &[Toma], base: &str, limite: usize, sigue: Sigue, abre: Abre) -> Result<Listo, String> {
    let Some((a, skin)) = e.reparto.iter().find(|x| Some(x.0.id) == e.escena.elegido).or(e.reparto.first()) else { return Err("no hay ningún Pokémon".into()) };
    let mut van = 0;
    for (n, t) in tomas.iter().enumerate() {
        let avance = |x: f32| sigue((n as f32 + x) / tomas.len() as f32);
        let mut una = || -> Result<(), String> {
            let mut a = Actor { x: 0.0, y: 0.0, z: 0.0, giro: 0.0, postura: Some(t.pose.postura.into()), anim: t.pose.anim.clone(), shiny: t.shiny || a.shiny, ..a.clone() };
            (a.t, a.animado) = if t.gif.is_some() { (0.0, true) } else { (t.pose.t, false) };
            let otra = if a.shiny && skin.shiny_aparte { abre(&a.fuente, true).ok() } else { None };
            let r: Reparto = vec![(a.clone(), otra.unwrap_or_else(|| skin.clone()))];
            let fs = figuras(&r);
            let mut es = Escena { elegido: Some(a.id), actores: vec![a], forma: None, texto: Default::default(), logo: None, a_mano: false, ..e.escena.clone() };
            es.camara = Some(encuadra(&fs, es.elegido, &Encuadre { forma: 1.0, ..t.encuadre }));
            let p = e.archivo.join(format!("{base}_{:02}_{}.{}", n + 1, llano(&t.nombre).replace(' ', "_"), if t.gif.is_some() { "gif" } else { "png" }));
            match t.gif {
                Some((mov, s)) => escribe(&p, &gif(m, &es, &r, mov, (480, 480), s, limite, &avance)?).map_err(|e| e.to_string()),
                None => guarda_imagen(&p, &m.foto(&es, &fs, &Pedido { sigue: &avance, ..Pedido::nuevo(1200, 1200) })?),
            }
        };
        match una() {
            Ok(()) => van += 1,
            Err(x) if van == 0 => return Err(x),
            Err(x) if x == "cancelado" => break,
            Err(x) => return Err(format!("se guardaron {van} de {}, y ahí falló: {x}", tomas.len())),
        }
    }
    Ok(Listo { archivo: e.archivo.clone(), tomas: Some((van, tomas.len())), pesa: None, fallan: vec![], grises: vec![] })
}

/// La animación de esta skin que hace de la que llevaba la otra: la misma, o la que se llama igual en su grupo (`animation.otro.cry`).
fn suya(s: &Skin, n: &Option<String>) -> Option<String> {
    let n = n.as_ref()?;
    let fin = |x: &str| x.splitn(3, '.').nth(2).map(str::to_string);
    s.clip(n).or_else(|| s.clips.iter().find(|c| fin(&c.nombre).is_some() && fin(&c.nombre) == fin(n))).map(|c| c.nombre.clone())
}
/// La misma foto con cada skin: mismo sitio, luz, fondo y pose. La cámara, a la misma altura y con el mismo aire alrededor, sea grande o pequeña.
fn tanda(m: &mut Motor, e: &Encargo, t: &Tanda, sigue: Sigue, abre: Abre) -> Result<Listo, String> {
    let Some((a0, _)) = e.reparto.iter().find(|x| Some(x.0.id) == e.escena.elegido).or(e.reparto.first()) else { return Err("no hay ningún Pokémon".into()) };
    let forma = e.ancho as f64 / e.alto as f64;
    // lo que el usuario ha movido la cámara, respecto a la que se pondría sola
    let suelta = Escena { camara: None, ..e.escena.clone() };
    let movida = e.escena.camara.filter(|_| e.escena.a_mano).map(|c| {
        let es = Escena { vista: Vista { giro: c.giro, elev: c.elev, fov: c.fov, ..Default::default() }, ..suelta.clone() };
        let sola = Motor::camara(&es, &figuras(&e.reparto), forma);
        (es.vista, c.dist / sola.dist, [0, 1, 2].map(|i| (c.centro[i] - sola.centro[i]) / sola.dist))
    });
    let (corto, largo) = (llano(&t.ahora.nombre), llano(&t.ahora.corto()));
    let mut usados: std::collections::HashSet<String> =
        std::fs::read_dir(&e.archivo).into_iter().flatten().flatten().map(|x| x.file_name().to_string_lossy().to_lowercase()).collect();
    let (mut fallan, mut grises, mut van, mut tocan, mut parado) = (vec![], vec![], 0, 0, false);
    'todas: for (n, f) in t.cuales.iter().enumerate() {
        if !sigue(n as f32 / t.cuales.len() as f32) {
            parado = true;
            break;
        }
        let Ok(normal) = abre(&f.fuente, false) else {
            fallan.push(f.corto());
            continue;
        };
        if normal.avisos.iter().any(|a| matches!(*a, "sin-textura" | "textura-rota")) {
            grises.push(f.corto());
        }
        let trajes: Vec<Option<String>> = if t.trajes && normal.trajes.len() > 1 { normal.trajes.iter().map(|x| Some(x.nombre.clone())).collect() } else { vec![None] };
        let varios = trajes.len() > 1;
        let mut fotos: Vec<(Option<String>, bool)> = Vec::new();
        for x in trajes {
            let tiene = normal.viste(x.as_deref()).1.is_some() || normal.shiny_aparte;
            // (si la de la escena va en shiny, las demás también, si pueden)
            let solo = normal.solo_shiny || (tiene && a0.shiny && !t.shiny);
            fotos.push((x.clone(), solo));
            if tiene && t.shiny && !solo {
                fotos.push((x, true));
            }
        }
        tocan += fotos.len();
        let cuantas = fotos.len();
        for (j, (traje, shiny)) in fotos.into_iter().enumerate() {
            let avance = |x: f32| sigue((n as f32 + (j as f32 + x) / cuantas as f32) / t.cuales.len() as f32);
            let de = traje.as_deref().filter(|_| varios).map(|x| de_traje(x, &normal.trajes[0].nombre, &normal.especie));
            let nombre = [Some(f.corto()), de, shiny.then(|| "shiny".to_string())].into_iter().flatten().collect::<Vec<_>>().join(" ");
            let una = || -> Result<Imagen, String> {
                let s = if shiny && normal.shiny_aparte { abre(&f.fuente, true)? } else { normal.clone() };
                let a = Actor {
                    fuente: f.fuente.clone(),
                    shiny,
                    traje,
                    animado: false,
                    anim: suya(&normal, &a0.anim).map(|n| crate::poses::la_suya(&normal, &s, &n).unwrap_or(n)),
                    cara: suya(&s, &a0.cara),
                    base: suya(&s, &a0.base),
                    ..a0.clone()
                };
                let otro = |x: &(Actor, Arc<Skin>)| (Actor { animado: false, ..x.0.clone() }, x.1.clone());
                let r: Reparto = e.reparto.iter().map(|x| if x.0.id == a.id { (a.clone(), s.clone()) } else { otro(x) }).collect();
                let fs = figuras(&r);
                let mut es = Escena { actores: r.iter().map(|x| x.0.clone()).collect(), ..suelta.clone() };
                if let Some((vista, k, corre)) = movida {
                    es.vista = vista;
                    let mut c = Motor::camara(&es, &fs, forma);
                    (0..3).for_each(|i| c.centro[i] += corre[i] * c.dist);
                    c.dist *= k;
                    es.camara = Some(c);
                }
                for x in [&mut es.texto.titulo, &mut es.texto.sub].into_iter().filter(|x| !x.trim().is_empty()) {
                    let dice = llano(x.trim());
                    if !dice.is_empty() && dice == corto {
                        *x = f.nombre.clone();
                    } else if !dice.is_empty() && dice == largo {
                        *x = f.corto();
                    }
                }
                let mut i = m.foto(&es, &fs, &Pedido { sigue: &|x| avance(x * 0.95), ..Pedido::nuevo(e.ancho, e.alto) })?;
                encima(&mut i, &parches(e.ancho, e.alto, &es), false);
                Ok(i)
            };
            match una() {
                Ok(i) => {
                    let (b, x) = (archivo_de(&nombre), if t.jpg { "jpg" } else { "png" });
                    let libre = (1..).map(|k| if k == 1 { format!("{b}.{x}") } else { format!("{b}_{k}.{x}") }).find(|x| usados.insert(x.clone())).unwrap();
                    // (si no se puede escribir, las demás tampoco: se dice y se deja)
                    guarda_imagen(&e.archivo.join(libre), &i).map_err(|x| format!("se guardaron {van}, y ahí falló: {x}"))?;
                    van += 1;
                }
                Err(x) if x == "cancelado" => {
                    parado = true;
                    break 'todas;
                }
                Err(_) => fallan.push(nombre),
            }
        }
    }
    if van == 0 && !parado {
        return Err(format!("no se ha podido hacer {}", fallan.join(", ")));
    }
    let de = if parado { tocan.max(t.cuales.len()).max(van + 1) } else { van };
    Ok(Listo { archivo: e.archivo.clone(), tomas: Some((van, de)), pesa: None, fallan, grises })
}
/// Un nombre de archivo que Windows admita. (Uno escrito en otro alfabeto se queda como está.)
fn archivo_de(n: &str) -> String {
    let s = llano(n).replace(' ', "_");
    let s = if s.is_empty() { n.chars().filter(|c| c.is_alphanumeric()).collect() } else { s };
    if s.is_empty() { "skin".into() } else { s }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn lo_que_se_graba() {
        use super::cuanto;
        // (una postura de 32 segundos: se pedían 7 y salían los 32)
        assert_eq!(cuanto(7.0, 32.0, false), 7.0);
        assert_eq!((cuanto(12.0, 40.0, false), cuanto(7.0, 11.0, false), cuanto(7.0, 4.6, false)), (12.0, 7.0, 7.0));
        // las que se repiten, en ciclos enteros cerca de lo pedido
        assert_eq!((cuanto(5.0, 2.0, false), cuanto(5.0, 6.0, false), cuanto(12.0, 5.0, false)), (6.0, 6.0, 10.0));
        // un ataque, entero; y sin animación, lo pedido
        assert_eq!((cuanto(2.0, 14.0, true), cuanto(5.0, 0.0, false)), (14.0, 5.0));
    }
    #[test]
    fn nombres_de_archivo() {
        assert_eq!(super::archivo_de("Raichu Alola: ¿qué? «x/y»"), "raichu_alola_que_x_y");
        assert_eq!((super::archivo_de("../.."), super::archivo_de("皮卡丘")), ("skin".to_string(), "皮卡丘".to_string()));
    }
}
