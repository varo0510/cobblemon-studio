//! Una sola copia abierta a la vez: dos se pisarían las escenas sin avisar.
use std::path::Path;
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetPropW, IsIconic, SW_RESTORE, SetForegroundWindow, SetPropW, ShowWindow};
use windows::core::{BOOL, HSTRING};

/// Mientras exista, nadie más abre la app con estos datos.
pub struct Unica {
    nombre: HSTRING,
    cerrojo: HANDLE,
}
impl Drop for Unica {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.cerrojo) };
    }
}

/// `None`: ya hay otra, y se ha puesto delante.
pub fn pide(datos: &Path) -> Option<Unica> {
    // (una por carpeta de datos: las de prueba no estorban a la buena)
    let huella = datos.to_string_lossy().to_lowercase().bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    let nombre = HSTRING::from(format!("CobblemonStudioFotos-{huella:016x}"));
    let cerrojo = unsafe { CreateMutexW(None, false, &nombre) }.ok()?;
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        let _ = unsafe { CloseHandle(cerrojo) };
        delante(&nombre);
        return None;
    }
    Some(Unica { nombre, cerrojo })
}
impl Unica {
    /// Marca la ventana, para que otra copia sepa cuál poner delante.
    pub fn marca(&self, ventana: isize) {
        let _ = unsafe { SetPropW(HWND(ventana as _), &self.nombre, Some(HANDLE(1 as _))) };
    }
}

fn delante(nombre: &HSTRING) {
    unsafe extern "system" fn mira(h: HWND, p: LPARAM) -> BOOL {
        let nombre = unsafe { &*(p.0 as *const HSTRING) };
        if unsafe { GetPropW(h, nombre) }.is_invalid() {
            return BOOL(1);
        }
        unsafe {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        }
        BOOL(0)
    }
    let _ = unsafe { EnumWindows(Some(mira), LPARAM(nombre as *const HSTRING as isize)) };
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn solo_una_por_carpeta() {
        let (a, b) = (Path::new("C:/unica a"), Path::new("C:/unica b"));
        let una = pide(a).unwrap();
        assert!(pide(a).is_none() && pide(b).is_some());
        drop(una);
        assert!(pide(a).is_some());
    }
}
