//! El aspecto: la foto manda y los mandos son dos franjas finas, teñidas del color del Pokémon. Letra: Bahnschrift, la que trae Windows.
use crate::trazos::TRAZOS;
use eframe::egui::epaint::text::{FontData, FontDefinitions, LayoutJob, TextWrapping, VariationCoords};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Painter, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};
use std::sync::Arc;

pub const PAPEL: Color32 = Color32::from_rgb(244, 241, 234);
pub const TENUE: Color32 = Color32::from_rgb(169, 171, 181);
pub const APAGADO: Color32 = Color32::from_rgb(125, 128, 139);
pub const SOBRE: Color32 = Color32::from_rgb(22, 23, 27);
pub const MAL: Color32 = Color32::from_rgb(255, 141, 122);
pub const OSCURO: Color32 = Color32::from_rgb(15, 16, 20);
pub const CAMPO: Color32 = Color32::from_rgb(32, 33, 39);
pub const HUECO: Color32 = Color32::from_rgba_premultiplied(14, 14, 14, 14);
pub const HUECO2: Color32 = Color32::from_rgba_premultiplied(28, 28, 28, 28);
pub const LINEA: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
pub const R: u8 = 9;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tema {
    pub acento: Color32,
    pub tinte: Color32,
}
impl Default for Tema {
    fn default() -> Self {
        Tema { acento: Color32::from_rgb(242, 181, 107), tinte: Color32::from_rgb(23, 24, 29) }
    }
}
fn hsl(h: f32, s: f32, l: f32) -> Color32 {
    let a = s * l.min(1.0 - l);
    let f = |n: f32| {
        let k = (n + h / 30.0) % 12.0;
        ((l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0).round() as u8
    };
    Color32::from_rgb(f(0.0), f(8.0), f(4.0))
}
impl Tema {
    /// Con el tono del fondo que va a juego con el Pokémon.
    pub fn de([r, g, b]: [u8; 3]) -> Tema {
        let [r, g, b] = [r, g, b].map(|x| x as f32 / 255.0);
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        let d = mx - mn;
        let h = if d == 0.0 {
            220.0
        } else if mx == r {
            (g - b) / d * 60.0
        } else if mx == g {
            (2.0 + (b - r) / d) * 60.0
        } else {
            (4.0 + (r - g) / d) * 60.0
        };
        let s = if mx > 0.0 && d / mx > 0.3 { 1.0 } else { 0.35 };
        let h = (h + 360.0) % 360.0;
        Tema { acento: hsl(h, 0.82 * s, 0.73), tinte: hsl(h, 0.17 * s, 0.105) }
    }
    /// De camino a otro: el cambio de color no da un salto.
    pub fn hacia(self, o: Tema, k: f32) -> Tema {
        let f = |a: Color32, b: Color32| {
            let c = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
            let r = Color32::from_rgb(c(a.r(), b.r()), c(a.g(), b.g()), c(a.b(), b.b()));
            if r == a { b } else { r }
        };
        Tema { acento: f(self.acento, o.acento), tinte: f(self.tinte, o.tinte) }
    }
}

fn familia(n: &str) -> FontFamily {
    FontFamily::Name(n.into())
}
/// Los rótulos, con peso.
pub fn rotulo(t: f32) -> FontId {
    FontId::new(t, familia("rotulo"))
}
pub fn medio(t: f32) -> FontId {
    FontId::new(t, familia("medio"))
}
pub fn fino(t: f32) -> FontId {
    FontId::new(t, familia("fino"))
}
pub fn texto(t: f32) -> FontId {
    FontId::new(t, FontFamily::Proportional)
}

pub fn prepara(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR").map_or_else(|| "C:/Windows".into(), std::path::PathBuf::from).join("Fonts");
    let resto = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    // (si un Windows no las tiene, se queda la de egui: peor, pero se lee)
    let mut pon = |familia: FontFamily, nombre: &str, archivo: &str, peso: Option<f32>| {
        let mut lista = resto.clone();
        if let Ok(b) = std::fs::read(dir.join(archivo)) {
            let mut d = FontData::from_owned(b);
            if let Some(p) = peso {
                d.tweak.coords = VariationCoords::new([(b"wght", p)]);
            }
            f.font_data.insert(nombre.into(), Arc::new(d));
            lista.insert(0, nombre.into());
        }
        f.families.insert(familia, lista);
    };
    pon(FontFamily::Proportional, "segoe", "segoeui.ttf", None);
    pon(familia("rotulo"), "bahn600", "bahnschrift.ttf", Some(600.0));
    pon(familia("medio"), "bahn500", "bahnschrift.ttf", Some(500.0));
    pon(familia("fino"), "bahn300", "bahnschrift.ttf", Some(300.0));
    ctx.set_fonts(f);
    ctx.set_theme(egui::Theme::Dark);
}

/// Los colores de egui (casillas, desplegables, barras), al tema.
pub fn viste(ctx: &egui::Context, t: Tema) {
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.scroll.bar_width = 7.0;
        s.spacing.scroll.floating = true;
        let v = &mut s.visuals;
        v.override_text_color = Some(PAPEL);
        v.panel_fill = t.tinte;
        v.window_fill = CAMPO;
        v.extreme_bg_color = HUECO;
        v.selection.bg_fill = t.acento.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(1.0, t.acento);
        v.text_cursor.stroke = Stroke::new(1.5, t.acento);
        for (w, c) in [(&mut v.widgets.inactive, HUECO), (&mut v.widgets.hovered, HUECO2), (&mut v.widgets.active, HUECO2), (&mut v.widgets.open, HUECO2)] {
            w.bg_fill = c;
            w.weak_bg_fill = c;
            w.bg_stroke = Stroke::NONE;
            w.corner_radius = CornerRadius::same(8);
            w.expansion = 0.0;
        }
    });
}

pub fn dentro(r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(x, y), vec2(w, h))
}
/// Un trozo de la ventana con su propio `Ui`, que no se sale de él.
pub fn caja<T>(ui: &mut Ui, r: Rect, id: &str, f: impl FnOnce(&mut Ui) -> T) -> T {
    ui.scope_builder(egui::UiBuilder::new().max_rect(r).id_salt(id), |ui| {
        ui.set_clip_rect(r.intersect(ui.clip_rect()));
        f(ui)
    })
    .inner
}

pub fn icono(p: &Painter, r: Rect, n: &str, c: Color32, grueso: f32) {
    let Some((_, ls)) = TRAZOS.iter().find(|x| x.0 == n) else { return };
    let k = r.width().min(r.height()) / 22.0;
    let o = r.center() - vec2(11.0, 11.0) * k;
    for l in *ls {
        p.line(l.iter().map(|q| o + vec2(q[0], q[1]) * k).collect(), Stroke::new(grueso * k.max(0.7), c));
    }
}
/// Una línea de texto que, si no cabe, acaba en puntos suspensivos. Da lo que ocupa.
pub fn escribe(p: &Painter, r: Rect, a: Align2, t: &str, f: FontId, c: Color32) -> Rect {
    let mut j = LayoutJob::simple_singleline(t.into(), f, c);
    j.wrap = TextWrapping::truncate_at_width(r.width().max(1.0));
    let g = p.layout_job(j);
    let q = a.align_size_within_rect(g.size(), r);
    p.galley(q.min, g, c);
    q
}
pub fn ancho(ui: &Ui, t: &str, f: FontId) -> f32 {
    ui.painter().layout_no_wrap(t.into(), f, PAPEL).size().x
}

/// Algo que se pulsa, con su nombre para el teclado y los lectores de pantalla. El dibujo, aparte.
pub fn zona(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, nombre: &str, vale: bool, elegido: Option<bool>) -> Response {
    let s = ui.interact(r, ui.scope_id().with(id), if vale { Sense::click() } else { Sense::hover() });
    s.widget_info(|| match elegido {
        Some(e) => WidgetInfo::selected(Role::Button, vale, e, nombre),
        None => WidgetInfo::labeled(Role::Button, vale, nombre),
    });
    if s.has_focus() {
        ui.painter().rect_stroke(r.expand(1.0), CornerRadius::same(R), Stroke::new(2.0, ui.visuals().selection.stroke.color), StrokeKind::Outside);
    }
    if vale && s.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    s
}
/// Un botón con solo su dibujo.
pub fn boton_icono(ui: &Ui, r: Rect, ico: &str, nombre: &str, vale: bool, color: Option<Color32>) -> Response {
    let s = zona(ui, r, ("ico", ico, nombre), nombre, vale, None);
    if s.hovered() && vale {
        ui.painter().rect_filled(r, CornerRadius::same(R), HUECO2);
    }
    let c = if !vale { APAGADO.gamma_multiply(0.5) } else { color.unwrap_or(if s.hovered() { PAPEL } else { TENUE }) };
    icono(ui.painter(), r.shrink(r.width() * 0.21), ico, c, 1.5);
    s.on_hover_text(nombre)
}
/// Uno de los de la ventana (minimizar, maximizar, cerrar): sin redondear y con un trazo fino, como los de Windows. `peligro`: el fondo al pasar por encima.
pub fn boton_ventana(ui: &Ui, r: Rect, ico: &str, nombre: &str, peligro: Option<Color32>) -> Response {
    let s = zona(ui, r, ("ventana", ico), nombre, true, None);
    if s.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(R), peligro.unwrap_or(HUECO2));
    }
    icono(ui.painter(), Rect::from_center_size(r.center(), vec2(15.0, 15.0)), ico, if s.hovered() { PAPEL } else { TENUE }, 1.4);
    s.on_hover_text(nombre)
}
/// Un botón con texto. `fuerte`: el que hace lo importante.
pub fn boton(ui: &Ui, r: Rect, t: &str, vale: bool, fuerte: bool) -> Response {
    let s = zona(ui, r, ("boton", t), t, vale, None);
    let acento = ui.visuals().selection.stroke.color;
    let (fondo, letra) = match (fuerte, s.hovered() && vale) {
        (true, false) => (acento, SOBRE),
        (true, true) => (acento.lerp_to_gamma(Color32::WHITE, 0.15), SOBRE),
        (false, false) => (HUECO, PAPEL),
        (false, true) => (HUECO2, PAPEL),
    };
    let k = if vale { 1.0 } else { 0.35 };
    ui.painter().rect_filled(r, CornerRadius::same(R), fondo.gamma_multiply(k));
    escribe(ui.painter(), r.shrink2(vec2(10.0, 0.0)), Align2::CENTER_CENTER, t, if fuerte { rotulo(15.0) } else { medio(13.5) }, letra.gamma_multiply(k));
    s
}
/// Una opción entre varias.
pub fn opcion(ui: &Ui, r: Rect, t: &str, elegida: bool, vale: bool) -> Response {
    let s = zona(ui, r, ("opcion", t), t, vale, Some(elegida));
    ui.painter().rect_filled(r, CornerRadius::same(R), if elegida || s.hovered() { HUECO2 } else { HUECO });
    if elegida {
        marco(ui, r, 1.5);
    }
    s
}
/// El marco de lo elegido.
pub fn marco(ui: &Ui, r: Rect, g: f32) {
    ui.painter().rect_stroke(r, CornerRadius::same(R), Stroke::new(g, ui.visuals().selection.stroke.color), StrokeKind::Inside);
}

/// Un deslizador con su nombre y su valor. Con las flechas también se mueve.
pub fn desliza(ui: &mut Ui, nombre: &str, v: &mut f64, (min, max): (f64, f64), paso: f64, ver: impl Fn(f64) -> String) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let pista = dentro(r, 0.0, 20.0, r.width(), 20.0);
    let mut s = ui.interact(pista, ui.scope_id().with(("desliza", nombre)), Sense::click_and_drag());
    let x0 = *v;
    let util = pista.shrink2(vec2(8.0, 0.0));
    let mut tocado = false;
    if let Some(p) = s.interact_pointer_pos().filter(|_| s.dragged() || s.clicked()) {
        tocado = true;
        *v = min + (max - min) * ((p.x - util.left()) / util.width()).clamp(0.0, 1.0) as f64;
        *v = (*v / paso).round() * paso;
    }
    if s.has_focus() {
        ui.memory_mut(|m| m.set_focus_lock_filter(s.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() }));
        let d = ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f64 - i.num_presses(egui::Key::ArrowLeft) as f64);
        tocado |= d != 0.0;
        *v += d * paso.max((max - min) / 100.0);
    }
    // (solo si se toca: con el ratón sobre la foto se puede ir más allá, y enseñarlo no debe cambiarlo)
    if tocado {
        *v = v.clamp(min, max);
    }
    if *v != x0 {
        s.mark_changed();
    }
    let valor = *v;
    s.widget_info(|| WidgetInfo::slider(true, valor, nombre));
    let t = ver(valor);
    let w = ancho(ui, &t, texto(13.0));
    let (p, acento) = (ui.painter(), ui.visuals().selection.stroke.color);
    escribe(p, dentro(r, 0.0, 0.0, r.width() - w - 8.0, 18.0), Align2::LEFT_CENTER, nombre, texto(13.0), TENUE);
    escribe(p, dentro(r, r.width() - w - 1.0, 0.0, w + 1.0, 18.0), Align2::RIGHT_CENTER, &t, texto(13.0), PAPEL);
    let x = util.left() + util.width() * ((valor - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let y = pista.center().y;
    p.line_segment([pos2(util.left(), y), pos2(util.right(), y)], Stroke::new(4.0, Color32::from_white_alpha(45)));
    p.line_segment([pos2(util.left(), y), pos2(x, y)], Stroke::new(4.0, acento.gamma_multiply(0.6)));
    p.circle_filled(pos2(x, y), if s.hovered() || s.dragged() { 9.0 } else { 8.0 }, acento);
    if s.has_focus() {
        p.circle_stroke(pos2(x, y), 11.5, Stroke::new(2.0, acento));
    }
    s
}
/// Una casilla.
pub fn marca(ui: &mut Ui, nombre: &str, v: &mut bool) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let mut s = ui.interact(r, ui.scope_id().with(("marca", nombre)), Sense::click());
    if s.clicked() {
        *v = !*v;
        s.mark_changed();
    }
    let x = *v;
    s.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, x, nombre));
    let (p, acento) = (ui.painter(), ui.visuals().selection.stroke.color);
    let c = dentro(r, 1.0, 4.5, 17.0, 17.0);
    p.rect_filled(c, CornerRadius::same(5), if x { acento } else { HUECO2 });
    if x {
        p.line(vec![c.min + vec2(4.0, 9.0), c.min + vec2(7.3, 12.3), c.min + vec2(13.0, 5.2)], Stroke::new(2.2, SOBRE));
    }
    if s.has_focus() {
        p.rect_stroke(c.expand(2.0), CornerRadius::same(6), Stroke::new(2.0, acento), StrokeKind::Outside);
    }
    escribe(p, dentro(r, 28.0, 0.0, r.width() - 28.0, r.height()), Align2::LEFT_CENTER, nombre, texto(13.5), PAPEL);
    s
}
/// Un color, con su nombre. Va y viene como `#rrggbb`.
pub fn color(ui: &mut Ui, nombre: &str, v: &mut String) -> bool {
    let mut c = motor::luz::color(v).map(|x| (x * 255.0).round() as u8);
    ui.horizontal(|ui| {
        let e = ui.label(egui::RichText::new(nombre).font(texto(13.0)).color(TENUE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.color_edit_button_srgb(&mut c).labelled_by(e.id).changed()).inner
    })
    .inner
        && {
            *v = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            true
        }
}
/// Un desplegable. Da el elegido si cambia.
pub fn lista(ui: &mut Ui, nombre: &str, opciones: &[(String, String)], ahora: &str) -> Option<String> {
    let e = ui.label(egui::RichText::new(nombre).font(texto(13.0)).color(TENUE));
    let visto = opciones.iter().find(|o| o.0 == ahora).map_or("", |o| o.1.as_str());
    let mut sale = None;
    egui::ComboBox::from_id_salt(("lista", nombre))
        .width(ui.available_width())
        .selected_text(visto)
        .show_ui(ui, |ui| {
            for (k, n) in opciones {
                if ui.selectable_label(k == ahora, n).clicked() && k != ahora {
                    sale = Some(k.clone());
                }
            }
        })
        .response
        .labelled_by(e.id);
    sale
}
pub fn titulo(ui: &mut Ui, t: &str) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(t).font(rotulo(14.0)).color(PAPEL));
}
pub fn nota(ui: &mut Ui, t: &str) {
    ui.label(egui::RichText::new(t).font(texto(13.0)).color(TENUE));
}

/// Ruedecita de espera.
pub fn espera(ui: &Ui, c: Pos2, r: f32) {
    let t = ui.input(|i| i.time) as f32 * 7.0;
    let arco: Vec<Pos2> = (0..=12).map(|i| t + i as f32 * 0.13).map(|a| c + vec2(a.cos(), a.sin()) * r).collect();
    ui.painter().circle_stroke(c, r, Stroke::new(2.0, LINEA));
    ui.painter().line(arco, Stroke::new(2.0, ui.visuals().selection.stroke.color));
    ui.ctx().request_repaint();
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn el_tono_del_pokemon() {
        let t = Tema::de([82, 61, 44]);
        assert!(t.acento.r() > t.acento.g() && t.acento.g() > t.acento.b() && t.tinte.r() < 40);
        // un gris no tiñe
        let g = Tema::de([80, 80, 82]);
        assert!(g.acento.r().abs_diff(g.acento.b()) < 50);
        let mut x = Tema::default();
        for _ in 0..60 {
            x = x.hacia(t, 0.2);
        }
        assert_eq!(x, t);
    }
}
