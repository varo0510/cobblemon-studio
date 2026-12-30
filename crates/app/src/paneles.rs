//! Lo que se ve: la foto, casi a pantalla completa, y alrededor dos franjas de mandos.
use crate::graba::Mov;
use crate::manos::Cual;
use crate::nombres::FILTROS;
use crate::obrero::Para;
use crate::poses::{BORDE, FORMAS, con_mayuscula, legible};
use crate::tema::*;
use crate::{Apartado, App, Arrastre, Icono, Item, LIMITES, Lado, Que, TAMANOS, nombre_carpeta, textura};
use eframe::egui::{self, Align2, Color32, CornerRadius, CursorIcon, Key, PointerButton, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2};
use glam::DVec3;
use motor::escena::{Escena, Foco, TipoFondo};
use motor::luz::ESTILOS;
use std::time::{Duration, Instant};

const ARRIBA: f32 = 54.0;
const BARRA: f32 = 60.0;
const ANCHO_LADO: f32 = 292.0;
const APARTADOS: [(Apartado, &str, &str); 6] = [
    (Apartado::Pokemon, "Pokémon", "pokemon"),
    (Apartado::Pose, "Pose", "pose"),
    (Apartado::Luz, "Luz", "luz"),
    (Apartado::Fondo, "Fondo", "fondo"),
    (Apartado::Camara, "Cámara", "camara"),
    (Apartado::Texto, "Texto", "texto"),
];

fn grados(v: f64) -> String {
    format!("{}°", v.round())
}
pub fn porc(v: f64) -> String {
    format!("{} %", (v * 100.0).round())
}
fn dos(v: f64) -> String {
    format!("{v:.2}").replace('.', ",")
}

impl App {
    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.recibe(&ctx);
        self.h.cogido = ctx.input(|i| i.pointer.any_down());
        self.vuelve(&ctx);
        viste(&ctx, self.tema);
        self.teclado(&ctx);
        self.sueltan(&ctx);
        let r = ui.max_rect();
        ui.painter().rect_filled(r, 0, self.tema.tinte);
        // en ventanas bajas, las miniaturas encogen: la foto manda
        let alto = if r.height() < 720.0 {
            146.0
        } else if r.height() >= 1200.0 {
            232.0
        } else {
            176.0
        };
        let bandeja = if self.abierto.is_some() { alto + 10.0 } else { 0.0 };
        // (lo abierto se decide aquí: si un botón lo cambia a mitad de cuadro, vale para el siguiente)
        let (abierto, panel) = (self.abierto, self.lado);
        let lado = if panel.is_some() { ANCHO_LADO } else { 0.0 };
        let centro = Rect::from_min_max(pos2(r.left(), r.top() + ARRIBA), pos2(r.right(), r.bottom() - BARRA - bandeja));
        caja(ui, dentro(r, 0.0, 0.0, r.width(), ARRIBA), "arriba", |ui| self.arriba(ui));
        let foto = Rect::from_min_max(centro.min + vec2(14.0, 0.0), pos2(centro.right() - 14.0 - lado, centro.bottom()));
        caja(ui, foto, "foto", |ui| self.foto(ui));
        if let Some(l) = panel {
            let q = Rect::from_min_max(pos2(centro.right() - lado, centro.top()), pos2(centro.right() - 12.0, centro.bottom()));
            caja(ui, q, "lado", |ui| {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.set_max_width(q.width() - 10.0);
                    match l {
                        Lado::Ajustes => self.ajustes(ui),
                        Lado::Guardar => self.guardar(ui),
                        Lado::Escenas => self.escenas(ui),
                    }
                    ui.add_space(12.0);
                });
            });
        }
        if let Some(a) = abierto {
            let q = Rect::from_min_max(pos2(r.left() + 14.0, centro.bottom() + 10.0), pos2(r.right() - 14.0, r.bottom() - BARRA));
            let vale = self.guardar.va.is_none();
            caja(ui, q, "bandeja", |ui| {
                ui.add_enabled_ui(vale, |ui| match a {
                    Apartado::Pokemon => self.pokemon(ui),
                    Apartado::Texto => self.texto(ui),
                    _ => self.tira(ui, a),
                });
            });
        }
        caja(ui, dentro(r, 0.0, r.height() - BARRA, r.width(), BARRA), "barra", |ui| self.barra(ui));
        self.pinta_avisos(ui, foto.center().x);
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            ui.painter().rect_filled(r, 0, self.tema.tinte.gamma_multiply(0.86));
            ui.painter().rect_stroke(r, 0, Stroke::new(3.0, self.tema.acento), StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "Suelta aquí tu modelo, tu carpeta o tu fondo", rotulo(26.0), PAPEL);
        }
        caja(ui, r, "bordes", |ui| self.bordes(ui));
        self.pide_tira(&ctx);
        self.autoguarda(&ctx, false);
    }

    // ---------------------------------------------------------------- teclado y archivos que se sueltan
    fn teclado(&mut self, ctx: &egui::Context) {
        if self.guardar.va.is_some() {
            return;
        }
        let escribe = ctx.text_edit_focused();
        let k = |k: Key| ctx.input(|i| i.key_pressed(k));
        let (ctrl, may) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        if ctrl && !escribe {
            if k(Key::Z) && !may {
                self.h.deshaz();
            } else if k(Key::Y) || k(Key::Z) {
                self.h.rehaz();
            }
            return;
        }
        if escribe {
            return;
        }
        // (con un desplegable abierto, Escape lo cierra a él)
        if k(Key::Escape) && !egui::Popup::is_any_open(ctx) {
            if self.lado.is_some() { self.lado = None } else { self.abierto = None }
        }
        if k(Key::Delete)
            && let Some(id) = self.elegido().map(|a| a.id)
        {
            self.quita(id);
        }
        if k(Key::F) {
            self.encuadra();
        }
        // (con un botón señalado, el espacio es suyo; en un deslizador, las flechas lo mueven a él)
        let foco = ctx.memory(|m| m.focused()).is_some_and(|f| f != egui::Id::unique("foto"));
        if foco {
            return;
        }
        if k(Key::Space) {
            self.reproduce();
        }
        let (g, e) = (k(Key::ArrowLeft) as i32 - k(Key::ArrowRight) as i32, k(Key::ArrowUp) as i32 - k(Key::ArrowDown) as i32);
        if (g, e) != (0, 0) {
            self.camara("girar la cámara", Some("flechas"), |c| (c.giro, c.elev) = (c.giro + g as f64 * 5.0, (c.elev + e as f64 * 4.0).clamp(-40.0, 89.0)));
        }
        let z = (k(Key::Plus) || k(Key::Equals)) as i32 - k(Key::Minus) as i32;
        if z != 0 {
            self.camara("acercar", Some("rueda"), |c| c.dist *= if z > 0 { 0.92 } else { 1.08 });
        }
    }
    fn sueltan(&mut self, ctx: &egui::Context) {
        let v: Vec<std::path::PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if v.is_empty() || self.guardar.va.is_some() {
            return;
        }
        let es = |p: &std::path::PathBuf, f: &str| p.to_string_lossy().to_lowercase().ends_with(f);
        if let Some(p) = v.iter().find(|p| es(p, ".geo.json") || es(p, ".bbmodel")) {
            self.abre_modelo(p);
        } else if let Some(p) = v.iter().find(|p| p.is_dir()) {
            if self.abre_carpeta(p) {
                self.abierto = Some(Apartado::Pokemon);
            }
        } else if v.iter().any(|p| [".png", ".jpg", ".jpeg", ".webp"].iter().any(|x| es(p, x))) {
            // (todas van a «Mis fondos»; se ve la última)
            v.iter().filter(|p| [".png", ".jpg", ".jpeg", ".webp"].iter().any(|x| es(p, x))).for_each(|p| self.suma_fondo(p));
            self.abierto = Some(Apartado::Fondo);
        } else {
            self.avisa("Eso no se puede poner en escena: vale un modelo (.bbmodel o .geo.json), una carpeta de skins o una imagen para el fondo.", true);
        }
    }

    // ---------------------------------------------------------------- arriba
    fn arriba(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let ctx = ui.ctx().clone();
        // es la barra de la ventana: lo que queda libre la arrastra, y dos clics la agrandan o la devuelven
        let entera = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        // (sin coger el foco: si no, se quedaría con el espacio y las flechas)
        let mueve = ui.interact(r, ui.scope_id().with("mover"), Sense::CLICK | Sense::DRAG);
        if mueve.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        } else if mueve.double_clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!entera));
        }
        let libre = self.guardar.va.is_none();
        let (d, h) = (self.h.deshara().map(str::to_string), self.h.rehara().map(str::to_string));
        // el logo, y el nombre si hay sitio
        let logo = self.logo.get_or_insert_with(|| {
            let i = lector::fuente::Imagen::lee(include_bytes!("../icono/barra.png")).unwrap_or(lector::fuente::Imagen { w: 1, h: 1, rgba: vec![0; 4] });
            textura(&ctx, "logo", &i)
        });
        egui::Image::new(&*logo).paint_at(ui, dentro(r, 17.0, 16.0, 22.0, 22.0));
        let mut x = 52.0;
        if r.width() >= 1180.0 {
            let t = escribe(ui.painter(), dentro(r, 47.0, 8.0, 160.0, 38.0), Align2::LEFT_CENTER, crate::datos::NOMBRE, medio(14.0), TENUE);
            ui.interact(t, ui.scope_id().with("nombre_app"), Sense::hover()).widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, crate::datos::NOMBRE));
            ui.painter().line_segment([pos2(t.right() + 14.0, r.top() + 17.0), pos2(t.right() + 14.0, r.top() + 37.0)], Stroke::new(1.0, LINEA));
            x = t.right() + 22.0 - r.left();
        }
        let b = |k: f32| dentro(r, x + k, 8.0, 38.0, 38.0);
        if boton_icono(ui, b(0.0), "deshacer", "Deshacer", libre && d.is_some(), None).on_hover_text(d.map_or("Nada que deshacer".into(), |d| format!("{d} (Ctrl+Z)"))).clicked() {
            self.h.deshaz();
        }
        if boton_icono(ui, b(42.0), "rehacer", "Rehacer", libre && h.is_some(), None).on_hover_text(h.map_or("Nada que rehacer".into(), |d| format!("{d} (Ctrl+Y)"))).clicked() {
            self.h.rehaz();
        }
        // quién sale: pulsándolo, «Mis escenas»
        let (n, f) = self.elegido().map_or(("Mis escenas".into(), String::new()), |a| {
            let q = self.ficha(&a.fuente);
            (q.nombre, q.forma)
        });
        let otros = self.h.estado().actores.len().saturating_sub(1);
        let mas = [f, if otros > 0 { format!("y {otros} más") } else { String::new() }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
        let (w1, w2) = (ancho(ui, &n, rotulo(17.0)), ancho(ui, &mas, medio(15.0)));
        let w = (w1 + w2 + 52.0).min(r.width() * 0.46);
        let q = Rect::from_center_size(r.center(), vec2(w, 38.0));
        let s = zona(ui, q, "nombre", &format!("{}. Mis escenas", format!("{n} {mas}").trim()), libre, Some(self.lado == Some(Lado::Escenas)));
        if s.hovered() || self.lado == Some(Lado::Escenas) {
            ui.painter().rect_filled(q, CornerRadius::same(R), HUECO2);
        }
        let p = ui.painter();
        let t = escribe(p, dentro(q, 14.0, 0.0, w - 44.0, 38.0), Align2::LEFT_CENTER, &n, rotulo(17.0), PAPEL);
        escribe(p, Rect::from_min_max(pos2(t.right() + 7.0, q.top() + 1.0), pos2(q.right() - 26.0, q.bottom())), Align2::LEFT_CENTER, &mas, medio(15.0), TENUE);
        let c = pos2(q.right() - 16.0, q.center().y);
        p.line(vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.5), c + vec2(4.0, -2.0)], Stroke::new(1.6, TENUE));
        if s.on_hover_text("Mis escenas").clicked() {
            self.lado = if self.lado == Some(Lado::Escenas) { None } else { Some(Lado::Escenas) };
            self.lista = self.datos.escenas();
        }
        // los de la ventana, como los de Windows; cerrar se pone rojo
        let v = |k: f32| dentro(r, r.width() - 150.0 + k * 46.0, 8.0, 46.0, 38.0);
        let rojo = Color32::from_rgb(196, 43, 28);
        if boton_ventana(ui, v(0.0), "minimiza", "Minimizar", None).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        let (ico, n) = if entera { ("restaura", "Restaurar") } else { ("maximiza", "Maximizar") };
        if boton_ventana(ui, v(1.0), ico, n, None).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!entera));
        }
        if boton_ventana(ui, v(2.0), "quita", "Cerrar", Some(rojo)).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let g = dentro(r, r.width() - 264.0, 8.0, 100.0, 38.0);
        if boton(ui, g, "Guardar", !self.figuras.is_empty(), true).clicked() {
            self.lado = if self.lado == Some(Lado::Guardar) { None } else { Some(Lado::Guardar) };
        }
    }
    /// Los bordes de la ventana, que sin la barra de Windows se agarran aquí. Encima de todo.
    fn bordes(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)) {
            return;
        }
        let r = ui.max_rect();
        ui.painter().rect_stroke(r, 0, Stroke::new(1.0, LINEA), StrokeKind::Inside);
        use egui::viewport::ResizeDirection as D;
        let (g, e) = (5.0, 14.0);
        let zonas = [
            (D::NorthWest, Rect::from_min_size(r.left_top(), vec2(e, e)), CursorIcon::ResizeNorthWest),
            (D::NorthEast, Rect::from_min_size(r.right_top() - vec2(e, 0.0), vec2(e, e)), CursorIcon::ResizeNorthEast),
            (D::SouthWest, Rect::from_min_size(r.left_bottom() - vec2(0.0, e), vec2(e, e)), CursorIcon::ResizeSouthWest),
            (D::SouthEast, Rect::from_min_size(r.right_bottom() - vec2(e, e), vec2(e, e)), CursorIcon::ResizeSouthEast),
            (D::North, Rect::from_min_max(r.left_top(), pos2(r.right(), r.top() + g)), CursorIcon::ResizeVertical),
            (D::South, Rect::from_min_max(pos2(r.left(), r.bottom() - g), r.right_bottom()), CursorIcon::ResizeVertical),
            (D::West, Rect::from_min_max(r.left_top(), pos2(r.left() + g, r.bottom())), CursorIcon::ResizeHorizontal),
            (D::East, Rect::from_min_max(pos2(r.right() - g, r.top()), r.right_bottom()), CursorIcon::ResizeHorizontal),
        ];
        for (k, (d, q, c)) in zonas.into_iter().enumerate() {
            let s = ui.interact(q, ui.scope_id().with(("borde", k)), Sense::DRAG);
            if s.hovered() || s.dragged() {
                ctx.set_cursor_icon(c);
            }
            if s.drag_started_by(PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d));
            }
        }
    }

    // ---------------------------------------------------------------- la foto
    fn foto(&mut self, ui: &mut Ui) {
        let z = ui.max_rect();
        let mut r = z;
        if let Some(f) = self.h.estado().forma {
            let w = z.width().min(z.height() * f as f32);
            r = Rect::from_center_size(z.center(), vec2(w, w / f as f32));
        }
        let ppp = ui.ctx().pixels_per_point();
        let r = Rect::from_min_size((r.min * ppp).round() / ppp, r.size()); // (a píxel entero: si no, se ve borrosa)
        let (w, h) = ((r.width() * ppp).round().max(1.0) as u32, (r.height() * ppp).round().max(1.0) as u32);
        let s = ui.interact(r, egui::Id::unique("foto"), Sense::click_and_drag());
        s.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Image, true, "La foto. Flechas para girar la cámara, más y menos para acercar, F para encuadrar, espacio para parar o animar")
        });
        self.raton(ui, r, &s);
        let t = self.pinta_vista(ui.ctx(), w, h);
        let p = ui.painter();
        if self.h.estado().fondo.tipo == TipoFondo::Transparente {
            p.rect_filled(r, CornerRadius::same(12), Color32::from_rgb(43, 45, 52));
            let l = 11.0;
            for y in 0..(r.height() / l).ceil() as i32 {
                for x in (y % 2..(r.width() / l).ceil() as i32).step_by(2) {
                    let q = Rect::from_min_size(r.min + vec2(x as f32, y as f32) * l, vec2(l, l)).intersect(r);
                    // (las esquinas son redondas)
                    if [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()].iter().all(|e| !q.contains(*e)) {
                        p.rect_filled(q, 0, Color32::from_rgb(52, 54, 62));
                    }
                }
            }
        }
        if let Some(t) = t {
            p.add(egui::epaint::RectShape::filled(r, CornerRadius::same(12), Color32::WHITE).with_texture(t, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))));
        }
        self.pinta_rotulos(ui, r, w, h);
        let p = ui.painter();
        self.con_raton &= s.has_focus();
        if s.has_focus() && !self.con_raton {
            p.rect_stroke(r, CornerRadius::same(12), Stroke::new(2.0, self.tema.acento), StrokeKind::Inside);
        }
        if let Some(v) = self.bajando.filter(|_| !self.hay_modelos) {
            p.text(r.center() - vec2(0.0, 22.0), Align2::CENTER_CENTER, "Bajando los modelos de Cobblemon", rotulo(20.0), PAPEL);
            p.text(r.center() + vec2(0.0, 38.0), Align2::CENTER_CENTER, "Solo la primera vez, y cuando Cobblemon los cambie", texto(14.0), TENUE);
            let b = Rect::from_center_size(r.center() + vec2(0.0, 10.0), vec2(260.0, 6.0));
            p.rect_filled(b, CornerRadius::same(3), HUECO2);
            p.rect_filled(dentro(b, 0.0, 0.0, b.width() * v, 6.0), CornerRadius::same(3), self.tema.acento);
        } else if self.h.estado().actores.is_empty() && self.poniendo.is_none() {
            p.text(r.center(), Align2::CENTER_CENTER, "Elige un Pokémon para empezar", rotulo(20.0), PAPEL.gamma_multiply(0.7));
        }
        if !self.figuras.is_empty() && self.guardar.va.is_none() {
            let va = self.h.estado().actores.iter().any(|a| a.animado);
            let b = Rect::from_min_size(pos2(r.left() + 14.0, r.bottom() - 54.0), vec2(40.0, 40.0));
            p.circle_filled(b.center(), 20.0, OSCURO.gamma_multiply(0.75));
            if boton_icono(ui, b, if va { "para" } else { "anda" }, if va { "Parar" } else { "Animar" }, true, Some(PAPEL)).clicked() {
                self.reproduce();
            }
        }
        if self.guardar.va.is_none() {
            self.pinta_parte(ui, r);
            self.pinta_luces(ui, r);
        }
        if let Some(q) = self.poniendo.as_ref().filter(|q| self.hay_modelos && q.desde.elapsed() > Duration::from_millis(180)) {
            let t = format!("Trayendo a {}", self.ficha(&q.clave.0).entero());
            let w = ancho(ui, &t, medio(13.5)) + 54.0;
            let b = Rect::from_center_size(pos2(r.center().x, r.bottom() - 36.0), vec2(w, 36.0));
            ui.painter().rect_filled(b, CornerRadius::same(18), OSCURO.gamma_multiply(0.88));
            espera(ui, pos2(b.left() + 21.0, b.center().y), 7.0);
            escribe(ui.painter(), dentro(b, 38.0, 0.0, w - 44.0, 36.0), Align2::LEFT_CENTER, &t, medio(13.5), PAPEL);
        } else if self.poniendo.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
        }
    }

    /// El fondo gira la cámara, un Pokémon se mueve por el suelo, la rueda acerca y el botón derecho desplaza.
    fn raton(&mut self, ui: &Ui, r: Rect, s: &egui::Response) {
        if self.guardar.va.is_some() {
            ui.ctx().set_cursor_icon(if s.hovered() { CursorIcon::Progress } else { CursorIcon::Default });
            return;
        }
        let en = |p: egui::Pos2| (((p.x - r.left()) / r.width() * 2.0 - 1.0) as f64, (1.0 - (p.y - r.top()) / r.height() * 2.0) as f64);
        let Some(c) = self.h.estado().camara else { return };
        let alto = r.height() as f64;
        let tan = (c.fov.to_radians() / 2.0).tan();
        if s.drag_started() {
            self.con_raton = true;
            s.request_focus(); // (si se estaba escribiendo, Ctrl+Z vuelve a ser de la foto)
        }
        if s.drag_started()
            && let Some(o) = ui.input(|i| i.pointer.press_origin())
        {
            let otro = s.drag_started_by(PointerButton::Secondary) || s.drag_started_by(PointerButton::Middle) || ui.input(|i| i.modifiers.shift);
            let (x, y) = en(o);
            let rotulo = if otro { None } else { self.rotulo_en((x + 1.0) / 2.0, (1.0 - y) / 2.0) };
            let toque = if otro || rotulo.is_some() { None } else { self.toca(x, y) };
            let parte = toque.as_ref().filter(|_| self.en_pose()).and_then(|t| self.parte_de(t));
            let cogida = parte.and_then(|p| {
                let f = self.figuras.iter().find(|f| f.actor.id == p.0)?;
                Some((p, Arrastre::Parte { id: p.0, hueso: f.skin.modelo.huesos[p.1].nombre.clone(), agarre: f.agarra(p.1, c.giro) }))
            });
            let sitio = rotulo.map(|q| match (q, &self.h.estado().logo) {
                (Cual::Logo, Some(l)) => Arrastre::Rotulo(q, l.x, l.y),
                _ => Arrastre::Rotulo(q, self.h.estado().texto.x, self.h.estado().texto.y),
            });
            let quien = toque.and_then(|t| Some((t, self.h.estado().actores.iter().find(|a| a.id == t.actor)?)));
            let antes = sitio.or(cogida.as_ref().map(|x| x.1.clone()));
            self.arrastre = antes.or(Some(match quien {
                Some((t, a)) => Arrastre::Mueve { id: a.id, x: a.x, z: a.z, u: 2.0 * tan * t.lejos / alto, giro: c.giro.to_radians() },
                None if otro => Arrastre::Desplaza(c),
                None => Arrastre::Gira(c),
            }));
            if let Some((p, _)) = cogida {
                let fija = self.parte_fija && self.parte == Some(p);
                self.elige_parte(p, fija);
                self.senala(Some(p));
            }
        }
        if s.dragged()
            && let (Some(a), Some(o), Some(p)) = (self.arrastre.clone(), ui.input(|i| i.pointer.press_origin()), s.interact_pointer_pos())
        {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let (dx, dy) = ((p.x - o.x) as f64, (p.y - o.y) as f64);
            match a {
                Arrastre::Gira(k) => self.camara("girar la cámara", Some("arrastra"), |c| (c.giro, c.elev) = (k.giro + dx * 0.35, (k.elev + dy * 0.3).clamp(-40.0, 89.0))),
                Arrastre::Desplaza(k) => {
                    let (u, e) = (2.0 * tan * k.dist / alto, motor::camara::ejes(k.giro, k.elev));
                    self.camara("desplazar la cámara", Some("arrastra"), |c| c.centro = (DVec3::from(k.centro) - e.der * (dx * u) + e.arr * (dy * u)).into());
                }
                Arrastre::Rotulo(q, x, y) => {
                    let en = ((x + dx / r.width() as f64).clamp(0.0, 1.0), (y + dy / r.height() as f64).clamp(0.0, 1.0));
                    let logo = q == Cual::Logo;
                    self.h.cambia(if logo { "mover el logo" } else { "mover el texto" }, Some("arrastra"), |e| match &mut e.logo {
                        Some(l) if logo => (l.x, l.y) = en,
                        _ => (e.texto.x, e.texto.y) = en,
                    });
                }
                Arrastre::Parte { id, hueso, agarre } => {
                    let g = agarre.gira(dx, dy);
                    self.h.cambia(&format!("girar {}", bonito_hueso(&hueso).to_lowercase()), Some("arrastra"), |e| {
                        if let Some(a) = e.actores.iter_mut().find(|a| a.id == id) {
                            if g == [0.0; 3] {
                                a.pose.remove(&hueso);
                            } else {
                                a.pose.insert(hueso, g);
                            }
                        }
                    });
                }
                Arrastre::Mueve { id, x, z, u, giro: g } => {
                    // (arrastrar hacia abajo lo trae hacia la cámara)
                    let (a, f) = (dx * u, dy * u * 2.0);
                    let cent = |v: f64| (v * 100.0).round() / 100.0;
                    let (nx, nz) = (cent(x - g.cos() * a + g.sin() * f), cent(z - g.sin() * a - g.cos() * f));
                    self.h.cambia("mover un Pokémon", Some("arrastra"), |e| {
                        e.elegido = Some(id);
                        if let Some(a) = e.actores.iter_mut().find(|a| a.id == id) {
                            (a.x, a.z) = (nx, nz);
                        }
                    });
                }
            }
        } else if let Some(p) = s.hover_pos() {
            let (x, y) = en(p);
            let algo = !self.figuras.is_empty();
            let rotulo = self.rotulo_en((x + 1.0) / 2.0, (1.0 - y) / 2.0).is_some();
            let toque = if rotulo { None } else { self.toca(x, y) };
            let parte = toque.as_ref().filter(|_| self.en_pose()).and_then(|t| self.parte_de(t));
            self.senala(parte);
            let mueve = rotulo || (toque.is_some() && parte.is_none());
            ui.ctx().set_cursor_icon(if !algo {
                CursorIcon::Default
            } else if mueve {
                CursorIcon::Move
            } else {
                CursorIcon::Grab
            });
        } else {
            self.senala(None);
        }
        if s.drag_stopped() {
            self.arrastre = None;
            self.h.suelta();
        }
        if s.double_clicked() {
            self.encuadra();
        } else if s.clicked()
            && let Some(p) = s.interact_pointer_pos()
        {
            self.con_raton = true;
            s.request_focus();
            let (x, y) = en(p);
            if let Some(t) = self.toca(x, y) {
                self.h.anota(|e| e.elegido = Some(t.actor));
                if let Some(p) = self.parte_de(&t).filter(|_| self.en_pose()) {
                    let fija = self.parte_fija && self.parte == Some(p);
                    self.elige_parte(p, fija);
                }
            }
        }
        let rueda = ui.input(|i| i.smooth_scroll_delta().y);
        if s.hovered() && rueda != 0.0 {
            self.camara("acercar", Some("rueda"), |c| c.dist *= (-(rueda as f64).clamp(-400.0, 400.0) * 0.002).exp());
        }
    }

    // ---------------------------------------------------------------- la barra de abajo
    fn barra(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let ws: Vec<f32> = APARTADOS.iter().map(|a| ancho(ui, a.1, medio(14.5)) + 64.0).collect();
        let mut x = r.center().x - (ws.iter().sum::<f32>() + 4.0 * 4.0) / 2.0;
        for ((a, n, ico), w) in APARTADOS.iter().zip(ws) {
            let q = Rect::from_min_size(pos2(x, r.top() + 9.0), vec2(w, 42.0));
            x += w + 4.0;
            let on = self.abierto == Some(*a);
            let s = zona(ui, q, n, n, true, Some(on));
            if s.hovered() {
                ui.painter().rect_filled(q, CornerRadius::same(R), HUECO);
            }
            let c = if on || s.hovered() { PAPEL } else { TENUE };
            icono(ui.painter(), dentro(q, 17.0, 10.0, 22.0, 22.0), ico, if on { self.tema.acento } else { c }, 1.5);
            escribe(ui.painter(), dentro(q, 47.0, 0.0, w - 50.0, 42.0), Align2::LEFT_CENTER, n, medio(14.5), c);
            if on {
                ui.painter().rect_filled(dentro(q, 17.0, 37.5, w - 34.0, 2.5), CornerRadius::same(2), self.tema.acento);
            }
            if s.clicked() {
                // (el mismo botón lo cierra: la foto gana sitio)
                self.abierto = if on { None } else { Some(*a) };
            }
        }
    }

    // ---------------------------------------------------------------- Pokémon
    fn pokemon(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let izq = if r.width() < 1150.0 { 200.0 } else { 236.0 };
        let der = if r.width() < 1150.0 { 214.0 } else { 244.0 };
        caja(ui, dentro(r, 0.0, 0.0, izq, r.height()), "buscador", |ui| self.buscador(ui));
        caja(ui, Rect::from_min_max(pos2(r.left() + izq + 16.0, r.top()), pos2(r.right() - der - 16.0, r.bottom())), "fichas", |ui| self.pinta_fichas(ui));
        caja(ui, Rect::from_min_max(pos2(r.right() - der, r.top()), r.max), "escena", |ui| self.en_escena(ui));
    }
    fn buscador(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let c = dentro(r, 0.0, 0.0, r.width(), 42.0);
        ui.painter().rect_filled(c, CornerRadius::same(R), HUECO);
        let mut b = std::mem::take(&mut self.busca);
        let e = ui.put(
            c.shrink2(vec2(13.0, 10.0)),
            TextEdit::singleline(&mut b).frame(egui::Frame::NONE).margin(0).font(medio(16.0)).hint_text("Nombre o número").desired_width(c.width()),
        );
        ui.painter().rect_stroke(c, CornerRadius::same(R), if e.has_focus() { Stroke::new(2.0, self.tema.acento) } else { Stroke::new(1.0, LINEA) }, StrokeKind::Inside);
        self.busca = b;
        if e.changed() {
            self.encuentra();
        }
        if e.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && !self.busca.trim().is_empty()
            && let Some(f) = self.encontrados.first().map(|i| self.fichas()[*i].fuente.clone())
        {
            self.pon(f, false, false);
        }
        caja(ui, Rect::from_min_max(pos2(r.left(), r.top() + 50.0), r.max), "origen", |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let fila = |ui: &mut Ui, ico: &str, t: &str, on: Option<bool>, quita: bool| -> (bool, bool, egui::Rect) {
                    let (q, _) = ui.allocate_exact_size(vec2(ui.available_width() - 4.0, 31.0), Sense::hover());
                    let b = if quita { Rect::from_min_max(q.min, pos2(q.right() - 30.0, q.bottom())) } else { q };
                    let s = zona(ui, b, (ico, t), t, true, on);
                    if on == Some(true) || s.hovered() {
                        ui.painter().rect_filled(b, CornerRadius::same(R), if on == Some(true) { HUECO2 } else { HUECO });
                    }
                    let c = if on == Some(true) || s.hovered() { PAPEL } else { TENUE };
                    icono(ui.painter(), dentro(b, 9.0, 6.5, 18.0, 18.0), ico, c, 1.5);
                    escribe(ui.painter(), dentro(b, 36.0, 0.0, b.width() - 42.0, 31.0), Align2::LEFT_CENTER, t, texto(13.5), c);
                    let fuera = quita
                        && boton_icono(ui, dentro(q, q.width() - 27.0, 3.0, 25.0, 25.0), "quita", &format!("Quitar {t} de la lista"), true, None)
                            .on_hover_text("No borra nada del disco")
                            .clicked();
                    (s.clicked(), fuera, b)
                };
                if fila(ui, "pokemon", "Cobblemon", Some(self.carpeta.is_none() && !self.en_novedades), false).0 {
                    self.ve_a_cobblemon();
                }
                if !self.novedades.is_empty() {
                    let (abre, _, q) = fila(ui, "novedades", "Novedades", Some(self.en_novedades), false);
                    if self.por_ver() {
                        ui.painter().circle_filled(pos2(q.right() - 14.0, q.center().y), 4.0, self.tema.acento);
                    }
                    if abre {
                        self.ve_a_novedades();
                    }
                }
                for p in self.prefs.carpetas.clone() {
                    let (abre, quita, _) = fila(ui, "carpeta", &nombre_carpeta(&p), Some(self.carpeta.as_ref() == Some(&p)), true);
                    if quita {
                        self.quita_carpeta(&p);
                    } else if abre {
                        self.abre_carpeta(&p);
                    }
                }
                if fila(ui, "mas", "Abrir una carpeta o pack", None, false).0 {
                    self.pregunta(Para::Carpeta, || rfd::FileDialog::new().pick_folder());
                }
                if fila(ui, "archivo", "Abrir un modelo", None, false).0 {
                    self.pregunta(Para::Modelo, || rfd::FileDialog::new().add_filter("Modelo de Blockbench o de Cobblemon", &["bbmodel", "json"]).pick_file());
                }
            });
        });
    }
    fn pinta_fichas(&mut self, ui: &mut Ui) {
        if self.en_novedades {
            let r = ui.max_rect();
            let mut x = 0.0;
            for (f, n) in FILTROS {
                let w = ancho(ui, n, medio(13.0)) + 24.0;
                let q = dentro(r, x, 0.0, w, 28.0);
                let on = self.filtro == f;
                let s = opcion(ui, q, n, on, true);
                escribe(ui.painter(), q, Align2::CENTER_CENTER, n, medio(13.0), if on { PAPEL } else { TENUE });
                if s.clicked() {
                    self.filtro = f;
                    self.encuentra();
                }
                x += w + 6.0;
            }
            ui.add_space(34.0);
        }
        if self.encontrados.is_empty() && self.en_novedades && self.busca.trim().is_empty() {
            return nota(ui, "De esto no ha cambiado nada en los últimos tres meses.");
        }
        if self.encontrados.is_empty() {
            return nota(
                ui,
                &if self.busca.is_empty() {
                    "Aquí no hay nada todavía.".to_string()
                } else {
                    format!("{} «{}».", if self.en_novedades { "Ninguna novedad es de" } else { "Ningún Pokémon se llama" }, self.busca)
                },
            );
        }
        let w = ui.available_width() - 12.0;
        // (las novedades, por días y con lo que ha cambiado: algo más anchas)
        let n = ((w + 6.0) / if self.en_novedades { 236.0 } else { 178.0 }).floor().max(1.0) as usize;
        let (an, al) = ((w + 6.0) / n as f32 - 6.0, 54.0);
        // cada fila, a su altura: el título de un día, o unas fichas (desde la que hace tantas) y qué ha cambiado en cada una
        enum Fila {
            Dia(String),
            Fichas(usize, Vec<(usize, String)>),
        }
        let (mut filas, mut alto, mut van) = (vec![], 0.0, 0);
        let todas = [(String::new(), self.encontrados.iter().map(|i| (*i, String::new())).collect())];
        for (dia, v) in if self.en_novedades { &self.dias[..] } else { &todas[..] } {
            if !dia.is_empty() {
                filas.push((alto, Fila::Dia(dia.clone())));
                alto += 24.0;
            }
            for c in v.chunks(n) {
                filas.push((alto, Fila::Fichas(van, c.to_vec())));
                (alto, van) = (alto + al + 6.0, van + c.len());
            }
        }
        let ahora = self.elegido().map(|a| a.fuente.clone());
        let mut pone = None;
        let mut pide: Vec<_> = self.h.estado().actores.iter().map(|a| a.fuente.clone()).filter(|f| !self.iconos.contains_key(f)).collect();
        ScrollArea::vertical().id_salt((&self.carpeta, &self.busca, self.en_novedades, self.filtro as u8)).auto_shrink(false).show_viewport(ui, |ui, v| {
            ui.set_height(alto);
            let o = ui.max_rect().min;
            let mut ven = vec![];
            for (y, f) in filas.iter().filter(|(y, _)| *y < v.bottom() && y + al + 6.0 > v.top()) {
                match f {
                    Fila::Dia(d) => _ = escribe(ui.painter(), Rect::from_min_size(o + vec2(2.0, *y), vec2(w, 22.0)), Align2::LEFT_CENTER, d, medio(13.0), TENUE),
                    Fila::Fichas(de, c) => ven.extend(c.iter().enumerate().map(|(k, (cual, que))| (de + k, *cual, que, vec2(k as f32 * (an + 6.0), *y)))),
                }
            }
            for (i, cual, que, d) in ven {
                let f = &self.fichas()[cual];
                let q = Rect::from_min_size(o + d, vec2(an, al));
                let on = ahora.as_ref() == Some(&f.fuente);
                let s = zona(ui, q, ("ficha", i), &f.entero(), true, Some(on));
                let p = ui.painter();
                p.rect_filled(q, CornerRadius::same(R), if s.hovered() { HUECO2 } else { HUECO });
                let c = dentro(q, 5.0, 5.0, 44.0, 44.0);
                match self.iconos.get(&f.fuente) {
                    Some(Icono::Hecho(t)) => {
                        egui::Image::new(t).corner_radius(6).paint_at(ui, c);
                    }
                    x => {
                        if !pide.contains(&f.fuente) && !matches!(x, Some(Icono::Mal(t)) if t.elapsed() < Duration::from_secs(60)) {
                            pide.push(f.fuente.clone());
                        }
                        let k = if on { self.tema.acento } else { APAGADO };
                        match f.num {
                            Some(x) => _ = p.text(c.center(), Align2::CENTER_CENTER, format!("{x:03}"), fino(20.0), k),
                            None => icono(p, c.shrink(11.0), "pokemon", k, 1.5),
                        }
                    }
                }
                let t = dentro(q, 60.0, 0.0, an - 68.0, al);
                let nombre = if que.is_empty() { f.nombre.clone() } else { f.entero() };
                let abajo = if !que.is_empty() {
                    que.clone()
                } else {
                    [f.num.map(|x| format!("{x:03}")).unwrap_or_default(), f.forma.clone()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")
                };
                if abajo.is_empty() {
                    escribe(p, t, Align2::LEFT_CENTER, &nombre, rotulo(14.5), PAPEL);
                } else {
                    escribe(p, dentro(t, 0.0, 8.0, t.width(), 20.0), Align2::LEFT_CENTER, &nombre, rotulo(14.5), PAPEL);
                    escribe(p, dentro(t, 0.0, 27.0, t.width(), 18.0), Align2::LEFT_CENTER, &abajo, texto(12.0), TENUE);
                }
                if on {
                    marco(ui, q, 1.5);
                }
                // añadir junto a los que hay
                let m = dentro(q, an - 36.0, 12.0, 30.0, 30.0);
                let sobre = s.hovered() || ui.rect_contains_pointer(m);
                if sobre || ui.memory(|x| x.has_focus(ui.scope_id().with(("junto", i)))) {
                    let j = zona(ui, m, ("junto", i), &format!("Añadir a {} junto a los que hay", f.entero()), true, None);
                    ui.painter().rect_filled(m, CornerRadius::same(R), self.tema.acento);
                    icono(ui.painter(), m.shrink(6.0), "mas", SOBRE, 2.0);
                    if j.on_hover_text("Añadir junto a los que hay").clicked() {
                        pone = Some((f.fuente.clone(), true));
                        continue;
                    }
                }
                if s.clicked() && pone.is_none() {
                    pone = Some((f.fuente.clone(), ui.input(|i| i.modifiers.shift)));
                }
            }
        });
        if pide != self.pedidos {
            self.pedidos = pide.clone();
            self.obrero.iconos(pide);
        }
        if let Some((f, junto)) = pone {
            self.pon(f, junto, false);
        }
    }
    fn en_escena(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        ui.painter().line_segment([r.left_top(), pos2(r.left(), r.bottom())], Stroke::new(1.0, LINEA));
        let es = self.h.estado().clone();
        caja(ui, Rect::from_min_max(r.min + vec2(16.0, 0.0), pos2(r.right(), r.bottom() - 46.0)), "quienes", |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for a in &es.actores {
                    let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
                    let f = self.ficha(&a.fuente);
                    let falta = self.ausentes.contains(&self.clave(a));
                    let (n, on) = (f.entero(), self.elegido().map(|x| x.id) == Some(a.id));
                    if on {
                        ui.painter().rect_filled(q, CornerRadius::same(R), HUECO2);
                    }
                    let c = dentro(q, 4.0, 4.0, 44.0, 44.0);
                    if let Some(Icono::Hecho(t)) = self.iconos.get(&a.fuente) {
                        egui::Image::new(t).corner_radius(6).paint_at(ui, c);
                    } else {
                        ui.painter().rect_filled(c, CornerRadius::same(6), HUECO);
                    }
                    let s = zona(ui, dentro(q, 4.0, 4.0, q.width() - 92.0, 44.0), ("quien", a.id), &format!("Elegir a {n}"), true, Some(on));
                    let t = dentro(q, 57.0, 0.0, q.width() - 145.0, 52.0);
                    if falta {
                        escribe(ui.painter(), dentro(t, 0.0, 8.0, t.width(), 18.0), Align2::LEFT_CENTER, &f.nombre, rotulo(13.5), TENUE);
                        escribe(ui.painter(), dentro(t, 0.0, 26.0, t.width(), 16.0), Align2::LEFT_CENTER, "no está", texto(12.0), MAL);
                    } else if f.forma.is_empty() {
                        escribe(ui.painter(), t, Align2::LEFT_CENTER, &f.nombre, rotulo(13.5), PAPEL);
                    } else {
                        escribe(ui.painter(), dentro(t, 0.0, 8.0, t.width(), 18.0), Align2::LEFT_CENTER, &f.nombre, rotulo(13.5), PAPEL);
                        escribe(ui.painter(), dentro(t, 0.0, 26.0, t.width(), 16.0), Align2::LEFT_CENTER, &f.forma, texto(12.0), TENUE);
                    }
                    if s.clicked() {
                        self.h.anota(|e| e.elegido = Some(a.id));
                    }
                    let hay = self.figuras.iter().find(|f| f.actor.id == a.id).is_some_and(|f| f.viste().1.is_some() || f.skin.shiny_aparte);
                    let b = |k: f32| dentro(q, q.width() - 85.0 + k * 28.0, 12.0, 27.0, 28.0);
                    ui.push_id(a.id, |ui| {
                        if boton_icono(ui, b(0.0), "shiny", if hay || a.shiny { "Shiny" } else { "No tiene shiny" }, hay || a.shiny, a.shiny.then_some(self.tema.acento)).clicked()
                        {
                            let id = a.id;
                            self.h.cambia("shiny", None, |e| e.actores.iter_mut().filter(|x| x.id == id).for_each(|x| x.shiny = !x.shiny));
                        }
                        if boton_icono(ui, b(1.0), "duplica", "Duplicar", true, None).clicked() {
                            self.duplica(a.id);
                        }
                        if boton_icono(ui, b(2.0), "quita", "Quitar", true, None).clicked() {
                            self.quita(a.id);
                        }
                    });
                    if on {
                        self.trajes(ui);
                    }
                }
            });
        });
        self.boton_ajustar(ui, Rect::from_min_max(pos2(r.left() + 17.0, r.bottom() - 38.0), r.max), false);
    }
    /// Las texturas entre las que elegir, si la skin trae varias: en miniatura, puestas.
    fn trajes(&mut self, ui: &mut Ui) {
        let items = self.items();
        if items.is_empty() {
            return;
        }
        const POR_FILA: usize = 5; // (así una fila se ve entera)
        let l = ((ui.available_width() - 5.0 * (POR_FILA as f32 - 1.0)) / POR_FILA as f32).floor();
        let (t, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0 + items.len().div_ceil(POR_FILA) as f32 * (l + 5.0)), Sense::hover());
        let cual = items.iter().find(|i| self.esta(i)).map(App::nombre_item).unwrap_or_default();
        escribe(ui.painter(), dentro(t, 4.0, 0.0, t.width() - 4.0, 18.0), Align2::LEFT_CENTER, &format!("Textura: {cual}"), texto(12.0), TENUE);
        for (n, i) in items.iter().enumerate() {
            let q = dentro(t, (n % POR_FILA) as f32 * (l + 5.0), 22.0 + (n / POR_FILA) as f32 * (l + 5.0), l, l);
            let (nombre, on) = (App::nombre_item(i), self.esta(i));
            let s = zona(ui, q, ("traje", n), &format!("Textura {nombre}"), true, Some(on));
            ui.painter().rect_filled(q, CornerRadius::same(R), if s.hovered() { HUECO2 } else { HUECO });
            if let Some(f) = self.tira.fotos.get(n).and_then(Option::as_ref) {
                egui::Image::new(f).corner_radius(R).paint_at(ui, q);
            }
            if on {
                marco(ui, q, 1.5);
            }
            if s.on_hover_text(nombre).clicked() {
                self.elige(i);
            }
        }
    }
    fn boton_ajustar(&mut self, ui: &Ui, r: Rect, alto: bool) {
        let on = self.lado == Some(Lado::Ajustes);
        let s = zona(ui, r, "ajustar", "Ajustar", true, Some(on));
        let (f, c) = if on {
            (self.tema.acento, SOBRE)
        } else if s.hovered() {
            (HUECO2, PAPEL)
        } else {
            (HUECO, TENUE)
        };
        ui.painter().rect_filled(r, CornerRadius::same(R), f);
        if alto {
            icono(ui.painter(), Rect::from_center_size(r.center() - vec2(0.0, 13.0), vec2(22.0, 22.0)), "ajustar", c, 1.5);
            escribe(ui.painter(), dentro(r, 0.0, r.height() / 2.0 + 4.0, r.width(), 20.0), Align2::CENTER_CENTER, "Ajustar", medio(13.5), c);
        } else {
            icono(ui.painter(), Rect::from_center_size(r.center() - vec2(32.0, 0.0), vec2(20.0, 20.0)), "ajustar", c, 1.5);
            escribe(ui.painter(), Rect::from_min_max(r.center() - vec2(14.0, 15.0), r.max), Align2::LEFT_CENTER, "Ajustar", medio(13.5), c);
        }
        if s.clicked() {
            self.lado = if on { None } else { Some(Lado::Ajustes) };
        }
    }

    // ---------------------------------------------------------------- tiras de miniaturas
    fn tira(&mut self, ui: &mut Ui, ap: Apartado) {
        let r = ui.max_rect();
        let l = r.height() - 42.0;
        let mut izq = r.left();
        if ap == Apartado::Camara {
            self.formas(ui, dentro(r, 0.0, 3.0, 186.0, r.height()));
            izq += 202.0;
        }
        self.boton_ajustar(ui, Rect::from_min_max(pos2(r.right() - 92.0, r.top() + 3.0), pos2(r.right(), r.top() + 3.0 + l)), true);
        let items = self.items();
        let mut elige = None;
        caja(ui, Rect::from_min_max(pos2(izq, r.top()), pos2(r.right() - 106.0, r.bottom())), "tira", |ui| {
            // (con la rueda también se recorre)
            if ui.rect_contains_pointer(ui.max_rect()) {
                ui.input_mut(|i| {
                    if i.smooth_scroll_delta.x == 0.0 {
                        i.smooth_scroll_delta = vec2(i.smooth_scroll_delta.y, 0.0)
                    }
                });
            }
            ScrollArea::horizontal().id_salt(format!("{ap:?}")).auto_shrink(false).show(ui, |ui| {
                let caras = items.iter().position(|i| matches!(i, Item::Cara(..)));
                let w = items.len() as f32 * (l + 14.0) + if caras.is_some() { 14.0 } else { 0.0 };
                let (t, _) = ui.allocate_exact_size(vec2(w, r.height() - 12.0), Sense::hover());
                for (n, i) in items.iter().enumerate() {
                    let x = n as f32 * (l + 14.0) + if caras.is_some_and(|c| n >= c) { 14.0 } else { 0.0 };
                    let q = dentro(t, 3.0 + x, 3.0, l + 4.0, l);
                    if caras == Some(n) {
                        ui.painter().line_segment([q.left_top() + vec2(-12.0, 8.0), q.left_bottom() + vec2(-12.0, -8.0)], Stroke::new(1.0, LINEA));
                    }
                    let (nombre, on) = (App::nombre_item(i), self.esta(i));
                    let s = zona(ui, q.with_max_y(q.bottom() + 26.0), ("item", n), &nombre, true, Some(on));
                    if s.gained_focus() {
                        s.scroll_to_me(None); // (con el tabulador se llega también a las que no se ven)
                    }
                    if !ui.is_rect_visible(q) {
                        continue;
                    }
                    let k = if s.hovered() { q.translate(vec2(0.0, -2.0)) } else { q };
                    match (i, self.tira.fotos.get(n).and_then(Option::as_ref)) {
                        (Item::Nuevo, _) => {
                            ui.painter().rect_stroke(k, CornerRadius::same(R), Stroke::new(1.5, LINEA), StrokeKind::Inside);
                            icono(ui.painter(), Rect::from_center_size(k.center(), vec2(24.0, 24.0)), "imagen", TENUE, 1.5);
                        }
                        (_, Some(f)) => {
                            ui.painter().rect_filled(k, CornerRadius::same(R), Color32::from_rgb(52, 54, 62));
                            egui::Image::new(f).corner_radius(R).paint_at(ui, k);
                        }
                        _ => _ = ui.painter().rect_filled(k, CornerRadius::same(R), HUECO),
                    }
                    if on {
                        ui.painter().rect_stroke(k, CornerRadius::same(R), Stroke::new(2.5, self.tema.acento), StrokeKind::Outside);
                    }
                    escribe(ui.painter(), dentro(q, 0.0, l + 6.0, q.width(), 18.0), Align2::CENTER_CENTER, &nombre, medio(13.0), if on || s.hovered() { PAPEL } else { TENUE });
                    if s.clicked() {
                        elige = Some(i.clone());
                    }
                }
            });
        });
        if let Some(i) = elige {
            self.elige(&i);
        }
    }
    fn formas(&mut self, ui: &mut Ui, r: Rect) {
        let al = (r.height() - 48.0) / 2.0;
        for (i, (n, f)) in FORMAS.iter().enumerate() {
            let q = dentro(r, (i % 3) as f32 * 64.0, (i / 3) as f32 * (al + 6.0), 58.0, al);
            let on = self.h.estado().forma == *f;
            let s = zona(ui, q, ("forma", n), &format!("Forma {n}"), true, Some(on));
            ui.painter().rect_filled(q, CornerRadius::same(R), if s.hovered() { HUECO2 } else { HUECO });
            let c = if on {
                self.tema.acento
            } else if s.hovered() {
                PAPEL
            } else {
                TENUE
            };
            let k = f.unwrap_or(1.5) as f32;
            let m = if k >= 1.0 { vec2(34.0f32.min(24.0 * k), 34.0f32.min(24.0 * k) / k) } else { vec2(24.0 * k, 24.0) };
            ui.painter().rect_stroke(Rect::from_center_size(pos2(q.center().x, q.top() + al / 2.0 - 9.0), m), CornerRadius::same(2), Stroke::new(1.5, c), StrokeKind::Inside);
            escribe(ui.painter(), dentro(q, 0.0, al - 21.0, 58.0, 16.0), Align2::CENTER_CENTER, n, medio(12.5), c);
            if on {
                marco(ui, q, 1.5);
            }
            if s.clicked() {
                self.h.cambia(&format!("forma {n}"), None, |e| {
                    e.forma = *f;
                    App::reencuadra(e);
                });
            }
        }
    }

    // ---------------------------------------------------------------- «Ajustar»
    /// Un deslizador que cambia la escena: arrastrarlo es un solo paso.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn d(&mut self, ui: &mut Ui, nombre: &'static str, lee: f64, (a, b): (f64, f64), paso: f64, ver: impl Fn(f64) -> String, pon: impl FnOnce(&mut Escena, f64)) {
        let mut v = lee;
        let s = desliza(ui, nombre, &mut v, (a, b), paso, ver);
        if s.changed() {
            self.h.cambia(&nombre.to_lowercase(), Some(nombre), |e| pon(e, v));
        }
        if s.drag_stopped() {
            self.h.suelta();
        }
    }
    /// Lo mismo, para el Pokémon elegido.
    #[allow(clippy::too_many_arguments)]
    fn da(&mut self, ui: &mut Ui, nombre: &'static str, lee: f64, rango: (f64, f64), paso: f64, ver: impl Fn(f64) -> String, pon: impl FnOnce(&mut motor::escena::Actor, f64)) {
        let id = self.elegido().map(|a| a.id);
        self.d(ui, nombre, lee, rango, paso, ver, |e, v| {
            if let Some(a) = e.actores.iter_mut().find(|a| Some(a.id) == id) {
                pon(a, v);
            }
        });
    }
    pub(crate) fn llano(&self, ui: &mut Ui, t: &str, vale: bool) -> bool {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
        boton(ui, r, t, vale, false).clicked()
    }
    fn ajustes(&mut self, ui: &mut Ui) {
        match self.abierto {
            Some(Apartado::Pokemon) => self.ajusta_pokemon(ui),
            Some(Apartado::Pose) => self.ajusta_pose(ui),
            Some(Apartado::Luz) => self.ajusta_luz(ui),
            Some(Apartado::Fondo) => self.ajusta_fondo(ui),
            Some(Apartado::Camara) => self.ajusta_camara(ui),
            Some(Apartado::Texto) => nota(ui, "El texto y el logo se ajustan abajo, y se arrastran sobre la foto."),
            None => nota(ui, "Abre un apartado de la barra de abajo para ajustarlo."),
        }
    }
    fn ajusta_pokemon(&mut self, ui: &mut Ui) {
        let Some(a) = self.elegido().cloned() else { return nota(ui, "Pon un Pokémon en escena.") };
        titulo(ui, &self.ficha(&a.fuente).entero());
        self.da(ui, "Tamaño", a.escala, (0.2, 3.0), 0.01, porc, |a, v| a.escala = v);
        self.da(ui, "Girado", a.giro, (-180.0, 180.0), 1.0, grados, |a, v| a.giro = v);
        self.da(ui, "Altura", a.y, (-20.0, 80.0), 0.5, dos, |a, v| a.y = v);
        self.da(ui, "De lado a lado", a.x, (-200.0, 200.0), 0.5, dos, |a, v| a.x = v);
        self.da(ui, "De delante a atrás", a.z, (-200.0, 200.0), 0.5, dos, |a, v| a.z = v);
        nota(ui, "También puedes arrastrarlo por el suelo con el ratón.");
    }
    fn ajusta_pose(&mut self, ui: &mut Ui) {
        let Some(a) = self.elegido().cloned() else { return nota(ui, "Pon un Pokémon en escena.") };
        let Some((skin, t, parado)) = self.figura().map(|f| (f.skin.clone(), f.t, f.instante())) else { return };
        let nombre = |n: &str| legible(&n.split('.').skip(1).collect::<Vec<_>>().join(" "));
        let con = |primero: &str| -> Vec<(String, String)> {
            std::iter::once((String::new(), primero.to_string())).chain(skin.clips.iter().map(|c| (c.nombre.clone(), nombre(&c.nombre)))).collect()
        };
        let (dura, bucle) = a.anim.as_ref().and_then(|n| skin.clip(n)).map_or((3.0, true), |c| (if c.dura > 0.0 { c.dura } else { 3.0 }, c.bucle));
        titulo(ui, "Animación");
        let suya = if a.postura.as_deref() == Some("battle") { "La de combate" } else { "La de estar de pie" };
        if let Some(v) = lista(ui, "Cuál", &con(suya), a.anim.as_deref().unwrap_or("")) {
            self.con_elegido("animación", None, |a| a.anim = (!v.is_empty()).then_some(v));
            self.h.anota(App::reencuadra);
        }
        let ahora = if a.animado { if bucle { t % dura.max(0.1) } else { t.min(dura) } } else { a.t.min(dura) };
        self.da(ui, "Momento", ahora, (0.0, dura.max(0.1)), 0.01, |v| format!("{} s", dos(v)), |a, v| (a.t, a.animado) = (v, false));
        let mut va = a.animado;
        if marca(ui, "En movimiento", &mut va).changed() {
            self.con_elegido("movimiento", None, |a| {
                if !va {
                    a.t = (parado * 1000.0).round() / 1000.0;
                }
                a.animado = va;
            });
        }
        // andando: lo deprisa que va, con los tres ritmos del juego a mano
        if let Some(de_serie) = motor::posa::anda(&skin, &a) {
            use motor::posa::{HUYE, PASEA, SIGUE};
            let ritmo = |v: f64| {
                let cerca = [(PASEA, "a su aire"), (SIGUE, "detrás de su entrenador"), (HUYE, "huyendo")].into_iter().find(|x| (x.0 - v).abs() < 0.05);
                format!("{} bloques/s{}", dos(v), cerca.map_or(String::new(), |x| format!(", {}", x.1)))
            };
            self.da(ui, "Velocidad", a.paso.unwrap_or(de_serie), (0.5, 6.0), 0.1, ritmo, |a, v| a.paso = Some(v));
            let botones = [("A su aire", PASEA), ("Siguiendo", SIGUE), ("Huyendo", HUYE)];
            let ahora = a.paso.unwrap_or(de_serie);
            if let Some(i) = Self::opciones(ui, &botones.map(|b| (b.0, (b.1 - ahora).abs() < 0.05)), 3, true) {
                self.con_elegido("velocidad", None, |a| a.paso = Some(botones[i].1));
            }
        }
        if !skin.particulas.is_empty() {
            let mut p = a.particulas;
            if marca(ui, "Partículas", &mut p).changed() {
                self.con_elegido("partículas", None, |a| a.particulas = p);
            }
        }
        titulo(ui, "Mezclar otra por debajo");
        if let Some(v) = lista(ui, "Se nota en lo que la otra no mueve", &con("Ninguna"), a.base.as_deref().unwrap_or("")) {
            let medio = skin.clip(&v).map_or(0.0, |c| (c.dura * 50.0).round() / 100.0);
            self.con_elegido("mezclar", None, |a| (a.base, a.base_t) = ((!v.is_empty()).then_some(v), medio));
        }
        if let Some(c) = a.base.as_ref().and_then(|n| skin.clip(n)) {
            self.da(ui, "Momento de la mezcla", a.base_t, (0.0, c.dura.max(0.1)), 0.01, |v| format!("{} s", dos(v)), |a, v| a.base_t = v);
        }
        titulo(ui, "Girar una parte");
        let partes: Vec<(String, String)> = std::iter::once((String::new(), "Elige una".into()))
            .chain(skin.modelo.huesos.iter().map(|h| (h.nombre.clone(), format!("{}{}", if a.pose.contains_key(&h.nombre) { "• " } else { "" }, bonito_hueso(&h.nombre)))))
            .collect();
        let hueso = if skin.modelo.hueso(&self.hueso).is_some() { self.hueso.clone() } else { String::new() };
        if let Some(v) = lista(ui, "Parte del cuerpo", &partes, &hueso) {
            self.hueso = v;
        }
        if !hueso.is_empty() {
            let p = a.pose.get(&hueso).copied().unwrap_or([0.0; 3]);
            for (i, n) in ["Arriba y abajo", "A los lados", "Ladear"].into_iter().enumerate() {
                let h = hueso.clone();
                self.da(ui, n, p[i], (-180.0, 180.0), 1.0, grados, move |a, v| {
                    let q = a.pose.entry(h.clone()).or_insert([0.0; 3]);
                    q[i] = v;
                    if *q == [0.0; 3] {
                        a.pose.remove(&h);
                    }
                });
            }
        }
        if self.llano(ui, "Quitar todo lo girado", !a.pose.is_empty()) {
            self.con_elegido("quitar lo girado", None, |a| a.pose.clear());
        }
    }
    fn ajusta_luz(&mut self, ui: &mut Ui) {
        let l = self.h.estado().luz.clone();
        let e = ESTILOS.iter().find(|e| e.id == l.estilo).unwrap_or(&ESTILOS[0]);
        titulo(ui, "En general");
        self.d(ui, "Claridad", l.expo.unwrap_or(1.0), (0.3, 2.0), 0.01, porc, |e, v| e.luz.expo = Some(v));
        self.d(ui, "Fría o cálida", l.calidez, (-1.0, 1.0), 0.02, |v| format!("{}{}", if v > 0.0 { "+" } else { "" }, (v * 100.0).round()), |e, v| e.luz.calidez = v);
        self.d(ui, "Resplandor de lo que brilla", l.brillo.unwrap_or(0.6), (0.0, 2.0), 0.01, porc, |e, v| e.luz.brillo = Some(v));
        titulo(ui, "Sol");
        self.foco(ui, "Fuerza del sol", "Color del sol", &l.sol, (e.sol.0, e.sol.1), 3.0, |e| &mut e.luz.sol);
        let dir = l.sol.dir.unwrap_or(e.sol.2);
        let largo = (dir[0].powi(2) + dir[1].powi(2) + dir[2].powi(2)).sqrt().max(1e-6);
        let (g, a) = (dir[0].atan2(-dir[2]).to_degrees(), (dir[1] / largo).asin().to_degrees());
        let de = |g: f64, a: f64| {
            let (g, a) = (g.to_radians(), a.to_radians());
            Some([g.sin() * a.cos(), a.sin(), -g.cos() * a.cos()])
        };
        self.d(ui, "Alrededor", g, (-180.0, 180.0), 1.0, grados, |e, v| e.luz.sol.dir = de(v, a));
        self.d(ui, "Altura del sol", a, (-10.0, 89.0), 1.0, grados, |e, v| e.luz.sol.dir = de(g, v));
        titulo(ui, "Sombras");
        self.d(ui, "En el suelo", l.sombra.unwrap_or(e.sombra), (0.0, 1.0), 0.01, porc, |e, v| e.luz.sombra = Some(v));
        self.d(ui, "Suavidad", l.suavidad.unwrap_or(1.0), (0.0, 3.0), 0.01, porc, |e, v| e.luz.suavidad = Some(v));
        let mut p = e.propia && l.propia != Some(false);
        if e.propia && marca(ui, "El Pokémon se da sombra", &mut p).changed() {
            self.h.cambia("sombra propia", None, |e| e.luz.propia = (!p).then_some(false));
        }
        titulo(ui, "Relleno");
        self.foco(ui, "Fuerza del relleno", "Color del relleno", &l.relleno, (e.relleno.0, e.relleno.1), 2.0, |e| &mut e.luz.relleno);
        titulo(ui, "Contraluz");
        self.foco(ui, "Fuerza del contraluz", "Color del contraluz", &l.contra, (e.contra.0, e.contra.1), 3.0, |e| &mut e.luz.contra);
        titulo(ui, "Ambiente");
        self.d(ui, "Fuerza del ambiente", l.cielo.i.unwrap_or(e.cielo.0), (0.0, 2.0), 0.01, dos, |e, v| e.luz.cielo.i = Some(v));
        self.c(ui, "Color desde arriba", l.cielo.arriba.as_deref().unwrap_or(e.cielo.1), |e, v| e.luz.cielo.arriba = Some(v));
        self.c(ui, "Color desde abajo", l.cielo.abajo.as_deref().unwrap_or(e.cielo.2), |e, v| e.luz.cielo.abajo = Some(v));
        let mut sigue = l.fija.is_none();
        if marca(ui, "Las luces siguen a la cámara", &mut sigue).changed() {
            self.h.cambia("luces con la cámara", None, |e| e.luz.fija = if sigue { None } else { e.camara.map(|c| c.giro) });
        }
        ui.add_space(4.0);
        if self.llano(ui, "Volver a como venía", true) {
            self.h.cambia("luz como venía", None, |e| e.luz = motor::escena::Luz { estilo: e.luz.estilo.clone(), ..Default::default() });
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn foco(&mut self, ui: &mut Ui, n: &'static str, nc: &'static str, f: &Foco, (i, c): (f64, &str), max: f64, de: fn(&mut Escena) -> &mut Foco) {
        self.d(ui, n, f.i.unwrap_or(i), (0.0, max), 0.01, dos, |e, v| de(e).i = Some(v));
        self.c(ui, nc, f.color.as_deref().unwrap_or(c), |e, v| de(e).color = Some(v));
    }
    pub(crate) fn c(&mut self, ui: &mut Ui, n: &'static str, ahora: &str, pon: impl FnOnce(&mut Escena, String)) {
        let mut v = ahora.to_string();
        if color(ui, n, &mut v) {
            self.h.cambia(&n.to_lowercase(), Some(n), |e| pon(e, v));
        }
    }
    fn ajusta_fondo(&mut self, ui: &mut Ui) {
        let f = self.h.estado().fondo.clone();
        titulo(ui, "Fondo");
        if matches!(f.tipo, TipoFondo::Imagen | TipoFondo::Pano) {
            let mut p = f.tipo == TipoFondo::Pano;
            if marca(ui, "Es una foto de 360°", &mut p).changed() {
                self.h.cambia("fondo de 360°", None, |e| e.fondo.tipo = if p { TipoFondo::Pano } else { TipoFondo::Imagen });
            }
        } else {
            let t = [("liso", "Liso"), ("degradado", "Degradado, de arriba a abajo"), ("foco", "Foco en el centro"), ("transparente", "Sin fondo")]
                .map(|(a, b)| (a.to_string(), b.to_string()));
            let ahora = match f.tipo {
                TipoFondo::Degradado => "degradado",
                TipoFondo::Foco => "foco",
                TipoFondo::Transparente => "transparente",
                _ => "liso",
            };
            let c1 = f.color.clone().filter(|_| f.tipo != TipoFondo::Auto).unwrap_or_else(|| self.a_juego());
            if let Some(v) = lista(ui, "Cómo es", &t, ahora) {
                let c = c1.clone();
                self.h.cambia("tipo de fondo", None, |e| {
                    e.fondo.tipo = match v.as_str() {
                        "degradado" => TipoFondo::Degradado,
                        "foco" => TipoFondo::Foco,
                        "transparente" => TipoFondo::Transparente,
                        _ => TipoFondo::Liso,
                    };
                    e.fondo.color.get_or_insert(c);
                });
            }
            let dos = matches!(f.tipo, TipoFondo::Degradado | TipoFondo::Foco);
            if f.tipo != TipoFondo::Transparente {
                let n = if f.tipo == TipoFondo::Foco {
                    "Color del centro"
                } else if dos {
                    "Color de arriba"
                } else {
                    "Color"
                };
                self.c(ui, n, &c1, |e, v| {
                    if e.fondo.tipo == TipoFondo::Auto {
                        e.fondo.tipo = TipoFondo::Liso;
                    }
                    e.fondo.color = Some(v);
                });
            }
            if dos {
                self.c(ui, if f.tipo == TipoFondo::Foco { "Color de los bordes" } else { "Color de abajo" }, f.color2.as_deref().unwrap_or(BORDE), |e, v| e.fondo.color2 = Some(v));
            }
        }
        ui.add_space(4.0);
        // (los que ya vienen en la lista no hace falta guardarlos)
        if let Some(c) = self.color_puesto().filter(|c| !(0..crate::poses::FONDOS.len()).any(|i| crate::poses::fondo(i) == *c)) {
            match self.prefs.colores.iter().position(|x| *x == c) {
                None => {
                    if self.llano(ui, "Guardar en «Mis fondos»", true) {
                        self.prefs.colores.push(c);
                        self.datos.guarda_preferencias(&self.prefs);
                        self.avisa("Guardado: lo tienes en Fondo, en todas tus escenas.", false);
                    }
                }
                Some(i) => {
                    if self.llano(ui, "Quitar este de «Mis fondos»", true) {
                        self.prefs.colores.remove(i);
                        self.datos.guarda_preferencias(&self.prefs);
                        self.avisa_con("Quitado de «Mis fondos».", false, Some(("Recuperarlo", crate::Accion::RecuperaColor(i, c))));
                    }
                }
            }
        }
        if self.llano(ui, "Volver al que va a juego", f.tipo != TipoFondo::Auto) {
            self.h.cambia("fondo a juego", None, |e| e.fondo = Default::default());
        }
        if self.llano(ui, "Abrir la carpeta de «Mis fondos»", true) {
            let p = self.datos.raiz.join("fondos");
            let _ = std::fs::create_dir_all(&p);
            self.hace(&ui.ctx().clone(), crate::Accion::AbreCarpeta(p));
        }
        if let Some(p) = f.imagen.filter(|p| self.mios.contains(p))
            && self.llano(ui, "Quitar esta de «Mis fondos»", true)
        {
            match self.datos.quita_fondo(&p) {
                Ok(a) => {
                    self.h.cambia("fondo a juego", None, |e| e.fondo = Default::default());
                    self.mios = self.datos.fondos();
                    self.avisa_con("Quitada de «Mis fondos».", false, Some(("Recuperarla", crate::Accion::RecuperaFondo(a, p))));
                }
                Err(e) => self.avisa(format!("No se pudo quitar: {e}"), true),
            }
        }
    }
    fn ajusta_camara(&mut self, ui: &mut Ui) {
        let Some(c) = self.h.estado().camara else { return };
        titulo(ui, "Cámara");
        let mano = |f: fn(&mut motor::escena::Camara, f64)| {
            move |e: &mut Escena, v: f64| {
                if let Some(c) = &mut e.camara {
                    f(c, v);
                    e.a_mano = true;
                }
            }
        };
        self.d(ui, "Alrededor", (c.giro + 180.0).rem_euclid(360.0) - 180.0, (-180.0, 180.0), 1.0, grados, mano(|c, v| c.giro = v));
        self.d(ui, "Altura de la cámara", c.elev, (-40.0, 89.0), 1.0, grados, mano(|c, v| c.elev = v));
        self.d(ui, "Distancia", c.dist.max(0.01).ln(), (2.0, 9.0), 0.01, |_| String::new(), mano(|c, v| c.dist = v.exp()));
        // al cambiar la lente, la cámara se acerca o se aleja para que el Pokémon siga midiendo lo mismo
        let lente = |v: f64| if v <= 4.0 { "plana".into() } else { grados(v) };
        self.d(
            ui,
            "Profundidad",
            c.fov,
            (3.0, 80.0),
            1.0,
            lente,
            mano(|c, v| {
                let t = |x: f64| (x.to_radians() / 2.0).tan();
                c.dist *= t(c.fov) / t(v);
                c.fov = v;
            }),
        );
        if self.llano(ui, "Encuadrar", true) {
            self.encuadra();
        }
        titulo(ui, "Con el ratón");
        nota(ui, "Arrastra el fondo para girar, usa la rueda para acercar y el botón derecho para desplazar. Arrastrando un Pokémon, se mueve por el suelo.");
    }

    // ---------------------------------------------------------------- «Guardar»
    /// Varias opciones en una fila, o cada una en la suya. Da la pulsada.
    fn opciones(ui: &mut Ui, v: &[(&str, bool)], por_fila: usize, vale: bool) -> Option<usize> {
        let mut sale = None;
        for (f, fila) in v.chunks(por_fila).enumerate() {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
            let w = (r.width() - 6.0 * (fila.len() as f32 - 1.0)) / fila.len() as f32;
            for (i, (n, on)) in fila.iter().enumerate() {
                let q = dentro(r, i as f32 * (w + 6.0), 0.0, w, 34.0);
                let s = opcion(ui, q, n, *on, vale);
                escribe(ui.painter(), q.shrink2(vec2(6.0, 0.0)), Align2::CENTER_CENTER, n, medio(13.5), if *on { PAPEL } else { TENUE });
                if s.clicked() {
                    sale = Some(f * por_fila + i);
                }
            }
        }
        sale
    }
    fn guardar(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new("Guardar").font(rotulo(19.0)));
        // (con el cuadro de Windows abierto tampoco: lo que se guarda es lo que había al abrirlo)
        let libre = self.guardar.va.is_none() && !self.preguntando;
        // (si la forma de la foto ya no es la del tamaño elegido, manda lo que se ve)
        if let Some((w, h)) = TAMANOS[self.guardar.tam].1
            && self.h.estado().forma.is_none_or(|f| (f - w as f64 / h as f64).abs() > 0.005)
        {
            self.guardar.tam = 0;
        }
        const QUE: [(Que, &str, &str); 6] = [
            (Que::Foto, "Foto", "Guardar la foto"),
            (Que::Gif, "GIF", "Guardar el GIF"),
            (Que::Video, "Vídeo", "Guardar el vídeo"),
            (Que::Angulos, "Ángulos", "Guardar los ángulos"),
            (Que::Sesion, "Sesión completa", "Elegir carpeta y hacerlas"),
            (Que::Tanda, "Varias skins a la vez", "Elegir carpeta y hacerlas"),
        ];
        let que = self.guardar.que;
        let v = QUE.map(|q| (q.1, q.0 == que));
        let (a, b) = (App::opciones(ui, &v[..3], 3, libre), App::opciones(ui, &v[3..], 2, libre));
        if let Some(i) = a.or(b.map(|i| i + 3)) {
            self.guardar.que = QUE[i].0;
        }
        let sin_fondo = self.h.estado().fondo.tipo == TipoFondo::Transparente;
        match que {
            Que::Foto => self.guardar_foto(ui, libre, sin_fondo),
            Que::Gif | Que::Video => {
                titulo(ui, "Movimiento");
                const M: [(Mov, &str); 3] = [(Mov::Vuelta, "Una vuelta"), (Mov::Mece, "Se mece"), (Mov::Nada, "Solo su animación")];
                if let Some(i) = App::opciones(ui, &M.map(|m| (m.1, m.0 == self.guardar.mov)), 1, libre) {
                    self.guardar.mov = M[i].0;
                }
                ui.add_enabled_ui(libre, |ui| desliza(ui, "Duración", &mut self.guardar.segundos, (2.0, 12.0), 1.0, |v| format!("{v} s")));
                if que == Que::Gif {
                    titulo(ui, "Para");
                    if let Some(i) = App::opciones(ui, &[0, 1, 2].map(|i| (LIMITES[i].0, i == self.guardar.limite)), 1, libre) {
                        self.guardar.limite = i;
                    }
                }
                if sin_fondo {
                    nota(
                        ui,
                        if que == Que::Gif {
                            "Saldrá sin fondo y sin la sombra del suelo: un GIF no tiene medias transparencias."
                        } else {
                            "Un vídeo no puede ir sin fondo: saldrá con el color a juego."
                        },
                    );
                }
            }
            Que::Tanda => {}
            Que::Angulos => nota(ui, "Seis ángulos en una sola imagen, con tu luz y tu fondo."),
            Que::Sesion => {
                nota(ui, "Fotos y GIF de presentación, con tu luz y tu fondo. Quita las que no quieras.");
                ui.spacing_mut().item_spacing.y = 2.0;
                for t in self.tomas() {
                    let mut on = !self.guardar.fuera.contains(&t.nombre);
                    let n = if t.gif.is_some() { format!("{} (GIF)", t.nombre) } else { t.nombre.clone() };
                    if ui.add_enabled_ui(libre, |ui| marca(ui, &n, &mut on)).inner.changed() {
                        if on {
                            self.guardar.fuera.remove(&t.nombre);
                        } else {
                            self.guardar.fuera.insert(t.nombre);
                        }
                    }
                }
            }
        }
        if que == Que::Tanda {
            self.guardar_tanda(ui, libre, sin_fondo);
        }
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        match self.guardar.va {
            Some(v) => {
                ui.painter().rect_filled(r, CornerRadius::same(R), HUECO);
                ui.painter().rect_filled(dentro(r, 0.0, 0.0, r.width() * v, 40.0), CornerRadius::same(R), self.tema.acento.gamma_multiply(0.45));
                escribe(ui.painter(), r, Align2::CENTER_CENTER, &porc(v as f64), medio(13.5), PAPEL);
                ui.add_space(4.0);
                if self.llano(ui, "Cancelar", true) {
                    self.obrero.cancela_foto();
                }
            }
            None => {
                let n = QUE.iter().find(|q| q.0 == que).map_or("Guardar", |q| q.2);
                if boton(ui, r, n, libre && !self.figuras.is_empty(), true).clicked() {
                    self.pide_donde();
                }
            }
        }
    }
    /// Qué skins de la lista abierta se hacen. Sale la lista que se esté viendo: buscar también sirve para marcar.
    fn guardar_tanda(&mut self, ui: &mut Ui, libre: bool, sin_fondo: bool) {
        self.prepara_tanda();
        nota(ui, "Una foto de cada una, como la que ves: misma pose, luz, fondo y encuadre. Si el título es el nombre del Pokémon, en cada una va el suyo.");
        let de = self.carpeta.as_ref().map_or("Cobblemon".into(), |p| nombre_carpeta(p));
        titulo(ui, &format!("{de}: {} de {}", self.guardar.tanda.len(), self.fichas().len()));
        let ven: Vec<(lector::skin::Origen, String)> = self.encontrados.iter().map(|i| &self.fichas()[*i]).map(|f| (f.fuente.clone(), f.entero())).collect();
        let buscando = !self.busca.trim().is_empty();
        let n = if buscando { ["Marcar las que salen", "Quitar las que salen"] } else { ["Todas", "Ninguna"] };
        match App::opciones(ui, &n.map(|n| (n, false)), if buscando { 1 } else { 2 }, libre && !ven.is_empty()) {
            Some(0) => self.guardar.tanda.extend(ven.iter().map(|x| x.0.clone())),
            Some(_) => ven.iter().for_each(|x| _ = self.guardar.tanda.remove(&x.0)),
            None => {}
        }
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let w = ui.available_width();
            ScrollArea::vertical().id_salt("tanda").max_height(220.0).min_scrolled_height(220.0).show_rows(ui, 26.0, ven.len(), |ui, cuales| {
                ui.set_min_width(w - 12.0);
                for i in cuales {
                    let (o, n) = &ven[i];
                    let mut on = self.guardar.tanda.contains(o);
                    if ui.push_id(i, |ui| ui.add_enabled_ui(libre, |ui| marca(ui, n, &mut on)).inner).inner.changed() {
                        if on {
                            self.guardar.tanda.insert(o.clone());
                        } else {
                            self.guardar.tanda.remove(o);
                        }
                    }
                }
            });
        });
        titulo(ui, "También");
        ui.add_enabled_ui(libre, |ui| {
            marca(ui, "Su shiny, si tiene", &mut self.guardar.tanda_shiny);
            marca(ui, "Cada textura, si trae varias", &mut self.guardar.tanda_trajes);
        });
        self.guardar_foto(ui, libre, sin_fondo);
    }
    fn guardar_foto(&mut self, ui: &mut Ui, libre: bool, sin_fondo: bool) {
        titulo(ui, "Tamaño");
        let (vw, vh) = self.tam_vista;
        for (i, (n, t)) in TAMANOS.iter().enumerate() {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
            let on = self.guardar.tam == i;
            let s = opcion(ui, r, n, on, libre);
            let (w, h) = t.unwrap_or_else(|| {
                let k = (self.guardar.escala as f64).min(16384.0 / vw.max(vh) as f64);
                ((vw as f64 * k).round() as u32, (vh as f64 * k).round() as u32)
            });
            let k = w as f32 / h as f32;
            let m = if k >= 1.0 { vec2(30.0f32.min(20.0 * k), 30.0f32.min(20.0 * k) / k) } else { vec2(20.0 * k, 20.0) };
            let c = if on { PAPEL } else { TENUE };
            ui.painter().rect_stroke(Rect::from_center_size(pos2(r.left() + 27.0, r.center().y), m), CornerRadius::same(2), Stroke::new(1.5, c), StrokeKind::Inside);
            escribe(ui.painter(), dentro(r, 54.0, 0.0, 130.0, 38.0), Align2::LEFT_CENTER, n, medio(13.5), c);
            escribe(ui.painter(), dentro(r, 150.0, 0.0, r.width() - 161.0, 38.0), Align2::RIGHT_CENTER, &format!("{w} × {h}"), texto(12.0), TENUE);
            if s.clicked() {
                self.guardar.tam = i;
                if let Some((w, h)) = t {
                    self.h.cambia(&format!("forma para {n}"), None, |e| {
                        e.forma = Some(*w as f64 / *h as f64);
                        App::reencuadra(e);
                    });
                }
            }
        }
        if self.guardar.tam == 0
            && let Some(i) = App::opciones(ui, &[("×1", 1), ("×2", 2), ("×4", 4), ("×8", 8)].map(|(n, x)| (n, self.guardar.escala == x)), 4, libre)
        {
            self.guardar.escala = 1 << i;
        }
        titulo(ui, "Formato");
        if let Some(i) = App::opciones(ui, &[("PNG", !self.guardar.jpg), ("JPG", self.guardar.jpg)], 2, libre) {
            self.guardar.jpg = i == 1;
        }
        if sin_fondo {
            nota(ui, if self.guardar.jpg { "Un JPG no puede ir sin fondo: saldrá con el color a juego." } else { "Saldrá con el fondo transparente." });
        }
    }

    // ---------------------------------------------------------------- «Mis escenas»
    fn escenas(&mut self, ui: &mut Ui) {
        ui.label(egui::RichText::new("Mis escenas").font(rotulo(19.0)));
        nota(ui, "Se guardan solas mientras trabajas.");
        if self.llano(ui, "Escena nueva", self.guardar.va.is_none()) {
            self.cambia_escena(&ui.ctx().clone(), None, false);
        }
        for g in self.lista.clone() {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.0), Sense::hover());
            let on = self.id.as_ref() == Some(&g.id);
            ui.painter().rect_filled(r, CornerRadius::same(R), HUECO);
            let c = dentro(r, 7.0, 7.0, 72.0, 72.0);
            if self.fotos_escena.get(&g.id).is_none_or(|f| f.0 + 1 < g.fecha)
                && let Some(i) = std::fs::read(self.datos.foto_escena(&g.id)).ok().and_then(|b| lector::fuente::Imagen::lee(&b).ok())
            {
                self.fotos_escena.insert(g.id.clone(), (g.fecha, textura(ui.ctx(), "escena", &i)));
            }
            ui.push_id(&g.id, |ui| {
                let cambia = self.renombra.as_ref().is_some_and(|x| x.0 == g.id);
                let s = zona(ui, r, "abre", &format!("Abrir {}", g.titulo()), !cambia, Some(on));
                if s.hovered() {
                    ui.painter().rect_filled(r, CornerRadius::same(R), HUECO);
                }
                match self.fotos_escena.get(&g.id) {
                    Some(f) => egui::Image::new(&f.1).corner_radius(6).paint_at(ui, c),
                    None => _ = ui.painter().rect_filled(c, CornerRadius::same(6), HUECO),
                }
                if on {
                    marco(ui, r, 1.5);
                }
                if let Some((_, mut t)) = self.renombra.take_if(|x| x.0 == g.id) {
                    let e = ui.put(dentro(r, 89.0, 12.0, r.width() - 98.0, 26.0), TextEdit::singleline(&mut t).font(rotulo(14.0)).background_color(CAMPO));
                    if e.lost_focus() {
                        if !ui.input(|i| i.key_pressed(Key::Escape)) {
                            self.renombra(&g.id, &t);
                        }
                    } else {
                        e.request_focus();
                        self.renombra = Some((g.id.clone(), t));
                    }
                } else {
                    escribe(ui.painter(), dentro(r, 91.0, 12.0, r.width() - 100.0, 22.0), Align2::LEFT_CENTER, g.titulo(), rotulo(14.0), PAPEL);
                }
                escribe(ui.painter(), dentro(r, 91.0, 33.0, r.width() - 100.0, 18.0), Align2::LEFT_CENTER, &cuando(g.fecha), texto(12.0), TENUE);
                let b = |k: f32| dentro(r, r.width() - 90.0 + k * 28.0, 54.0, 27.0, 27.0);
                if !on && boton_icono(ui, b(-1.0), "junta", "Juntar con la escena abierta", true, None).clicked() {
                    self.junta_escena(&g);
                } else if boton_icono(ui, b(0.0), "texto", "Cambiar el nombre", true, None).clicked() {
                    self.renombra = Some((g.id.clone(), g.titulo().into()));
                } else if boton_icono(ui, b(1.0), "duplica", "Duplicar la escena", true, None).clicked() {
                    if on {
                        self.autoguarda(&ui.ctx().clone(), true);
                    }
                    if let Err(e) = self.datos.duplica_escena(&g.id) {
                        self.avisa(format!("No se pudo duplicar: {e}"), true);
                    }
                    self.lee_lista();
                } else if boton_icono(ui, b(2.0), "quita", "Borrar", true, None).clicked() {
                    self.borra_escena(&g.id);
                } else if s.clicked() && !on {
                    self.cambia_escena(&ui.ctx().clone(), Some(g.id.clone()), false);
                }
            });
        }
        if self.lista.is_empty() {
            nota(ui, "Aún no hay ninguna: aparecerá aquí en cuanto cambies algo.");
        }
        if self.rotas > 0 {
            nota(ui, &format!("Hay {} que no se pueden leer: su archivo está dañado. Siguen en la carpeta «escenas».", self.rotas));
        }
        if !self.borradas.is_empty() {
            titulo(ui, "Borradas");
            for g in self.borradas.iter().take(5).cloned().collect::<Vec<_>>() {
                ui.push_id(&g.id, |ui| {
                    if self.llano(ui, &format!("Recuperar {}, {}", g.titulo(), cuando(g.fecha).to_lowercase()), true) {
                        self.hace(&ui.ctx().clone(), crate::Accion::Recupera(g.id.clone()));
                    }
                });
            }
        }
        titulo(ui, &format!("Cobblemon Studio {}", crate::al_dia::VERSION));
        if let Some(v) = self.nueva.as_ref().map(|n| n.version.clone())
            && self.llano(ui, &format!("Actualizar a la {v}"), self.guardar.va.is_none())
        {
            self.hace(&ui.ctx().clone(), crate::Accion::Actualiza);
        }
        nota(ui, &format!("{} modelos de The Cobblemon Team (cobblemon.com), con licencia CC BY-NC 3.0 (sin uso comercial).", self.catalogo.len()));
    }

    // ---------------------------------------------------------------- avisos
    fn pinta_avisos(&mut self, ui: &mut Ui, centro: f32) {
        let ahora = Instant::now();
        self.avisos.retain(|a| a.hasta > ahora);
        let r = ui.max_rect();
        let (mut y, mut hace) = (r.top() + 66.0, None);
        for (i, a) in self.avisos.iter().enumerate() {
            let wb = a.accion.as_ref().map_or(0.0, |x| ancho(ui, x.0, rotulo(13.5)) + 38.0);
            let g = ui.painter().layout(a.texto.clone(), texto(14.0), PAPEL, (r.width() * 0.6).min(560.0));
            let (w, h) = (g.size().x + 32.0 + wb, g.size().y.max(32.0) + 18.0);
            let q = Rect::from_center_size(pos2(centro, y + h / 2.0), vec2(w, h));
            let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Middle, ui.scope_id().with("avisos")));
            p.rect_filled(q.translate(vec2(0.0, 4.0)).expand(3.0), CornerRadius::same(13), Color32::from_black_alpha(70));
            p.rect_filled(q, CornerRadius::same(11), OSCURO);
            if a.mal {
                p.rect_stroke(q, CornerRadius::same(11), Stroke::new(1.0, MAL.gamma_multiply(0.6)), StrokeKind::Inside);
            }
            p.galley(pos2(q.left() + 16.0, q.center().y - g.size().y / 2.0), g, PAPEL);
            // (para los lectores de pantalla)
            ui.interact(q, ui.scope_id().with(("dice", i)), Sense::hover()).widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &a.texto));
            if let Some((n, x)) = &a.accion {
                let b = Rect::from_min_size(pos2(q.right() - wb + 4.0, q.center().y - 16.0), vec2(wb - 14.0, 32.0));
                egui::Area::new(ui.scope_id().with(("aviso", i))).order(egui::Order::Foreground).fixed_pos(b.min).show(ui.ctx(), |ui| {
                    let (b, _) = ui.allocate_exact_size(b.size(), Sense::hover());
                    if boton(ui, b, n, true, false).clicked() {
                        hace = Some((i, x.clone()));
                    }
                });
            }
            y += h + 8.0;
        }
        if let Some((i, x)) = hace {
            self.avisos.remove(i);
            self.hace(&ui.ctx().clone(), x);
        }
        if let Some(t) = self.avisos.iter().map(|a| a.hasta).min() {
            ui.ctx().request_repaint_after(t.saturating_duration_since(ahora));
        }
    }
}

/// `arm_left2` → `Brazo izq. 2`
pub fn bonito_hueso(b: &str) -> String {
    let en = |p: &str| match p {
        "l" | "left" => "izq.".into(),
        "r" | "right" => "der.".into(),
        "head" => "cabeza".into(),
        "body" => "cuerpo".into(),
        "arm" => "brazo".into(),
        "leg" => "pierna".into(),
        "wing" => "ala".into(),
        "tail" => "cola".into(),
        "hand" => "mano".into(),
        "foot" => "pie".into(),
        "neck" => "cuello".into(),
        "ear" => "oreja".into(),
        "eye" => "ojo".into(),
        "mouth" => "boca".into(),
        "angle" | "pivot" => String::new(), // (huesos de apoyo: se llaman como la parte que mueven)
        p => p.to_string(),
    };
    let mut t = String::new();
    for c in b.to_lowercase().chars() {
        // (el número, separado)
        if c.is_ascii_digit() && !t.ends_with(|x: char| x.is_ascii_digit() || x == ' ') {
            t.push(' ');
        }
        t.push(if "_-.".contains(c) { ' ' } else { c });
    }
    con_mayuscula(&t.split_whitespace().map(en).filter(|p| !p.is_empty()).collect::<Vec<String>>().join(" "))
}

/// «Hoy, 18:05», «Ayer, 9:30» o «18 dic, 21:00», en la hora del equipo.
fn cuando(seg: u64) -> String {
    let (dia, h, m) = crate::reloj::local(seg);
    let hoy = crate::reloj::local(crate::datos::ahora()).0;
    let d = match hoy - dia {
        0 => "Hoy".into(),
        1 => "Ayer".into(),
        _ => crate::reloj::fecha(dia),
    };
    format!("{d}, {h}:{m:02}")
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn huesos() {
        assert_eq!((bonito_hueso("arm_left2"), bonito_hueso("head_angle"), bonito_hueso("Wing_Open_R")), ("Brazo izq. 2".into(), "Cabeza".into(), "Ala open der.".into()));
    }
}
