//! Lo que se coge con el ratón sobre la foto, además de la cámara: el texto y el logo, las partes del cuerpo y las luces.
use crate::obrero::Para;
use crate::paneles::{bonito_hueso, porc};
use crate::tema::*;
use crate::{Apartado, App};
use eframe::egui::{self, Align2, Color32, CornerRadius, CursorIcon, Event, Key, Rect, ScrollArea, Sense, Stroke, TextEdit, TextureHandle, Ui, pos2, vec2};
use motor::escena::{Escena, Foco, Logo, Texto};
use motor::luz::{ESTILOS, color as a_rgb};
use motor::posa::Toque;
use motor::rotulo::{Caja, LETRAS, cajas, parches};

/// Lo escrito, listo para ponerlo encima de la vista.
#[derive(Default)]
pub struct Rotulos {
    de: Option<(Texto, Option<Logo>, u32, u32)>,
    trozos: Vec<(Rect, TextureHandle)>,
    texto: Option<Caja>,
    logo: Option<Caja>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cual {
    Texto,
    Logo,
}

impl App {
    // ---------------------------------------------------------------- texto y logo
    /// Los mismos píxeles que llevará la foto guardada a este tamaño.
    pub(crate) fn pinta_rotulos(&mut self, ui: &Ui, r: Rect, w: u32, h: u32) {
        let e = self.h.estado();
        let de = (e.texto.clone(), e.logo.clone(), w, h);
        if self.rotulos.de.as_ref() != Some(&de) {
            let trozos = parches(w, h, e).into_iter().map(|p| {
                let q = Rect::from_min_size(pos2(p.x as f32 / w as f32, p.y as f32 / h as f32), vec2(p.imagen.w as f32 / w as f32, p.imagen.h as f32 / h as f32));
                (q, crate::textura(ui.ctx(), "rótulo", &p.imagen))
            });
            let (texto, logo) = cajas(w, h, e);
            self.rotulos = Rotulos { trozos: trozos.collect(), texto, logo, de: Some(de) };
        }
        for (q, t) in &self.rotulos.trozos {
            let q = Rect::from_min_size(r.min + q.min.to_vec2() * r.size(), q.size() * r.size());
            ui.painter().with_clip_rect(r.intersect(ui.clip_rect())).image(t.id(), q, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
    /// El texto o el logo que hay en un punto de la foto (0…1 desde arriba a la izquierda).
    pub(crate) fn rotulo_en(&self, x: f64, y: f64) -> Option<Cual> {
        let en = |c: &Option<Caja>| c.is_some_and(|c| x >= c.x - 0.01 && x <= c.x + c.w + 0.01 && y >= c.y - 0.015 && y <= c.y + c.h + 0.015);
        if en(&self.rotulos.texto) {
            Some(Cual::Texto)
        } else if en(&self.rotulos.logo) {
            Some(Cual::Logo)
        } else {
            None
        }
    }
    pub(crate) fn texto(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let w = ((r.width() - 48.0) / 3.0).min(360.0);
        let x0 = r.center().x - (w * 3.0 + 48.0) / 2.0;
        let col = |n: usize| Rect::from_min_size(pos2(x0 + n as f32 * (w + 24.0), r.top()), vec2(w, r.height()));
        let t = self.h.estado().texto.clone();
        caja(ui, col(0), "escribe", |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            self.campo(ui, "Título", "Nombre, diseño…", &t.titulo, |e, v| e.texto.titulo = v);
            self.campo(ui, "Debajo", "Autor, detalle…", &t.sub, |e, v| e.texto.sub = v);
        });
        caja(ui, col(1), "letra", |ui| {
            let ls: Vec<(String, String)> = LETRAS.iter().map(|l| (l.0.to_string(), l.1.to_string())).collect();
            if let Some(v) = lista(ui, "Letra", &ls, &t.letra) {
                self.h.cambia("letra", None, |e| e.texto.letra = v);
            }
            self.d(ui, "Tamaño del texto", t.tam, (0.3, 2.5), 0.01, porc, |e, v| e.texto.tam = v);
            self.c(ui, "Color del texto", &t.color, |e, v| e.texto.color = v);
        });
        caja(ui, col(2), "logo", |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.set_max_width(w - 10.0);
                let l = self.h.estado().logo.clone();
                if self.llano(ui, if l.is_some() { "Cambiar el logo" } else { "Poner un logo" }, true) {
                    self.obrero.pregunta(Para::Logo, || rfd::FileDialog::new().add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"]).pick_file());
                }
                if let Some(l) = l {
                    let pon = |f: fn(&mut Logo, f64)| {
                        move |e: &mut Escena, v: f64| {
                            if let Some(l) = &mut e.logo {
                                f(l, v)
                            }
                        }
                    };
                    self.d(ui, "Tamaño del logo", l.tam, (0.04, 0.6), 0.01, porc, pon(|l, v| l.tam = v));
                    self.d(ui, "Opacidad", l.op, (0.1, 1.0), 0.01, porc, pon(|l, v| l.op = v));
                    if self.llano(ui, "Quitar el logo", true) {
                        self.h.cambia("quitar el logo", None, |e| e.logo = None);
                    }
                }
                nota(ui, "El texto y el logo se arrastran sobre la foto.");
            });
        });
    }
    fn campo(&mut self, ui: &mut Ui, n: &'static str, pista: &str, ahora: &str, pon: impl FnOnce(&mut Escena, String)) {
        let l = ui.label(egui::RichText::new(n).font(texto(13.0)).color(TENUE));
        let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        ui.painter().rect_filled(q, CornerRadius::same(R), HUECO);
        let mut v = ahora.to_string();
        let campo = TextEdit::singleline(&mut v).frame(egui::Frame::NONE).margin(0).font(medio(15.0)).hint_text(pista).char_limit(60).desired_width(q.width());
        let e = ui.put(q.shrink2(vec2(12.0, 8.0)), campo).labelled_by(l.id);
        if e.has_focus() {
            marco(ui, q, 2.0);
        }
        if e.changed() {
            self.h.cambia("texto", Some(n), |e| pon(e, v));
        }
        if e.lost_focus() {
            self.h.suelta();
        }
    }
    pub fn pon_logo(&mut self, p: &std::path::Path) {
        match self.datos.suma_a("logos", p) {
            Ok(imagen) => {
                self.h.cambia("poner un logo", None, |e| {
                    let antes = e.logo.take();
                    e.logo = Some(antes.map_or(Logo { imagen: imagen.clone(), x: 0.88, y: 0.1, tam: 0.16, op: 1.0 }, |l| Logo { imagen, ..l }));
                });
            }
            Err(e) => self.avisa(format!("No se pudo usar esa imagen: {e}."), true),
        }
    }

    // ---------------------------------------------------------------- partes del cuerpo
    pub(crate) fn en_pose(&self) -> bool {
        self.abierto == Some(Apartado::Pose)
    }
    /// La parte que toca girar al tocar ahí. Con «Parte mayor» elegida, manda sobre lo que tenga dentro.
    pub(crate) fn parte_de(&self, t: &Toque) -> Option<(u32, usize)> {
        let f = self.figuras.iter().find(|f| f.actor.id == t.actor)?;
        let h = f.parte(t.hueso);
        let m = &f.skin.modelo;
        let mayor = self.parte.filter(|p| self.parte_fija && p.0 == t.actor && p.1 < m.huesos.len() && m.dentro(h, p.1));
        Some(mayor.unwrap_or((t.actor, h)))
    }
    pub(crate) fn elige_parte(&mut self, p: (u32, usize), fija: bool) {
        let n = self.figuras.iter().find(|f| f.actor.id == p.0).map(|f| f.skin.modelo.huesos[p.1].nombre.clone());
        (self.parte, self.parte_fija, self.hueso) = (Some(p), fija, n.unwrap_or_default());
        self.h.anota(|e| e.elegido = Some(p.0));
    }
    /// Ilumina la parte señalada. Solo en pantalla.
    pub(crate) fn senala(&mut self, p: Option<(u32, usize)>) {
        if self.motor.luce != p {
            self.motor.luce = p;
            self.falta_pintar = true;
        }
    }
    /// Qué parte es, y qué se puede hacer con ella.
    pub(crate) fn pinta_parte(&mut self, ui: &Ui, r: Rect) {
        let figura = |fs: &[motor::posa::Figura], p: (u32, usize)| fs.iter().position(|f| f.actor.id == p.0 && p.1 < f.skin.modelo.huesos.len());
        if self.parte.is_some_and(|p| figura(&self.figuras, p).is_none()) {
            self.parte = None;
        }
        if !self.en_pose() || self.figuras.is_empty() || self.poniendo.is_some() {
            return;
        }
        let p = self.motor.luce.or(self.parte);
        let Some((p, i)) = p.and_then(|p| Some((p, figura(&self.figuras, p)?))) else {
            return letrero(ui, r, "Arrastra una parte del cuerpo para girarla", 0.0);
        };
        let f = &self.figuras[i];
        let h = &f.skin.modelo.huesos[p.1];
        let (n, hueso, padre) = (bonito_hueso(&h.nombre), h.nombre.clone(), h.padre);
        let girada = f.actor.pose.contains_key(&hueso);
        let suya = self.parte == Some(p);
        let bs = if suya { 224.0 } else { 0.0 };
        letrero(ui, r, &n, bs);
        if !suya {
            return;
        }
        let x = r.center().x + (ancho(ui, &n, medio(13.5)) + 32.0 + bs) / 2.0 - bs;
        let b = |k: f32| Rect::from_min_size(pos2(x + k * 109.0, r.bottom() - 50.0), vec2(104.0, 28.0));
        if boton(ui, b(0.0), "Parte mayor", padre.is_some(), false).clicked()
            && let Some(m) = padre
        {
            self.elige_parte((p.0, m), true);
        }
        if boton(ui, b(1.0), "Como estaba", girada, false).clicked() {
            self.h.cambia(&format!("dejar {} como estaba", n.to_lowercase()), None, |e| {
                if let Some(a) = e.actores.iter_mut().find(|a| a.id == p.0) {
                    a.pose.remove(&hueso);
                }
            });
        }
    }

    // ---------------------------------------------------------------- luces
    /// El sol y el contraluz, para arrastrarlos. En el centro vienen de la cámara; hacia el borde, de lado; más allá, por detrás.
    pub(crate) fn pinta_luces(&mut self, ui: &Ui, r: Rect) {
        if self.abierto != Some(Apartado::Luz) || self.figuras.is_empty() {
            return;
        }
        type De = fn(&mut Escena) -> &mut Foco;
        let sol: De = |e| &mut e.luz.sol;
        let contra: De = |e| &mut e.luz.contra;
        let lado = r.width().min(r.height()) as f64;
        for (n, paso, de) in [("Sol", "mover el sol", sol), ("Contraluz", "mover el contraluz", contra)] {
            let mut e = self.h.estado().clone();
            let est = ESTILOS.iter().find(|x| x.id == e.luz.estilo).unwrap_or(&ESTILOS[0]);
            let suyo = if n == "Sol" { &est.sol } else { &est.contra };
            // (sujetas a la escena, se pasan a los ejes de la cámara)
            let gira = e.luz.fija.zip(e.camara).map_or(0.0, |(f, c)| (c.giro - f).to_radians());
            let f = de(&mut e).clone();
            if f.i.unwrap_or(suyo.0) <= 0.0 {
                continue;
            }
            let d = alrededor(f.dir.unwrap_or(suyo.2), gira);
            let (x, y) = a_pantalla(d);
            let c = r.center() + vec2((x * lado) as f32, (y * lado) as f32);
            let s = ui.interact(Rect::from_center_size(c, vec2(38.0, 38.0)), ui.scope_id().with(("luz", n)), Sense::click_and_drag());
            s.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{n}. Arrástralo, o muévelo con las flechas")));
            let mut a = None;
            if s.dragged()
                && let Some(p) = s.interact_pointer_pos()
            {
                a = Some((((p.x - r.center().x) as f64) / lado, ((p.y - r.center().y) as f64) / lado));
            }
            if s.has_focus() {
                ui.memory_mut(|m| m.set_focus_lock_filter(s.id, egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() }));
                let k = |k: Key| ui.input(|i| i.events.iter().filter(|e| matches!(e, Event::Key { key, pressed: true, .. } if *key == k)).count()) as f64;
                let m = (k(Key::ArrowRight) - k(Key::ArrowLeft), k(Key::ArrowDown) - k(Key::ArrowUp));
                if m != (0.0, 0.0) {
                    a = Some((x + m.0 * 0.02, y + m.1 * 0.02));
                }
            }
            if let Some((x, y)) = a {
                self.h.cambia(paso, Some(paso), |e| de(e).dir = Some(alrededor(a_direccion(x, y), -gira)));
            }
            if s.drag_stopped() {
                self.h.suelta();
            }
            if s.hovered() || s.dragged() {
                ui.ctx().set_cursor_icon(if s.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
            }
            let tinta = a_rgb(f.color.as_deref().unwrap_or(suyo.1)).map(|v| (v * 255.0) as u8);
            let tinta = Color32::from_rgb(tinta[0], tinta[1], tinta[2]);
            let detras = d[2] > 0.0;
            let p = ui.painter();
            p.circle_filled(c, 18.0, OSCURO.gamma_multiply(if detras { 0.55 } else { 0.8 }));
            p.circle_stroke(c, 18.0, Stroke::new(if s.has_focus() { 3.0 } else { 1.5 }, if detras { tinta.gamma_multiply(0.5) } else { tinta }));
            icono(p, Rect::from_center_size(c, vec2(22.0, 22.0)), "luz", tinta, 1.5);
            let w = ancho(ui, n, medio(12.5)) + 14.0;
            let q = Rect::from_center_size(c + vec2(0.0, 31.0), vec2(w, 20.0));
            p.rect_filled(q, CornerRadius::same(10), OSCURO.gamma_multiply(0.7));
            escribe(p, q, Align2::CENTER_CENTER, n, medio(12.5), PAPEL);
        }
    }
}

/// Unas palabras abajo, en el centro de la foto. `mas`: el sitio que necesitan sus botones.
fn letrero(ui: &Ui, r: Rect, t: &str, mas: f32) {
    let w = ancho(ui, t, medio(13.5)) + 32.0 + mas;
    let b = Rect::from_center_size(pos2(r.center().x, r.bottom() - 36.0), vec2(w, 36.0));
    ui.painter().rect_filled(b, CornerRadius::same(18), OSCURO.gamma_multiply(0.8));
    escribe(ui.painter(), dentro(b, 16.0, 0.0, w - mas - 30.0, 36.0), Align2::LEFT_CENTER, t, medio(13.5), PAPEL);
}

const TOPE: f64 = 160.0 * std::f64::consts::PI / 180.0;
const RADIO: f64 = 0.46;
/// Una dirección, girada alrededor de la vertical.
fn alrededor([x, y, z]: [f64; 3], g: f64) -> [f64; 3] {
    [x * g.cos() - z * g.sin(), y, x * g.sin() + z * g.cos()]
}
/// (La raíz las aparta del centro: no tapan la cara.)
fn a_pantalla(d: [f64; 3]) -> (f64, f64) {
    let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
    let t = (-d[2] / n).clamp(-1.0, 1.0).acos().min(TOPE);
    let (f, r) = (d[1].atan2(d[0]), (t / TOPE).sqrt() * RADIO);
    (f.cos() * r, -f.sin() * r)
}
fn a_direccion(x: f64, y: f64) -> [f64; 3] {
    let (t, f) = ((x.hypot(y) / RADIO).powi(2).min(1.0) * TOPE, (-y).atan2(x));
    [t.sin() * f.cos(), t.sin() * f.sin(), -t.cos()].map(|v| (v * 1e4).round() / 1e4)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn las_luces_van_y_vuelven() {
        for d in [[-0.9, 1.15, -0.8], [0.5, 0.7, 1.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0f64]] {
            let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let (x, y) = a_pantalla(alrededor(d, 0.7));
            let v = alrededor(a_direccion(x, y), -0.7);
            assert!((0..3).all(|k| (v[k] - d[k] / n).abs() < 1e-3), "{d:?} {v:?}");
        }
        assert!(a_pantalla([-1.0, 1.0, -1.0]).0 < 0.0 && a_pantalla([-1.0, 1.0, -1.0]).1 < 0.0);
    }
}
