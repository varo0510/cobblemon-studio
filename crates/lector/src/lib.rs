//! Lee los modelos, animaciones y skins de Cobblemon. Sin gráficos y sin ventana.
//! Los archivos vienen de otras personas: se analizan, nunca se ejecutan, y uno roto es un error con palabras, no un cierre.
pub mod anim;
pub mod blockbench;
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
    let b = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    // (el juego admite comentarios, `.5`, comas de más y claves sin comillas: lo que él abre, aquí también)
    serde_json::from_slice(b)
        .or_else(|e| std::str::from_utf8(b).ok().and_then(|s| serde_json::from_str(&normal(s)).ok()).ok_or(e))
        .map_err(|e| format!("no es un JSON válido: {e}"))
}

/// Un JSON escrito con manga ancha, pasado a limpio.
fn normal(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (String::with_capacity(s.len()), 0);
    while i < b.len() {
        let a = i;
        match b[i] {
            c @ (b'"' | b'\'') => {
                i += 1;
                while i < b.len() && b[i] != c {
                    i += 1 + (b[i] == b'\\') as usize;
                }
                if i >= b.len() {
                    return String::new(); // (comillas sin cerrar: eso sí está roto)
                }
                i += 1;
                let dentro = s.get(a + 1..i - 1).unwrap_or("");
                out.push('"');
                out.push_str(&if c == b'"' { dentro.to_string() } else { dentro.replace("\\'", "'").replace('"', "\\\"") });
                out.push('"');
            }
            b'/' if b.get(i + 1) == Some(&b'/') => i = s[i..].find('\n').map_or(b.len(), |n| i + n),
            b'/' if b.get(i + 1) == Some(&b'*') => i = s[i..].find("*/").map_or(b.len(), |n| i + n + 2),
            b'#' => i = s[i..].find('\n').map_or(b.len(), |n| i + n),
            b']' | b'}' => {
                let n = out.trim_end().len();
                if out[..n].ends_with(',') {
                    out.truncate(n - 1);
                }
                out.push(b[i] as char);
                i += 1;
            }
            c if c.is_ascii_alphanumeric() || b"+-._$".contains(&c) || c >= 0x80 => {
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b"+-._$".contains(&b[i]) || b[i] >= 0x80) {
                    i += 1;
                }
                let p = &s[a..i];
                let (signo, n) = p.strip_prefix('-').map_or(("", p.strip_prefix('+').unwrap_or(p)), |n| ("-", n));
                if ["true", "false", "null"].contains(&p) {
                    out.push_str(p);
                } else if let Some(x) = n.starts_with(|c: char| c.is_ascii_digit() || c == '.').then(|| n.parse::<f64>().ok()).flatten().filter(|x| x.is_finite()) {
                    out.push_str(&format!("{signo}{x}"));
                } else {
                    out.push_str(&Value::String(p.into()).to_string());
                }
            }
            _ => {
                let c = s[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
            }
        }
    }
    out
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

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn json_con_manga_ancha() {
        let v = json("\u{feff}{ // nota\n  \"a\": .5, /* otra */ b: [1, -.25, +3,], 'c': 'di \"hola\"', \"url\": \"http://x//y\", \"n\": null, }".as_bytes()).unwrap();
        assert_eq!(v, serde_json::json!({"a": 0.5, "b": [1, -0.25, 3], "c": "di \"hola\"", "url": "http://x//y", "n": null}));
        for mal in ["", "{", "{a}", "[1", "\"", "'", "/*", "{\"a\": ñ", "}{"] {
            assert!(json(mal.as_bytes()).is_err(), "{mal}");
        }
    }
}
