#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use app::datos::{Datos, NOMBRE};
use app::{App, DeDonde, Ventana};
use eframe::egui::ViewportBuilder;
use eframe::wgpu::DeviceType;
use lector::paquete::Modelos;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Lo que deja libre la barra de tareas, en puntos: hasta que se abre la ventana, Windows ya lo da con la escala de la pantalla descontada.
fn hueco() -> (f32, f32) {
    use windows::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};
    let mut r = windows::Win32::Foundation::RECT::default();
    let _ = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as _), Default::default()) };
    ((r.right - r.left) as f32, (r.bottom - r.top) as f32)
}

fn main() {
    // (para desarrollar: una copia local de los archivos de Cobblemon y otra carpeta de datos)
    let datos = std::env::var_os("COBBLEMON_FOTOS_DATOS").map_or_else(Datos::del_usuario, |r| Datos { raiz: r.into() });
    let de = std::env::var_os("COBBLEMON_ASSETS").map_or_else(|| DeDonde::Internet(Modelos::nuevo(&datos.raiz)), |c| DeDonde::Carpeta(c.into()));
    let icono = eframe::icon_data::from_png_bytes(include_bytes!("../icono/128x128.png")).unwrap_or_default();
    let Some(unica) = app::unica::pide(&datos.raiz).map(std::rc::Rc::new) else { return };
    let mia = unica.clone();
    let registro = datos.raiz.join("registro.txt");
    app::pulso::apunta_fallos(registro.clone());
    let (w, h, entera) = app::tamano_inicial(hueco());
    // (por defecto reserva la memoria de la tarjeta en bloques enormes, pensados para juegos)
    let mut grafica = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(s) = &mut grafica.wgpu_setup {
        let pide = s.device_descriptor.clone();
        s.device_descriptor = std::sync::Arc::new(move |a| eframe::wgpu::DeviceDescriptor { memory_hints: eframe::wgpu::MemoryHints::MemoryUsage, ..pide(a) });
    }
    let o = eframe::NativeOptions {
        wgpu_options: grafica,
        viewport: ViewportBuilder::default()
            .with_title(NOMBRE)
            .with_inner_size([w, h])
            .with_min_inner_size([960.0, 480.0])
            .with_maximized(entera)
            .with_icon(icono)
            .with_decorations(false),
        // (sin la barra de Windows: la dibuja la app, del color de la escena; los bordes se agarran igual)
        ..Default::default()
    };
    let abre = || {
        eframe::run_native(
            NOMBRE,
            o,
            Box::new(move |cc| {
                let rs = cc.wgpu_render_state.clone().ok_or("sin tarjeta gráfica")?;
                // (la que Windows imita por software no sabe pintar esto: mejor decirlo que enseñar una foto vacía)
                if rs.adapter.get_info().device_type == DeviceType::Cpu {
                    return Err("solo hay una tarjeta gráfica simulada".into());
                }
                let a = App::nueva(&cc.egui_ctx, rs, datos, de);
                if let Ok(RawWindowHandle::Win32(h)) = cc.window_handle().map(|h| h.as_raw()) {
                    mia.marca(h.hwnd.get());
                    app::pulso::vigila(cc.egui_ctx.clone(), &a.pulso, h.hwnd.get(), registro);
                }
                Ok(Box::new(Ventana(a)))
            }),
        )
    };
    // (si la tarjeta se reinicia o algo se rompe, se dice y se ofrece volver: la escena ya está guardada)
    let r = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(abre)) {
        Ok(r) => r,
        Err(_) => {
            drop(unica);
            let t =
                "Algo ha fallado y la app se ha tenido que cerrar. Puede ser la tarjeta gráfica, si se ha reiniciado o actualizado.\n\nTu escena está guardada. ¿La abro otra vez?";
            let si = rfd::MessageDialog::new().set_title(NOMBRE).set_level(rfd::MessageLevel::Error).set_buttons(rfd::MessageButtons::YesNo).set_description(t).show();
            if si == rfd::MessageDialogResult::Yes
                && let Ok(e) = std::env::current_exe()
            {
                let _ = std::process::Command::new(e).spawn();
            }
            return;
        }
    };
    if let Err(e) = r {
        rfd::MessageDialog::new()
            .set_title(NOMBRE)
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("No se puede abrir la ventana. Hace falta una tarjeta gráfica con DirectX 12 o Vulkan y sus controladores al día.\n\n{e}"))
            .show();
    }
}
