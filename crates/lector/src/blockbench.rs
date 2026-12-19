//! Los proyectos de Blockbench (`.bbmodel`): lo mismo que saldría al exportarlos a Bedrock, más las texturas que llevan dentro.
//! Como al exportar, lo que está oculto en Blockbench también sale; lo marcado como «no exportar», no.
use crate::fuente::Imagen;
use crate::{Res, numero, trio};
use base64::Engine;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// Lo que hay en un proyecto, ya con la forma de los archivos del juego.
pub struct Proyecto {
    pub geo: Value,
    pub animaciones: Value,
    /// Lo que puede llevar puesto; primero, lo de siempre. Vacío si no trae ninguna textura que valga.
    pub trajes: Vec<Traje>,
    /// Lleva mallas, que el juego no tiene: no se ven.
    pub mallas: bool,
}
/// Uno de los diseños de un modelo, con su shiny y lo que le brilla.
pub struct Traje {
    pub nombre: String,
    pub textura: Dibujos,
    pub shiny: Option<Dibujos>,
    pub brillo: Option<Dibujos>,
    pub brillo_shiny: Option<Dibujos>,
}
/// Los fotogramas de una textura y a cuántos por segundo van.
#[derive(Clone)]
pub struct Dibujos {
    pub fps: f64,
    pub fotogramas: Vec<Imagen>,
}

struct Textura<'a> {
    v: &'a Value,
    /// Sin carpeta ni terminación, en minúsculas.
    nombre: String,
    /// El tamaño en el que se mide su mapeado.
    mide: [f64; 2],
}

/// `archivo`: cómo se llama, sin la terminación. `otro`: lee una imagen que esté junto al proyecto, si no va dentro.
pub fn lee(v: &Value, archivo: &str, otro: &dyn Fn(&str) -> Res<Vec<u8>>) -> Res<Proyecto> {
    let elementos = v["elements"].as_array().filter(|_| v["outliner"].is_array()).ok_or("el archivo no es un proyecto de Blockbench")?;
    let por_id: HashMap<&str, &Value> = elementos.iter().filter_map(|e| Some((e["uuid"].as_str()?, e))).collect();
    let mallas = elementos.iter().any(|e| e["type"] == "mesh");
    if !elementos.iter().any(es_cubo) {
        return Err(if mallas { "está hecho con mallas, y Cobblemon solo usa cubos" } else { "el proyecto no tiene ningún cubo" }.into());
    }
    let formato = v["meta"]["model_format"].as_str().unwrap_or("");
    let lado = |k: &str| numero(&v["resolution"][k]).filter(|x| *x > 0.0).unwrap_or(16.0);
    let mide = [lado("width"), lado("height")];
    // en estos, cada cara puede llevar su textura; en los demás todas van con la misma, y las otras son variantes (shiny, brillo…)
    let varias = matches!(formato, "free" | "java_block" | "modded_entity_block");
    let texturas: Vec<Textura> = v["textures"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| {
            let n = t["name"].as_str().unwrap_or("").to_lowercase();
            let suya = |k: &str| numero(&t[k]).filter(|x| *x > 0.0 && formato == "free");
            Textura { v: t, nombre: n.trim_end_matches(".png").into(), mide: [suya("uv_width").unwrap_or(mide[0]), suya("uv_height").unwrap_or(mide[1])] }
        })
        .collect();
    let abre = |t: &Textura| dibujos(t, otro);

    let mut p = Proyecto { geo: Value::Null, animaciones: animaciones(v, archivo), trajes: vec![], mallas };
    let caja = v["meta"]["box_uv"].as_bool().unwrap_or(false);
    let mut pinta = Pinta { caja, sitio: None };
    let mut ancho = mide;
    let usadas = if varias { usadas(elementos, &texturas) } else { vec![] };
    if usadas.len() > 1 {
        let (hoja, sitios, tam) = junta(&usadas, &texturas, &abre);
        ancho = tam;
        pinta.sitio = Some(sitios);
        p.trajes.push(Traje { nombre: String::new(), textura: Dibujos { fps: 0.0, fotogramas: vec![hoja] }, shiny: None, brillo: None, brillo_shiny: None });
    } else if let Some(b) = usadas.first().copied().or_else(|| principal(&texturas, &archivo.to_lowercase())) {
        ancho = texturas[b].mide;
        p.trajes = trajes(&texturas, b, &abre);
    }

    // los huesos: hasta la 4 van enteros en el árbol; desde la 5, aparte, y el árbol solo los nombra
    let aparte: HashMap<&str, &Value> = v["groups"].as_array().into_iter().flatten().filter_map(|g| Some((g["uuid"].as_str()?, g))).collect();
    let centro = if formato == "java_block" { [-8.0, 0.0, -8.0] } else { [0.0; 3] }; // (los bloques se miden desde una esquina)
    let (mut huesos, mut sueltos) = (Vec::new(), Vec::new());
    let raiz = v["outliner"].as_array().map_or(&[][..], |a| a);
    let mut pila: Vec<(&Value, Option<String>)> = raiz.iter().rev().map(|n| (n, None)).collect();
    while let Some((n, padre)) = pila.pop() {
        if let Some(id) = n.as_str() {
            sueltos.extend(por_id.get(id).and_then(|e| cubo(e, &pinta, centro)));
            continue;
        }
        let g = n["uuid"].as_str().and_then(|u| aparte.get(u)).copied().unwrap_or(n);
        if g["export"] == false {
            continue;
        }
        let nombre = g["name"].as_str().unwrap_or("hueso").to_string();
        let mut cubos = Vec::new();
        for h in n["children"].as_array().into_iter().flatten().rev() {
            match h.as_str() {
                Some(id) => cubos.extend(por_id.get(id).and_then(|e| cubo(e, &pinta, centro))),
                None => pila.push((h, Some(nombre.clone()))),
            }
        }
        cubos.reverse();
        let mut h = json!({"name": nombre, "pivot": al_reves(mas(trio(&g["origin"]), centro), [0]), "rotation": al_reves(trio(&g["rotation"]), [0, 1]), "cubes": cubos});
        if let Some(p) = padre {
            h["parent"] = p.into();
        }
        huesos.push(h);
    }
    if !sueltos.is_empty() {
        huesos.push(json!({"name": "bb_main", "pivot": [0, 0, 0], "cubes": sueltos}));
    }
    p.geo = json!({"minecraft:geometry": [{"description": {"texture_width": ancho[0], "texture_height": ancho[1]}, "bones": huesos}]});
    Ok(p)
}

fn es_cubo(e: &Value) -> bool {
    e["type"].as_str().unwrap_or("cube") == "cube" && e["from"].is_array()
}
fn mas(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| a[i] + b[i])
}
/// Blockbench y Bedrock miran la X al revés: cambian de signo los sitios en X y los giros en X e Y.
fn al_reves<const N: usize>(mut v: [f64; 3], ejes: [usize; N]) -> [f64; 3] {
    ejes.into_iter().for_each(|i| v[i] = 0.0 - v[i]);
    v
}

/// Cómo se mapean las caras: en caja si el cubo no dice otra cosa, y con las texturas juntas, dónde ha ido cada una.
struct Pinta {
    caja: bool,
    sitio: Option<Vec<(Value, [f64; 4])>>,
}

fn cubo(e: &Value, p: &Pinta, centro: [f64; 3]) -> Option<Value> {
    if !es_cubo(e) || e["export"] == false {
        return None;
    }
    let (de, a) = (mas(trio(&e["from"]), centro), mas(trio(&e["to"]), centro));
    let tam = [0, 1, 2].map(|i| a[i] - de[i]);
    let mut q = json!({"origin": [-(de[0] + tam[0]), de[1], de[2]], "size": tam, "inflate": numero(&e["inflate"]).unwrap_or(0.0)});
    let giro = trio(&e["rotation"]);
    if giro != [0.0; 3] {
        q["pivot"] = json!(al_reves(mas(trio(&e["origin"]), centro), [0]));
        q["rotation"] = json!(al_reves(giro, [0, 1]));
    }
    if p.sitio.is_none() && e["box_uv"].as_bool().unwrap_or(p.caja) {
        let o = trio(&e["uv_offset"]);
        q["uv"] = json!([o[0], o[1]]);
        q["mirror"] = (e["mirror_uv"] == true).into();
        return Some(q);
    }
    let mut caras = Map::new();
    for (n, f) in e["faces"].as_object().into_iter().flatten() {
        let Some(u) = f["uv"].as_array().filter(|u| u.len() == 4 && !f["texture"].is_null()) else { continue };
        let mut r = [0, 1, 2, 3].map(|i| numero(&u[i]).unwrap_or(0.0));
        if let Some(s) = &p.sitio {
            let Some([x, y, kx, ky]) = s.iter().find(|s| s.0 == f["texture"]).map(|s| s.1) else { continue };
            r = [x + r[0] * kx, y + r[1] * ky, x + r[2] * kx, y + r[3] * ky];
        }
        // (arriba y abajo, Bedrock las mide desde la otra esquina)
        if n == "up" || n == "down" {
            r = [r[2], r[3], r[0], r[1]];
        }
        caras.insert(n.clone(), json!({"uv": [r[0], r[1]], "uv_size": [r[2] - r[0], r[3] - r[1]], "uv_rotation": f["rotation"]}));
    }
    q["uv"] = caras.into();
    Some(q)
}

// ---------------------------------------------------------------- texturas
fn es_brillo(t: &Textura) -> bool {
    t.v["render_mode"] == "emissive" || t.nombre.contains("emissive") || t.nombre.contains("glow") || t.nombre.ends_with("_e")
}
/// La textura de siempre: la elegida en Blockbench, la que se llama como el archivo o la primera que no sea una variante.
fn principal(ts: &[Textura], archivo: &str) -> Option<usize> {
    let variante = |t: &Textura| es_brillo(t) || t.nombre.contains("shiny") || t.nombre.ends_with("_alpha");
    let busca = |f: &dyn Fn(&Textura) -> bool| ts.iter().position(f);
    busca(&|t| t.v["use_as_default"] == true && !es_brillo(t))
        .or_else(|| busca(&|t| t.nombre == archivo))
        .or_else(|| busca(&|t| !variante(t)))
        .or_else(|| busca(&|t| !es_brillo(t)))
        .or((!ts.is_empty()).then_some(0))
}
fn dibujos(t: &Textura, otro: &dyn Fn(&str) -> Res<Vec<u8>>) -> Option<Dibujos> {
    let dentro = t.v["source"].as_str().and_then(|s| s.split_once("base64,")).and_then(|s| base64::prelude::BASE64_STANDARD.decode(s.1.trim()).ok());
    let i = dentro.and_then(|b| Imagen::lee(&b).ok()).or_else(|| Imagen::lee(&otro(t.v["name"].as_str()?).ok()?).ok())?;
    // animada: los fotogramas, uno debajo de otro
    let n = (i.h as f64 / i.w as f64) / (t.mide[1] / t.mide[0]);
    if n < 1.5 || n.fract() != 0.0 || i.h % n as u32 != 0 {
        return Some(Dibujos { fps: 0.0, fotogramas: vec![i] });
    }
    let alto = i.h / n as u32;
    let uno = (i.w * alto * 4) as usize;
    let fps = numero(&t.v["fps"]).filter(|x| *x > 0.0).unwrap_or(20.0 / numero(&t.v["frame_time"]).filter(|x| *x > 0.0).unwrap_or(1.0));
    Some(Dibujos { fps, fotogramas: i.rgba.chunks_exact(uno).map(|c| Imagen { w: i.w, h: alto, rgba: c.to_vec() }).collect() })
}
/// La principal, y detrás las demás que no sean la shiny ni el brillo de otra.
fn trajes(ts: &[Textura], b: usize, abre: &dyn Fn(&Textura) -> Option<Dibujos>) -> Vec<Traje> {
    let n = ts[b].nombre.as_str();
    let llamada = |n: &str, fin: &[&str]| fin.iter().find_map(|f| ts.iter().find(|t| t.nombre == format!("{n}{f}"))).and_then(abre);
    // (si ninguna se llama como la principal, la que diga que lo es)
    let brilla = |shiny: bool| ts.iter().enumerate().find(|(i, t)| *i != b && es_brillo(t) && t.nombre.contains("shiny") == shiny).and_then(|x| abre(x.1));
    let es_shiny = |t: &&Textura| t.nombre.ends_with("shiny") && !es_brillo(t) && !n.contains("shiny");
    const BRILLO: [&str; 3] = ["_emissive", "_e", "_glow"];
    const BRILLO_SHINY: [&str; 3] = ["_shiny_emissive", "_emissive_shiny", "_shiny_e"];
    let (brillo, brillo_shiny) = (llamada(n, &BRILLO).or_else(|| brilla(false)), llamada(n, &BRILLO_SHINY).or_else(|| brilla(true)));
    let shiny = llamada(n, &["_shiny"]).or_else(|| ts.iter().find(es_shiny).and_then(abre));
    let mut v: Vec<Traje> = Vec::new();
    v.extend(abre(&ts[b]).map(|textura| Traje { nombre: n.into(), textura, shiny, brillo: brillo.clone(), brillo_shiny: brillo_shiny.clone() }));
    for (i, t) in ts.iter().enumerate() {
        if i == b || es_brillo(t) || t.nombre.contains("shiny") || v.iter().any(|x| x.nombre == t.nombre) {
            continue;
        }
        let Some(textura) = abre(t) else { continue };
        // (sin brillo propio, el de siempre: en el juego, las capas se heredan)
        let (a, c) = (llamada(&t.nombre, &BRILLO), llamada(&t.nombre, &BRILLO_SHINY));
        let (brillo, brillo_shiny) = if a.is_some() { (a, c) } else { (brillo.clone(), c.or(brillo_shiny.clone())) };
        v.push(Traje { nombre: t.nombre.clone(), textura, shiny: llamada(&t.nombre, &["_shiny"]), brillo, brillo_shiny });
    }
    v
}
/// Las texturas que llevan las caras. Cada cara dice el número de la suya.
fn usadas(elementos: &[Value], ts: &[Textura]) -> Vec<usize> {
    let mut v: Vec<usize> = elementos
        .iter()
        .filter(|e| es_cubo(e))
        .flat_map(|e| e["faces"].as_object().into_iter().flatten())
        .filter_map(|(_, f)| f["texture"].as_u64().map(|i| i as usize).or_else(|| ts.iter().position(|t| !f["texture"].is_null() && t.v["uuid"] == f["texture"])))
        .filter(|i| *i < ts.len())
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}
/// Todas en una sola imagen, en columnas: dónde empieza cada una y cuántos píxeles son cada unidad de su mapeado.
fn junta(usadas: &[usize], ts: &[Textura], abre: &dyn Fn(&Textura) -> Option<Dibujos>) -> (Imagen, Vec<(Value, [f64; 4])>, [f64; 2]) {
    const TOPE: u32 = 4096;
    let is: Vec<(usize, Imagen)> = usadas.iter().filter_map(|i| Some((*i, abre(&ts[*i])?.fotogramas.into_iter().next()?))).collect();
    let (mut x, mut y, mut w, mut h) = (0, 0, 1, 1);
    let mut sitios = Vec::new();
    for (_, i) in &is {
        if y > 0 && y + i.h > TOPE {
            (x, y) = (w, 0);
        }
        sitios.push((x, y));
        y += i.h;
        (w, h) = (w.max(x + i.w), h.max(y));
    }
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut v = Vec::new();
    for ((n, i), (x, y)) in is.iter().zip(sitios) {
        for f in 0..i.h {
            let (a, b) = ((((y + f) * w + x) * 4) as usize, (f * i.w * 4) as usize);
            rgba[a..a + (i.w * 4) as usize].copy_from_slice(&i.rgba[b..b + (i.w * 4) as usize]);
        }
        let s = [x as f64, y as f64, i.w as f64 / ts[*n].mide[0], i.h as f64 / ts[*n].mide[1]];
        v.extend([(json!(n), s), (ts[*n].v["uuid"].clone(), s)]);
    }
    (Imagen { w, h, rgba }, v, [w as f64, h as f64])
}

// ---------------------------------------------------------------- animaciones
fn animaciones(v: &Value, archivo: &str) -> Value {
    let mut nombres: HashMap<&str, &str> = HashMap::new();
    let mut pila: Vec<&Value> = ["groups", "outliner"].iter().flat_map(|k| v[*k].as_array().into_iter().flatten()).collect();
    while let Some(g) = pila.pop() {
        if let (Some(u), Some(n)) = (g["uuid"].as_str(), g["name"].as_str()) {
            nombres.insert(u, n);
        }
        pila.extend(g["children"].as_array().into_iter().flatten());
    }
    // desde la 5, los fotogramas se guardan como los huesos: con la X de Blockbench
    let nueva = v["meta"]["format_version"].as_str().and_then(|x| x.split('.').next()?.parse::<u32>().ok()).is_some_and(|x| x >= 5);
    let mut todas = Map::new();
    for a in v["animations"].as_array().into_iter().flatten() {
        let n = a["name"].as_str().unwrap_or("animacion");
        // (las posturas se buscan por `animation.grupo.nombre`)
        let n = if n.split('.').count() > 2 { n.to_string() } else { format!("animation.{archivo}.{}", n.rsplit('.').next().unwrap_or(n)) };
        let mut huesos = Map::new();
        for (id, b) in a["animators"].as_object().into_iter().flatten().filter(|b| b.1["type"].as_str().unwrap_or("bone") == "bone") {
            let Some(hueso) = nombres.get(id.as_str()).copied().or(b["name"].as_str()) else { continue };
            let mut canales = Map::new();
            for c in ["rotation", "position", "scale"] {
                let mut ks: Vec<&Value> = b["keyframes"].as_array().into_iter().flatten().filter(|k| k["channel"] == c).collect();
                ks.sort_by(|a, b| cuando(a).total_cmp(&cuando(b)));
                if !ks.is_empty() {
                    let ejes: &[&str] = if nueva { [&["x", "y"][..], &["x"], &[]][["rotation", "position", "scale"].iter().position(|x| *x == c).unwrap()] } else { &[] };
                    canales.insert(c.into(), canal(&ks, ejes));
                }
            }
            if !canales.is_empty() {
                huesos.insert(hueso.into(), canales.into());
            }
        }
        let mut x = json!({"bones": huesos});
        match a["loop"].as_str() {
            Some("loop") => x["loop"] = true.into(),
            Some("hold") => x["loop"] = "hold_on_last_frame".into(),
            _ if a["loop"] == true => x["loop"] = true.into(),
            _ => {}
        }
        if let Some(l) = numero(&a["length"]).filter(|x| *x > 0.0) {
            x["animation_length"] = l.into();
        }
        todas.insert(n, x);
    }
    json!({"animations": todas})
}
fn cuando(k: &Value) -> f64 {
    numero(&k["time"]).unwrap_or(0.0)
}
/// Un número o una fórmula, cambiada de signo si hace falta.
fn valor(v: &Value, cambia: bool) -> Value {
    let n = numero(v).or_else(|| v.as_str().and_then(|s| if s.trim().is_empty() { Some(0.0) } else { s.trim().parse().ok() }));
    match (n, v.as_str()) {
        (Some(n), _) => json!(if cambia { 0.0 - n } else { n }),
        (None, Some(s)) if cambia => format!("-({})", s.trim().trim_end_matches(';')).into(),
        (None, Some(s)) => s.trim().into(),
        _ => json!(0.0),
    }
}
fn canal(ks: &[&Value], ejes: &[&str]) -> Value {
    let punto = |k: &Value, i: usize| json!(["x", "y", "z"].map(|e| valor(&k["data_points"][i][e], ejes.contains(&e))));
    let ultimo = |k: &Value| k["data_points"].as_array().map_or(0, |a| a.len().saturating_sub(1));
    let es = |k: &Value, q: &str| k["interpolation"] == q;
    if let [k] = ks {
        return punto(k, ultimo(k)); // (uno solo es un valor fijo, y sus fórmulas no se cortan en cada vuelta)
    }
    let mut v = Map::new();
    for (i, k) in ks.iter().enumerate() {
        let antes = i.checked_sub(1).map(|i| ks[i]).filter(|a| es(a, "step"));
        let sale = punto(k, ultimo(k));
        let x = if let Some(a) = antes {
            json!({"pre": punto(a, ultimo(a)), "post": sale})
        } else if ultimo(k) > 0 {
            json!({"pre": punto(k, 0), "post": sale})
        } else if es(k, "catmullrom") || es(k, "bezier") {
            json!({"post": sale, "lerp_mode": "catmullrom"})
        } else {
            sale
        };
        v.insert(cuando(k).to_string(), x);
    }
    v.into()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::geo::Modelo;
    use base64::prelude::BASE64_STANDARD;

    fn png(w: u32, h: u32, f: impl Fn(u32) -> [u8; 4]) -> String {
        let mut b = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_fn(w, h, |_, y| image::Rgba(f(y))).write_to(&mut b, image::ImageFormat::Png).unwrap();
        format!("data:image/png;base64,{}", BASE64_STANDARD.encode(b.into_inner()))
    }
    fn proyecto(version: &str, formato: &str) -> Value {
        let cara = |n: u32| json!({"uv": [0, 0, 8, 8], "texture": n});
        json!({
            "meta": {"format_version": version, "model_format": formato, "box_uv": formato == "bedrock"},
            "resolution": {"width": 16, "height": 16},
            "elements": [
                {"uuid": "c1", "from": [1, 0, 0], "to": [3, 4, 5], "origin": [1, 2, 3], "rotation": [10, 20, 30], "uv_offset": [2, 3], "faces": {"north": cara(0), "up": cara(1), "down": {"uv": [0, 0, 1, 1], "texture": null}}},
                {"uuid": "c2", "from": [0, 0, 0], "to": [1, 1, 1], "export": false, "faces": {}},
                {"uuid": "m", "type": "mesh"}
            ],
            "groups": [{"uuid": "g", "name": "body", "origin": [1, 2, 3], "rotation": [10, 20, 30]}],
            "outliner": [{"uuid": "g", "name": "body", "origin": [1, 2, 3], "rotation": [10, 20, 30], "children": ["c1", "c2", "m"]}],
            "textures": [
                {"name": "bicho_shiny.png", "source": png(16, 16, |_| [0, 0, 255, 255])},
                {"name": "bicho.png", "source": png(16, 32, |y| if y < 16 { [255, 0, 0, 255] } else { [0, 255, 0, 255] }), "frame_time": 2},
                {"name": "bicho_emissive.png", "source": png(16, 16, |_| [9, 9, 9, 255])}
            ],
            "animations": [{"name": "ground_idle", "loop": "loop", "length": 2, "animators": {"g": {"name": "body", "type": "bone", "keyframes": [
                {"channel": "rotation", "time": 1, "interpolation": "step", "data_points": [{"x": "5", "y": 1, "z": "q.anim_time"}]},
                {"channel": "rotation", "time": 0, "interpolation": "linear", "data_points": [{"x": "math.sin(1)", "y": "", "z": 0}]},
                {"channel": "rotation", "time": 2, "interpolation": "linear", "data_points": [{"x": 0, "y": 0, "z": 0}]},
                {"channel": "position", "time": 0, "interpolation": "linear", "data_points": [{"x": 3, "y": 4, "z": 5}]}
            ]}}}]
        })
    }
    fn abre(v: &Value) -> Res<Proyecto> {
        lee(v, "Bicho", &|_| Err("no está".into()))
    }

    #[test]
    fn como_al_exportar() {
        let p = abre(&proyecto("5.0", "bedrock")).unwrap();
        let b = &p.geo["minecraft:geometry"][0]["bones"][0];
        assert_eq!((&b["pivot"], &b["rotation"], b["cubes"].as_array().unwrap().len()), (&json!([-1.0, 2.0, 3.0]), &json!([-10.0, -20.0, 30.0]), 1));
        let q = &b["cubes"][0];
        assert_eq!((&q["origin"], &q["size"], &q["uv"]), (&json!([-3.0, 0.0, 0.0]), &json!([2.0, 4.0, 5.0]), &json!([2.0, 3.0])));
        assert_eq!((&q["pivot"], &q["rotation"], p.mallas), (&json!([-1.0, 2.0, 3.0]), &json!([-10.0, -20.0, 30.0]), true));
        let a = &p.animaciones["animations"]["animation.Bicho.ground_idle"];
        assert_eq!((&a["loop"], &a["animation_length"]), (&json!(true), &json!(2.0)));
        let c = &a["bones"]["body"];
        assert_eq!(c["position"], json!([-3.0, 4.0, 5.0]));
        assert_eq!(c["rotation"], json!({"0": ["-(math.sin(1))", 0.0, 0.0], "1": [-5.0, -1.0, "q.anim_time"], "2": {"pre": [-5.0, -1.0, "q.anim_time"], "post": [0.0, 0.0, 0.0]}}));
        // hasta la versión 4, las animaciones ya se guardaban como en el juego
        let p = abre(&proyecto("4.10", "bedrock")).unwrap();
        assert_eq!(p.animaciones["animations"]["animation.Bicho.ground_idle"]["bones"]["body"]["position"], json!([3.0, 4.0, 5.0]));
    }
    #[test]
    fn cada_textura_en_su_sitio() {
        let p = abre(&proyecto("5.0", "bedrock")).unwrap();
        let color = |d: Option<Dibujos>| d.map(|d| (d.fps, d.fotogramas.iter().map(|i| [i.rgba[0], i.rgba[1], i.rgba[2]]).collect::<Vec<_>>())).unwrap();
        assert_eq!(p.trajes.len(), 1);
        let t = p.trajes.into_iter().next().unwrap();
        assert_eq!(color(Some(t.textura)), (10.0, vec![[255, 0, 0], [0, 255, 0]]));
        assert_eq!((color(t.shiny), color(t.brillo)), ((0.0, vec![[0, 0, 255]]), (0.0, vec![[9, 9, 9]])));
        assert!(t.brillo_shiny.is_none());
        // otros diseños: con lo suyo, y si no tienen brillo, el de siempre
        let mut v = proyecto("5.0", "bedrock");
        for (n, c) in [("bicho_fuego.png", 1), ("bicho_fuego_shiny.png", 2), ("bicho_hielo.png", 3), ("bicho_hielo_emissive.png", 4)] {
            v["textures"].as_array_mut().unwrap().push(json!({"name": n, "source": png(16, 16, |_| [c, 0, 0, 255])}));
        }
        let ts = abre(&v).unwrap().trajes;
        let r = |d: &Option<Dibujos>| d.as_ref().map(|d| d.fotogramas[0].rgba[0]);
        let v: Vec<_> = ts.iter().map(|t| (t.nombre.as_str(), t.textura.fotogramas[0].rgba[0], r(&t.shiny), r(&t.brillo))).collect();
        assert_eq!(v, [("bicho", 255, Some(0), Some(9)), ("bicho_fuego", 1, Some(2), Some(9)), ("bicho_hielo", 3, None, Some(4))]);
    }
    #[test]
    fn varias_texturas_a_la_vez() {
        let p = abre(&proyecto("4.10", "free")).unwrap();
        let t = &p.trajes[0].textura.fotogramas[0];
        let m = Modelo::lee(&p.geo).unwrap();
        // el color que le toca al centro de una cara
        let color = |c: usize| {
            let (u, v) = (0..4).fold((0.0, 0.0), |s, k| (s.0 + m.cubos[0].uv[c * 4 + k][0] / 4.0, s.1 + m.cubos[0].uv[c * 4 + k][1] / 4.0));
            let i = (((v * t.h as f32) as u32 * t.w + (u * t.w as f32) as u32) * 4) as usize;
            t.rgba[i..i + 3].to_vec()
        };
        assert_eq!((color(5), color(2), m.cubos[0].indices.len()), (vec![0, 0, 255], vec![255, 0, 0], 12));
    }
    #[test]
    fn lo_que_no_vale() {
        for v in [json!({}), json!(3), json!({"elements": [], "outliner": []}), json!({"elements": [{"type": "mesh", "uuid": "a"}], "outliner": ["a"]})] {
            assert!(abre(&v).is_err());
        }
        // roto, pero con un cubo: se abre lo que se pueda
        let v = json!({"elements": [{"uuid": "c", "from": [0, 0, 0], "to": [1]}], "outliner": ["c", "no", 3, {"children": [null]}], "textures": [{"name": "x.png", "source": "data:image/png;base64,%%"}], "animations": [{"animators": {"z": {"keyframes": [{}]}}}]});
        let p = abre(&v).unwrap();
        assert!(p.trajes.is_empty() && Modelo::lee(&p.geo).unwrap().cubos.len() == 1);
    }
}
