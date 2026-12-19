//! El índice de los modelos de Cobblemon: lo que no se puede adivinar por el nombre del archivo (texturas, capas, posturas).
use crate::{Res, json};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct CapaIndice {
    /// Cómo la llama el juego: una capa de un pack con el mismo nombre la sustituye.
    pub n: String,
    pub t: Vec<String>,
    pub s: Option<Vec<String>>,
    pub fps: f64,
    /// Brilla.
    pub e: u8,
    /// Translúcida.
    pub tr: u8,
    /// Solo se ve por delante.
    pub c: u8,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct PoseIndice {
    pub clips: Vec<String>,
    pub ocultos: Vec<String>,
    pub giros: serde_json::Map<String, serde_json::Value>,
    pub sobran: Vec<String>,
}
pub type PosesIndice = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Entrada {
    pub name: String,
    pub dex: String,
    pub geo: String,
    pub tex: Option<String>,
    pub texs: Option<Vec<String>>,
    pub tex_shiny: Option<Vec<String>>,
    pub fps: f64,
    pub corte: Option<f64>,
    pub capas: Vec<CapaIndice>,
    pub anim: Option<String>,
    pub poses: Option<PosesIndice>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct Indice {
    pub commit: String,
    pub models: Vec<Entrada>,
}

impl Indice {
    pub fn lee(b: &[u8]) -> Res<Indice> {
        serde_json::from_value(json(b)?).map_err(|e| format!("el índice no vale: {e}"))
    }
    /// El que va dentro de la app.
    pub fn propio() -> Indice {
        Indice::lee(include_bytes!("../../../datos/indice.json")).expect("el índice de la app")
    }
    pub fn por_geo(&self, geo: &str) -> Option<&Entrada> {
        self.models.iter().find(|m| m.geo == geo)
    }
    /// Un modelo de Cobblemon por su nombre exacto.
    pub fn por_nombre(&self, nombre: &str) -> Option<&Entrada> {
        self.models.iter().find(|m| m.name == nombre)
    }
    /// El de una especie con esos aspectos (`alolan`, `mega_x`, `female`…), si tiene uno propio.
    pub fn de_aspectos(&self, especie: &str, aspectos: &[&str]) -> Option<&Entrada> {
        let suyo = |m: &&Entrada| m.name.strip_prefix(especie).and_then(|r| r.strip_prefix('_')).is_some_and(|r| aspectos.iter().any(|a| a.replace('-', "_") == r));
        self.models.iter().find(suyo)
    }
    /// El modelo normal de una especie: el que se llama como ella, o el primero de su carpeta (`0001_bulbasaur/`).
    pub fn de_especie(&self, especie: &str) -> Option<&Entrada> {
        let suya = |p: &str| p.split_once('_').is_some_and(|(n, e)| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) && e == especie);
        self.models.iter().find(|m| m.name == especie).or_else(|| self.models.iter().find(|m| m.geo.split('/').any(suya)))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn el_de_la_app() {
        let i = Indice::propio();
        assert_eq!(i.models.len(), 1207);
        assert_eq!(i.de_especie("charizard").unwrap().name, "charizard");
        assert!(i.de_especie("bulbasaur").unwrap().name.starts_with("bulbasaur_"));
        let vivillon = i.models.iter().find(|m| m.name == "vivillon").unwrap();
        assert!(vivillon.capas.iter().any(|c| c.t[0].contains("wings")));
    }
}
