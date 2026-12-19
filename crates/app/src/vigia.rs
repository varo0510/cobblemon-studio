//! Mira si cambian los archivos de las skins abiertas: al guardar en Blockbench, la foto se pone al día sola.
use crate::obrero::Clave;
use lector::fuente::{Estado, escribe, estado};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Lo que acompaña a un modelo con su mismo nombre.
const FINES: [&str; 5] = [".png", "_shiny.png", "_emissive.png", "_e.png", ".animation.json"];
/// En la copia de un modelo suelto, de dónde salió.
const ORIGEN: &str = "origen.txt";

/// Copia un modelo, y lo que se llame como él, a una carpeta de la app; y apunta de dónde, para seguir sus cambios.
pub fn copia(p: &Path, raiz: &Path) -> Result<(), String> {
    let mal = |e: std::io::Error| e.to_string();
    for (de, a) in parejas(p, raiz) {
        match std::fs::read(&de) {
            Ok(b) => escribe(&a, &b).map_err(mal)?,
            Err(e) if de == p => return Err(mal(e)),
            Err(_) => {}
        }
    }
    escribe(&raiz.join(ORIGEN), p.to_string_lossy().as_bytes()).map_err(mal)
}
fn parejas(p: &Path, raiz: &Path) -> Vec<(PathBuf, PathBuf)> {
    let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let base = lector::skin::nombre_de(n);
    let nombres = std::iter::once(&n[base.len()..]).chain(FINES).map(|f| format!("{base}{f}"));
    nombres.map(|n| (p.with_file_name(&n), raiz.join("assets/cobblemon").join(&n))).collect()
}

#[derive(Default)]
pub struct Vigia {
    skins: HashMap<Clave, Vec<(PathBuf, Estado)>>,
    /// Cómo se vio cada archivo la última vez: hasta verlo igual dos veces, puede estar a medio escribir.
    visto: HashMap<PathBuf, Estado>,
    /// Los originales que ya se han comparado con su copia.
    hechos: HashMap<PathBuf, Estado>,
}
impl Vigia {
    pub fn sigue(&mut self, k: Clave, archivos: Vec<(PathBuf, Estado)>) {
        self.skins.insert(k, archivos);
    }
    /// Lo mismo, pero desde como están ahora: lo que hay no vale, y hasta que no cambie no merece releerse.
    pub fn sigue_desde_ahora(&mut self, k: Clave, archivos: Vec<(PathBuf, Estado)>) {
        self.sigue(k, archivos.into_iter().map(|(p, e)| (p.clone(), estado(&p).unwrap_or(e))).collect());
    }
    pub fn solo(&mut self, quedan: impl Fn(&Clave) -> bool) {
        self.skins.retain(|k, _| quedan(k));
    }
    /// ¿Ha cambiado, y ya está quieto? Un archivo que no está se espera: al guardar puede desaparecer un momento.
    fn cambia(visto: &mut HashMap<PathBuf, Estado>, p: &Path, antes: Option<Estado>) -> Option<Estado> {
        let e = estado(p)?;
        if Some(e) == antes {
            return None;
        }
        (visto.insert(p.into(), e) == Some(e)).then_some(e)
    }
    /// Una ronda. Da las skins que hay que volver a leer; de esas se olvida hasta que se vuelvan a seguir.
    pub fn mira(&mut self) -> Vec<Clave> {
        let Vigia { skins, visto, hechos } = self;
        // los modelos sueltos: lo que cambie en el original pasa a la copia
        for k in skins.keys() {
            let lector::skin::Origen::Suelto { raiz, .. } = &k.0 else { continue };
            let Ok(p) = std::fs::read_to_string(raiz.join(ORIGEN)) else { continue };
            for (de, a) in parejas(Path::new(&p), raiz) {
                let Some(e) = Self::cambia(visto, &de, hechos.get(&de).copied()) else { continue };
                hechos.insert(de.clone(), e);
                // (si la copia es más nueva, es que ya lo tiene)
                let vieja = estado(&a).is_none_or(|c| c.0 < e.0);
                if let Some(b) = std::fs::read(&de).ok().filter(|b| vieja && std::fs::read(&a).ok().as_ref() != Some(b)) {
                    let _ = escribe(&a, &b);
                }
            }
        }
        let mut v = Vec::new();
        for (k, fs) in skins.iter() {
            // (todos, aunque ya se sepa que sí: así el segundo archivo de un mismo guardado no cuenta como otro cambio)
            if fs.iter().filter(|(p, e)| Self::cambia(visto, p, Some(*e)).is_some()).count() > 0 {
                v.push(k.clone());
            }
        }
        skins.retain(|k, _| !v.contains(k));
        v
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use lector::skin::Origen;

    #[test]
    fn avisa_cuando_cambia_y_se_queda_quieto() {
        let d = std::env::temp_dir().join(format!("vigía {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (original, raiz) = (d.join("trabajo/bicho.bbmodel"), d.join("copia"));
        escribe(&original, b"uno").unwrap();
        copia(&original, &raiz).unwrap();
        let mia = raiz.join("assets/cobblemon/bicho.bbmodel");
        let k: Clave = (Origen::Suelto { raiz: raiz.clone(), rel: "bicho.bbmodel".into() }, false);
        let mut v = Vigia::default();
        let ahora = || vec![(mia.clone(), estado(&mia).unwrap())];
        v.sigue(k.clone(), ahora());
        assert!((0..4).all(|_| v.mira().is_empty()), "sin cambios no hay nada que hacer");
        // se guarda en Blockbench: pasa a la copia y se avisa una vez
        std::thread::sleep(std::time::Duration::from_millis(20));
        escribe(&original, b"dos!").unwrap();
        assert!(v.mira().is_empty(), "recién tocado puede estar a medias");
        let n: usize = (0..6).map(|_| v.mira().len()).sum();
        assert_eq!((n, std::fs::read(&mia).unwrap()), (1, b"dos!".to_vec()));
        // si el original desaparece, la copia sigue valiendo
        v.sigue(k.clone(), ahora());
        std::fs::remove_file(&original).unwrap();
        assert!((0..4).all(|_| v.mira().is_empty()) && mia.exists());
        // y una textura que antes no estaba también llega
        escribe(&original.with_file_name("bicho.png"), b"png").unwrap();
        (0..3).for_each(|_| _ = v.mira());
        assert!(raiz.join("assets/cobblemon/bicho.png").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
