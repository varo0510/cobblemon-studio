//! La escena y su historia: todo cambio pasa por aquí, y de ahí sale el deshacer.
use motor::escena::Escena;
use std::time::{Duration, Instant};

const TOPE: usize = 300;
/// Lo que aguanta abierto un paso: dos golpes de rueda seguidos son uno; con una pausa, dos.
const PAUSA: Duration = Duration::from_millis(700);

#[derive(Default)]
pub struct Historial {
    actual: Escena,
    atras: Vec<(Escena, String)>,
    delante: Vec<(Escena, String)>,
    junta: Option<&'static str>,
    ultimo: Option<Instant>,
    /// Hay un botón del ratón pulsado: por larga que sea la pausa, es el mismo arrastre.
    pub cogido: bool,
    /// Sube con cada cambio: para saber si hay algo que guardar.
    pub version: u64,
}

impl Historial {
    pub fn estado(&self) -> &Escena {
        &self.actual
    }
    /// Los cambios seguidos con la misma clave (arrastrar un deslizador, girar la cámara) son un solo paso. Dice si ha cambiado algo.
    pub fn cambia(&mut self, etiqueta: &str, junta: Option<&'static str>, f: impl FnOnce(&mut Escena)) -> bool {
        let mut nuevo = self.actual.clone();
        f(&mut nuevo);
        if nuevo == self.actual {
            return false;
        }
        let pausa = !self.cogido && self.ultimo.is_some_and(|u| u.elapsed() > PAUSA);
        self.ultimo = Some(Instant::now());
        if junta.is_none() || junta != self.junta || self.atras.is_empty() || pausa {
            self.atras.push((self.actual.clone(), etiqueta.into()));
            if self.atras.len() > TOPE {
                self.atras.remove(0);
            }
        }
        self.junta = junta;
        self.actual = nuevo;
        self.delante.clear();
        self.version += 1;
        true
    }
    /// Acabó el arrastre: el siguiente ya es otro paso.
    pub fn suelta(&mut self) {
        // (si ha vuelto a donde estaba, no ha pasado nada: ni paso, ni cámara «movida a mano»)
        let igual = |a: &Escena| Escena { a_mano: self.actual.a_mano, ..a.clone() } == self.actual;
        if self.junta.take().is_some() && self.atras.last().is_some_and(|x| igual(&x.0)) {
            self.actual = self.atras.pop().unwrap().0;
        }
    }
    /// Lo que no es una decisión del usuario (la cámara que se encuadra sola) se apunta sin crear un paso.
    pub fn anota(&mut self, f: impl FnOnce(&mut Escena)) {
        f(&mut self.actual);
    }
    /// Otra escena: empieza sin nada que deshacer.
    pub fn carga(&mut self, e: Escena) {
        *self = Historial { actual: e, version: self.version + 1, ..Default::default() };
    }
    pub fn deshaz(&mut self) -> bool {
        let Some((e, t)) = self.atras.pop() else { return false };
        self.delante.push((std::mem::replace(&mut self.actual, e), t));
        self.junta = None;
        self.version += 1;
        true
    }
    pub fn rehaz(&mut self) -> bool {
        let Some((e, t)) = self.delante.pop() else { return false };
        self.atras.push((std::mem::replace(&mut self.actual, e), t));
        self.junta = None;
        self.version += 1;
        true
    }
    pub fn deshara(&self) -> Option<&str> {
        self.atras.last().map(|x| x.1.as_str())
    }
    pub fn rehara(&self) -> Option<&str> {
        self.delante.last().map(|x| x.1.as_str())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn pasos() {
        let mut h = Historial::default();
        let pon = |h: &mut Historial, v: f64, j| h.cambia("forma", j, |e| e.forma = Some(v));
        assert!(pon(&mut h, 1.0, None) && !pon(&mut h, 1.0, None));
        // arrastrar es un solo paso; al soltar, empieza otro
        for v in [1.1, 1.2, 1.3] {
            pon(&mut h, v, Some("x"));
        }
        h.suelta();
        pon(&mut h, 2.0, Some("x"));
        assert!(h.deshaz());
        assert_eq!(h.estado().forma, Some(1.3));
        assert!(h.deshaz());
        assert_eq!((h.estado().forma, h.rehara()), (Some(1.0), Some("forma")));
        assert!(h.rehaz());
        assert_eq!(h.estado().forma, Some(1.3));
        // un cambio nuevo borra lo que se podía rehacer
        pon(&mut h, 5.0, None);
        assert!(h.rehara().is_none() && h.deshaz());
        assert_eq!(h.estado().forma, Some(1.3));
        // arrastrar y volver al sitio no es un paso; dos gestos con una pausa en medio son dos, salvo que no se haya soltado
        let pasos = |h: &Historial| h.atras.len();
        let n = pasos(&h);
        pon(&mut h, 1.4, Some("x"));
        pon(&mut h, 1.3, Some("x"));
        h.suelta();
        assert_eq!(pasos(&h), n);
        for (cogido, mas) in [(false, 2), (true, 1)] {
            let n = pasos(&h);
            h.cogido = cogido;
            pon(&mut h, 7.0 + mas as f64, Some("y"));
            h.ultimo = Instant::now().checked_sub(PAUSA * 2);
            pon(&mut h, 8.5 + mas as f64, Some("y"));
            h.suelta();
            assert_eq!(pasos(&h), n + mas);
        }
        while h.deshaz() {}
        assert_eq!(h.estado().forma, None);
    }
}
