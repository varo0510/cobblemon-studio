//! A veces, al abrirse, la ventana dejaba de atender a los avisos de los otros hilos hasta que se la tocaba. Esto la vigila: si
//! tiene algo que hacer y no lo hace, la despierta, y apunta qué ha funcionado.
use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

#[derive(Default)]
pub struct Pulso {
    /// Veces que se ha dibujado.
    pub pasadas: AtomicU64,
    /// Avisos de otros hilos sin leer.
    pub pendientes: AtomicI64,
    /// Hay algo moviéndose: tendría que dibujarse sin parar.
    pub moviendose: AtomicBool,
}
impl Pulso {
    fn debe(&self) -> bool {
        self.pendientes.load(Relaxed) > 0 || self.moviendose.load(Relaxed)
    }
}

#[cfg(windows)]
pub fn vigila(ctx: egui::Context, p: &Arc<Pulso>, ventana: isize, registro: PathBuf) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{RDW_INTERNALPAINT, RDW_INVALIDATE, RedrawWindow};
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindow};
    let p = Arc::downgrade(p);
    let espera = |ms| std::thread::sleep(Duration::from_millis(ms));
    let hilo = move || {
        let h = HWND(ventana as _);
        loop {
            let Some(q) = p.upgrade() else { return };
            let antes = q.pasadas.load(Relaxed);
            let parada = || q.debe() && q.pasadas.load(Relaxed) == antes;
            espera(800);
            if !unsafe { IsWindow(Some(h)) }.as_bool() {
                return;
            }
            if !parada() || unsafe { IsIconic(h) }.as_bool() {
                continue;
            }
            let (pendientes, pedido) = (q.pendientes.load(Relaxed), ctx.has_requested_repaint());
            ctx.request_repaint();
            espera(250);
            let mut que = "un aviso más";
            if parada() {
                que = "pedirle a Windows que la repinte";
                let _ = unsafe { RedrawWindow(Some(h), None, None, RDW_INVALIDATE | RDW_INTERNALPAINT) };
                espera(250);
                if parada() {
                    que = "nada todavía";
                }
            }
            apunta(&registro, &format!("La ventana se ha parado (dibujada {antes} veces, {pendientes} avisos sin leer, ya pedido: {pedido}). La despierta: {que}."));
        }
    };
    let _ = std::thread::Builder::new().name("pulso".into()).spawn(hilo);
}

/// Una línea en el registro, que no crece sin fin.
fn apunta(p: &std::path::Path, t: &str) {
    let antes = std::fs::read_to_string(p).unwrap_or_default();
    let mut v: Vec<&str> = antes.lines().collect();
    let t = format!("{} {t}", crate::datos::ahora());
    v.push(&t);
    let de = v.len().saturating_sub(50);
    let _ = lector::fuente::escribe(p, (v[de..].join("\n") + "\n").as_bytes());
}
