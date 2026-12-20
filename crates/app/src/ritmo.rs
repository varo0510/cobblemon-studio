//! A qué ritmo se dibuja lo que se mueve: el que se ve fluido, no todo el que dé la pantalla. Y si el equipo no llega, con qué detalle.
use std::time::{Duration, Instant};

/// Cuántos dibujos se miran antes de decidir que el equipo no llega.
const VENTANA: u32 = 40;
const DETALLES: [f64; 3] = [1.0, 0.75, 0.5];

pub struct Ritmo {
    /// Las veces por segundo que se refresca la pantalla.
    pub hz: f64,
    ultimo: Option<Instant>,
    toca: Option<Instant>,
    mirados: u32,
    lentos: u32,
    nivel: usize,
    /// Desde cuándo va con menos detalle, y cuánto esperar antes de volver a probar con más.
    desde: Option<Instant>,
    espera: Duration,
    /// Lo último fue probar con más.
    subio: bool,
}
impl Default for Ritmo {
    fn default() -> Self {
        Ritmo { hz: 60.0, ultimo: None, toca: None, mirados: 0, lentos: 0, nivel: 0, desde: None, espera: Duration::from_secs(20), subio: false }
    }
}
impl Ritmo {
    /// El de la pantalla de este equipo.
    pub fn nuevo() -> Ritmo {
        Ritmo { hz: hz_de_la_pantalla(), ..Default::default() }
    }
    /// Lo que pasa entre dos dibujos: refrescos enteros de la pantalla, para que vaya parejo. Unos 60 por segundo; 30 si se está en otra ventana.
    fn cada(&self, delante: bool) -> Duration {
        let n = (self.hz / if delante { 60.0 } else { 30.0 }).round().max(1.0);
        Duration::from_secs_f64(n / self.hz)
    }
    /// ¿Toca mover la animación? Cuántos segundos hay que adelantarla.
    pub fn toca(&mut self, ahora: Instant, delante: bool) -> Option<f64> {
        let cada = self.cada(delante);
        let margen = Duration::from_secs_f64(0.5 / self.hz);
        if self.toca.is_some_and(|t| ahora + margen < t && t <= ahora + cada + margen) {
            return None;
        }
        let pasa = self.ultimo.map_or(cada, |u| ahora.saturating_duration_since(u));
        (self.ultimo, self.toca) = (Some(ahora), Some(ahora + cada));
        if delante {
            self.mira(ahora, pasa > cada.mul_f64(1.45));
        }
        Some(pasa.as_secs_f64().min(0.1))
    }
    /// Cuánto falta para el siguiente.
    pub fn falta(&self, ahora: Instant) -> Duration {
        self.toca.map_or(Duration::ZERO, |t| t.saturating_duration_since(ahora))
    }
    /// Ya no se mueve nada.
    pub fn para(&mut self) {
        (self.ultimo, self.toca, self.mirados, self.lentos) = (None, None, 0, 0);
    }
    fn mira(&mut self, ahora: Instant, lento: bool) {
        self.mirados += 1;
        self.lentos += lento as u32;
        if self.mirados < VENTANA {
            return;
        }
        let mal = self.lentos * 10 > self.mirados * 7;
        (self.mirados, self.lentos) = (0, 0);
        if mal && self.nivel + 1 < DETALLES.len() {
            // (si ya se había probado a subir y no pudo, la próxima vez se tarda más en probar)
            if std::mem::take(&mut self.subio) {
                self.espera = (self.espera * 2).min(Duration::from_secs(600));
            }
            self.nivel += 1;
            self.desde = Some(ahora);
        } else if !mal && self.nivel > 0 && self.desde.is_some_and(|d| ahora.saturating_duration_since(d) > self.espera) {
            self.nivel -= 1;
            self.subio = true;
            self.desde = Some(ahora);
        }
    }
    /// El tamaño al que se dibuja mientras se mueve. Quieto, siempre es el entero.
    pub fn detalle(&self) -> f64 {
        DETALLES[self.nivel]
    }
}

/// Cada cuánto se refresca la pantalla principal.
#[cfg(windows)]
pub fn hz_de_la_pantalla() -> f64 {
    use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    let bien = unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut m) }.as_bool();
    // (0 y 1 quieren decir «la que tenga»)
    if bien && m.dmDisplayFrequency >= 24 { (m.dmDisplayFrequency as f64).min(1000.0) } else { 60.0 }
}
#[cfg(not(windows))]
pub fn hz_de_la_pantalla() -> f64 {
    60.0
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Cuántas veces se mueve en un segundo de una pantalla que puede dibujar en cada refresco.
    fn por_segundo(hz: f64, delante: bool) -> usize {
        let (mut r, t0) = (Ritmo { hz, ..Default::default() }, Instant::now());
        (0..hz as u64).filter(|i| r.toca(t0 + Duration::from_secs_f64(*i as f64 / hz), delante).is_some()).count()
    }
    #[test]
    fn unos_sesenta_por_segundo() {
        let v = [60.0, 75.0, 120.0, 143.0, 165.0, 240.0].map(|hz| por_segundo(hz, true));
        assert_eq!(v, [60, 75, 60, 72, 55, 60]);
        assert_eq!([60.0, 143.0].map(|hz| por_segundo(hz, false)), [30, 29]);
    }
    #[test]
    fn la_animacion_no_se_atrasa() {
        let (mut r, t0) = (Ritmo { hz: 143.0, ..Default::default() }, Instant::now());
        let van: f64 = (0..1430).filter_map(|i| r.toca(t0 + Duration::from_secs_f64(i as f64 / 143.0), true)).sum();
        assert!((van - 10.0).abs() < 0.05, "{van}");
        // tras una pausa larga no da un salto
        r.para();
        assert!(r.toca(t0 + Duration::from_secs(99), true).unwrap() < 0.02);
    }
    #[test]
    fn si_no_llega_baja_el_detalle_y_luego_prueba_a_subirlo() {
        let (mut r, mut t) = (Ritmo::default(), Instant::now());
        let mut pasa = |r: &mut Ritmo, n: u32, ms: u64| {
            for _ in 0..n {
                t += Duration::from_millis(ms);
                r.toca(t, true);
            }
        };
        pasa(&mut r, 200, 17);
        assert_eq!(r.detalle(), 1.0);
        pasa(&mut r, 45, 40);
        assert_eq!(r.detalle(), 0.75);
        pasa(&mut r, 400, 40);
        assert_eq!(r.detalle(), 0.5);
        // un tirón suelto no cuenta
        pasa(&mut r, 2500, 17);
        assert_eq!(r.detalle(), 1.0);
        pasa(&mut r, 5, 300);
        pasa(&mut r, 100, 17);
        assert_eq!(r.detalle(), 1.0);
    }
}
