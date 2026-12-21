//! El dibujo en la tarjeta gráfica.
use crate::camara::{Encuadre, Medida, Puesta, Trozo, ejes, encuadra};
use crate::escena::{Camara, Escena, TipoFondo};
use crate::luz::{BORDE_SOMBRA, LADO_SOMBRA, Puestas, color, color_a_juego, halton};
use crate::particulas::Cuadro;
use crate::posa::Figura;
use glam::{DMat4, DVec3, Mat4};
use lector::Res;
use lector::fuente::Imagen;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use wgpu::util::DeviceExt;
use wgpu::*;

// (sin conversión automática a sRGB: lo translúcido y los bordes se mezclan ya codificados, como siempre)
const COLOR: TextureFormat = TextureFormat::Rgba8Unorm;
const SUMA: TextureFormat = TextureFormat::Rgba32Float;
const HALO: TextureFormat = TextureFormat::Rgba16Float;
const FONDO: TextureFormat = TextureFormat::Depth32Float;
/// Las fotos grandes se pintan por trozos de este lado.
const TROZO: u32 = 2048;
const ALTO_HALO: u32 = 480;
const SIN_TARJETA: &str = "Este equipo no tiene una tarjeta gráfica compatible, o le faltan sus controladores (hace falta DirectX 12 o Vulkan).";
/// Lo que se adelantan las capas para no pelearse con lo de debajo: 2 pasos de una profundidad de 24 bits. Con más, los párpados
/// escondidos detrás del ojo asomaban.
const ADELANTO: f32 = 2.0 / 16777215.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertice {
    pos: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    recibe: f32,
}
const VERTICE: VertexBufferLayout<'static> =
    VertexBufferLayout { array_stride: 36, step_mode: VertexStepMode::Vertex, attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32] };

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct UPasada {
    vp: Mat4,
    sombra: Mat4,
    cielo: [f32; 4],
    tierra: [f32; 4],
    focos: [[f32; 4]; 6],
    som: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct UPlano {
    a: [f32; 4],
    b: [f32; 4],
    c1: [f32; 4],
    c2: [f32; 4],
    trozo: [f32; 4],
    ojo: [f32; 4],
    rayo: Mat4,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Mezcla {
    Tapa,
    Normal,
    Suma,
}
/// Cómo se pinta algo: lo que obliga a cambiar de tubería.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Modo {
    mezcla: Mezcla,
    profundidad: bool,
    dos_caras: bool,
    muestras: u32,
}
struct Material {
    modo: Modo,
    textura: Arc<Imagen>,
    u: [f32; 12],
}
/// Un trozo de la lista de índices con el mismo material.
struct Tramo {
    material: usize,
    de: u32,
    a: u32,
}
/// (orden, profundidad de lejos a cerca, número), material e índices, contados desde su primer vértice.
type Pieza<'a> = ((i32, f64, usize), usize, u32, &'a [u8]);
/// Los índices de un cuadro suelto: el suelo, una partícula.
const CUADRO: [u8; 6] = [0, 2, 1, 2, 3, 1];
/// Todo lo que hay, ya colocado. Se hace una vez por dibujo y sirve para lo pintado, lo que brilla y la sombra.
struct Malla {
    vertices: Buffer,
    /// El primer vértice de cada cubo de cada Pokémon; `OCULTO` en los que no se ven.
    cubos: Vec<Vec<u32>>,
    particulas: Vec<(Cuadro, u32)>,
}
const OCULTO: u32 = u32::MAX;
struct Lote {
    vertices: Buffer,
    indices: Buffer,
    materiales: Vec<(Modo, BindGroup, BindGroup)>,
    tramos: Vec<Tramo>,
}

/// Lo que da sombra: vértices, índices, y qué textura dice dónde tapa cada trozo.
struct Tapan {
    vertices: Buffer,
    indices: Buffer,
    tramos: Vec<(BindGroup, BindGroup, u32, u32)>,
}
/// Lo del resplandor: sus lienzos y sus pasadas, que de un dibujo a otro son los mismos.
struct Halo {
    nitido: Texture,
    hondo: TextureView,
    junto: Texture,
    /// Qué se pinta, con qué y dónde, por orden.
    pasos: Vec<(&'static str, TextureFormat, BindGroup, TextureView)>,
}
/// Los lienzos de un tamaño: la pasada, con 4 muestras por píxel, y dos para ir sumando por turnos.
struct Lienzos {
    color4: Texture,
    hondo: Texture,
    una: Texture,
    sumas: [Texture; 2],
}
impl Lienzos {
    fn nuevos(d: &Device, w: u32, h: u32) -> Lienzos {
        let l = |f, m| lienzo(d, w, h, f, m);
        Lienzos { color4: l(COLOR, 4), hondo: l(FONDO, 4), una: l(COLOR, 1), sumas: [l(SUMA, 1), l(SUMA, 1)] }
    }
    /// Donde está la suma de las `n` primeras pasadas.
    fn suma(&self, n: u32) -> &Texture {
        &self.sumas[n as usize % 2]
    }
}

/// La vista en pantalla: lo que lleva pintado, para ir afinándolo mientras nada cambie.
#[derive(Default)]
pub struct Vivo {
    lienzos: Option<Lienzos>,
    escena: Option<(Plano, Lote, Tapan, Option<(Texture, Texture)>)>,
    halo: Option<Halo>,
    hechas: u32,
    fino: bool,
    fin: Option<Texture>,
}
impl Vivo {
    pub fn textura(&self) -> Option<&Texture> {
        self.fin.as_ref()
    }
    /// ¿Es ya la foto final?
    pub fn acabada(&self) -> bool {
        self.fino && self.hechas >= crate::PASADAS
    }
}

/// Qué foto se quiere.
pub struct Pedido<'a> {
    pub ancho: u32,
    pub alto: u32,
    pub pasadas: u32,
    /// Sin fondo, aunque la escena lo tenga.
    pub transparente: bool,
    /// Lo que es solo fondo sale con opacidad 253 (liso) o 254, para que el GIF lo trate aparte.
    pub marca: bool,
    /// Se le cuenta cuánto va (0…1); si devuelve `false`, se deja.
    pub sigue: &'a dyn Fn(f32) -> bool,
}
impl Pedido<'_> {
    pub fn nuevo(ancho: u32, alto: u32) -> Pedido<'static> {
        Pedido { ancho, alto, pasadas: crate::PASADAS, transparente: false, marca: false, sigue: &|_| true }
    }
}

/// Lo que hay que saber de la escena antes de pintarla.
struct Plano {
    puesta: Puesta,
    luces: Puestas,
    piso: f64,
    radio: f64,
}

pub struct Motor {
    pub tarjeta: AdapterInfo,
    /// Las capas, sin la sombra del propio Pokémon, como las pintaba Cobblemon Studio. Solo para comparar fotos.
    pub como_antes: bool,
    /// La parte señalada con el ratón (Pokémon y hueso): en la vista sale más clara.
    pub luce: Option<(u32, usize)>,
    d: Device,
    q: Queue,
    g_pasada: BindGroupLayout,
    g_sombra: BindGroupLayout,
    g_material: BindGroupLayout,
    g_textura: BindGroupLayout,
    g_plano: BindGroupLayout,
    l_escena: PipelineLayout,
    l_plano: PipelineLayout,
    s_escena: ShaderModule,
    s_plano: ShaderModule,
    t_sombra: RenderPipeline,
    t_escena: HashMap<Modo, RenderPipeline>,
    t_plano: HashMap<(&'static str, TextureFormat), RenderPipeline>,
    suave: Sampler,
    suave_vuelta: Sampler,
    sombras: Texture,
    negro: Texture,
    texturas: HashMap<usize, (Weak<Imagen>, BindGroup)>,
    blanca: Arc<Imagen>,
    fondo: Option<(std::path::PathBuf, Texture)>,
    /// Lo de la última foto, por si la siguiente es igual de grande.
    halo: Option<Halo>,
    lienzos: Option<Lienzos>,
}

fn v4(c: [f64; 3]) -> [f32; 4] {
    [c[0] as f32, c[1] as f32, c[2] as f32, 0.0]
}
fn vista(t: &Texture) -> TextureView {
    t.create_view(&Default::default())
}

impl Motor {
    /// `floja`: con el dibujado por procesador de Windows, para probar.
    pub fn nuevo(floja: bool) -> Res<Motor> {
        let i = Instance::new(InstanceDescriptor::new_without_display_handle_from_env());
        let pide = RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, force_fallback_adapter: floja, ..Default::default() };
        let a = pollster::block_on(i.request_adapter(&pide)).map_err(|_| SIN_TARJETA)?;
        // (el dibujado por procesador de Windows no pinta nada de esto: mejor decirlo que dar una foto vacía)
        if !floja && a.get_info().device_type == DeviceType::Cpu {
            return Err(SIN_TARJETA.into());
        }
        Motor::aparte(&a)
    }

    /// Con su propio canal a la tarjeta. El de la ventana no se puede compartir con otro hilo: cada vez que cambia de tamaño necesita
    /// que por él no pase nada más, y si pasa, la app se rompe.
    pub fn aparte(a: &Adapter) -> Res<Motor> {
        let pide = DeviceDescriptor {
            required_limits: Limits { max_texture_dimension_2d: a.limits().max_texture_dimension_2d, ..Default::default() },
            memory_hints: MemoryHints::MemoryUsage,
            ..Default::default()
        };
        let (d, q) = pollster::block_on(a.request_device(&pide)).map_err(|e| format!("La tarjeta gráfica no responde: {e}"))?;
        Ok(Motor::con(a.get_info(), d, q))
    }

    /// Sobre una tarjeta ya abierta (la de la ventana).
    pub fn con(tarjeta: AdapterInfo, d: Device, q: Queue) -> Motor {
        let datos = |binding, dinamico| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: dinamico, min_binding_size: None },
            count: None,
        };
        let imagen = |binding, sample_type| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture { sample_type, view_dimension: TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let (a_pixel, filtrada) = (TextureSampleType::Float { filterable: false }, TextureSampleType::Float { filterable: true });
        let grupo = |entries: &[BindGroupLayoutEntry]| d.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries });
        let g_pasada = grupo(&[datos(0, true), imagen(1, TextureSampleType::Depth)]);
        let g_sombra = grupo(&[datos(0, true)]);
        let g_material = grupo(&[datos(0, false)]);
        let g_textura = grupo(&[imagen(0, a_pixel)]);
        let muestreo = BindGroupLayoutEntry { binding: 5, visibility: ShaderStages::FRAGMENT, ty: BindingType::Sampler(SamplerBindingType::Filtering), count: None };
        let g_plano = grupo(&[datos(0, false), imagen(1, a_pixel), imagen(2, filtrada), imagen(3, filtrada), imagen(4, filtrada), muestreo]);
        let forma = |g: &[Option<&BindGroupLayout>]| d.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: g, immediate_size: 0 });
        let l_escena = forma(&[Some(&g_pasada), Some(&g_material), Some(&g_textura)]);
        let l_plano = forma(&[Some(&g_plano)]);
        let l_sombra = forma(&[Some(&g_sombra), Some(&g_material), Some(&g_textura)]);
        let s_escena = d.create_shader_module(include_wgsl!("escena.wgsl"));
        let s_plano = d.create_shader_module(include_wgsl!("plano.wgsl"));
        let t_sombra = d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("sombra"),
            layout: Some(&l_sombra),
            vertex: VertexState { module: &s_escena, entry_point: Some("vs_sombra"), compilation_options: Default::default(), buffers: &[Some(VERTICE)] },
            primitive: PrimitiveState { cull_mode: Some(Face::Back), ..Default::default() },
            depth_stencil: Some(profundidad(true)),
            multisample: Default::default(),
            fragment: Some(FragmentState { module: &s_escena, entry_point: Some("fs_sombra"), compilation_options: Default::default(), targets: &[] }),
            multiview_mask: None,
            cache: None,
        });
        let muestrea = |u| d.create_sampler(&SamplerDescriptor { address_mode_u: u, mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..Default::default() });
        let (suave, suave_vuelta) = (muestrea(AddressMode::ClampToEdge), muestrea(AddressMode::Repeat));
        let sombras = lienzo(&d, LADO_SOMBRA, LADO_SOMBRA, FONDO, 1);
        let negro = sube(&d, &q, &Imagen { w: 1, h: 1, rgba: vec![0, 0, 0, 255] });
        let blanca = Arc::new(Imagen { w: 1, h: 1, rgba: vec![255; 4] });
        let (t_escena, t_plano, texturas) = Default::default();
        #[rustfmt::skip]
        let m = Motor { tarjeta, como_antes: false, luce: None, d, q, g_pasada, g_sombra, g_material, g_textura, g_plano, l_escena, l_plano, s_escena, s_plano, t_sombra, t_escena, t_plano, suave, suave_vuelta, sombras, negro, texturas, blanca, fondo: None, halo: None, lienzos: None };
        m
    }

    fn tuberia(&mut self, m: Modo) {
        if self.t_escena.contains_key(&m) {
            return;
        }
        let junta = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, operation: BlendOperation::Add };
        let blend = match m.mezcla {
            Mezcla::Tapa => None,
            Mezcla::Normal => Some(BlendState::ALPHA_BLENDING),
            Mezcla::Suma => Some(BlendState { color: junta(BlendFactor::SrcAlpha, BlendFactor::One), alpha: junta(BlendFactor::SrcAlpha, BlendFactor::One) }),
        };
        let t = self.d.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("escena"),
            layout: Some(&self.l_escena),
            vertex: VertexState { module: &self.s_escena, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[Some(VERTICE)] },
            primitive: PrimitiveState { cull_mode: if m.dos_caras { None } else { Some(Face::Back) }, front_face: FrontFace::Cw, ..Default::default() },
            depth_stencil: Some(profundidad(m.profundidad)),
            multisample: MultisampleState { count: m.muestras, ..Default::default() },
            fragment: Some(FragmentState {
                module: &self.s_escena,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format: COLOR, blend, write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        self.t_escena.insert(m, t);
    }

    fn textura(&mut self, i: &Arc<Imagen>) -> BindGroup {
        let k = Arc::as_ptr(i) as usize;
        if let Some((w, g)) = self.texturas.get(&k)
            && w.upgrade().is_some_and(|x| Arc::ptr_eq(&x, i))
        {
            return g.clone();
        }
        self.texturas.retain(|_, x| x.0.strong_count() > 0);
        let t = sube(&self.d, &self.q, &cabe(i, self.d.limits().max_texture_dimension_2d));
        let g = self.d.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.g_textura,
            entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&vista(&t)) }],
        });
        self.texturas.insert(k, (Arc::downgrade(i), g.clone()));
        g
    }

    fn datos(&self, b: &[u8], usage: BufferUsages) -> Buffer {
        self.d.create_buffer_init(&util::BufferInitDescriptor { label: None, contents: b, usage })
    }

    /// Coloca los vértices de todo: los cuatro primeros, el suelo.
    fn malla(&self, fs: &[Figura], p: &Plano, luce: Option<(u32, usize)>) -> Malla {
        let cuantos: usize = fs.iter().map(|f| f.skin.modelo.cubos.len()).sum();
        let mut vs: Vec<Vertice> = Vec::with_capacity(cuantos * 24 + 64);
        let (l, y) = ((p.radio * 20.0) as f32, (p.piso - 0.01) as f32);
        vs.extend([[-l, -l], [l, -l], [-l, l], [l, l]].map(|[x, z]| Vertice { pos: [x, y, z], normal: [0.0, 1.0, 0.0], uv: [0.0; 2], recibe: 1.0 }));
        let mut cubos = Vec::with_capacity(fs.len());
        for f in fs {
            let m = &f.skin.modelo;
            let suyos = m.cubos.iter().map(|c| {
                if !f.en.visible[c.hueso] || c.indices.is_empty() {
                    return OCULTO;
                }
                let a = f.en.huesos[c.hueso] * c.base;
                let n = normal_de(a);
                let b = vs.len() as u32;
                let luce = luce.is_some_and(|(id, h)| id == f.actor.id && m.dentro(c.hueso, h));
                let recibe = (p.luces.propia && !c.plano) as u8 as f32 + if luce { 2.0 } else { 0.0 };
                for cara in 0..6 {
                    // (los cuatro vértices de una cara miran al mismo sitio)
                    let k = cara * 4;
                    let mut normal = [0.0; 3];
                    for i in k..k + 4 {
                        if i == k || c.normal[i] != c.normal[i - 1] {
                            normal = (n * DVec3::from(c.normal[i].map(f64::from))).normalize_or_zero().as_vec3().into();
                        }
                        vs.push(Vertice { pos: a.transform_point3(DVec3::from(c.pos[i].map(f64::from))).as_vec3().into(), normal, uv: c.uv[i], recibe });
                    }
                }
                b
            });
            cubos.push(suyos.collect());
        }
        let mut particulas = Vec::new();
        for f in fs {
            let Some(sim) = &f.particulas else { continue };
            for c in sim.cuadros(&f.en, p.puesta.ojo, p.puesta.giro) {
                let b = vs.len() as u32;
                let [u0, v0, u1, v1] = c.uv.map(|x| x as f32);
                let e = |x: f64, y: f64, uv| Vertice { pos: (c.sitio + c.lado_x * x + c.lado_y * y).as_vec3().into(), normal: [0.0; 3], uv, recibe: 0.0 };
                vs.extend([e(-0.5, 0.5, [u0, v0]), e(0.5, 0.5, [u1, v0]), e(-0.5, -0.5, [u0, v1]), e(0.5, -0.5, [u1, v1])]);
                particulas.push((c, b));
            }
        }
        Malla { vertices: self.datos(bytemuck::cast_slice(&vs), BufferUsages::VERTEX), cubos, particulas }
    }

    /// En qué orden hay que pintarlo todo, y con qué. `brillos`: solo lo que brilla, con lo demás en negro.
    fn lote(&mut self, fs: &[Figura], p: &Plano, malla: &Malla, orden: DMat4, muestras: u32, brillos: bool) -> Lote {
        let mut ms: Vec<Material> = Vec::new();
        let mut piezas: Vec<Pieza> = Vec::with_capacity(malla.cubos.iter().map(Vec::len).sum::<usize>() * 2 + malla.particulas.len() + 1);
        // (redondeada: dos piezas a la misma distancia empatan de verdad y manda su número, no el ruido de las cuentas)
        let hondo = |p: DVec3| (orden.project_point3(p).z * 1e9).round();
        let mut num = 0;
        if p.luces.hay_suelo && !brillos {
            let modo = Modo { mezcla: Mezcla::Normal, profundidad: false, dos_caras: false, muestras };
            ms.push(Material { modo, textura: self.blanca.clone(), u: [0.0, 0.0, 0.0, p.luces.sombra as f32, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0] });
            piezas.push(((-1, 0.0, 0), 0, 0, &CUADRO));
        }
        for (f, sitios) in fs.iter().zip(&malla.cubos) {
            let (s, t) = (&f.skin, f.t);
            let (_, de_shiny, suyas) = f.viste();
            let shiny = f.actor.shiny && de_shiny.is_some();
            let cuerpo = ms.len();
            let base = f.textura().en(t).clone();
            let negro = if brillos { 0.0 } else { 1.0 };
            let modo = Modo { mezcla: if brillos { Mezcla::Tapa } else { Mezcla::Normal }, profundidad: true, dos_caras: false, muestras };
            ms.push(Material { modo, textura: base, u: [negro, negro, negro, 1.0, s.corte, 0.0, 1.0, 0.0, brillos as u8 as f32, 0.0, 0.0, 0.0] });
            let mut capas = Vec::new();
            for c in suyas.iter().filter(|c| c.brilla || !brillos) {
                let dos = c.translucida && !c.brilla && !c.solo_delante;
                let tex = c.shiny.as_ref().filter(|_| shiny).unwrap_or(&c.normal).en(t).clone();
                let modo = Modo { mezcla: Mezcla::Normal, profundidad: false, dos_caras: dos, muestras };
                // (en el orden de la lista, como el juego: cada capa entera, y encima la siguiente)
                capas.push((2 + capas.len() as i32, ms.len()));
                ms.push(Material {
                    modo,
                    textura: tex,
                    u: [1.0, 1.0, 1.0, 1.0, 0.1, ADELANTO, !c.translucida as u8 as f32, dos as u8 as f32, c.brilla as u8 as f32, self.como_antes as u8 as f32, 0.0, 0.0],
                });
            }
            let cubos = &s.modelo.cubos;
            for (i, c) in cubos.iter().enumerate() {
                let b = sitios[i];
                if b == OCULTO {
                    continue;
                }
                let z = hondo((f.en.huesos[c.hueso] * c.base).w_axis.truncate());
                // en negro tapan de cerca a lejos; lo demás se pinta de lejos a cerca
                piezas.push((if brillos { (-9, z, num + i) } else { (0, -z, num + i) }, cuerpo, b, &c.indices));
                for (j, (o, m)) in capas.iter().enumerate() {
                    piezas.push(((*o, -z, num + cubos.len() + s.modelo.puesto[i] * capas.len() + j), *m, b, &c.indices));
                }
            }
            num += cubos.len() * (1 + capas.len());
        }
        for (c, b) in malla.particulas.iter().filter(|c| c.0.aditivo || !brillos) {
            let [r, g, bl, a] = c.color.map(|x| x as f32);
            let modo = Modo { mezcla: if c.aditivo { Mezcla::Suma } else { Mezcla::Normal }, profundidad: false, dos_caras: true, muestras };
            let u = [r, g, bl, a, c.corte, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
            // (las de un mismo chorro suelen ir iguales: comparten material)
            if ms.last().is_none_or(|m| m.modo != modo || m.u != u || !Arc::ptr_eq(&m.textura, &c.textura)) {
                ms.push(Material { modo, textura: c.textura.clone(), u });
            }
            piezas.push(((i32::MAX, -hondo(c.sitio), num), ms.len() - 1, *b, &CUADRO));
            num += 1;
        }
        piezas.sort_by(|(a, ..), (b, ..)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        let mut is: Vec<u32> = Vec::with_capacity(piezas.len() * 36);
        let mut tramos: Vec<Tramo> = Vec::new();
        for (_, m, b, ix) in piezas {
            let de = is.len() as u32;
            is.extend(ix.iter().map(|i| b + *i as u32));
            match tramos.last_mut().filter(|t| t.material == m) {
                Some(t) => t.a = is.len() as u32,
                None => tramos.push(Tramo { material: m, de, a: is.len() as u32 }),
            }
        }
        if is.is_empty() {
            is.push(0); // (una lista vacía no se puede subir)
        }
        let materiales = ms.iter().map(|m| {
            self.tuberia(m.modo);
            let u = self.datos(bytemuck::cast_slice(&m.u), BufferUsages::UNIFORM);
            let g = self.d.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.g_material,
                entries: &[BindGroupEntry { binding: 0, resource: u.as_entire_binding() }],
            });
            (m.modo, g, self.textura(&m.textura))
        });
        let materiales = materiales.collect();
        Lote { vertices: malla.vertices.clone(), indices: self.datos(bytemuck::cast_slice(&is), BufferUsages::INDEX), materiales, tramos }
    }

    fn pinta(&self, rp: &mut RenderPass, l: &Lote, g: &BindGroup, desde: u32) {
        rp.set_bind_group(0, g, &[desde]);
        rp.set_vertex_buffer(0, l.vertices.slice(..));
        rp.set_index_buffer(l.indices.slice(..), IndexFormat::Uint32);
        for t in &l.tramos {
            let (modo, m, tex) = &l.materiales[t.material];
            rp.set_pipeline(&self.t_escena[modo]);
            rp.set_bind_group(1, m, &[]);
            rp.set_bind_group(2, tex, &[]);
            rp.draw_indexed(t.de..t.a, 0, 0..1);
        }
    }

    fn plano(&mut self, e: &mut CommandEncoder, que: &'static str, destino: &Texture, ts: [&Texture; 4], u: &UPlano, vuelta: bool) {
        self.tuberia_plana(que, destino.format());
        let g = self.grupo_plano(ts, u, vuelta);
        self.pinta_plano(e, que, destino.format(), &g, &vista(destino));
    }
    fn pinta_plano(&self, e: &mut CommandEncoder, que: &'static str, f: TextureFormat, g: &BindGroup, v: &TextureView) {
        let mut rp = pase(e, Some((v, None, Color::TRANSPARENT)), None);
        rp.set_pipeline(&self.t_plano[&(que, f)]);
        rp.set_bind_group(0, g, &[]);
        rp.draw(0..3, 0..1);
    }
    fn tuberia_plana(&mut self, que: &'static str, f: TextureFormat) {
        if !self.t_plano.contains_key(&(que, f)) {
            let t = self.d.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(que),
                layout: Some(&self.l_plano),
                vertex: VertexState { module: &self.s_plano, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState { module: &self.s_plano, entry_point: Some(que), compilation_options: Default::default(), targets: &[Some(f.into())] }),
                multiview_mask: None,
                cache: None,
            });
            self.t_plano.insert((que, f), t);
        }
    }
    fn grupo_plano(&self, ts: [&Texture; 4], u: &UPlano, vuelta: bool) -> BindGroup {
        let b = self.datos(bytemuck::bytes_of(u), BufferUsages::UNIFORM);
        let w = ts.map(vista);
        let t = |i: usize| BindGroupEntry { binding: i as u32 + 1, resource: BindingResource::TextureView(&w[i]) };
        let s = if vuelta { &self.suave_vuelta } else { &self.suave };
        let entries =
            &[BindGroupEntry { binding: 0, resource: b.as_entire_binding() }, t(0), t(1), t(2), t(3), BindGroupEntry { binding: 5, resource: BindingResource::Sampler(s) }];
        self.d.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.g_plano, entries })
    }

    fn medidas(&self, es: &Escena, fs: &[Figura], c: &Camara) -> Plano {
        let m = Medida::de(fs);
        let (medio, radio) = (m.medio(), m.radio());
        Plano { puesta: Puesta::nueva(c, medio, radio), luces: Puestas::nuevas(&es.luz, c.giro, medio, radio), piso: m.piso(), radio }
    }

    /// El color de fondo que va con el Pokémon elegido.
    pub fn a_juego(es: &Escena, fs: &[Figura]) -> [u8; 3] {
        let Some(f) = fs.iter().find(|f| Some(f.actor.id) == es.elegido).or(fs.first()) else { return [0x2b, 0x2f, 0x3a] };
        let s = f.textura();
        color_a_juego(s.en(f.t))
    }

    /// Lo que brilla, en negro lo demás, difuminado a tres radios. Da lo nítido y el resplandor.
    fn resplandor(&mut self, fs: &[Figura], p: &Plano, malla: &Malla, forma: f64, guardado: &mut Option<Halo>) -> Option<(Texture, Texture)> {
        let hay = fs.iter().any(|f| f.viste().2.iter().any(|c| c.brilla)) || malla.particulas.iter().any(|c| c.0.aditivo);
        if p.luces.brillo <= 0.0 || !hay {
            return None;
        }
        let (h, w) = (ALTO_HALO, ((ALTO_HALO as f64 * forma).round() as u32).clamp(1, self.d.limits().max_texture_dimension_2d));
        let t = Trozo { ancho: forma, alto: 1.0, x: 0.0, y: 0.0, w: forma, h: 1.0 };
        let vp = p.puesta.proyeccion(&t) * p.puesta.vista();
        let l = self.lote(fs, p, malla, vp, 1, true);
        if guardado.as_ref().is_none_or(|x| x.nitido.width() != w) {
            *guardado = Some(self.halo(w, h));
        }
        let x = guardado.as_ref()?;
        let mut e = self.d.create_command_encoder(&Default::default());
        let (g, _) = self.pasadas(&[self.u_pasada(p, vp, 0)]);
        {
            let v = vista(&x.nitido);
            let mut rp = pase(&mut e, Some((&v, None, Color::BLACK)), Some(&x.hondo));
            self.pinta(&mut rp, &l, &g, 0);
        }
        x.pasos.iter().for_each(|(que, f, g, v)| self.pinta_plano(&mut e, que, *f, g, v));
        self.q.submit([e.finish()]);
        Some((x.nitido.clone(), x.junto.clone()))
    }
    fn halo(&mut self, w: u32, h: u32) -> Halo {
        for (que, f) in [("borron", COLOR), ("halo", HALO)] {
            self.tuberia_plana(que, f);
        }
        let hace = |f| lienzo(&self.d, w, h, f, 1);
        let (nitido, hondo, medio, junto) = (hace(COLOR), vista(&hace(FONDO)), hace(COLOR), hace(HALO));
        let bs = [hace(COLOR), hace(COLOR), hace(COLOR)];
        let n = &self.negro;
        let mut pasos = Vec::new();
        for (b, r) in bs.iter().zip([2.0f32, 5.0, 11.0]) {
            let (x, y) = (UPlano { a: [1.0 / w as f32, 0.0, r, 0.0], ..Default::default() }, UPlano { a: [0.0, 1.0 / h as f32, r, 0.0], ..Default::default() });
            pasos.push(("borron", COLOR, self.grupo_plano([n, &nitido, n, n], &x, false), vista(&medio)));
            pasos.push(("borron", COLOR, self.grupo_plano([n, &medio, n, n], &y, false), vista(b)));
        }
        pasos.push(("halo", HALO, self.grupo_plano([n, &bs[0], &bs[1], &bs[2]], &UPlano::default(), false), vista(&junto)));
        Halo { nitido, hondo, junto, pasos }
    }

    fn u_pasada(&self, p: &Plano, vp: DMat4, k: u32) -> UPasada {
        let (sol, sombra) = p.luces.sol(k);
        let mut focos = [[0.0; 4]; 6];
        for (i, (c, d)) in p.luces.focos.iter().enumerate() {
            focos[i * 2] = v4(*c);
            focos[i * 2 + 1] = v4(if i == 0 { sol } else { *d }.into());
        }
        let som = [p.luces.margen_sombra() as f32, BORDE_SOMBRA as f32, LADO_SOMBRA as f32, 1.0];
        // se pinta del revés y se endereza al componer, como WebGL: así las caras vistas de canto, más finas que un píxel, toman las
        // muestras en los mismos puntos que en la app de siempre y las fotos se pueden comparar
        let vp = DMat4::from_scale(DVec3::new(1.0, -1.0, 1.0)) * vp;
        UPasada { vp: vp.as_mat4(), sombra: sombra.as_mat4(), cielo: v4(p.luces.cielo), tierra: v4(p.luces.tierra), focos, som }
    }
    /// Los datos de varias pasadas seguidas: para pintar y para la sombra. Cada una empieza en `i * PASO`.
    fn pasadas(&self, us: &[UPasada]) -> (BindGroup, BindGroup) {
        let mut b = vec![0u8; us.len() * PASO];
        for (i, u) in us.iter().enumerate() {
            b[i * PASO..i * PASO + size_of::<UPasada>()].copy_from_slice(bytemuck::bytes_of(u));
        }
        let b = self.datos(&b, BufferUsages::UNIFORM);
        let u =
            BindGroupEntry { binding: 0, resource: BindingResource::Buffer(BufferBinding { buffer: &b, offset: 0, size: std::num::NonZeroU64::new(size_of::<UPasada>() as u64) }) };
        let s = vista(&self.sombras);
        let pinta = self.d.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.g_pasada,
            entries: &[u.clone(), BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&s) }],
        });
        (pinta, self.d.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.g_sombra, entries: &[u] }))
    }

    /// La cámara de la escena, o la que encuadra sola.
    pub fn camara(es: &Escena, fs: &[Figura], forma: f64) -> Camara {
        let v = &es.vista;
        es.camara.unwrap_or_else(|| encuadra(fs, es.elegido, &Encuadre { giro: v.giro, elev: v.elev, fov: v.fov, frac: v.frac, cabeza: v.cabeza, forma, actor: None }))
    }

    /// La foto.
    pub fn foto(&mut self, es: &Escena, fs: &[Figura], q: &Pedido) -> Res<Imagen> {
        let (w, h) = (q.ancho, q.alto);
        if w == 0 || h == 0 || w > 32768 || h > 32768 {
            return Err(format!("Ese tamaño de foto no vale: {w}×{h}"));
        }
        let forma = w as f64 / h as f64;
        let cam = Motor::camara(es, fs, forma);
        let p = self.medidas(es, fs, &cam);
        self.abre_fondo(es)?;
        let malla = self.malla(fs, &p, None);
        // (de una foto a la siguiente, los lienzos que valgan: un GIF son cien fotos iguales de grandes)
        let mut de_halo = self.halo.take();
        let halo = self.resplandor(fs, &p, &malla, forma, &mut de_halo);
        self.halo = de_halo;
        let lote = self.lote(fs, &p, &malla, p.puesta.proyeccion(&Trozo::entero(w, h)) * p.puesta.vista(), 4, false);
        let tapan = self.tapan(fs, &malla);
        let lado = TROZO.min(self.d.limits().max_texture_dimension_2d);
        let mut rgba = vec![0u8; w as usize * h as usize * 4];
        let total = (w.div_ceil(lado) * h.div_ceil(lado) * q.pasadas) as f32;
        let mut hechas = 0.0;
        for y in (0..h).step_by(lado as usize) {
            for x in (0..w).step_by(lado as usize) {
                let (tw, th) = (lado.min(w - x), lado.min(h - y));
                let t = Trozo { ancho: w as f64, alto: h as f64, x: x as f64, y: y as f64, w: tw as f64, h: th as f64 };
                let suma = self.suma(&p, &lote, &tapan, &t, q.pasadas, &mut |n| {
                    hechas += n as f32;
                    (q.sigue)(hechas / total)
                })?;
                let fin = lienzo(&self.d, tw, th, COLOR, 1);
                let mut e = self.d.create_command_encoder(&Default::default());
                self.compone(&mut e, &fin, es, fs, &p, &suma, halo.as_ref(), &t, q.transparente, q.marca);
                self.q.submit([e.finish()]);
                self.baja(&fin, &mut rgba, w as usize, x as usize, y as usize, q.marca)?;
            }
        }
        // (los de una foto grande ocupan cientos de megas: esos no se guardan)
        if w as u64 * h as u64 > 1 << 20 {
            self.lienzos = None;
        }
        Ok(Imagen { w, h, rgba })
    }

    /// Lo que da sombra: lo macizo de los cubos que se ven, en su textura o en una capa. Lo que es luz (un aura, una llama) no.
    fn tapan(&mut self, fs: &[Figura], malla: &Malla) -> Tapan {
        let mut is: Vec<u32> = Vec::with_capacity(malla.cubos.iter().map(Vec::len).sum::<usize>() * 36);
        let mut tramos = Vec::new();
        for (f, sitios) in fs.iter().zip(&malla.cubos) {
            let de = is.len() as u32;
            for (c, b) in f.skin.modelo.cubos.iter().zip(sitios).filter(|x| *x.1 != OCULTO) {
                is.extend(c.indices.iter().map(|i| b + *i as u32));
            }
            let a = is.len() as u32;
            let (_, de_shiny, capas) = f.viste();
            let shiny = f.actor.shiny && de_shiny.is_some();
            let base = f.textura().en(f.t);
            let mut pon = |i: &Arc<Imagen>, corte: f32| {
                let u = self.datos(bytemuck::cast_slice(&[0.0, 0.0, 0.0, 0.0, corte, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0f32]), BufferUsages::UNIFORM);
                let entries = &[BindGroupEntry { binding: 0, resource: u.as_entire_binding() }];
                let m = self.d.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.g_material, entries });
                tramos.push((m, self.textura(i), de, a));
            };
            pon(base, f.skin.corte);
            for c in capas.iter().filter(|c| !(c.brilla && c.translucida)) {
                let i = c.shiny.as_ref().filter(|_| shiny).unwrap_or(&c.normal).en(f.t);
                let corte = if c.translucida { 0.5 } else { 0.1 };
                if tapa_mas(base, i, corte) {
                    pon(i, corte);
                }
            }
        }
        if is.is_empty() {
            (is, tramos) = (vec![0], Vec::new());
        }
        Tapan { vertices: malla.vertices.clone(), indices: self.datos(bytemuck::cast_slice(&is), BufferUsages::INDEX), tramos }
    }

    /// Pinta una pasada y la añade a la suma. `i`: cuántas hay ya; ninguna, si se va a usar tal cual.
    fn pasada(&mut self, e: &mut CommandEncoder, lz: &Lienzos, l: &Lote, tapan: &Tapan, g: &(BindGroup, BindGroup), desde: u32, i: Option<u32>) {
        {
            let vs = vista(&self.sombras);
            let mut rp = pase(e, None, Some(&vs));
            rp.set_pipeline(&self.t_sombra);
            rp.set_bind_group(0, &g.1, &[desde]);
            rp.set_vertex_buffer(0, tapan.vertices.slice(..));
            rp.set_index_buffer(tapan.indices.slice(..), IndexFormat::Uint32);
            for (m, t, de, a) in &tapan.tramos {
                rp.set_bind_group(1, m, &[]);
                rp.set_bind_group(2, t, &[]);
                rp.draw_indexed(*de..*a, 0, 0..1);
            }
        }
        {
            let (v4c, vz, v1) = (vista(&lz.color4), vista(&lz.hondo), vista(&lz.una));
            let mut rp = pase(e, Some((&v4c, Some(&v1), Color::TRANSPARENT)), Some(&vz));
            self.pinta(&mut rp, l, &g.0, desde);
        }
        // (si solo va a haber una, no hay nada que sumar)
        let Some(i) = i else { return };
        let n = self.negro.clone();
        let u = UPlano { a: [1.0 / (i + 1) as f32, 0.0, 0.0, 0.0], ..Default::default() };
        self.plano(e, "suma", lz.suma(i + 1), [lz.suma(i), &lz.una, &n, &n], &u, false);
    }
    /// Los datos de la pasada `k` (0: sin desplazar).
    fn u_de(&self, p: &Plano, t: &Trozo, k: u32) -> UPasada {
        let mueve = |b| if k > 0 { halton(k, b) - 0.5 } else { 0.0 };
        self.u_pasada(p, p.puesta.proyeccion(&Trozo { x: t.x + mueve(2), y: t.y + mueve(3), ..*t }) * p.puesta.vista(), k)
    }

    /// Suma las pasadas de un trozo.
    fn suma(&mut self, p: &Plano, l: &Lote, tapan: &Tapan, t: &Trozo, pasadas: u32, sigue: &mut dyn FnMut(u32) -> bool) -> Res<Texture> {
        let (w, h) = (t.w as u32, t.h as u32);
        let guardados = self.lienzos.take().filter(|l| (l.una.width(), l.una.height()) == (w, h));
        let lz = guardados.unwrap_or_else(|| Lienzos::nuevos(&self.d, w, h));
        let us: Vec<UPasada> = (1..=pasadas).map(|i| self.u_de(p, t, if pasadas == 1 { 0 } else { i })).collect();
        let g = self.pasadas(&us);
        // por tandas: así la tarjeta no se queda ocupada demasiado rato de una vez, y se puede cancelar
        let tanda = if w as u64 * h as u64 > 1 << 20 { 4 } else { 16 };
        for i0 in (0..pasadas).step_by(tanda) {
            let mut e = self.d.create_command_encoder(&Default::default());
            let i1 = (i0 + tanda as u32).min(pasadas);
            for i in i0..i1 {
                self.pasada(&mut e, &lz, l, tapan, &g, i * PASO as u32, Some(i));
            }
            self.q.submit([e.finish()]);
            if !sigue(i1 - i0) {
                return Err("cancelado".into());
            }
        }
        let suma = lz.suma(pasadas).clone();
        self.lienzos = Some(lz);
        Ok(suma)
    }

    /// La vista en pantalla. Con `cambia`, se rehace con una pasada; sin cambios, se afina con una más cada vez hasta ser la foto.
    /// Dice si aún le quedan pasadas.
    pub fn vista(&mut self, v: &mut Vivo, es: &Escena, fs: &[Figura], w: u32, h: u32, cambia: bool) -> Res<bool> {
        let (w, h) = (w.max(1), h.max(1));
        let otra = v.lienzos.as_ref().is_none_or(|l| (l.una.width(), l.una.height()) != (w, h));
        if otra {
            v.lienzos = Some(Lienzos::nuevos(&self.d, w, h));
        }
        let t = Trozo::entero(w, h);
        if cambia || otra || v.escena.is_none() {
            self.abre_fondo(es)?;
            let forma = w as f64 / h as f64;
            let p = self.medidas(es, fs, &Motor::camara(es, fs, forma));
            let malla = self.malla(fs, &p, self.luce);
            let halo = self.resplandor(fs, &p, &malla, forma, &mut v.halo);
            let lote = self.lote(fs, &p, &malla, p.puesta.proyeccion(&t) * p.puesta.vista(), 4, false);
            let tapan = self.tapan(fs, &malla);
            (v.escena, v.hechas, v.fino) = (Some((p, lote, tapan, halo)), 0, false);
        } else if !v.fino {
            (v.hechas, v.fino) = (0, true); // (la primera, sin desplazar, no cuenta para la foto)
        } else if v.hechas >= crate::PASADAS {
            return Ok(false);
        }
        let (Some(lz), Some((p, lote, tapan, halo))) = (&v.lienzos, &v.escena) else { return Ok(false) };
        let g = self.pasadas(&[self.u_de(p, &t, if v.fino { v.hechas + 1 } else { 0 })]);
        let mut e = self.d.create_command_encoder(&Default::default());
        self.pasada(&mut e, lz, lote, tapan, &g, 0, v.fino.then_some(v.hechas));
        v.hechas += 1;
        let hecho = if v.fino { lz.suma(v.hechas) } else { &lz.una };
        // (el mismo lienzo de un dibujo a otro: la ventana no tiene que volver a engancharlo)
        let fin = v.fin.take().filter(|f| (f.width(), f.height()) == (w, h)).unwrap_or_else(|| lienzo(&self.d, w, h, COLOR, 1));
        self.compone(&mut e, &fin, es, fs, p, hecho, halo.as_ref(), &t, false, false);
        self.q.submit([e.finish()]);
        v.fin = Some(fin);
        Ok(!v.fino || v.hechas < crate::PASADAS)
    }
    /// Espera a que la tarjeta acabe (para medir).
    pub fn espera(&self) {
        let _ = self.d.poll(PollType::wait_indefinitely());
    }
    /// La vista, bajada de la tarjeta (para las pruebas).
    pub fn baja_vista(&self, v: &Vivo) -> Res<Imagen> {
        let t = v.fin.as_ref().ok_or("aún no hay nada pintado")?;
        let mut rgba = vec![0; (t.width() * t.height() * 4) as usize];
        self.baja(t, &mut rgba, t.width() as usize, 0, 0, false)?;
        Ok(Imagen { w: t.width(), h: t.height(), rgba })
    }

    fn abre_fondo(&mut self, es: &Escena) -> Res<()> {
        let Some(r) = es.fondo.imagen.as_ref().filter(|_| matches!(es.fondo.tipo, TipoFondo::Imagen | TipoFondo::Pano)) else { return Ok(()) };
        if self.fondo.as_ref().is_none_or(|f| f.0 != *r) {
            let i = std::fs::read(r).map_err(|e| e.to_string()).and_then(|b| Imagen::lee(&b)).map_err(|e| format!("No se pudo abrir la imagen del fondo: {e}"))?;
            // (la de la ventana admite menos que la de las fotos: se ve reducida y se guarda entera)
            self.fondo = Some((r.clone(), sube(&self.d, &self.q, &cabe(&i, self.d.limits().max_texture_dimension_2d))));
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn compone(
        &mut self,
        e: &mut CommandEncoder,
        fin: &Texture,
        es: &Escena,
        fs: &[Figura],
        p: &Plano,
        suma: &Texture,
        halo: Option<&(Texture, Texture)>,
        t: &Trozo,
        transparente: bool,
        marca: bool,
    ) {
        let f = &es.fondo;
        let tipo = match f.tipo {
            _ if transparente => 0,
            TipoFondo::Transparente => 0,
            TipoFondo::Liso | TipoFondo::Auto => 1,
            TipoFondo::Degradado => 2,
            TipoFondo::Foco => 3,
            TipoFondo::Imagen | TipoFondo::Pano if f.imagen.is_none() => 1,
            TipoFondo::Imagen => 4,
            TipoFondo::Pano => 5,
        };
        let c1 = f.color.as_deref().filter(|_| f.tipo != TipoFondo::Auto).map_or_else(|| Motor::a_juego(es, fs).map(|x| x as f64 / 255.0), color);
        let c2 = color(f.color2.as_deref().unwrap_or("#101218"));
        let n = self.negro.clone();
        let foto = self.fondo.as_ref().filter(|_| tipo > 3).map_or(n.clone(), |f| f.1.clone());
        let forma = t.ancho / t.alto;
        // del punto de la pantalla a la escena; el fondo lejano está en profundidad 1
        let rayo = (p.puesta.proyeccion(&Trozo { ancho: forma, alto: 1.0, x: 0.0, y: 0.0, w: forma, h: 1.0 }) * p.puesta.vista()).inverse();
        let u = UPlano {
            a: [tipo as f32, halo.map_or(0.0, |_| p.luces.brillo as f32), foto.width() as f32 / foto.height() as f32, forma as f32],
            b: [t.ancho as f32, t.alto as f32, marca as u8 as f32, 0.0],
            c1: v4(c1),
            c2: v4(c2),
            trozo: [t.x / t.ancho, t.y / t.alto, t.w / t.ancho, t.h / t.alto].map(|x| x as f32),
            ojo: v4(p.puesta.ojo.into()),
            rayo: rayo.as_mat4(),
        };
        let (nitido, resplandor) = halo.map_or((&n, &n), |h| (&h.0, &h.1));
        self.plano(e, "compone", fin, [suma, nitido, resplandor, &foto], &u, tipo == 5);
    }

    /// De la tarjeta a la foto, con el color sin multiplicar por la opacidad.
    fn baja(&self, t: &Texture, rgba: &mut [u8], ancho: usize, x: usize, y: usize, marca: bool) -> Res<()> {
        let (w, h) = (t.width(), t.height());
        let fila = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let b = self.d.create_buffer(&BufferDescriptor {
            label: None,
            size: fila as u64 * h as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut e = self.d.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(
            t.as_image_copy(),
            TexelCopyBufferInfo { buffer: &b, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(fila), rows_per_image: None } },
            t.size(),
        );
        self.q.submit([e.finish()]);
        let (manda, llega) = std::sync::mpsc::channel();
        b.slice(..).map_async(MapMode::Read, move |r| _ = manda.send(r));
        let mal = |e: String| format!("La tarjeta gráfica no ha devuelto la foto: {e}");
        self.d.poll(PollType::wait_indefinitely()).map_err(|e| mal(e.to_string()))?;
        llega.recv().map_err(|e| mal(e.to_string()))?.map_err(|e| mal(e.to_string()))?;
        let datos = b.slice(..).get_mapped_range().map_err(|e| mal(e.to_string()))?;
        for (j, f) in datos.chunks(fila as usize).enumerate() {
            let d = ((y + j) * ancho + x) * 4;
            let suya = &mut rgba[d..d + w as usize * 4];
            suya.copy_from_slice(&f[..w as usize * 4]);
            for p in suya.chunks_exact_mut(4).filter(|p| p[3] > 0 && p[3] < if marca { 253 } else { 255 }) {
                for k in 0..3 {
                    p[k] = (p[k] as f64 * 255.0 / p[3] as f64).round_ties_even().min(255.0) as u8;
                }
            }
        }
        Ok(())
    }

    /// Para los iconos: todos igual de grandes a la vista. Mira la silueta pintada, no la caja: lo muy fino (una antena) no
    /// manda, y lo alargado llena el cuadro mientras que lo macizo deja más aire.
    pub fn encuadra_silueta(&mut self, es: &Escena, fs: &[Figura]) -> Res<Camara> {
        const N: usize = 96;
        const FINO: f64 = 0.1;
        const ALA: f64 = 0.18;
        const LLENO: f64 = 0.9;
        const MACIZO: f64 = 0.74;
        let mut e = es.clone();
        let mut c = encuadra(fs, es.elegido, &Encuadre { frac: 0.84, ..Default::default() });
        for _ in 0..4 {
            e.camara = Some(c);
            let im = self.foto(&e, fs, &Pedido { pasadas: 1, transparente: true, ..Pedido::nuevo(N as u32, N as u32) })?;
            let (mut col, mut fil) = ([0u32; N], [0u32; N]);
            for (i, p) in im.pixeles().enumerate().filter(|x| x.1[3] > 150) {
                let _ = p;
                col[i % N] += 1;
                fil[i / N] += 1;
            }
            let tramo = |v: &[u32; N]| {
                let tope = *v.iter().max()?;
                let en = |min: f64| Some((v.iter().position(|x| *x as f64 >= min)? as f64, v.iter().rposition(|x| *x as f64 >= min)? as f64 + 1.0));
                let ((a, b), (c, d)) = (en(1.0)?, en((tope as f64 * FINO).max(1.0))?);
                let m = (d - c) * ALA;
                Some((a.max(c - m) / N as f64, b.min(d + m) / N as f64))
            };
            let (Some(x), Some(y)) = (tramo(&col), tramo(&fil)) else { break };
            let (w, h) = (x.1 - x.0, y.1 - y.0);
            let s = (w / LLENO).max(h / LLENO).max((w * h).sqrt() / MACIZO);
            let (dx, dy) = (x.0 + x.1 - 1.0, 1.0 - y.0 - y.1);
            let (j, medio) = (ejes(c.giro, c.elev), c.dist * (c.fov.to_radians() / 2.0).tan());
            c.centro = (DVec3::from(c.centro) + j.der * (dx * medio) + j.arr * (dy * medio)).into();
            c.dist *= s;
            if (s - 1.0).abs() < 0.03 && dx.abs() < 0.03 && dy.abs() < 0.03 {
                break;
            }
        }
        Ok(c)
    }
}

/// Hacia dónde miran las caras de algo colocado. Sin dividir por el volumen: así también vale para una pieza que la animación ha
/// aplastado del todo (con la inversa, el signo salía al azar y la pieza, a oscuras o al revés).
pub fn normal_de(a: DMat4) -> glam::DMat3 {
    let [x, y, z] = [a.x_axis, a.y_axis, a.z_axis].map(|c| c.truncate());
    let n = glam::DMat3::from_cols(y.cross(z), z.cross(x), x.cross(y));
    let l = [x.length(), y.length(), z.length()];
    let aplastada = l[0].min(l[1]).min(l[2]) < 1e-6 * l[0].max(l[1]).max(l[2]);
    if !aplastada && x.dot(n.x_axis) < 0.0 { -n } else { n }
}

const PASO: usize = 512;
const _: () = assert!(size_of::<UPasada>() <= PASO);

/// Si la capa es maciza en algún sitio donde la textura no lo es: si no, no añade sombra y no hay que pintarla.
/// (Se pregunta en cada cuadro y hay que mirarlas enteras: la respuesta se guarda mientras las dos existan.)
fn tapa_mas(base: &Arc<Imagen>, capa: &Arc<Imagen>, corte: f32) -> bool {
    type Sabidas = HashMap<[usize; 2], (Weak<Imagen>, Weak<Imagen>, bool)>;
    static YA: Mutex<Option<Sabidas>> = Mutex::new(None);
    let k = [base, capa].map(|i| Arc::as_ptr(i) as usize);
    let mut ya = YA.lock().unwrap_or_else(|e| e.into_inner());
    let ya = ya.get_or_insert_default();
    if let Some((_, _, si)) = ya.get(&k).filter(|(b, c, _)| b.strong_count() > 0 && c.strong_count() > 0) {
        return *si;
    }
    ya.retain(|_, (b, c, _)| b.strong_count() > 0 && c.strong_count() > 0);
    let opaco = |i: &Imagen, x: u32, y: u32| i.rgba[((y * i.w + x) * 4 + 3) as usize];
    let si = (0..capa.h).any(|y| {
        let yb = (y as u64 * base.h as u64 / capa.h as u64) as u32;
        (0..capa.w).any(|x| opaco(capa, x, y) as f32 >= corte * 255.0 && opaco(base, (x as u64 * base.w as u64 / capa.w as u64) as u32, yb) < 26)
    });
    ya.insert(k, (Arc::downgrade(base), Arc::downgrade(capa), si));
    si
}
fn profundidad(escribe: bool) -> DepthStencilState {
    DepthStencilState { format: FONDO, depth_write_enabled: Some(escribe), depth_compare: Some(CompareFunction::LessEqual), stencil: Default::default(), bias: Default::default() }
}
fn lienzo(d: &Device, width: u32, height: u32, format: TextureFormat, sample_count: u32) -> Texture {
    let usage = TextureUsages::RENDER_ATTACHMENT | if sample_count == 1 { TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC } else { TextureUsages::empty() };
    d.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}
/// Una textura más grande de lo que admite la tarjeta, reducida: se lee por proporción, así que cae en el mismo sitio.
fn cabe(i: &Imagen, max: u32) -> std::borrow::Cow<'_, Imagen> {
    if i.w <= max && i.h <= max {
        return std::borrow::Cow::Borrowed(i);
    }
    let (w, h) = (i.w.min(max), i.h.min(max));
    let de = |x: u32, n: u32, m: u32| (x as u64 * m as u64 / n as u64) as usize;
    let rgba = (0..h).flat_map(|y| (0..w).flat_map(move |x| -> [u8; 4] { i.rgba[(de(y, h, i.h) * i.w as usize + de(x, w, i.w)) * 4..][..4].try_into().unwrap() })).collect();
    std::borrow::Cow::Owned(Imagen { w, h, rgba })
}
fn sube(d: &Device, q: &Queue, i: &Imagen) -> Texture {
    let t = TextureDescriptor {
        label: None,
        size: Extent3d { width: i.w, height: i.h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: COLOR,
        usage: TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    };
    d.create_texture_with_data(q, &t, util::TextureDataOrder::LayerMajor, &i.rgba)
}
type Salida<'a> = (&'a TextureView, Option<&'a TextureView>, Color);
fn pase<'a>(e: &'a mut CommandEncoder, color: Option<Salida<'a>>, hondo: Option<&'a TextureView>) -> RenderPass<'a> {
    let color = color.map(|(view, resolve_target, c)| {
        let store = if resolve_target.is_some() { StoreOp::Discard } else { StoreOp::Store };
        [Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops: Operations { load: LoadOp::Clear(c), store } })]
    });
    e.begin_render_pass(&RenderPassDescriptor {
        label: None,
        color_attachments: color.as_ref().map_or(&[], |c| &c[..]),
        depth_stencil_attachment: hondo.map(|view| RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn caras_de_piezas_aplastadas_y_en_espejo() {
        let mira = |a: DMat4, n: DVec3| (normal_de(a) * n).normalize_or_zero();
        let giro = DMat4::from_rotation_y(0.7);
        for s in [DVec3::new(1.0, 1.0, 0.0), DVec3::new(2.0, 1.0, 1e-17), DVec3::new(2.0, 1.0, -1e-17), DVec3::new(3.0, 1.0, 0.5)] {
            assert!((mira(giro * DMat4::from_scale(s), DVec3::Z) - giro.transform_vector3(DVec3::Z)).length() < 1e-9, "{s}");
        }
        // en espejo, la cara de la derecha pasa a mirar a la izquierda
        assert!((mira(DMat4::from_scale(DVec3::new(-1.0, 1.0, 1.0)), DVec3::X) - DVec3::NEG_X).length() < 1e-9);
    }
}
