//! La escena: lo que se guarda en un JSON y de donde sale la foto. Los mismos nombres que en Cobblemon Studio.
use lector::skin::Origen;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Actor {
    pub id: u32,
    pub fuente: Origen,
    #[serde(default)]
    pub shiny: bool,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub z: f64,
    /// Grados alrededor de la vertical.
    #[serde(default)]
    pub giro: f64,
    #[serde(default = "uno")]
    pub escala: f64,
    /// `standing` o `battle`.
    #[serde(default)]
    pub postura: Option<String>,
    /// La animación que suena en vez de la de la postura.
    #[serde(default)]
    pub anim: Option<String>,
    /// La expresión: manda en los huesos de la cara.
    #[serde(default)]
    pub cara: Option<String>,
    /// El instante, en segundos.
    #[serde(default)]
    pub t: f64,
    #[serde(default)]
    pub animado: bool,
    /// Lo deprisa que anda, en bloques por segundo, si está andando. Sin decir: el de su postura (`posa::anda`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paso: Option<f64>,
    /// Otra animación congelada por debajo: se nota en lo que la principal no mueve.
    #[serde(default)]
    pub base: Option<String>,
    #[serde(default, rename = "baseT")]
    pub base_t: f64,
    /// Partes giradas a mano, en grados.
    #[serde(default)]
    pub pose: BTreeMap<String, [f64; 3]>,
    #[serde(default = "si")]
    pub particulas: bool,
    /// Cuál de los diseños de la skin lleva. Ninguno: el de siempre.
    #[serde(default)]
    pub traje: Option<String>,
}
impl Actor {
    pub fn nuevo(id: u32, fuente: Origen) -> Actor {
        Actor {
            id,
            fuente,
            shiny: false,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            giro: 0.0,
            escala: 1.0,
            postura: None,
            anim: None,
            cara: None,
            t: 0.6,
            animado: false,
            paso: None,
            base: None,
            base_t: 0.0,
            pose: BTreeMap::new(),
            particulas: true,
            traje: None,
        }
    }
}
fn uno() -> f64 {
    1.0
}
fn si() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Foco {
    pub i: Option<f64>,
    pub color: Option<String>,
    /// [derecha, arriba, hacia el fondo] respecto a la cámara.
    pub dir: Option<[f64; 3]>,
}
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cielo {
    pub i: Option<f64>,
    pub arriba: Option<String>,
    pub abajo: Option<String>,
}

/// Un estilo de luz y lo que se le haya cambiado a mano.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Luz {
    pub estilo: String,
    pub sol: Foco,
    pub relleno: Foco,
    pub contra: Foco,
    pub cielo: Cielo,
    pub expo: Option<f64>,
    /// −1 fría … 1 cálida.
    pub calidez: f64,
    /// Cuánto resplandece lo que brilla.
    pub brillo: Option<f64>,
    pub sombra: Option<f64>,
    pub suavidad: Option<f64>,
    /// El Pokémon se da sombra a sí mismo.
    pub propia: Option<bool>,
    /// Las luces se quedan donde están en vez de acompañar a la cámara.
    pub fija: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoFondo {
    Transparente,
    Liso,
    #[default]
    Auto,
    Degradado,
    Foco,
    Imagen,
    Pano,
}
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Fondo {
    pub tipo: TipoFondo,
    pub color: Option<String>,
    pub color2: Option<String>,
    /// El archivo de la imagen.
    #[serde(alias = "url")]
    pub imagen: Option<std::path::PathBuf>,
}

/// Lo escrito sobre la foto. El sitio, en proporción a ella.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Texto {
    pub titulo: String,
    pub sub: String,
    pub x: f64,
    pub y: f64,
    pub tam: f64,
    pub color: String,
    pub letra: String,
}
impl Default for Texto {
    fn default() -> Self {
        Texto { titulo: String::new(), sub: String::new(), x: 0.5, y: 0.87, tam: 1.0, color: "#ffffff".into(), letra: "din".into() }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Logo {
    pub imagen: std::path::PathBuf,
    pub x: f64,
    pub y: f64,
    /// Cuánto del ancho ocupa.
    pub tam: f64,
    pub op: f64,
}

/// La cámara mira a `centro` desde `dist`; `giro` 0 es de frente.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Camara {
    pub giro: f64,
    pub elev: f64,
    pub dist: f64,
    pub centro: [f64; 3],
    pub fov: f64,
}

/// Desde dónde se mira cuando la cámara se pone sola.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vista {
    pub giro: f64,
    pub elev: f64,
    pub fov: f64,
    /// Cuánto del alto llena.
    pub frac: f64,
    pub cabeza: bool,
}
impl Default for Vista {
    fn default() -> Self {
        Vista { giro: -32.0, elev: 6.0, fov: 32.0, frac: 0.8, cabeza: false }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Escena {
    pub v: u32,
    pub actores: Vec<Actor>,
    pub elegido: Option<u32>,
    pub luz: Luz,
    pub fondo: Fondo,
    /// Sin ella, se encuadra sola según `vista`.
    pub camara: Option<Camara>,
    pub vista: Vista,
    /// La cámara la ha movido el usuario: no se toca al cambiar la pose.
    pub a_mano: bool,
    /// Ancho entre alto de la foto. Sin ella, la de la ventana.
    pub forma: Option<f64>,
    pub texto: Texto,
    pub logo: Option<Logo>,
}
impl Escena {
    /// Trae a los de `otra`, con números nuevos y como estaban entre ellos: el de más a la izquierda en `x = desde`, salvo si aquí no hay nadie.
    /// La luz, el fondo y lo demás siguen siendo los de esta; la cámara vuelve a encuadrar a todos.
    pub fn junta(&mut self, otra: &Escena, desde: f64) {
        let Some(izq) = otra.actores.iter().map(|a| a.x).reduce(f64::min) else { return };
        let mueve = if self.actores.is_empty() { 0.0 } else { desde - izq };
        let id = self.actores.iter().map(|a| a.id).max().unwrap_or(0);
        self.elegido = Some(id + 1);
        self.actores.extend((id + 1..).zip(&otra.actores).map(|(id, a)| Actor { id, x: a.x + mueve, ..a.clone() }));
        (self.camara, self.a_mano) = (None, false);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn va_y_vuelve_de_json() {
        let j = r##"{"v":1,"actores":[{"id":1,"fuente":{"tipo":"cobblemon","geo":"a.geo.json","nombre":"a"},"baseT":0.5,"pose":{"head":[1,2,3]}}],"elegido":1,"luz":{"estilo":"cine","sol":{"i":2}},"fondo":{"tipo":"foco","color":"#fff"},"camara":null}"##;
        let e: Escena = serde_json::from_str(j).unwrap();
        assert_eq!((e.actores[0].escala, e.actores[0].particulas, e.actores[0].base_t, e.luz.sol.i), (1.0, true, 0.5, Some(2.0)));
        assert_eq!(serde_json::from_str::<Escena>(&serde_json::to_string(&e).unwrap()).unwrap(), e);
    }
    #[test]
    fn juntar_escenas() {
        let o = |n: &str| Origen::Cobblemon { geo: format!("{n}.geo.json"), nombre: n.into() };
        let con = |v: &[(u32, &str, f64)]| Escena {
            actores: v.iter().map(|&(id, n, x)| Actor { x, z: 3.0, ..Actor::nuevo(id, o(n)) }).collect(),
            elegido: v.first().map(|a| a.0),
            a_mano: true,
            camara: Some(Camara { giro: 0.0, elev: 0.0, dist: 50.0, centro: [0.0; 3], fov: 30.0 }),
            ..Default::default()
        };
        let mut e = con(&[(1, "a", 0.0), (2, "b", 20.0)]);
        let antes = e.luz.clone();
        e.junta(&con(&[(1, "c", -5.0), (7, "d", 10.0)]), 40.0);
        let v: Vec<_> = e.actores.iter().map(|a| (a.id, format!("{:?}", a.fuente), a.x, a.z)).collect();
        // los que llegan, a la derecha a partir de x = 40, sin perder cómo estaban entre ellos ni pisar los números
        assert_eq!(v.iter().map(|a| a.0).collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_eq!(v.iter().map(|a| a.2).collect::<Vec<_>>(), [0.0, 20.0, 40.0, 55.0]);
        assert!(v[2].1.contains("\"c\"") && v[3].1.contains("\"d\"") && v[3].3 == 3.0);
        // queda elegido el primero que llega, y la cámara vuelve a encuadrar a todos
        assert_eq!((e.elegido, e.camara.is_none(), e.a_mano, e.luz == antes), (Some(3), true, false, true));
        // en una escena vacía se quedan donde estaban
        let mut n = Escena::default();
        n.junta(&con(&[(4, "c", -5.0)]), 40.0);
        assert_eq!((n.actores[0].id, n.actores[0].x, n.elegido), (1, -5.0, Some(1)));
    }
}
