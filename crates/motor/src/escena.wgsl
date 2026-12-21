// Los Pokémon, sus capas, el suelo y las partículas. La luz se calcula en lineal y el color sale ya en sRGB: todo lo que se
// mezcla después (cristales, bordes, pasadas) se mezcla así, como en la app de siempre.
struct Foco { color: vec4f, hacia: vec4f }
struct Pasada { vp: mat4x4f, sombra: mat4x4f, cielo: vec4f, tierra: vec4f, focos: array<Foco, 3>, som: vec4f }   // som: margen, radio, lado, hay
struct Material { color: vec4f, a: vec4f, b: vec4f }   // a: corte, adelanto, entera, dos caras · b: tipo (0 con luz, 1 a plena luz, 2 suelo), no recibe sombra, -, -
@group(0) @binding(0) var<uniform> P: Pasada;
@group(0) @binding(1) var sombras: texture_depth_2d;
@group(1) @binding(0) var<uniform> M: Material;
@group(2) @binding(0) var mapa: texture_2d<f32>;

struct V {
  @builtin(position) p: vec4f,
  // (en el borde de una cara se lee dentro de ella, no el píxel de al lado)
  @location(0) @interpolate(perspective, centroid) uv: vec2f,
  @location(1) n: vec3f,
  @location(2) s: vec3f,
  @location(3) @interpolate(flat) recibe: f32,
  // cuánto se hunde esta cara, vista desde el sol, al moverse por el mapa de la sombra
  @location(4) @interpolate(flat) cae: vec2f,
}
@vertex fn vs(@location(0) p: vec3f, @location(1) n: vec3f, @location(2) uv: vec2f, @location(3) recibe: f32) -> V {
  var o: V;
  o.p = P.vp * vec4f(p, 1.0);
  o.p.z -= M.a.y * o.p.w;
  o.uv = uv;
  o.n = n;
  o.recibe = recibe;
  let s = P.sombra * vec4f(p + n * P.som.x, 1.0);
  o.s = vec3f(s.x * 0.5 + 0.5, 0.5 - s.y * 0.5, s.z);
  o.cae = cae(n);
  return o;
}
// La cara es plana: con su normal se sabe a qué hondura está en cualquier punto del mapa. Mirar alrededor con la hondura de un solo
// punto hacía que las caras casi de canto se dieran sombra a sí mismas, a rayas.
fn cae(n: vec3f) -> vec2f {
  let t = transpose(P.sombra);
  let m = vec3f(dot(t[0].xyz, n) / dot(t[0].xyz, t[0].xyz), dot(t[1].xyz, n) / dot(t[1].xyz, t[1].xyz), dot(t[2].xyz, n) / dot(t[2].xyz, t[2].xyz));
  // (del todo de canto no le da el sol: basta con que la cuenta no se dispare)
  let z = max(abs(m.z), length(m) * 0.0005) * select(1.0, -1.0, m.z < 0.0);
  return select(vec2f(-2.0 * m.x, 2.0 * m.y) / z, vec2f(0.0), length(n) == 0.0);
}

struct VSombra { @builtin(position) p: vec4f, @location(0) uv: vec2f }
@vertex fn vs_sombra(@location(0) p: vec3f, @location(2) uv: vec2f) -> VSombra { return VSombra(P.sombra * vec4f(p, 1.0), uv); }
@fragment fn fs_sombra(v: VSombra) { if (lee(v.uv).a < M.a.x) { discard; } }
fn lee(uv: vec2f) -> vec4f {
  let tam = vec2i(textureDimensions(mapa));
  return textureLoad(mapa, clamp(vec2i(floor(uv * vec2f(tam))), vec2i(0), tam - 1), 0);
}

fn a_lineal(c: vec3f) -> vec3f { return select(pow(c * 0.9478672986 + 0.0521327014, vec3f(2.4)), c * 0.0773993808, c <= vec3f(0.04045)); }
fn a_srgb(c: vec3f) -> vec3f { return select(pow(c, vec3f(0.41666)) * 1.055 - 0.055, c * 12.92, c <= vec3f(0.0031308)); }

fn una(s: vec3f, cae: vec2f, d: vec2f) -> f32 {
  let q = clamp(vec2i(floor((s.xy + d) * P.som.z)), vec2i(0), vec2i(i32(P.som.z) - 1));
  // (la hondura de la cara en el centro del punto que se lee, no donde se pregunta)
  return step(s.z + dot((vec2f(q) + 0.5) / P.som.z - s.xy, cae), textureLoad(sombras, q, 0));
}
fn da_sol(s0: vec3f, cae: vec2f) -> f32 {
  var s = s0;
  s.z -= 0.0005;
  if (P.som.w == 0.0 || any(s.xy < vec2f(0.0)) || any(s.xy > vec2f(1.0)) || s.z > 1.0) { return 1.0; }
  let r = P.som.y / P.som.z;
  var t = una(s, cae, vec2f(0.0));
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      if (x == 0 && y == 0) { continue; }
      let d = vec2f(f32(x), f32(y)) * r;
      t += una(s, cae, d) + una(s, cae, d * 0.5);
    }
  }
  return t / 17.0;
}
fn luz(n: vec3f, sol: f32) -> vec3f {
  var d = mix(P.tierra.rgb, P.cielo.rgb, 0.5 * n.y + 0.5);
  // (la sombra es la del sol: el relleno y el contraluz siguen dando)
  for (var i = 0; i < 3; i++) { d += P.focos[i].color.rgb * saturate(dot(n, P.focos[i].hacia.xyz)) * select(1.0, sol, i == 0); }
  return d;
}

@fragment fn fs(v: V, @builtin(front_facing) delante: bool) -> @location(0) vec4f {
  let t = lee(v.uv);
  var sol = 1.0;
  if (v.recibe % 2.0 > 0.5 && M.b.y == 0.0) { sol = da_sol(v.s, v.cae); }
  if (M.b.x == 2.0) { return vec4f(0.0, 0.0, 0.0, M.color.a * (1.0 - sol)); }
  var a = t.a * M.color.a;
  if (a < M.a.x) { discard; }
  if (M.a.z > 0.0) { a = 1.0; }
  var c = a_lineal(t.rgb) * M.color.rgb;
  if (M.b.x == 0.0) {
    let n = v.n / max(length(v.n), 1e-6);
    c *= luz(select(n, -n, M.a.w > 0.0 && !delante), sol);
    if (v.recibe > 1.5) { c += vec3f(0.13); }   // (la parte señalada, solo en la vista)
    // lo muy iluminado se comprime con suavidad, conservando su tono, en vez de cortarse en blanco
    let m = max(c.r, max(c.g, c.b));
    if (m > 0.7) { c *= (0.7 + 0.23 * (1.0 - exp((0.7 - m) / 0.23))) / m; }
  }
  return vec4f(a_srgb(saturate(c)), a);
}
