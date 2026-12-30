//! Lo que la app guarda: escenas, fondos propios, iconos y preferencias. Todo en una carpeta, en archivos que se pueden abrir.
use lector::fuente::escribe;
use lector::paquete::Modelos;
use motor::escena::{Escena, Fondo};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// El mismo nombre que la app a la que sustituye; la carpeta es otra, para que no se pisen.
pub const NOMBRE: &str = "Cobblemon Studio";
pub const CARPETA: &str = "cobblemon-fotos";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferencias {
    /// Las carpetas de skins abiertas, la última primero.
    pub carpetas: Vec<PathBuf>,
    pub ultima: Option<String>,
    /// Las últimas novedades de Cobblemon que se han mirado.
    pub novedades: Option<String>,
    /// Los colores guardados en «Mis fondos», en el orden en que se guardaron.
    pub colores: Vec<Fondo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Guardada {
    pub id: String,
    /// El que le haya puesto el usuario.
    #[serde(default)]
    pub nombre: Option<String>,
    /// El de quien sale en ella.
    #[serde(default)]
    pub auto: String,
    /// Segundos desde 1970.
    pub fecha: u64,
    pub estado: Escena,
}
impl Guardada {
    pub fn titulo(&self) -> &str {
        self.nombre.as_deref().filter(|n| !n.is_empty()).unwrap_or(if self.auto.is_empty() { "Escena vacía" } else { &self.auto })
    }
}

#[derive(Debug, Clone)]
pub struct Datos {
    pub raiz: PathBuf,
}

pub fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Datos {
    pub fn del_usuario() -> Datos {
        Datos { raiz: std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join(CARPETA) }
    }
    /// Quita lo de versiones anteriores de los modelos: sus paquetes y los iconos hechos con ellos.
    pub fn limpia(&self, m: &Modelos, version: &str) {
        m.limpia(version);
        for e in std::fs::read_dir(&self.raiz).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("iconos-") && n != format!("{}{version}", crate::obrero::ICONOS) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
    pub fn preferencias(&self) -> Preferencias {
        std::fs::read(self.raiz.join("preferencias.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn guarda_preferencias(&self, p: &Preferencias) {
        let _ = escribe(&self.raiz.join("preferencias.json"), &serde_json::to_vec_pretty(p).unwrap_or_default());
    }

    fn escena(&self, id: &str) -> PathBuf {
        self.raiz.join("escenas").join(id)
    }
    pub fn id_nuevo(&self) -> String {
        let t = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
        (0..).map(|i| format!("e{}", t + i)).find(|i| !self.escena(i).exists()).unwrap()
    }
    pub fn guarda_escena(&self, g: &Guardada) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(g).map_err(|e| e.to_string())?;
        escribe(&self.escena(&g.id).join("escena.json"), &b).map_err(|e| e.to_string())
    }
    pub fn foto_escena(&self, id: &str) -> PathBuf {
        self.escena(id).join("foto.png")
    }
    pub fn abre_escena(&self, id: &str) -> Result<Guardada, String> {
        let b = std::fs::read(self.escena(id).join("escena.json")).map_err(|e| e.to_string())?;
        serde_json::from_slice(&b).map_err(|e| format!("el archivo de la escena está dañado ({e})"))
    }
    pub fn hay_escena(&self, id: &str) -> bool {
        self.escena(id).join("escena.json").exists()
    }
    /// Otra igual, con su foto.
    pub fn duplica_escena(&self, id: &str) -> Result<(), String> {
        let g = self.abre_escena(id)?;
        let otra = Guardada { id: self.id_nuevo(), nombre: Some(format!("{} (copia)", g.titulo())), fecha: ahora(), ..g };
        self.guarda_escena(&otra)?;
        let _ = std::fs::copy(self.foto_escena(id), self.foto_escena(&otra.id));
        Ok(())
    }
    /// Las que se han borrado, la última primero.
    pub fn borradas(&self) -> Vec<Guardada> {
        let lee = |p: PathBuf| serde_json::from_slice(&std::fs::read(p.join("escena.json")).ok()?).ok();
        let mut v: Vec<Guardada> = std::fs::read_dir(self.raiz.join("borradas")).into_iter().flatten().flatten().filter_map(|e| lee(e.path())).collect();
        v.sort_by(|a, b| b.fecha.cmp(&a.fecha));
        v
    }
    /// Cuántas hay que no se pueden leer.
    pub fn rotas(&self) -> usize {
        std::fs::read_dir(self.raiz.join("escenas"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join("escena.json").exists() && self.abre_escena(&e.file_name().to_string_lossy()).is_err())
            .count()
    }
    /// Todas, la última primero. Las que no se pueden leer se quedan en su carpeta, sin estorbar a las demás.
    pub fn escenas(&self) -> Vec<Guardada> {
        let mut v: Vec<Guardada> =
            std::fs::read_dir(self.raiz.join("escenas")).into_iter().flatten().flatten().filter_map(|e| self.abre_escena(e.file_name().to_str()?).ok()).collect();
        v.sort_by(|a, b| b.fecha.cmp(&a.fecha).then_with(|| b.id.cmp(&a.id)));
        v
    }
    /// Se aparta a la papelera propia: «Deshacer» la trae de vuelta.
    pub fn borra_escena(&self, id: &str) -> Result<(), String> {
        let p = self.raiz.join("borradas");
        std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_dir_all(p.join(id));
        std::fs::rename(self.escena(id), p.join(id)).map_err(|e| e.to_string())
    }
    pub fn recupera_escena(&self, id: &str) -> Result<(), String> {
        std::fs::rename(self.raiz.join("borradas").join(id), self.escena(id)).map_err(|e| e.to_string())
    }

    /// Las imágenes de «Mis fondos».
    pub fn fondos(&self) -> Vec<PathBuf> {
        let imagen = |p: &PathBuf| p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["png", "jpg", "jpeg", "webp"].contains(&e.to_lowercase().as_str()));
        let mut v: Vec<PathBuf> = std::fs::read_dir(self.raiz.join("fondos")).into_iter().flatten().flatten().map(|e| e.path()).filter(imagen).collect();
        v.sort();
        v
    }
    /// Copia una imagen a «Mis fondos»: así sigue ahí aunque se borre la original. Si ya hay otra con ese nombre, no la pisa.
    pub fn suma_fondo(&self, de: &Path) -> Result<PathBuf, String> {
        self.suma_a("fondos", de)
    }
    /// Lo aparta de «Mis fondos» a la papelera propia. Da dónde ha quedado.
    pub fn quita_fondo(&self, p: &Path) -> Result<PathBuf, String> {
        let d = self.raiz.join("borradas").join("fondos");
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let a = d.join(format!("{}_{}", ahora(), p.file_name().unwrap_or_default().to_string_lossy()));
        std::fs::rename(p, &a).map_err(|e| e.to_string())?;
        Ok(a)
    }
    pub fn suma_a(&self, carpeta: &str, de: &Path) -> Result<PathBuf, String> {
        let b = std::fs::read(de).map_err(|e| e.to_string())?;
        lector::fuente::Imagen::lee(&b).map_err(|_| "esa imagen no se puede abrir (vale PNG, JPG o WebP)".to_string())?;
        let (n, x) = (de.file_stem().unwrap_or_default().to_string_lossy(), de.extension().unwrap_or_default().to_string_lossy());
        let d = self.raiz.join(carpeta);
        let p = (1..).map(|i| d.join(if i == 1 { format!("{n}.{x}") } else { format!("{n} {i}.{x}") })).find(|p| !p.exists() || std::fs::read(p).is_ok_and(|y| y == b)).unwrap();
        escribe(&p, &b).map_err(|e| e.to_string())?;
        Ok(p)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn escenas_y_fondos() {
        let d = Datos { raiz: std::env::temp_dir().join(format!("app datos ñ {}", std::process::id())) };
        let g = |id: &str, fecha| Guardada { id: id.into(), nombre: None, auto: "Charizard".into(), fecha, estado: Escena { forma: Some(1.5), ..Default::default() } };
        d.guarda_escena(&g("e1", 5)).unwrap();
        d.guarda_escena(&g("e2", 9)).unwrap();
        // una rota no impide ver las demás, y sigue en su sitio
        escribe(&d.raiz.join("escenas/e3/escena.json"), b"{a medias").unwrap();
        let v = d.escenas();
        assert_eq!((v.len(), v[0].id.as_str(), v[0].titulo(), v[1].estado.forma), (2, "e2", "Charizard", Some(1.5)));
        assert!(d.raiz.join("escenas/e3/escena.json").exists());
        d.borra_escena("e2").unwrap();
        assert_eq!(d.escenas().len(), 1);
        d.recupera_escena("e2").unwrap();
        assert_eq!(d.escenas().len(), 2);
        // dos fondos distintos con el mismo nombre conviven; el mismo dos veces es uno
        let (a, b) = (d.raiz.join("a/mar.png"), d.raiz.join("b/mar.png"));
        for (p, c) in [(&a, 10u8), (&b, 200)] {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            image::RgbaImage::from_pixel(2, 2, image::Rgba([c, c, c, 255])).save(p).unwrap();
        }
        let (x, y, z) = (d.suma_fondo(&a).unwrap(), d.suma_fondo(&b).unwrap(), d.suma_fondo(&a).unwrap());
        assert!(x == z && x != y && d.fondos().len() == 2);
        assert!(d.suma_fondo(&d.raiz.join("escenas/e1/escena.json")).is_err());
        std::fs::remove_dir_all(&d.raiz).unwrap();
    }
}
