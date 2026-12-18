//! Las versiones nuevas de la app: se buscan al abrir, se bajan sin molestar y solo se instalan si llevan la firma de siempre.
//! Todo va con el formato de Tauri, el que ya entienden las versiones de antes: para ellas esta app es una actualización más.
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use minisign_verify::{PublicKey, Signature};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
// (se pueden cambiar al compilar, para probar una actualización entera sin publicar nada)
const FICHA: &str = match option_env!("ESTUDIO_FICHA") {
    Some(x) => x,
    None => "https://github.com/varo0510/cobblemon-studio/releases/latest/download/latest.json",
};
const CLAVE: &str = match option_env!("ESTUDIO_CLAVE") {
    Some(x) => x,
    None => "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEJCQTc3OTAxQjk1N0RGMzAKUldRdzMxZTVBWG1udXpvLys0ckJGR2svTXdYdUZwcHVFY3NLVnhCTDdtZWhCMlovM0twbXJRNHAK",
};
const TOPE: u64 = 300 << 20;

/// Una versión más nueva, ya bajada y comprobada.
#[derive(Debug, Clone, PartialEq)]
pub struct Nueva {
    pub version: String,
    pub instalador: PathBuf,
}

/// ¿Esta copia la puso el instalador? Las sueltas (las de desarrollo) no se actualizan.
pub fn instalada() -> bool {
    std::env::current_exe().is_ok_and(|e| e.with_file_name("uninstall.exe").exists())
}

/// Busca una versión más nueva y la deja lista. `None`: esta es la última.
pub fn busca(carpeta: &Path) -> Result<Option<Nueva>, String> {
    busca_en(FICHA, CLAVE, VERSION, carpeta)
}
fn busca_en(ficha: &str, clave: &str, actual: &str, carpeta: &Path) -> Result<Option<Nueva>, String> {
    let _ = std::fs::remove_dir_all(carpeta); // (el instalador de la vez anterior)
    let f: serde_json::Value = serde_json::from_slice(&pide(ficha, 1 << 20, 20)?).map_err(|e| e.to_string())?;
    let version = f["version"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    if !mayor(&version, actual) {
        return Ok(None);
    }
    let p = &f["platforms"]["windows-x86_64"];
    let (Some(url), Some(firma)) = (p["url"].as_str(), p["signature"].as_str()) else { return Err("la ficha no vale".into()) };
    let b = pide(url, TOPE, 900)?;
    comprueba(&b, firma, clave)?;
    let instalador = carpeta.join(format!("Cobblemon.Studio_{version}_x64-setup.exe"));
    lector::fuente::escribe(&instalador, &b).map_err(|e| e.to_string())?;
    Ok(Some(Nueva { version, instalador }))
}

/// `1.10.0` es mayor que `1.9.3`. Lo que no son tres números no es una versión.
fn mayor(a: &str, b: &str) -> bool {
    let n = |v: &str| -> Option<[u32; 3]> {
        let v: Vec<u32> = v.split('.').map(|x| x.parse().ok()).collect::<Option<_>>()?;
        v.try_into().ok()
    };
    n(a).is_some_and(|a| n(b).is_some_and(|b| a > b))
}

fn comprueba(b: &[u8], firma: &str, clave: &str) -> Result<(), String> {
    let texto = |x: &str| BASE64_STANDARD.decode(x.trim()).ok().and_then(|b| String::from_utf8(b).ok());
    let mal = || "la versión nueva no lleva la firma de siempre: no se instala".to_string();
    let clave = PublicKey::decode(&texto(clave).ok_or_else(mal)?).map_err(|_| mal())?;
    let firma = Signature::decode(&texto(firma).ok_or_else(mal)?).map_err(|_| mal())?;
    clave.verify(b, &firma, false).map_err(|_| mal())
}

fn pide(url: &str, tope: u64, segundos: u64) -> Result<Vec<u8>, String> {
    let mut r = ureq::get(url).config().timeout_global(Some(Duration::from_secs(segundos))).build().call().map_err(|e| e.to_string())?;
    let mut b = Vec::new();
    r.body_mut().as_reader().take(tope).read_to_end(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

/// Lanza el instalador, que espera a que la app se cierre. `reabre`: y luego la vuelve a abrir.
pub fn instala(n: &Nueva, reabre: bool) -> Result<(), String> {
    let mut c = std::process::Command::new(&n.instalador);
    c.args(["/S", "/UPDATE"]);
    if reabre {
        c.arg("/R");
    }
    c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    // (la clave y la firma de ejemplo de minisign, para el texto «test»)
    const DE_EJEMPLO: &str = "untrusted comment: minisign public key E7620F1842B4E81F\nRWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
    const FIRMA: &str = "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: timestamp:1556193335\tfile:test\ny/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg==";

    #[test]
    fn versiones() {
        assert!(mayor("1.10.0", "1.9.3") && mayor("2.0.0", "1.99.99") && !mayor("1.0.0", "1.0.0") && !mayor("0.5.3", "1.0.0"));
        assert!(!mayor("", "1.0.0") && !mayor("2.0", "1.0.0") && !mayor("9.9.9-beta", "1.0.0"));
        assert!(mayor(VERSION, "0.5.3"), "para quien tenga la de antes, esta tiene que ser más nueva");
    }
    #[test]
    fn solo_con_la_firma_de_siempre() {
        let b = |x: &str| BASE64_STANDARD.encode(x);
        assert_eq!(comprueba(b"test", &b(FIRMA), &b(DE_EJEMPLO)), Ok(()));
        assert!(comprueba(b"Test", &b(FIRMA), &b(DE_EJEMPLO)).is_err(), "un archivo cambiado");
        assert!(comprueba(b"test", &b(FIRMA), CLAVE).is_err(), "firmado con otra clave");
        assert!(comprueba(b"test", "", CLAVE).is_err() && comprueba(b"test", &b("hola"), CLAVE).is_err());
    }
    /// La pasa quien publica, con el instalador ya firmado.
    #[test]
    #[ignore = "necesita un instalador firmado"]
    fn la_firma_de_lo_que_se_publica() {
        let b = std::fs::read(std::env::var("ESTUDIO_INSTALADOR").unwrap()).unwrap();
        assert_eq!(comprueba(&b, &std::env::var("ESTUDIO_FIRMA").unwrap(), CLAVE), Ok(()));
    }
}
