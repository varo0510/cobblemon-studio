#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use app::datos::{Datos, NOMBRE};
use app::{App, DeDonde, Ventana};
use eframe::egui::ViewportBuilder;
use eframe::wgpu::DeviceType;
use lector::paquete::Modelos;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

fn main() {
    // (para desarrollar: una copia local de los archivos de Cobblemon y otra carpeta de datos)
    let datos = std::env::var_os("COBBLEMON_FOTOS_DATOS").map_or_else(Datos::del_usuario, |r| Datos { raiz: r.into() });
    let de = std::env::var_os("COBBLEMON_ASSETS").map_or_else(|| DeDonde::Internet(Modelos::nuevo(&datos.raiz)), |c| DeDonde::Carpeta(c.into()));
    let icono = eframe::icon_data::from_png_bytes(include_bytes!("../icono/128x128.png")).unwrap_or_default();
    let registro = datos.raiz.join("registro.txt");
    app::pulso::apunta_fallos(registro.clone());
    let o = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_title(NOMBRE).with_inner_size([1440.0, 900.0]).with_min_inner_size([960.0, 620.0]).with_icon(icono),
        ..Default::default()
    };
    let r = eframe::run_native(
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
                app::pulso::vigila(cc.egui_ctx.clone(), &a.pulso, h.hwnd.get(), registro);
            }
            Ok(Box::new(Ventana(a)))
        }),
    );
    if let Err(e) = r {
        rfd::MessageDialog::new()
            .set_title(NOMBRE)
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("No se puede abrir la ventana. Hace falta una tarjeta gráfica con DirectX 12 o Vulkan y sus controladores al día.\n\n{e}"))
            .show();
    }
}
