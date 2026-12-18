//! La hora del equipo, sin más piezas: Windows la da con una llamada.
#[repr(C)]
#[derive(Default)]
struct SystemTime {
    ano: u16,
    mes: u16,
    _semana: u16,
    dia: u16,
    hora: u16,
    minuto: u16,
    segundo: u16,
    _mili: u16,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn FileTimeToSystemTime(f: *const u64, s: *mut SystemTime) -> i32;
    fn SystemTimeToTzSpecificLocalTime(z: *const core::ffi::c_void, u: *const SystemTime, l: *mut SystemTime) -> i32;
}

/// Días desde 1970 de una fecha.
fn dias(a: i64, m: i64, d: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let ya = a.rem_euclid(400);
    let dy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146097 + ya * 365 + ya / 4 - ya / 100 + dy - 719468
}
/// Segundos desde 1970 → (día, hora, minuto) en la hora del equipo.
pub fn local(seg: u64) -> (i64, u32, u32) {
    let f = (seg + 11_644_473_600) * 10_000_000;
    let (mut u, mut l) = (SystemTime::default(), SystemTime::default());
    // Las dos solo leen y escriben en estas variables, que viven hasta después de la llamada.
    let bien = unsafe { FileTimeToSystemTime(&f, &mut u) != 0 && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &u, &mut l) != 0 };
    let t = if bien { l } else { u };
    (dias(t.ano as i64, t.mes as i64, t.dia as i64), t.hora as u32, t.minuto as u32)
}
/// `18 dic`
pub fn fecha(dia: i64) -> String {
    let (mut a, mut r) = (1970, dia);
    loop {
        let n = dias(a + 1, 1, 1) - dias(a, 1, 1);
        if r < n {
            break;
        }
        r -= n;
        a += 1;
    }
    let m = (1..=12).rev().find(|m| dias(a, *m, 1) - dias(a, 1, 1) <= r).unwrap_or(1);
    let d = r - (dias(a, m, 1) - dias(a, 1, 1)) + 1;
    format!("{d} {}", ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"][m as usize - 1])
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn fechas() {
        assert_eq!((dias(1970, 1, 1), dias(2026, 12, 18), dias(2024, 2, 29)), (0, 20805, 19782));
        assert_eq!((fecha(20805), fecha(19782), fecha(0)), ("18 dic".into(), "29 feb".into(), "1 ene".into()));
        let (d, h, m) = local(1_797_638_400); // (la hora exacta depende del equipo: el día, de uno arriba o abajo)
        assert!((20804..=20807).contains(&d) && h < 24 && m < 60);
    }
}
