//! El motor: recibe una escena y da píxeles. La vista y la foto salen del mismo pintado.
//!
//! En movimiento, una pasada con los bordes suavizados. Quieto, se suman hasta 32, con la cámara movida una fracción de píxel
//! y el sol movido un poco: bordes y sombras convergen a la foto final.
pub mod camara;
pub mod escena;
pub mod gpu;
pub mod luz;
pub mod particulas;
pub mod posa;
pub mod rotulo;

pub use gpu::{Motor, Pedido, Vivo};

/// Las pasadas de una foto buena.
pub const PASADAS: u32 = 32;
