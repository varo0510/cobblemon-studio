//! Las sombras: ni rayas, ni sierra, ni cuadrados donde la pieza es transparente. Sin tarjeta, se salta.
use lector::fuente::{Almacen, Imagen, escribe};
use lector::indice::Indice;
use lector::skin::{Biblioteca, Origen};
use motor::escena::{Actor, Escena};
use motor::posa::Figura;
use motor::{Motor, Pedido};
use serde_json::{Value, json};
use std::sync::Arc;

/// Un Pokémon con estas piezas (cada una en su hueso) y una textura de 16×16.
fn hecho(nombre: &str, piezas: &[Value], color: impl Fn(u32, u32) -> [u8; 4]) -> Figura {
    let d = std::env::temp_dir().join(format!("motor_sombras_{}_{nombre}", std::process::id()));
    let huesos: Vec<Value> = piezas.iter().enumerate().map(|(i, c)| json!({"name": format!("h{i}"), "cubes": [c]})).collect();
    let geo = json!({"minecraft:geometry": [{"description": {"texture_width": 16, "texture_height": 16}, "bones": huesos}]});
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_fn(16, 16, |x, y| image::Rgba(color(x, y))).write_to(&mut png, image::ImageFormat::Png).unwrap();
    escribe(&d.join("assets/cobblemon/x.geo.json"), geo.to_string().as_bytes()).unwrap();
    escribe(&d.join("assets/cobblemon/x.png"), png.get_ref()).unwrap();
    let b = Biblioteca::nueva(Indice::default(), Almacen::Vacio);
    let fuente = Origen::Suelto { raiz: d.clone(), rel: "x.geo.json".into() };
    let skin = b.abre(&fuente, false).unwrap();
    let a: Actor = serde_json::from_value(json!({"id": 1, "fuente": fuente})).unwrap();
    let _ = std::fs::remove_dir_all(&d);
    Figura::nueva(a, Arc::new(skin))
}
fn escena(f: &Figura, v: Value) -> Escena {
    Escena { actores: vec![f.actor.clone()], ..serde_json::from_value(v).unwrap() }
}
fn foto(m: &mut Motor, es: &Escena, f: &Figura) -> Imagen {
    m.foto(es, std::slice::from_ref(f), &Pedido { pasadas: 16, ..Pedido::nuevo(300, 300) }).unwrap()
}
fn difieren(a: &Imagen, b: &Imagen, tope: u8) -> usize {
    a.pixeles().zip(b.pixeles()).filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > tope)).count()
}
/// Dos motas lejos, a los lados del sol: hacen grande la escena, como unas alas abiertas, y no dan sombra a lo del medio.
fn motas() -> [Value; 2] {
    [json!({"origin": [44, 8, 50], "size": [1, 1, 1], "uv": [0, 0]}), json!({"origin": [-45, 8, -51], "size": [1, 1, 1], "uv": [0, 0]})]
}

/// Una pieza sola no se puede dar sombra a sí misma, la toque el sol como la toque. En la vuelta la luz va con la cámara y pasa por
/// todas las caras: de canto, salían rayas.
#[test]
fn una_pieza_no_se_raya_a_si_misma() {
    let Ok(mut m) = Motor::nuevo(false) else { return };
    let mut mal = Vec::new();
    for (n, giro) in [[0, 0, 0], [20, 35, 10], [-38, 12, 25]].into_iter().enumerate() {
        let ceja = json!({"origin": [-6, 6, -2], "size": [12, 5, 4], "pivot": [0, 8, 0], "rotation": giro, "uv": [0, 0]});
        let f = hecho(&format!("raya{n}"), &[&[ceja][..], &motas()].concat(), |_, _| [235, 190, 40, 255]);
        for vuelta in (0..360).step_by(20) {
            let luz = |propia: bool| {
                let luz = json!({"estilo": "dramatico", "propia": propia, "sombra": 0});
                let camara = json!({"giro": vuelta, "elev": 12, "dist": 45, "centro": [0, 8, 0], "fov": 30});
                escena(&f, json!({"luz": luz, "fondo": {"tipo": "liso", "color": "#000000"}, "camara": camara}))
            };
            let k = difieren(&foto(&mut m, &luz(true), &f), &foto(&mut m, &luz(false), &f), 3);
            if k > 0 {
                mal.push((giro, vuelta, k));
            }
        }
    }
    assert!(mal.is_empty(), "píxeles rayados (giro de la pieza, vuelta, cuántos): {mal:?}");
}

/// Lo transparente de una pieza no da sombra: media lámina vacía es como media lámina.
#[test]
fn lo_transparente_no_da_sombra() {
    let Ok(mut m) = Motor::nuevo(false) else { return };
    let lamina = |ancho: i32| {
        let cara = json!({"uv": [0, 0], "uv_size": [ancho, 16]});
        json!({"origin": [-8, 8, -8], "size": [ancho, 0, 16], "uv": {"up": cara, "down": cara}})
    };
    let mut hace = |n: &str, ancho| {
        let f = hecho(n, &[&[lamina(ancho)][..], &motas()].concat(), |x, _| [200, 200, 200, if ancho == 8 || x >= 8 { 255 } else { 0 }]);
        let camara = json!({"giro": 20, "elev": 50, "dist": 90, "centro": [0, 0, 0], "fov": 30});
        let es = escena(&f, json!({"luz": {"estilo": "estudio"}, "fondo": {"tipo": "liso", "color": "#ffffff"}, "camara": camara}));
        foto(&mut m, &es, &f)
    };
    let (media, vacia) = (hace("media", 8), hace("entera", 16));
    let oscuros = media.pixeles().filter(|p| p[0] < 200).count();
    assert!(oscuros > 500, "la lámina no da sombra: {oscuros}");
    // (algún píxel suelto del canto: uno acaba en la pieza y el otro en su textura)
    let k = difieren(&media, &vacia, 6);
    assert!(k < 10, "lo transparente deja sombra: {k}");
}
