//! La escena y su historia: todo cambio pasa por aquí, y de ahí sale el deshacer.
use motor::escena::Escena;

const TOPE: usize = 300;

#[derive(Default)]
pub struct Historial {
    actual: Escena,
    atras: Vec<(Escena, String)>,
    delante: Vec<(Escena, String)>,
    junta: Option<&'static str>,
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
        if junta.is_none() || junta != self.junta || self.atras.is_empty() {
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
        self.junta = None;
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
    /// Un cambio que no se ha podido pintar: fuera, como si no se hubiera hecho.
    pub fn descarta(&mut self) -> bool {
        let Some((e, _)) = self.atras.pop() else { return false };
        self.actual = e;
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
        // un cambio nuevo borra lo que se podía rehacer, y uno descartado no deja rastro
        pon(&mut h, 5.0, None);
        assert!(h.rehara().is_none() && h.descarta());
        assert_eq!(h.estado().forma, Some(1.3));
        while h.deshaz() {}
        assert_eq!(h.estado().forma, None);
    }
}
