//! El GIF, como los buenos codificadores: cada cuadro lleva SU paleta, sacada solo de lo que cambia, y un píxel solo se repinta si
//! su color de verdad se ha alejado de lo que ya se ve. Lo que apenas cambia no se toca: no parpadea y pesa menos.
use lector::fuente::Imagen;
use std::collections::HashMap;

/// Tamaño, colores y tolerancia de cada intento: si pasa del límite, el siguiente.
const INTENTOS: [(f64, usize, i32); 12] = [
    (1.0, 255, 3),
    (1.0, 255, 5),
    (1.0, 255, 7),
    (1.0, 255, 10),
    (1.0, 200, 13),
    (0.92, 200, 12),
    (0.84, 160, 12),
    (0.76, 128, 14),
    (0.62, 96, 16),
    (0.48, 64, 18),
    (0.38, 48, 20),
    (0.3, 32, 24),
];
/// Cuánto tiene que mejorar un color nuevo (en distancia al cuadrado) para cambiar el que se ve.
const MEJORA: i32 = 2;
/// El índice de «aquí no cambia nada».
const NADA: u8 = 255;

/// Los cuadros, guardados sin pérdida pero apretados: doce segundos sin comprimir son cientos de megas.
pub struct Gif {
    pub ancho: u32,
    pub alto: u32,
    pub fps: u32,
    /// Sin fondo: en un GIF lo transparente es todo o nada, así que cada cuadro va entero y borra el anterior.
    pub hueco: bool,
    cuadros: Vec<Vec<u8>>,
}

impl Gif {
    pub fn nuevo(ancho: u32, alto: u32, fps: u32, hueco: bool) -> Gif {
        Gif { ancho, alto, fps, hueco, cuadros: vec![] }
    }
    pub fn suma(&mut self, i: &Imagen) -> Result<(), String> {
        use image::ImageEncoder;
        use image::codecs::png::{CompressionType, FilterType, PngEncoder};
        let mut b = Vec::new();
        PngEncoder::new_with_quality(&mut b, CompressionType::Fast, FilterType::Up).write_image(&i.rgba, i.w, i.h, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
        self.cuadros.push(b);
        Ok(())
    }
    /// El GIF, por debajo de `limite` bytes si se puede (0: sin límite). `sigue`: cuánto va; `false` lo deja.
    pub fn saca(&self, limite: usize, sigue: &(dyn Fn(f32) -> bool + Sync)) -> Result<Vec<u8>, String> {
        let mut mejor: Vec<u8> = Vec::new();
        for (n, (k, colores, tol)) in INTENTOS.into_iter().enumerate() {
            let avance = |x: f32| sigue((n as f32 + x) / INTENTOS.len() as f32);
            let b = self.codifica(k, colores, tol, limite, &avance)?;
            if let Some(b) = b {
                mejor = b;
                break;
            }
        }
        // (ni el más pequeño cabe: se da igualmente, y quien lo pide decide)
        if mejor.is_empty() {
            self.codifica(INTENTOS[INTENTOS.len() - 1].0, INTENTOS[INTENTOS.len() - 1].1, INTENTOS[INTENTOS.len() - 1].2, 0, &|_| sigue(0.99)).map(Option::unwrap_or_default)
        } else {
            Ok(mejor)
        }
    }

    /// `None`: se ha pasado del límite (se deja en cuanto pasa).
    fn codifica(&self, k: f64, colores: usize, tol: i32, limite: usize, sigue: &dyn Fn(f32) -> bool) -> Result<Option<Vec<u8>>, String> {
        const BAYER: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
        let (w, h) = ((self.ancho as f64 * k).round() as usize, (self.alto as f64 * k).round() as usize);
        let n = w * h;
        let mut out = b"GIF89a".to_vec();
        let w16 = |out: &mut Vec<u8>, v: usize| out.extend((v as u16).to_le_bytes());
        w16(&mut out, w);
        w16(&mut out, h);
        out.extend([0x70, 0, 0]); // (sin paleta común)
        out.extend([0x21, 0xff, 11]);
        out.extend(b"NETSCAPE2.0");
        out.extend([3, 1, 0, 0, 0]);
        let pausa = (100.0 / self.fps as f64).round() as usize;
        // lo que se ve, y el color de verdad que se quiso pintar: si vuelve a pedirse el mismo, no hay nada que hacer
        let (mut visto, mut pedido) = (vec![[-1000i32; 3]; n], vec![[-1000i32; 3]; n]);
        let (mut obj, mut cambia) = (vec![[0i32; 3]; n], vec![false; n]);
        // el último cuadro espera aquí: si el siguiente no cambia nada, dura más
        let mut espera: Option<(usize, Vec<u8>)> = None;
        let dist = |a: [i32; 3], b: [i32; 3]| 2 * (a[0] - b[0]).pow(2) + 4 * (a[1] - b[1]).pow(2) + 3 * (a[2] - b[2]).pow(2);
        for (num, c) in self.cuadros.iter().enumerate() {
            if !sigue(num as f32 / self.cuadros.len() as f32) {
                return Err("cancelado".into());
            }
            let i = image::load_from_memory(c).map_err(|e| e.to_string())?.into_rgba8();
            // (lo marcado como fondo se queda marcado: al encoger, el que manda es el píxel del centro)
            let d = if (w, h) == (self.ancho as usize, self.alto as usize) { i } else { encoge(&i, w as u32, h as u32) };
            let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
            let (mut hist, mut fondos): (HashMap<u32, f32>, HashMap<[i32; 3], u32>) = Default::default();
            for (q, p) in d.as_raw().chunks_exact(4).enumerate() {
                cambia[q] = false;
                if self.hueco && p[3] < 150 {
                    continue; // (también se va la sombra del suelo: a medias no puede ser)
                }
                let fondo = !self.hueco && (p[3] == 253 || p[3] == 254);
                let (x, y) = (q % w, q / w);
                let mut c = [p[0] as i32, p[1] as i32, p[2] as i32];
                if fondo && p[3] == 254 {
                    // los tonos del fondo, con una trama fija: no cambia nunca y no sale a escalones
                    let t = (((BAYER[(y & 3) * 4 + (x & 3)] as f64 + 0.5) / 16.0 - 0.5) * 9.0) as f32;
                    c = c.map(|v| (v as f32 + t).clamp(0.0, 255.0) as i32);
                }
                obj[q] = c;
                let clave = ((c[0] as u32 >> 1) << 14) | ((c[1] as u32 >> 1) << 7) | (c[2] as u32 >> 1);
                if self.hueco {
                    // (entero y con paleta nueva: arrastrar los tonos de antes, o una paleta común, va más a tirones)
                    cambia[q] = true;
                    *hist.entry(clave).or_default() += 1.0;
                    continue;
                }
                // (el fondo, casi sin tolerancia: con ella quedaban fantasmas donde había estado el Pokémon)
                if c != pedido[q] && if fondo { dist(c, pedido[q]) > 9 } else { dist(c, visto[q]) > 9 * tol * tol } {
                    cambia[q] = true;
                    (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
                    if fondo {
                        *fondos.entry(c).or_default() += 1; // (el liso va reservado aparte)
                        *hist.entry(clave).or_default() += if p[3] == 253 { 0.0 } else { 0.3 };
                    } else {
                        *hist.entry(clave).or_default() += 1.0;
                    }
                }
            }
            if self.hueco {
                (x0, y0, x1, y1) = (0, 0, w - 1, h - 1);
            } else if hist.is_empty() {
                if let Some(e) = &mut espera {
                    e.0 += pausa;
                }
                continue;
            }
            vuelca(&mut out, espera.take(), self.hueco);
            // los colores exactos del fondo, reservados: si la paleta los redondeara, el cuadro siguiente lo repintaría todo y daría un destello
            let mut exactos: Vec<([i32; 3], u32)> = fondos.into_iter().collect();
            exactos.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            exactos.truncate(4);
            let mut pal = paleta(&hist, colores.min(255) - exactos.len());
            pal.extend(exactos.iter().map(|e| e.0));
            let mut ya: HashMap<[i32; 3], u8> = HashMap::new();
            let (aw, ah) = (x1 - x0 + 1, y1 - y0 + 1);
            let mut idx = vec![NADA; aw * ah];
            for y in 0..ah {
                for x in 0..aw {
                    let q = (y + y0) * w + x + x0;
                    if cambia[q] {
                        let c = *ya.entry(obj[q]).or_insert_with(|| (0..pal.len()).min_by_key(|j| dist(pal[*j], obj[q])).unwrap_or(0) as u8);
                        // (si el que hay ya se parece más que el mejor de esta paleta, se queda: cambiarlo a peor es lo que parpadea)
                        if !self.hueco && dist(visto[q], obj[q]) <= MEJORA * dist(pal[c as usize], obj[q]) {
                            continue;
                        }
                        idx[y * aw + x] = c;
                        (visto[q], pedido[q]) = (pal[c as usize], obj[q]);
                    }
                }
            }
            let mut b = vec![0x2c];
            [x0, y0, aw, ah].into_iter().for_each(|v| w16(&mut b, v));
            b.push(0x87);
            (0..256).for_each(|j| b.extend(pal.get(j).map_or([0; 3], |c| c.map(|v| v as u8))));
            lzw(&idx, &mut b);
            espera = Some((pausa, b));
            if limite > 0 && out.len() > limite {
                return Ok(None);
            }
        }
        vuelca(&mut out, espera, self.hueco);
        out.push(0x3b);
        Ok((limite == 0 || out.len() < limite).then_some(out))
    }
}
fn vuelca(out: &mut Vec<u8>, e: Option<(usize, Vec<u8>)>, hueco: bool) {
    if let Some((pausa, b)) = e {
        out.extend([0x21, 0xf9, 4, if hueco { 9 } else { 5 }]);
        out.extend((pausa as u16).to_le_bytes());
        out.extend([NADA, 0]);
        out.extend(b);
    }
}

/// A otro tamaño, conservando la marca de fondo del píxel del centro.
fn encoge(i: &image::RgbaImage, w: u32, h: u32) -> image::RgbaImage {
    let mut liso = i.clone();
    liso.pixels_mut().filter(|p| p[3] >= 253).for_each(|p| p[3] = 255);
    let mut r = image::imageops::resize(&liso, w, h, image::imageops::FilterType::Triangle);
    for (x, y, p) in r.enumerate_pixels_mut() {
        let c = |v: u32, n: u32, m: u32| (((v as f64 + 0.5) * m as f64 / n as f64) as u32).min(m - 1);
        let o = i.get_pixel(c(x, w, i.width()), c(y, h, i.height()));
        if o[3] == 253 || o[3] == 254 {
            *p = *o;
        }
    }
    r
}

/// Los colores que mejor cubren un histograma: se parte la caja de más varianza y luego cada color va al centro de lo que le toca.
fn paleta(hist: &HashMap<u32, f32>, colores: usize) -> Vec<[i32; 3]> {
    let mut real: Vec<([f32; 3], f32, u32)> = hist.iter().map(|(k, n)| ([(k >> 14 & 127) as f32, (k >> 7 & 127) as f32, (k & 127) as f32], *n, *k)).collect();
    real.sort_by_key(|x| x.2); // (el mismo GIF cada vez)
    // (un color pesa como mucho 1/48: el fondo, que lo ocupa casi todo, se llevaba la paleta)
    let tope = (real.iter().map(|x| x.1).sum::<f32>() / 48.0).max(1.0);
    struct Caja {
        b: Vec<([f32; 3], f32)>,
        n: f32,
        m: [f32; 3],
        v: [f32; 3],
    }
    let caja = |b: Vec<([f32; 3], f32)>| {
        let n: f32 = b.iter().map(|x| x.1).sum::<f32>().max(1e-6);
        let m = [0, 1, 2].map(|k| b.iter().map(|x| x.0[k] * x.1).sum::<f32>() / n);
        let v = [0, 1, 2].map(|k| b.iter().map(|x| (x.0[k] - m[k]).powi(2) * x.1).sum::<f32>() / n);
        Caja { b, n, m, v }
    };
    let mut cajas = vec![caja(real.iter().map(|x| (x.0, x.1.min(tope))).collect())];
    while cajas.len() < colores {
        let peso = |c: &Caja| {
            let k = (0..3).max_by(|a, b| c.v[*a].total_cmp(&c.v[*b])).unwrap();
            (if c.b.len() < 2 { 0.0 } else { c.v[k] * c.n }, k)
        };
        let (i, (s, eje)) = cajas.iter().map(peso).enumerate().max_by(|a, b| a.1.0.total_cmp(&b.1.0)).unwrap();
        if s <= 0.0 {
            break;
        }
        let mut c = cajas.swap_remove(i);
        c.b.sort_by(|x, y| x.0[eje].total_cmp(&y.0[eje]));
        let (mut van, mut corte) = (0.0, 1);
        for j in 0..c.b.len() - 1 {
            van += c.b[j].1;
            corte = j + 1;
            if van >= c.n / 2.0 {
                break;
            }
        }
        let resto = c.b.split_off(corte);
        cajas.extend([caja(c.b), caja(resto)]);
    }
    let mut cen: Vec<[f32; 3]> = cajas.iter().map(|c| c.m).collect();
    for _ in 0..5 {
        let mut sum = vec![[0.0f32; 4]; cen.len()];
        for (x, n, _) in &real {
            let d = |p: &[f32; 3]| 2.0 * (p[0] - x[0]).powi(2) + 4.0 * (p[1] - x[1]).powi(2) + 3.0 * (p[2] - x[2]).powi(2);
            let j = (0..cen.len()).map(|j| (d(&cen[j]), j)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
            let w = n.sqrt(); // (lo raro también cuenta)
            (0..3).for_each(|k| sum[j][k] += x[k] * w);
            sum[j][3] += w;
        }
        for (c, s) in cen.iter_mut().zip(&sum).filter(|x| x.1[3] > 0.0) {
            *c = [0, 1, 2].map(|k| s[k] / s[3]);
        }
    }
    cen.into_iter().map(|c| c.map(|x| ((x * 2.0 + 1.0).round() as i32).clamp(0, 255))).collect()
}

fn lzw(idx: &[u8], out: &mut Vec<u8>) {
    const BORRA: u32 = 256;
    const FIN: u32 = 257;
    out.push(8);
    let mut tabla: HashMap<u32, u32> = HashMap::with_capacity(4096);
    let (mut tam, mut sig) = (9, FIN + 1);
    let (mut acc, mut nb) = (0u32, 0);
    let mut b: Vec<u8> = Vec::with_capacity(idx.len() / 4);
    let mut emite = |c: u32, tam: u32| {
        acc |= c << nb;
        nb += tam;
        while nb >= 8 {
            b.push(acc as u8);
            acc >>= 8;
            nb -= 8;
        }
    };
    emite(BORRA, tam);
    let mut pre = idx[0] as u32;
    for k in &idx[1..] {
        let clave = pre << 8 | *k as u32;
        if let Some(c) = tabla.get(&clave) {
            pre = *c;
            continue;
        }
        emite(pre, tam);
        if sig < 4096 {
            tabla.insert(clave, sig);
            sig += 1;
            if sig > 1 << tam && tam < 12 {
                tam += 1;
            }
        } else {
            emite(BORRA, tam);
            tabla.clear();
            (tam, sig) = (9, FIN + 1);
        }
        pre = *k as u32;
    }
    emite(pre, tam);
    // (el lector ya ha apuntado un código más al leer el último: si con él se llena, espera el fin con un bit más)
    if sig == 1 << tam && tam < 12 {
        tam += 1;
    }
    emite(FIN, tam);
    emite(0, 7);
    for t in b.chunks(255) {
        out.push(t.len() as u8);
        out.extend(t);
    }
    out.push(0);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use image::AnimationDecoder;
    /// Un cuadrado de muchos colores que se mueve sobre un degradado marcado como fondo.
    fn cuadro(n: u32, hueco: bool) -> Imagen {
        let i = image::RgbaImage::from_fn(120, 80, |x, y| {
            let (cx, cy) = (20 + n * 4, 25);
            if (cx..cx + 30).contains(&x) && (cy..cy + 30).contains(&y) {
                image::Rgba([((x - cx) * 8) as u8, ((y - cy) * 8) as u8, 120, 255])
            } else if hueco {
                image::Rgba([0; 4])
            } else {
                image::Rgba([40, 60 + y as u8, 120, 254])
            }
        });
        Imagen { w: 120, h: 80, rgba: i.into_raw() }
    }
    fn lee(b: &[u8]) -> Vec<image::Frame> {
        image::codecs::gif::GifDecoder::new(std::io::Cursor::new(b)).unwrap().into_frames().collect_frames().unwrap()
    }
    #[test]
    fn se_ve_lo_que_se_metio() {
        let mut g = Gif::nuevo(120, 80, 25, false);
        (0..12).for_each(|n| g.suma(&cuadro(n, false)).unwrap());
        g.suma(&cuadro(11, false)).unwrap(); // (uno repetido: el anterior dura el doble)
        let b = g.saca(0, &|_| true).unwrap();
        let fs = lee(&b);
        assert_eq!(fs.len(), 12);
        assert_eq!((fs[0].delay().numer_denom_ms().0, fs[11].delay().numer_denom_ms().0), (40, 80));
        for (n, f) in fs.iter().enumerate() {
            let o = cuadro(n as u32, false);
            let d: u64 = f.buffer().as_raw().chunks(4).zip(o.rgba.chunks(4)).map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k]) as u64).sum::<u64>()).sum();
            assert!((d as f64) / (120.0 * 80.0 * 3.0) < 3.5, "el cuadro {n} no se parece: {}", d as f64 / 28800.0);
        }
        assert_eq!(b, g.saca(0, &|_| true).unwrap());
    }
    #[test]
    fn sin_fondo_y_con_limite() {
        let mut g = Gif::nuevo(120, 80, 25, true);
        (0..5).for_each(|n| g.suma(&cuadro(n, true)).unwrap());
        let fs = lee(&g.saca(0, &|_| true).unwrap());
        // donde estuvo el cuadrado en el primer cuadro, en el último no queda nada
        assert!(fs[0].buffer().get_pixel(22, 40)[3] == 255 && fs[4].buffer().get_pixel(22, 40)[3] == 0);
        let mut g = Gif::nuevo(120, 80, 25, false);
        (0..20).for_each(|n| g.suma(&cuadro(n, false)).unwrap());
        let entero = g.saca(0, &|_| true).unwrap().len();
        let menos = g.saca(entero * 2 / 3, &|_| true).unwrap();
        assert!(menos.len() < entero * 2 / 3 && lee(&menos).len() == 20, "{} de {entero}", menos.len());
        assert_eq!(g.saca(0, &|_| false).unwrap_err(), "cancelado");
    }
    /// Lo que se aclara poco a poco no puede ir a tirones, ni con algo al lado que cambie la paleta en cada cuadro.
    #[test]
    fn lo_suave_no_va_a_tirones() {
        let mut g = Gif::nuevo(120, 80, 25, false);
        for n in 0..24u32 {
            let i = image::RgbaImage::from_fn(120, 80, |x, y| {
                if x < 60 {
                    let (a, b) = ((x / 6 * 12 + n) as u8, (y / 8 * 10 + n) as u8);
                    image::Rgba([60 + a, 50 + b, 90 + a / 3 + b / 3, 255])
                } else {
                    image::Rgba([(x * 4 + n * 31) as u8, (y * 3 + n * 47) as u8, (x * y / 8 + n * 19) as u8, 255])
                }
            });
            g.suma(&Imagen { w: 120, h: 80, rgba: i.into_raw() }).unwrap();
        }
        let fs = lee(&g.saca(0, &|_| true).unwrap());
        let salto = |n: usize, x, y| (0..2).map(|k| fs[n - 1].buffer().get_pixel(x, y)[k].abs_diff(fs[n].buffer().get_pixel(x, y)[k])).max().unwrap();
        let malos = (1..fs.len()).map(|n| (0..80).flat_map(|y| (0..60).map(move |x| (x, y))).filter(|(x, y)| salto(n, *x, *y) > 7).count()).sum::<usize>();
        // (con la tolerancia de antes, un 9 %)
        let parte = 100.0 * malos as f64 / (23.0 * 4800.0);
        assert!(parte < 6.0, "da tirones el {parte:.3} %");
    }
    #[test]
    fn muchos_colores_al_azar() {
        // (llena la tabla del compresor una y otra vez)
        let mut s = 1u32;
        let mut azar = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 24) as u8
        };
        for lado in [1u32, 2, 17, 64, 200] {
            let rgba: Vec<u8> = (0..lado * lado).flat_map(|_| [azar() & 0xe0, azar() & 0xc0, azar() & 0xc0, 255]).collect();
            let mut g = Gif::nuevo(lado, lado, 25, false);
            g.suma(&Imagen { w: lado, h: lado, rgba: rgba.clone() }).unwrap();
            let f = lee(&g.saca(0, &|_| true).unwrap());
            let peor = f[0].buffer().as_raw().iter().zip(&rgba).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(peor < 40, "{lado}: {peor}");
        }
    }
}
