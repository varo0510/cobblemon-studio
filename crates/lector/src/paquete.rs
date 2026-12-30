//! Los modelos de Cobblemon, en un solo archivo. Un repositorio propio lo rehace cada día si Cobblemon cambia algo; la app baja el
//! último de una vez y borra el anterior.
use crate::Res;
use crate::indice::Indice;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use zip::ZipArchive;

pub const SITIO: &str = "https://github.com/varo0510/cobblemon-modelos";
/// El formato de paquete que esta app entiende.
const FORMATO: u32 = 1;
const TOPE: u64 = 400 << 20;

/// Lo que se publica junto al paquete, para saber si hay uno nuevo sin bajarlo.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Ficha {
    pub formato: u32,
    pub version: String,
    pub modelos: usize,
    pub bytes: u64,
    pub sha256: String,
}

/// Lo que cambió en Cobblemon un día.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Dia {
    /// `2026-12-23`
    pub fecha: String,
    pub cambios: Vec<Cambio>,
}
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Cambio {
    pub geo: String,
    /// `nuevo`, `modelo`, `animaciones` (hay nuevas), `movimiento` (las que había, retocadas) y `textura`.
    pub que: Vec<String>,
}

/// Un paquete abierto: entero en memoria, así nada lo tiene cogido en el disco cuando toca borrarlo.
#[derive(Clone)]
pub struct Paquete {
    pub version: String,
    archivo: ZipArchive<Cursor<Arc<[u8]>>>,
}
impl Paquete {
    fn de(version: &str, b: Vec<u8>) -> Res<Paquete> {
        let archivo = ZipArchive::new(Cursor::new(b.into())).map_err(|e| format!("el paquete de modelos está dañado: {e}"))?;
        Ok(Paquete { version: version.into(), archivo })
    }
    pub fn lee(&self, rel: &str) -> Res<Vec<u8>> {
        let mut z = self.archivo.clone(); // (solo copia la posición)
        let f = z.by_name(rel).map_err(|_| format!("no está: {rel}"))?;
        let mut b = Vec::new();
        f.take(TOPE).read_to_end(&mut b).map_err(|e| format!("no se puede leer {rel}: {e}"))?;
        Ok(b)
    }
    pub fn indice(&self) -> Res<Indice> {
        Indice::lee(&self.lee("indice.json")?)
    }
    /// Lo que ha cambiado estos meses, lo último primero. Los paquetes de antes no lo traen: entonces, nada.
    pub fn novedades(&self) -> Vec<Dia> {
        self.lee("novedades.json").ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
}

/// Los paquetes de una carpeta: el que hay, buscar otro, bajarlo y quitar los viejos.
#[derive(Debug, Clone)]
pub struct Modelos {
    raiz: PathBuf,
    sitio: String,
}
impl Modelos {
    pub fn nuevo(raiz: &Path) -> Modelos {
        Modelos { raiz: raiz.into(), sitio: SITIO.into() }
    }
    /// De otro sitio (para las pruebas).
    pub fn de_sitio(raiz: &Path, sitio: &str) -> Modelos {
        Modelos { raiz: raiz.into(), sitio: sitio.into() }
    }
    fn suma(&self, version: &str) -> PathBuf {
        self.raiz.join(format!("modelos-{version}.sha256"))
    }
    fn archivo(&self, version: &str) -> PathBuf {
        self.raiz.join(format!("modelos-{version}.zip"))
    }

    /// El que ya está bajado, si lo hay y está sano.
    pub fn guardado(&self) -> Option<Paquete> {
        let mut v: Vec<_> = fs::read_dir(&self.raiz).ok()?.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.file_name().into_string().ok()?))).collect();
        v.sort();
        v.iter().rev().find_map(|(_, n)| {
            let version = n.strip_prefix("modelos-")?.strip_suffix(".zip")?;
            let b = fs::read(self.raiz.join(n)).ok()?;
            // (estropeado por dentro se abre igual, pero le faltan Pokémon: entonces no vale, y se vuelve a bajar)
            if fs::read_to_string(self.suma(version)).is_ok_and(|s| s.trim() != suma_de(&b)) {
                return None;
            }
            let p = Paquete::de(version, b).ok()?;
            p.indice().is_ok().then_some(p)
        })
    }

    /// La ficha del último, si no es el que se tiene.
    pub fn busca(&self, tengo: Option<&str>) -> Res<Option<Ficha>> {
        let mut b = Vec::new();
        pide(&format!("{}/releases/latest/download/modelos.json", self.sitio), 20)?.take(1 << 16).read_to_end(&mut b).map_err(corte)?;
        let formato = crate::json(&b)?["formato"].as_u64().ok_or("la ficha de los modelos no vale")?;
        if formato > FORMATO as u64 {
            return Err("los modelos nuevos necesitan una versión más nueva de la app".into());
        }
        let f: Ficha = serde_json::from_slice(&b).map_err(|e| format!("la ficha de los modelos no vale: {e}"))?;
        // (la versión acaba en el nombre de un archivo)
        if f.version.is_empty() || !f.version.bytes().all(|c| c.is_ascii_alphanumeric()) || f.bytes > TOPE {
            return Err("la ficha de los modelos no vale".into());
        }
        Ok((Some(f.version.as_str()) != tengo).then_some(f))
    }

    /// Lo baja, comprueba que ha llegado entero y lo guarda. `avance`: cuánto va; `false` lo deja.
    pub fn baja(&self, f: &Ficha, avance: &dyn Fn(f32) -> bool) -> Res<Paquete> {
        let mut r = pide(&format!("{}/releases/download/m-{}/modelos.zip", self.sitio, f.version), 600)?.take(f.bytes + 1);
        let mut b = Vec::with_capacity(f.bytes as usize);
        let mut trozo = vec![0; 128 << 10];
        loop {
            let n = r.read(&mut trozo).map_err(corte)?;
            if n == 0 {
                break;
            }
            b.extend_from_slice(&trozo[..n]);
            if !avance((b.len() as f64 / f.bytes as f64).min(1.0) as f32) {
                return Err("cancelado".into());
            }
        }
        let suma = suma_de(&b);
        if suma != f.sha256.to_lowercase() {
            return Err("los modelos no han llegado enteros".into());
        }
        let p = Paquete::de(&f.version, b)?;
        p.indice()?;
        let archivo = self.archivo(&f.version);
        crate::fuente::escribe(&archivo, p.archivo.clone().into_inner().get_ref()).map_err(|e| format!("no se pueden guardar los modelos: {e}"))?;
        let _ = crate::fuente::escribe(&self.suma(&f.version), suma.as_bytes());
        Ok(p)
    }

    /// Quita los paquetes que no son este. (Solo lo que se llama como lo que hace la app.)
    pub fn limpia(&self, version: &str) {
        for e in fs::read_dir(&self.raiz).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let viejo = n.strip_prefix("modelos-").is_some_and(|x| x.ends_with(".zip") || x.ends_with(".tmp") || x.ends_with(".sha256"));
            if viejo && e.path() != self.archivo(version) && e.path() != self.suma(version) {
                let _ = fs::remove_file(e.path());
            }
        }
    }
}

fn suma_de(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}
fn corte(e: std::io::Error) -> String {
    format!("la descarga se ha cortado: {e}")
}
fn pide(url: &str, segundos: u64) -> Res<impl Read + use<>> {
    let r = ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(segundos)))
        .http_status_as_error(false)
        .build()
        .call()
        .map_err(|e| format!("no hay conexión con los modelos ({e})"))?;
    match r.status().as_u16() {
        200 => Ok(r.into_body().into_reader()),
        n => Err(format!("el servidor de los modelos no responde bien (error {n})")),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::HashMap;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::Mutex;

    type Webs = Arc<Mutex<HashMap<String, Vec<u8>>>>;
    /// Un servidor de mentira.
    fn servidor() -> (String, Webs) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let (dir, webs) = (format!("http://{}", l.local_addr().unwrap()), Webs::default());
        let w = webs.clone();
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut linea = String::new();
                r.read_line(&mut linea).unwrap();
                let mut x = String::new();
                while r.read_line(&mut x).is_ok_and(|n| n > 2) {
                    x.clear();
                }
                let b = w.lock().unwrap().get(linea.split(' ').nth(1).unwrap()).cloned();
                let _ = write!(s, "HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", if b.is_some() { "200 OK" } else { "404 No" }, b.as_ref().map_or(0, Vec::len));
                let _ = s.write_all(&b.unwrap_or_default());
            }
        });
        (dir, webs)
    }
    fn publica(w: &Webs, version: &str, texto: &str, roto: bool) {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (n, t) in [("indice.json", r#"{"models":[{"name":"x","geo":"a/x.geo.json"}]}"#), ("a/ñ.txt", texto)] {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(t.as_bytes()).unwrap();
        }
        let mut b = z.finish().unwrap().into_inner();
        let suma: String = Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect();
        let ficha = format!(r#"{{"formato":1,"version":"{version}","commit":"c","mod":"1","modelos":1,"bytes":{},"sha256":"{suma}","fecha":"hoy"}}"#, b.len());
        if roto {
            b.truncate(b.len() / 2);
        }
        let mut w = w.lock().unwrap();
        w.insert("/releases/latest/download/modelos.json".into(), ficha.into());
        w.insert(format!("/releases/download/m-{version}/modelos.zip"), b);
    }

    #[test]
    fn baja_el_ultimo_y_quita_el_viejo() {
        let d = std::env::temp_dir().join(format!("paquete ñ {}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let (sitio, w) = servidor();
        let m = Modelos::de_sitio(&d, &sitio);
        assert!(m.guardado().is_none() && m.busca(None).unwrap_err().contains("404"));
        publica(&w, "uno", "hola", false);
        let f = m.busca(None).unwrap().unwrap();
        let va = Mutex::new(0.0f32);
        let p = m
            .baja(&f, &|x| {
                *va.lock().unwrap() = x;
                true
            })
            .unwrap();
        assert_eq!((p.lee("a/ñ.txt").unwrap(), *va.lock().unwrap(), p.indice().unwrap().models.len()), (b"hola".to_vec(), 1.0, 1));
        assert!(p.lee("a/otra").unwrap_err().contains("no está"));
        assert_eq!(m.busca(Some("uno")).unwrap(), None);
        // uno nuevo que llega a medias: se sigue con el que había
        publica(&w, "dos", "adiós", true);
        let f = m.busca(Some("uno")).unwrap().unwrap();
        assert!(m.baja(&f, &|_| true).is_err());
        assert_eq!(m.guardado().unwrap().version, "uno");
        // y ahora entero
        publica(&w, "dos", "adiós", false);
        assert_eq!(m.baja(&f, &|_| false).err().unwrap(), "cancelado");
        let p = m.baja(&f, &|_| true).unwrap();
        fs::write(d.join("preferencias.json"), "{}").unwrap();
        m.limpia(&p.version);
        let mut hay: Vec<_> = fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        hay.sort();
        assert_eq!(hay, ["modelos-dos.sha256", "modelos-dos.zip", "preferencias.json"]);
        assert_eq!(m.guardado().unwrap().lee("a/ñ.txt").unwrap(), "adiós".as_bytes());
        // unos bytes cambiados en medio: se abre, pero ya no vale
        let bueno = fs::read(d.join("modelos-dos.zip")).unwrap();
        let mut malo = bueno.clone();
        malo[45] ^= 0xff;
        fs::write(d.join("modelos-dos.zip"), malo).unwrap();
        assert!(m.guardado().is_none());
        fs::write(d.join("modelos-dos.zip"), bueno).unwrap();
        // uno guardado que se ha estropeado no cuenta; y una ficha rara tampoco
        fs::write(d.join("modelos-dos.zip"), b"basura").unwrap();
        assert!(m.guardado().is_none());
        for (f, dice) in [(r#"{"formato":2}"#, "más nueva"), (r#"{"formato":1,"version":"../x","modelos":1,"bytes":1,"sha256":""}"#, "no vale"), ("hola", "")] {
            w.lock().unwrap().insert("/releases/latest/download/modelos.json".into(), f.into());
            assert!(m.busca(None).unwrap_err().contains(dice), "{f}");
        }
        fs::remove_dir_all(&d).unwrap();
    }
}
