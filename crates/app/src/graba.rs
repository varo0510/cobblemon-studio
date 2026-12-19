//! Todo lo que se guarda: foto, GIF, vídeo, hoja de ángulos y sesión completa. Corre en el hilo de la tarjeta.
use crate::gif::Gif;
use crate::obrero::{Reparto, figuras, guarda_imagen};
use crate::poses::{Pose, VISTAS};
use crate::video::Video;
use lector::fuente::{Imagen, escribe};
use lector::skin::{Origen, Skin};
use motor::camara::{Encuadre, encuadra, encuadra_vuelta};
use motor::escena::Escena;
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
}
type Sigue<'a> = &'a (dyn Fn(f32) -> bool + Sync);
const FPS_GIF: u32 = 25;
const FPS_VIDEO: u32 = 30;

/// `abre`: la skin de otro Pokémon (la shiny, cuando es otro modelo).
pub fn hace(m: &mut Motor, e: Encargo, sigue: Sigue, abre: &dyn Fn(&Origen) -> Option<Arc<Skin>>) -> Result<Listo, String> {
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
    }
    Ok(Listo { archivo: e.archivo, tomas: None, pesa })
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
            if k > 0.0 && f.actor.animado && f.actor.anim.is_none() {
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
fn sesion(m: &mut Motor, e: &Encargo, tomas: &[Toma], base: &str, limite: usize, sigue: Sigue, abre: &dyn Fn(&Origen) -> Option<Arc<Skin>>) -> Result<Listo, String> {
    let Some((a, skin)) = e.reparto.iter().find(|x| Some(x.0.id) == e.escena.elegido).or(e.reparto.first()) else { return Err("no hay ningún Pokémon".into()) };
    let mut van = 0;
    for (n, t) in tomas.iter().enumerate() {
        let avance = |x: f32| sigue((n as f32 + x) / tomas.len() as f32);
        let mut una = || -> Result<(), String> {
            let mut a =
                motor::escena::Actor { x: 0.0, y: 0.0, z: 0.0, giro: 0.0, postura: Some(t.pose.postura.into()), anim: t.pose.anim.clone(), shiny: t.shiny || a.shiny, ..a.clone() };
            (a.t, a.animado) = if t.gif.is_some() { (0.0, true) } else { (t.pose.t, false) };
            let otra = if a.shiny && skin.shiny_aparte { abre(&a.fuente) } else { None };
            let r: Reparto = vec![(a.clone(), otra.unwrap_or_else(|| skin.clone()))];
            let fs = figuras(&r);
            let mut es = Escena { elegido: Some(a.id), actores: vec![a], forma: None, texto: Default::default(), logo: None, a_mano: false, ..e.escena.clone() };
            es.camara = Some(encuadra(&fs, es.elegido, &Encuadre { forma: 1.0, ..t.encuadre }));
            let p = e.archivo.join(format!("{base}_{:02}_{}.{}", n + 1, crate::nombres::llano(&t.nombre).replace(' ', "_"), if t.gif.is_some() { "gif" } else { "png" }));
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
    Ok(Listo { archivo: e.archivo.clone(), tomas: Some((van, tomas.len())), pesa: None })
}
