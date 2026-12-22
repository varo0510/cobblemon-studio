//! Con la tarjeta de verdad y un Pokémon inventado. Sin tarjeta, se salta.
use lector::fuente::{Almacen, escribe};
use lector::indice::Indice;
use lector::skin::{Biblioteca, Origen};
use motor::camara::{Medida, Puesta};
use motor::escena::{Actor, Escena};
use motor::posa::Figura;
use motor::{Motor, PASADAS, Pedido, Vivo};
use std::sync::Arc;

fn inventado() -> (Escena, Figura) {
    con_anim(r#"{"animations":{"animation.x.ground_idle":{"loop":true,"animation_length":1,"bones":{"head":{"rotation":{"0":[0,0,0],"0.5":[0,60,0],"1":[0,0,0]}}}}}}"#)
}
fn con_anim(anim: &str) -> (Escena, Figura) {
    // (una carpeta para cada una: por el largo de la animación, dos pruebas a la vez podían caer en la misma)
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("motor_vivo_{}_{n}", std::process::id()));
    let geo = r#"{"minecraft:geometry":[{"description":{"texture_width":16,"texture_height":16},"bones":[{"name":"body","cubes":[{"origin":[-5,0,-6],"size":[10,16,12],"uv":[0,0]}]},{"name":"head","parent":"body","pivot":[0,16,0],"cubes":[{"origin":[-3,16,-6],"size":[6,6,6],"uv":[0,0]}]}]}]}"#;
    let mut png = Vec::new();
    // un PNG de 1×1 naranja
    png.extend(include_bytes!("naranja.png"));
    for (n, b) in [("x.geo.json", geo.as_bytes()), ("x.animation.json", anim.as_bytes()), ("x.png", &png)] {
        escribe(&d.join("assets/cobblemon").join(n), b).unwrap();
    }
    let b = Biblioteca::nueva(Indice::default(), Almacen::Vacio);
    let fuente = Origen::Suelto { raiz: d.clone(), rel: "x.geo.json".into() };
    let skin = b.abre(&fuente, false).unwrap();
    let a: Actor = serde_json::from_value(serde_json::json!({"id": 7, "fuente": fuente, "t": 0.2})).unwrap();
    let _ = std::fs::remove_dir_all(&d);
    (Escena { actores: vec![a.clone()], ..Default::default() }, Figura::nueva(a, Arc::new(skin)))
}

#[test]
fn la_vista_quieta_es_la_foto() {
    let Ok(mut m) = Motor::nuevo(false) else { return };
    let (mut es, mut f) = inventado();
    es.camara = Some(Motor::camara(&es, std::slice::from_ref(&f), 1.5));
    let mut v = Vivo::default();
    let fs = std::slice::from_ref(&f);
    let mut quedan = m.vista(&mut v, &es, fs, 300, 200, true).unwrap();
    let mut n = 0;
    while quedan {
        quedan = m.vista(&mut v, &es, fs, 300, 200, false).unwrap();
        n += 1;
    }
    assert!(v.acabada() && n == PASADAS);
    let (a, b) = (m.baja_vista(&v).unwrap(), m.foto(&es, fs, &Pedido::nuevo(300, 200)).unwrap());
    assert!(a.rgba.iter().zip(&b.rgba).all(|(x, y)| x.abs_diff(*y) <= 1), "lo que se ve no es lo que se guarda");
    // al cambiar, vuelve a empezar, y animado se mueve
    f.avanza(0.5);
    assert!(m.vista(&mut v, &es, std::slice::from_ref(&f), 300, 200, true).unwrap() && !v.acabada());
    assert!(m.baja_vista(&v).unwrap() != a);
}

#[test]
fn tocar_partes() {
    let (es, f) = inventado();
    let fs = std::slice::from_ref(&f);
    let (c, m) = (Motor::camara(&es, fs, 1.0), Medida::de(fs));
    let p = Puesta::nueva(&c, m.medio(), m.radio());
    let toca = |x, y| f.toca(p.ojo, p.rayo(x, y, 1.0)).map(|t| (t.actor, f.skin.modelo.huesos[t.hueso].nombre.clone()));
    assert_eq!(toca(0.0, -0.3), Some((7, "body".into())));
    assert_eq!(toca(0.0, 0.62), Some((7, "head".into())));
    assert_eq!(toca(-0.95, 0.9), None);
}

#[test]
fn girar_una_parte_con_el_raton() {
    let (es, mut f) = inventado();
    let c = Motor::camara(&es, std::slice::from_ref(&f), 1.0);
    let cabeza = f.skin.modelo.hueso("head").unwrap();
    let hacia = |f: &Figura| f.en.huesos[cabeza].transform_vector3(glam::DVec3::NEG_Z).normalize();
    let (g, antes) = (f.agarra(cabeza, c.giro), hacia(&f));
    assert_eq!(g.gira(0.0, 0.0), [0.0; 3]);
    f.actor.pose.insert("head".into(), g.gira(100.0, 0.0)); // 1 radián alrededor de la vertical
    f.lleva(f.t, false);
    let quiere = glam::DQuat::from_rotation_y(1.0) * antes;
    assert!((hacia(&f) - quiere).length() < 0.01, "{:?} {quiere:?}", hacia(&f));
    // y desde ahí, hacia abajo
    let g = f.agarra(cabeza, c.giro);
    let antes = hacia(&f);
    f.actor.pose.insert("head".into(), g.gira(0.0, 60.0));
    f.lleva(f.t, false);
    let quiere = glam::DQuat::from_axis_angle(motor::camara::ejes(c.giro, 0.0).der, 0.6) * antes;
    assert!((hacia(&f) - quiere).length() < 0.01);
}

#[test]
fn lo_senalado_solo_se_ve_en_la_vista_y_el_fondo_se_marca() {
    let Ok(mut m) = Motor::nuevo(false) else { return };
    let (mut es, f) = inventado();
    es.camara = Some(Motor::camara(&es, std::slice::from_ref(&f), 1.0));
    let fs = std::slice::from_ref(&f);
    let antes = m.foto(&es, fs, &Pedido::nuevo(120, 120)).unwrap();
    m.luce = Some((7, f.skin.modelo.hueso("head").unwrap()));
    let mut v = Vivo::default();
    m.vista(&mut v, &es, fs, 120, 120, true).unwrap();
    let vista = m.baja_vista(&v).unwrap();
    let claros = vista.rgba.iter().zip(&antes.rgba).filter(|(a, b)| **a > b.saturating_add(15)).count();
    assert!(claros > 300, "la parte señalada no se aclara: {claros}");
    assert!(m.foto(&es, fs, &Pedido::nuevo(120, 120)).unwrap() == antes, "la foto guardada lleva la parte señalada");
    let marcada = m.foto(&es, fs, &Pedido { marca: true, ..Pedido::nuevo(120, 120) }).unwrap();
    let (fondo, resto) = marcada.pixeles().fold((0, 0), |(a, b), p| (a + (p[3] == 253) as u32, b + (p[3] == 255) as u32));
    assert!(marcada.rgba[3] == 253 && fondo > 3000 && resto > 1500, "{fondo} {resto}");
    assert!(marcada.pixeles().zip(antes.pixeles()).all(|(a, b)| a[..3] == b[..3]), "marcar el fondo cambia los colores");
}

/// Una animación puede aplastar una pieza del todo: girarla con el ratón no puede dejar números imposibles en la escena.
#[test]
fn girar_una_pieza_aplastada() {
    let (es, mut f) = inventado();
    let c = Motor::camara(&es, std::slice::from_ref(&f), 1.0);
    let cabeza = f.skin.modelo.hueso("head").unwrap();
    for t in [glam::DVec3::new(0.0, 1.0, 1.0), glam::DVec3::new(1.0, 0.0, 0.0), glam::DVec3::ZERO] {
        f.en.huesos[cabeza] *= glam::DMat4::from_scale(t);
        let g = f.agarra(cabeza, c.giro).gira(30.0, 12.0);
        assert!(g.iter().all(|x| x.is_finite()), "{g:?}");
        f.lleva(f.t, false);
    }
}

/// Lo que respira con una fórmula no dice cuánto dura: hay que encontrarle la vuelta, y acabar donde empezó.
#[test]
fn el_bucle_enlaza() {
    // (una vuelta cada 2,4 segundos)
    let (_, mut f) = con_anim(r#"{"animations":{"animation.x.ground_idle":{"loop":true,"bones":{"head":{"rotation":[0,"math.sin(query.anim_time*150)*30",0]}}}}}"#);
    f.actor.animado = true;
    let l = motor::posa::bucle(std::slice::from_ref(&f), 2.0, 25.0);
    assert!((l - 2.4).abs() < 0.021, "{l}");
    // quieto, lo que se pida
    f.actor.animado = false;
    assert_eq!(motor::posa::bucle(std::slice::from_ref(&f), 2.0, 25.0), 2.0);
    // y con una duración que no cuadra, el fundido lo deja igual que al empezar
    f.actor.animado = true;
    let t0 = f.actor.t;
    f.lleva(t0, true);
    let antes = f.en.huesos.clone();
    f.avanza(t0 + 1.0);
    let lejos = |f: &Figura| f.en.huesos.iter().zip(&antes).map(|(a, b)| (a.x_axis - b.x_axis).length()).fold(0.0, f64::max);
    assert!(lejos(&f) > 0.1);
    f.funde(1.0, 1.0);
    assert!(lejos(&f) < 1e-6);
}

/// Lo escrito hacia arriba sube; lo escrito hacia la derecha sale hacia la izquierda, y el sitio de donde nace no: como en el juego.
#[test]
fn las_particulas_suben() {
    let nace = |forma: &str, aparta: [f64; 3], dir: &str| {
        let d = std::env::temp_dir().join(format!("motor_sube_{}_{forma}_{}", std::process::id(), dir.len()));
        let base = d.join("assets/cobblemon/bedrock/pokemon");
        let geo = r#"{"minecraft:geometry":[{"description":{"texture_width":16,"texture_height":16},"bones":[{"name":"body","pivot":[0,0,0],"locators":{"punto":[0,0,0]},"cubes":[{"origin":[-5,0,-6],"size":[10,16,12],"uv":[0,0]}]}]}]}"#;
        let anim = r#"{"animations":{"animation.bicho.ground_idle":{"loop":true,"animation_length":10,"bones":{"body":{"rotation":[0,0,0]}},"particle_effects":{"0.0":{"effect":"chispa","locator":"punto"}}}}}"#;
        let poser = r#"{"rootBone":"body","poses":{"standing":{"poseTypes":["STAND"],"animations":["q.bedrock('bicho', 'ground_idle')"]}}}"#;
        let resolver = r#"{"species":"cobblemon:bicho","order":0,"variations":[{"aspects":[],"model":"cobblemon:bicho.geo","poser":"cobblemon:bicho","texture":"cobblemon:textures/no.png"}]}"#;
        let efecto = format!(
            r#"{{"particle_effect":{{"description":{{"identifier":"cobblemon:chispa","basic_render_parameters":{{"material":"particles_alpha","texture":"textures/particles/no"}}}},"components":{{"minecraft:emitter_rate_instant":{{"num_particles":1}},"minecraft:emitter_lifetime_once":{{"active_time":1}},"minecraft:emitter_shape_{forma}":{{"offset":{aparta:?}{dir}}},"minecraft:particle_initial_speed":4,"minecraft:particle_motion_dynamic":{{}},"minecraft:particle_lifetime_expression":{{"max_lifetime":5}},"minecraft:particle_appearance_billboard":{{"size":[0.1,0.1],"facing_camera_mode":"rotate_xyz","uv":{{"texture_width":1,"texture_height":1,"uv":[0,0],"uv_size":[1,1]}}}}}}}}}}"#
        );
        for (n, b) in [
            ("models/bicho.geo.json", geo),
            ("animations/bicho.animation.json", anim),
            ("posers/bicho.json", poser),
            ("resolvers/0_bicho.json", resolver),
            ("../particles/chispa.particle.json", &efecto),
        ] {
            escribe(&base.join(n), b.as_bytes()).unwrap();
        }
        std::fs::create_dir_all(base.join("../../textures/particles")).unwrap();
        std::fs::write(base.join("../../textures/particles/no.png"), include_bytes!("naranja.png")).unwrap();
        let o = Origen::Pack { raiz: d.clone(), especie: "bicho".into(), aspecto: String::new() };
        let s = Arc::new(Biblioteca::nueva(Indice::default(), Almacen::Vacio).abre(&o, false).unwrap());
        let mut f = Figura::nueva(Actor { animado: true, t: 0.0, ..Actor::nuevo(1, o) }, s);
        (1..=10).for_each(|i| f.avanza(i as f64 * 0.05));
        let _ = std::fs::remove_dir_all(&d);
        let p = f.particulas.as_ref().expect("la skin trae partículas");
        p.cuadros(&f.en, glam::DVec3::Z * 100.0, glam::DQuat::IDENTITY).last().expect("algo en el aire").sitio
    };
    // medio segundo después, a 4 por segundo, ha subido; y desde donde dice el sitio
    let sube = nace("point", [0.0, 0.0, 0.0], r#","direction":[0,1,0]"#);
    assert!(sube.y > 5.0 && sube.x.abs() < 0.1, "{sube}");
    let arriba = nace("point", [0.0, 1.0, 0.0], r#","direction":[0,0,1]"#);
    assert!(arriba.y > 5.0, "{arriba}");
    // (en la escena, la X del modelo va reflejada)
    let (sitio, lado) = (nace("point", [1.0, 0.0, 0.0], r#","direction":[0,0,1]"#), nace("point", [0.0, 0.0, 0.0], r#","direction":[1,0,0]"#));
    assert!(sitio.x < -5.0 && lado.x > 5.0, "{sitio} {lado}");
}

/// Las piernas que van con lo que anda (`v.limb_swing`) se mueven andando (por la postura o por la animación), y de pie no; y la velocidad se puede elegir.
#[test]
fn anda_con_el_paso() {
    let pierna = "\"math.sin(v.limb_swing*45)*30*math.clamp(v.limb_swing_amount*5,0,1)\"";
    let (_, mut f) = con_anim(&format!(
        r#"{{"animations":{{"animation.x.ground_walk":{{"loop":true,"animation_length":2,"bones":{{"head":{{"rotation":[0,{pierna},0]}}}}}},"animation.x.ground_idle":{{"loop":true,"animation_length":2,"bones":{{"head":{{"rotation":[0,{pierna},0]}}}}}}}}}}"#
    ));
    let gira = |f: &mut Figura, t: f64| {
        f.lleva(t, false);
        f.en.base[f.skin.modelo.hueso("head").unwrap()][1]
    };
    let mueve = |f: &mut Figura| (gira(f, 0.0) - gira(f, 0.25)).abs();
    f.actor.postura = Some("walking".into());
    assert!(mueve(&mut f) > 0.3, "en la postura de andar no se mueve");
    f.actor.postura = Some("standing".into());
    assert!(mueve(&mut f) < 1e-9, "de pie anda");
    f.actor.anim = Some("animation.x.ground_walk".into());
    assert!(mueve(&mut f) > 0.3, "con la animación de andar no se mueve");
    assert_eq!(motor::posa::anda(&f.skin, &f.actor), Some(2.0));
    // más despacio, menos recorrido en el mismo rato
    let deprisa = (gira(&mut f, 0.0) - gira(&mut f, 0.05)).abs();
    f.actor.paso = Some(0.5);
    let despacio = (gira(&mut f, 0.0) - gira(&mut f, 0.05)).abs();
    assert!(despacio < deprisa * 0.5, "{despacio} {deprisa}");
    // y de pie, aunque se pida, no anda
    f.actor.anim = None;
    assert!(mueve(&mut f) < 1e-9 && motor::posa::anda(&f.skin, &f.actor).is_none());
}
