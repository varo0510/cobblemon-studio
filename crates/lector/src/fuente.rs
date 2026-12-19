//! De dónde salen los archivos: una carpeta de skins, o los modelos de Cobblemon (un clon local, los ya bajados o su repositorio).
use crate::Res;
use crate::paquete::Paquete;
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Debug, Clone, PartialEq)]
pub struct Imagen {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

impl Imagen {
    pub fn lee(bytes: &[u8]) -> Res<Imagen> {
        let im = image::load_from_memory(bytes).map_err(|e| format!("no se puede abrir la imagen: {e}"))?.into_rgba8();
        Ok(Imagen { w: im.width(), h: im.height(), rgba: im.into_raw() })
    }
    /// Sin nada pintado (los ojos que un Pokémon normal no usa).
    pub fn vacia(&self) -> bool {
        self.pixeles().all(|p| p[3] == 0)
    }
    pub fn pixeles(&self) -> impl Iterator<Item = &[u8]> {
        self.rgba.chunks_exact(4)
    }
}

/// Una ruta de un archivo ajeno que no se sale de su carpeta.
fn dentro(raiz: &Path, rel: &str) -> Res<PathBuf> {
    let limpia = !rel.contains(':') && !rel.split(['/', '\\']).any(|p| p.is_empty() || p == "." || p == "..");
    if !limpia || !Path::new(rel).components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(format!("ruta no válida: {rel}"));
    }
    Ok(raiz.join(rel))
}

/// Un pack en una carpeta. Las rutas son desde `assets/cobblemon/`; las de otro espacio de nombres lo llevan delante: `mipack:textures/x.png`.
pub struct Carpeta {
    base: PathBuf,
    /// No es un pack, sino una carpeta cualquiera: de ella solo salen los proyectos de Blockbench y sus imágenes.
    proyectos: bool,
    lista: OnceLock<Vec<String>>,
    leidos: Mutex<HashMap<PathBuf, Estado>>,
}
/// Cómo está un archivo: cuándo cambió y cuánto ocupa.
pub type Estado = (std::time::SystemTime, u64);
pub fn estado(p: &Path) -> Option<Estado> {
    let m = fs::metadata(p).ok()?;
    Some((m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len()))
}

impl Carpeta {
    pub fn nueva(raiz: &Path) -> Carpeta {
        let base = raiz.join("assets");
        let proyectos = !base.is_dir();
        Carpeta { base: if proyectos { raiz.to_path_buf() } else { base }, proyectos, lista: OnceLock::new(), leidos: Mutex::default() }
    }

    /// Lo que se ha leído hasta ahora, y cómo estaba.
    pub fn leidos(&self) -> Vec<(PathBuf, Estado)> {
        self.leidos.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(p, e)| (p.clone(), *e)).collect()
    }
    fn anota(&self, p: &Path, e: Estado) {
        self.leidos.lock().unwrap_or_else(|e| e.into_inner()).insert(p.into(), e);
    }
    pub fn lista(&self) -> &[String] {
        fn mira(d: &Path, pre: &str, out: &mut Vec<String>, hondo: u32) {
            let Ok(r) = fs::read_dir(d) else { return };
            let mut v: Vec<_> = r.flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, e.file_type().ok()?))).collect();
            v.sort_by_cached_key(|x| x.0.to_uppercase());
            for (n, t) in v {
                let rel = format!("{pre}{n}");
                if t.is_file() {
                    out.push(rel);
                } else if t.is_dir() && hondo < 24 {
                    mira(&d.join(&n), &format!("{rel}/"), out, hondo + 1);
                }
            }
        }
        self.lista.get_or_init(|| {
            let mut v = Vec::new();
            if self.proyectos {
                mira(&self.base, "", &mut v, 20); // (sin bajar mucho: puede ser la de descargas)
                let vale = |r: &String| [".bbmodel", ".png", ".animation.json"].iter().any(|f| r.to_lowercase().ends_with(f));
                return v.into_iter().filter(vale).collect();
            }
            mira(&self.base.join("cobblemon"), "", &mut v, 0);
            let mut otros: Vec<String> = fs::read_dir(&self.base).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
            otros.sort();
            for n in otros.iter().filter(|n| *n != "cobblemon" && *n != "minecraft") {
                mira(&self.base.join(n), &format!("{n}:"), &mut v, 0);
            }
            v
        })
    }

    /// Un JSON, guardando los pequeños (resolvers, posers, partículas) ya leídos: un pack con muchos Pokémon los relee por cada uno.
    pub fn json(&self, rel: &str) -> Res<Arc<serde_json::Value>> {
        type Leidos = HashMap<PathBuf, (std::time::SystemTime, u64, Arc<serde_json::Value>)>;
        static YA: Mutex<Option<Leidos>> = Mutex::new(None);
        let (espacio, r) = rel.split_once(':').unwrap_or(("cobblemon", rel));
        let p = dentro(&self.base, &if self.proyectos { rel.to_string() } else { format!("{espacio}/{r}") })?;
        let m = fs::metadata(&p).map_err(|_| format!("no está: {rel}"))?;
        let (cuando, largo) = (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len());
        let mut ya = YA.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, _, v)) = ya.get_or_insert_default().get(&p).filter(|x| x.0 == cuando && x.1 == largo) {
            self.anota(&p, (cuando, largo));
            return Ok(v.clone());
        }
        drop(ya);
        let v = Arc::new(crate::json(&self.lee(rel)?)?);
        if largo < 64 << 10 {
            let mut ya = YA.lock().unwrap_or_else(|e| e.into_inner());
            let ya = ya.get_or_insert_default();
            if ya.len() > 20_000 {
                ya.clear();
            }
            ya.insert(p, (cuando, largo, v.clone()));
        }
        Ok(v)
    }
    pub fn lee(&self, rel: &str) -> Res<Vec<u8>> {
        let (espacio, r) = rel.split_once(':').unwrap_or(("cobblemon", rel));
        let r = if self.proyectos { rel.to_string() } else { format!("{espacio}/{r}") };
        let p = dentro(&self.base, &r)?;
        let antes = estado(&p); // (antes de leerlo: si cambia a la vez, se nota después)
        let b = fs::read(&p).map_err(|_| format!("no está: {rel}"))?;
        if let Some(e) = antes {
            self.anota(&p, e);
        }
        Ok(b)
    }
}

/// Los archivos de Cobblemon. No van dentro de la app: salen del paquete que se baja, o de una carpeta (un clon, para desarrollar).
pub enum Almacen {
    Paquete(Paquete),
    Carpeta(PathBuf),
    /// Aún no se han bajado.
    Vacio,
}
impl Almacen {
    pub fn lee(&self, rel: &str) -> Res<Vec<u8>> {
        match self {
            Almacen::Paquete(p) => p.lee(rel),
            Almacen::Carpeta(c) => fs::read(dentro(c, rel)?).map_err(|_| format!("no está: {rel}")),
            Almacen::Vacio => Err("todavía no se han bajado los modelos de Cobblemon".into()),
        }
    }
}

/// Escribe de golpe: o queda el archivo entero, o queda como estaba.
pub fn escribe(p: &Path, b: &[u8]) -> std::io::Result<()> {
    static N: AtomicU32 = AtomicU32::new(0);
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    let nombre = p.file_name().unwrap_or_default().to_string_lossy();
    let t = p.with_file_name(format!("{nombre}.{}_{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let r = fs::write(&t, b).and_then(|()| fs::rename(&t, p));
    if r.is_err() {
        let _ = fs::remove_file(&t);
    }
    r
}

/// Imágenes ya abiertas, para no abrir dos veces la misma mientras alguien la use.
#[derive(Default)]
pub struct Album(Mutex<HashMap<String, std::sync::Weak<Imagen>>>);

impl Album {
    pub fn abre(&self, clave: &str, lee: impl FnOnce() -> Res<Vec<u8>>) -> Res<Arc<Imagen>> {
        if let Some(i) = self.0.lock().unwrap_or_else(|e| e.into_inner()).get(clave).and_then(|w| w.upgrade()) {
            return Ok(i);
        }
        let i = Arc::new(Imagen::lee(&lee()?)?);
        self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(clave.into(), Arc::downgrade(&i));
        Ok(i)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nadie_sale_de_su_carpeta() {
        for r in ["../x", "a/../../x", "/x", "C:/x", "c:x", "a/./../b", "a\\..\\b", ""] {
            assert!(dentro(Path::new("p"), r).is_err(), "{r}");
        }
        assert!(dentro(Path::new("p"), "a/ñ b/c.json").is_ok());
    }

    #[test]
    fn se_escribe_de_golpe_y_se_lee() {
        let d = std::env::temp_dir().join(format!("lector_{}", std::process::id()));
        let p = d.join("assets/cobblemon/a/b.txt");
        escribe(&p, b"uno").unwrap();
        escribe(&p, b"dos").unwrap();
        let c = Carpeta::nueva(&d);
        assert_eq!((c.lista(), c.lee("a/b.txt").unwrap()), (&["a/b.txt".to_string()][..], b"dos".to_vec()));
        assert!(Almacen::Carpeta(d.clone()).lee("no.png").unwrap_err().contains("no está"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn una_imagen_rota_se_dice() {
        assert!(Imagen::lee(b"no soy una imagen").is_err());
    }
}
