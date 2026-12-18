//! Lee los modelos, animaciones y skins de Cobblemon. Sin gráficos y sin ventana.
//! Los archivos vienen de otras personas: se analizan, nunca se ejecutan, y uno roto es un error con palabras, no un cierre.
pub mod anim;
pub mod fuente;
pub mod geo;
pub mod indice;
pub mod molang;
pub mod paquete;
pub mod skin;

use serde_json::Value;

pub type Fallo = String;
pub type Res<T> = Result<T, Fallo>;

/// Un JSON de un pack (con la marca de orden de bytes que dejan algunos editores).
pub fn json(bytes: &[u8]) -> Res<Value> {
    serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)).map_err(|e| format!("no es un JSON válido: {e}"))
}

/// `cobblemon:textures/x.png` → `textures/x.png`
pub fn sin_espacio(s: &str) -> &str {
    match s.split_once(':') {
        Some((a, b)) if !a.is_empty() && a.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.-".contains(&c)) => b,
        _ => s,
    }
}

/// La ruta de algo nombrado en un pack: `cobblemon:a.png` → `a.png`; de otro espacio de nombres, se queda como está.
pub fn ruta(s: &str) -> &str {
    s.strip_prefix("cobblemon:").unwrap_or(s)
}

/// Un número, venga como número o como texto («"1.5"»).
pub fn numero(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        Value::Bool(b) => Some(*b as u8 as f64),
        _ => None,
    }
    .filter(|x| x.is_finite())
}

/// Tres números de una lista; lo que falte, 0.
pub fn trio(v: &Value) -> [f64; 3] {
    [0, 1, 2].map(|i| v.get(i).and_then(numero).unwrap_or(0.0))
}
