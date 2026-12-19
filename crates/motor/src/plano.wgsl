// Pasadas a pantalla completa: ir sumando, el resplandor y juntarlo todo con el fondo.
struct U { a: vec4f, b: vec4f, c1: vec4f, c2: vec4f, trozo: vec4f, ojo: vec4f, rayo: mat4x4f }
@group(0) @binding(0) var<uniform> D: U;
@group(0) @binding(1) var t0: texture_2d<f32>;   // se lee píxel a píxel
@group(0) @binding(2) var t1: texture_2d<f32>;
@group(0) @binding(3) var t2: texture_2d<f32>;
@group(0) @binding(4) var t3: texture_2d<f32>;
@group(0) @binding(5) var suave: sampler;

struct V { @builtin(position) p: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
  let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return V(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), q);
}

// a.x: cuánto pesa la pasada nueva
@fragment fn suma(v: V) -> @location(0) vec4f {
  let q = vec2i(v.p.xy);
  return mix(textureLoad(t0, q, 0), textureLoad(t1, q, 0), D.a.x);
}

// a.xy: el paso; a.z: el radio
@fragment fn borron(v: V) -> @location(0) vec4f {
  var c = vec3f(0.0);
  var t = 0.0;
  let s = D.a.z;
  for (var i = -33; i <= 33; i++) {
    let x = f32(i);
    if (abs(x) > 3.0 * s) { continue; }
    let w = exp(-0.5 * x * x / (s * s));
    c += w * textureSampleLevel(t1, suave, v.uv + D.a.xy * x, 0.0).rgb;
    t += w;
  }
  return vec4f(c / t, 1.0);
}
@fragment fn halo(v: V) -> @location(0) vec4f {
  return vec4f(textureSampleLevel(t1, suave, v.uv, 0.0).rgb * 0.85 + textureSampleLevel(t2, suave, v.uv, 0.0).rgb * 0.6 + textureSampleLevel(t3, suave, v.uv, 0.0).rgb * 0.35, 1.0);
}

fn mayor(c: vec3f) -> f32 { return max(c.r, max(c.g, c.b)); }
fn grano(p: vec2f) -> f32 { return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))); }
// t0: lo pintado; t1: lo que brilla, nítido; t2: el resplandor; t3: la foto del fondo
// a: tipo de fondo, brillo, forma de la foto del fondo, forma de la foto · b: ancho y alto de la foto, marcar el fondo
@fragment fn compone(v: V) -> @location(0) vec4f {
  // (lo pintado viene del revés: ver `u_pasada`)
  let m = textureLoad(t0, vec2i(i32(v.p.x), i32(textureDimensions(t0).y) - 1 - i32(v.p.y)), 0);
  let u = D.trozo.xy + v.uv * D.trozo.zw;   // dentro de la foto entera, de arriba a abajo
  let tipo = i32(D.a.x);
  let forma = D.a.w;
  var f = D.c1.rgb;
  var a = 1.0;
  switch tipo {
    case 0: { f = vec3f(0.0); a = 0.0; }
    case 2: { f = mix(D.c1.rgb, D.c2.rgb, pow(u.y, 1.35)); }
    case 3: { let d = (vec2f(u.x, 1.0 - u.y) - vec2f(0.5, 0.55)) * vec2f(forma, 1.0) / max(1.0, forma); f = mix(D.c1.rgb, D.c2.rgb, pow(min(1.0, length(d) / 0.65), 1.6)); }
    case 4: { var q = u - 0.5; if (forma > D.a.z) { q.y *= D.a.z / forma; } else { q.x *= forma / D.a.z; } f = textureSampleLevel(t3, suave, q + 0.5, 0.0).rgb; }
    case 5: {
      let w = D.rayo * vec4f(u.x * 2.0 - 1.0, 1.0 - u.y * 2.0, 1.0, 1.0);
      let d = normalize(w.xyz / w.w - D.ojo.xyz);
      let g = atan2(d.x, -d.z) / 6.2831853 + 0.5;
      let h = 0.5 - asin(clamp(d.y, -1.0, 1.0)) / 3.14159265;
      f = textureSampleLevel(t3, suave, vec2f(g, h), 0.0).rgb;
    }
    default: {}
  }
  if (tipo == 2 || tipo == 3) { f += (grano(vec2f(u.x, 1.0 - u.y) * D.b.xy) - 0.5) / 255.0; }   // (sin escalones en el degradado)
  var c = f * a * (1.0 - m.a) + m.rgb;
  var al = m.a + a * (1.0 - m.a);
  var brilla = 0.0;
  if (D.a.y > 0.0) {
    let n = textureSampleLevel(t1, suave, vec2f(u.x, 1.0 - u.y), 0.0).rgb;
    var h = textureSampleLevel(t2, suave, vec2f(u.x, 1.0 - u.y), 0.0).rgb;
    h = clamp(h * smoothstep(0.03, 0.1, mayor(h)) * D.a.y * (1.0 - min(1.0, mayor(n) / 0.55)), vec3f(0.0), vec3f(1.0));
    c = c + h - c * h;
    brilla = mayor(h);
    al = max(al, 1.0 - (1.0 - al) * (1.0 - mayor(h)));
  }
  // (el GIF necesita saber qué es fondo: liso 253, con tonos 254)
  if (D.b.z > 0.0 && m.a < 0.02 && al > 0.99 && brilla < 0.002) { al = select(254.0, 253.0, tipo == 1) / 255.0; }
  return vec4f(saturate(c), saturate(al));
}
