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
  return o;
}
@vertex fn vs_sombra(@location(0) p: vec3f) -> @builtin(position) vec4f { return P.sombra * vec4f(p, 1.0); }

fn a_lineal(c: vec3f) -> vec3f { return select(pow(c * 0.9478672986 + 0.0521327014, vec3f(2.4)), c * 0.0773993808, c <= vec3f(0.04045)); }
fn a_srgb(c: vec3f) -> vec3f { return select(pow(c, vec3f(0.41666)) * 1.055 - 0.055, c * 12.92, c <= vec3f(0.0031308)); }

fn una(uv: vec2f, z: f32) -> f32 {
  let q = clamp(vec2i(floor(uv * P.som.z)), vec2i(0), vec2i(i32(P.som.z) - 1));
  return step(z, textureLoad(sombras, q, 0));
}
fn da_sol(s: vec3f) -> f32 {
  let z = s.z - 0.0005;
  if (P.som.w == 0.0 || any(s.xy < vec2f(0.0)) || any(s.xy > vec2f(1.0)) || z > 1.0) { return 1.0; }
  let r = P.som.y / P.som.z;
  var t = una(s.xy, z);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      if (x == 0 && y == 0) { continue; }
      let d = vec2f(f32(x), f32(y)) * r;
      t += una(s.xy + d, z) + una(s.xy + d * 0.5, z);
    }
  }
  return t / 17.0;
}
fn luz(n: vec3f, sol: f32) -> vec3f {
  var d = vec3f(0.0);
  for (var i = 0; i < 3; i++) { d += P.focos[i].color.rgb * saturate(dot(n, P.focos[i].hacia.xyz)); }
  return mix(P.tierra.rgb, P.cielo.rgb, 0.5 * n.y + 0.5) + d * sol;
}

@fragment fn fs(v: V, @builtin(front_facing) delante: bool) -> @location(0) vec4f {
  let tam = vec2i(textureDimensions(mapa));
  let t = textureLoad(mapa, clamp(vec2i(floor(v.uv * vec2f(tam))), vec2i(0), tam - 1), 0);
  var sol = 1.0;
  if (v.recibe % 2.0 > 0.5 && M.b.y == 0.0) { sol = da_sol(v.s); }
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
