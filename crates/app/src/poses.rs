//! Lo que se elige mirando: poses y caras de un Pokémon (con las animaciones que trae), fondos, vistas y formas.
use crate::nombres::bonito;
use lector::skin::Skin;
use motor::escena::{Fondo, TipoFondo, Vista};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub struct Pose {
    pub nombre: String,
    pub postura: &'static str,
    pub anim: Option<String>,
    pub t: f64,
    pub bucle: bool,
}

const POSES: &[(&str, &str)] = &[
    ("physical", "Ataque"),
    ("special", "Ataque especial"),
    ("status", "Estado"),
    ("cry", "Grito"),
    ("battle_cry", "Grito de combate"),
    ("pose", "Posando"),
    ("render", "Retrato"),
    ("ground_walk", "Andando"),
    ("ground_run", "Corriendo"),
    ("sleep", "Dormido"),
    ("water_idle", "En el agua"),
    ("water_swim", "Nadando"),
    ("surfacewater_idle", "A flote"),
    ("air_idle", "En el aire"),
    ("air_fly", "Volando"),
    ("air_glide", "Planeando"),
    ("dance", "Bailando"),
    ("recoil", "Golpeado"),
    ("faint", "Debilitado"),
    ("look_quirk", "Mirando"),
    ("hold_item", "Con un objeto"),
];
const CARAS: &[(&str, &str)] = &[
    ("happy", "Contento"),
    ("angry", "Enfadado"),
    ("sad", "Triste"),
    ("hurt", "Dolorido"),
    ("shocked", "Asustado"),
    ("surprised", "Sorprendido"),
    ("unamused", "Hastiado"),
    ("determined", "Decidido"),
    ("disinterested", "Pasota"),
    ("cheeks_active", "Mofletes"),
];

/// `animation.x.ground_idle` → `ground_idle`
pub fn corto(n: &str) -> &str {
    n.splitn(3, '.').nth(2).unwrap_or_else(|| n.rsplit('.').next().unwrap_or(n))
}
pub fn legible(s: &str) -> String {
    con_mayuscula(&s.replace(['_', '.', '-'], " "))
}
pub fn con_mayuscula(s: &str) -> String {
    let mut c = s.trim().chars();
    c.next().map_or_else(String::new, |a| a.to_uppercase().chain(c).collect())
}
/// Las que no son una pose: pruebas, parpadeos, montar…
fn tecnica(s: &str) -> bool {
    let s = s.to_lowercase();
    s.contains("test")
        || s.contains("size")
        || ["scale", "ride_", "shoulder_", "blink", "ditto"].iter().any(|x| s.starts_with(x))
        || ["_base", "speed"].iter().any(|x| s.ends_with(x))
        || ["new", "expressions", "shock", "ground_idle", "idle", "battle_idle"].contains(&s.as_str())
}

/// La pose de `esta` que se llama como la que en `otra` usa esa animación: el Tajo de la shiny, en vez del de la normal.
pub fn la_suya(otra: &Skin, esta: &Skin, anim: &str) -> Option<String> {
    let mias = poses(esta);
    let usa = |p: &Pose| p.anim.as_deref() == Some(anim);
    if mias.iter().any(usa) {
        return Some(anim.into());
    }
    let n = poses(otra).into_iter().find(usa)?.nombre;
    mias.into_iter().find(|p| p.nombre == n)?.anim
}

/// Las poses de un Pokémon. En las que no son un bucle, el instante más expresivo: el medio.
pub fn poses(s: &Skin) -> Vec<Pose> {
    let (pie, lucha) = (s.postura("standing"), s.postura("battle"));
    let mut out = vec![Pose { nombre: "De pie".into(), postura: "standing", anim: None, t: 0.6, bucle: true }];
    if lucha.as_ref().is_some_and(|l| pie.as_ref().is_none_or(|p| p.nombre != l.nombre)) {
        out.push(Pose { nombre: "Combate".into(), postura: "battle", anim: None, t: 0.6, bucle: true });
    }
    let mete = |out: &mut Vec<Pose>, clip: &str, nombre: String| {
        let Some(c) = s.clip(clip).filter(|_| out.iter().all(|p| p.nombre != nombre)) else { return };
        let dura = if c.sin_fin || c.dura == 0.0 { 1.0 } else { c.dura };
        let t = if c.bucle { (dura * 0.4).min(0.6) } else { (dura * 50.0).round() / 100.0 };
        out.push(Pose { nombre, postura: "standing", anim: Some(clip.into()), t, bucle: c.bucle });
    };
    for (k, n) in POSES {
        // (la que diga su poser: una shiny puede traer sus ataques y llevar también los de la normal, que se llaman igual)
        let dicha = s.accion(pie.as_ref().or(lucha.as_ref()), k).map(|x| x.0).filter(|n| s.clip(n).is_some());
        let suyo = s.clips.iter().find(|c| corto(&c.nombre) == *k).map(|c| c.nombre.clone());
        if let Some(c) = dicha.clone().filter(|n| corto(n) == *k).or(suyo).or(dicha) {
            mete(&mut out, &c, n.to_string());
        }
    }
    let en_postura: HashSet<&String> = pie.iter().chain(&lucha).flat_map(|p| &p.clips).collect();
    let ya = |k: &str| POSES.iter().chain(CARAS).any(|x| x.0 == k);
    let mut vistas = HashSet::new();
    let otras =
        s.clips.iter().filter(|c| !ya(corto(&c.nombre)) && !tecnica(corto(&c.nombre)) && !en_postura.contains(&c.nombre)).filter(|c| vistas.insert(corto(&c.nombre).to_string()));
    for c in otras.take(14) {
        mete(&mut out, &c.nombre, legible(corto(&c.nombre)));
    }
    out
}
/// Las expresiones: (animación, nombre).
pub fn caras(s: &Skin) -> Vec<(String, &'static str)> {
    CARAS.iter().filter_map(|(k, n)| Some((s.clips.iter().find(|c| corto(&c.nombre) == *k)?.nombre.clone(), *n))).collect()
}

/// Los fondos de la casa. El primero va a juego con el Pokémon.
pub const FONDOS: &[(&str, TipoFondo, &str, &str)] = &[
    ("A juego", TipoFondo::Auto, "", ""),
    ("Foco", TipoFondo::Foco, "", ""),
    ("Papel", TipoFondo::Liso, "#ece7dc", ""),
    ("Gris estudio", TipoFondo::Liso, "#8a8e98", ""),
    ("Carbón", TipoFondo::Liso, "#17181c", ""),
    ("Cielo", TipoFondo::Degradado, "#6fb1e6", "#e6f2fa"),
    ("Ocaso", TipoFondo::Degradado, "#4a3a78", "#ff9d6b"),
    ("Noche", TipoFondo::Degradado, "#0c1230", "#3b4a86"),
    ("Pradera", TipoFondo::Degradado, "#a9dcf0", "#79b35a"),
    ("Chicle", TipoFondo::Foco, "#ffc3d8", "#d96fa0"),
    ("Menta", TipoFondo::Foco, "#c8f0dd", "#57a98b"),
    ("Sin fondo", TipoFondo::Transparente, "", ""),
];
/// El segundo color, mientras no se elige otro.
pub const BORDE: &str = "#101218";
pub fn fondo(i: usize) -> Fondo {
    let (_, tipo, a, b) = FONDOS[i];
    let c = |s: &str| (!s.is_empty()).then(|| s.to_string());
    Fondo { tipo, color: c(a), color2: c(b), imagen: None }
}

const fn v(giro: f64, elev: f64) -> Vista {
    Vista { giro, elev, fov: 32.0, frac: 0.8, cabeza: false }
}
pub const VISTAS: &[(&str, Vista)] = &[
    ("Tres cuartos", v(-32.0, 6.0)),
    ("De frente", v(0.0, 4.0)),
    ("Otro perfil", v(32.0, 6.0)),
    ("De lado", v(-90.0, 4.0)),
    ("De espaldas", v(150.0, 8.0)),
    ("Desde arriba", v(-32.0, 48.0)),
    ("Desde abajo", v(-24.0, -14.0)),
    ("Cara", Vista { giro: -15.0, elev: 4.0, fov: 32.0, frac: 0.62, cabeza: true }),
];
pub const FORMAS: &[(&str, Option<f64>)] = &[("Libre", None), ("1:1", Some(1.0)), ("4:5", Some(0.8)), ("16:9", Some(16.0 / 9.0)), ("9:16", Some(9.0 / 16.0))];

/// El nombre de un fondo propio, por su archivo.
pub fn nombre_fondo(p: &std::path::Path) -> String {
    bonito(&p.file_stem().unwrap_or_default().to_string_lossy())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn textos() {
        assert_eq!((corto("animation.x.ground_idle"), corto("animation.pose"), legible("tail_wag.big")), ("ground_idle", "pose", "Tail wag big".into()));
        assert!(tecnica("blink2") && tecnica("IDLE") && tecnica("walkspeed") && !tecnica("wag"));
    }
}
