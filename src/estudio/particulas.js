// ============================================================================
// PARTÍCULAS — simulador de las de Snowstorm que usan las skins, en la escena que se le dé.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio = window.Estudio || {};
  const DEG = Math.PI / 180, U = 16;
  // ---------------------------------------------------------------- PARTÍCULAS (Snowstorm, lo que usan las skins)
  Estudio.Particulas = { crea({ escena }) {
    const M = { sin: d => Math.sin(d * DEG), cos: d => Math.cos(d * DEG), abs: Math.abs, sqrt: Math.sqrt, pow: Math.pow, min: Math.min, max: Math.max,
      floor: Math.floor, ceil: Math.ceil, round: Math.round, clamp: (v, a, b) => Math.min(b, Math.max(a, v)), lerp: (a, b, k) => a + (b - a) * k,
      mod: (a, b) => a - b * Math.floor(a / b), pi: Math.PI, exp: Math.exp, random: (a, b) => (a || 0) + Math.random() * ((b || 1) - (a || 0)) };
    const AZAR = /^(particle|emitter)_random_([1-4])$/, DATO = { particle_age: 'age', particle_lifetime: 'life', emitter_age: 'eage', emitter_lifetime: 'elife' };
    let curvas = {};   // las de la partícula que se está leyendo: {nombre: P => valor}
    const varDe = (pre, nom) => { if (pre !== 'variable') return null; if (Object.prototype.hasOwnProperty.call(curvas, nom)) return curvas[nom];
      const m = nom.match(AZAR); if (m) { const k = m[1] === 'particle' ? 'r' : 'er', n = m[2] - 1; return P => P[k][n]; }
      const d = Object.prototype.hasOwnProperty.call(DATO, nom) && DATO[nom]; return d ? P => P[d] : null; };
    function expr(src) {   // (analizada por compilaMolang, de anim-bedrock.js: el texto del pack nunca se ejecuta)
      if (typeof src === 'number') return () => src;
      if (src == null || src === '') return () => 0;
      const fn = compilaMolang(src, varDe, M); if (!fn) return () => 0;
      return P => { try { const r = fn(P); return Number.isFinite(r) ? r : 0; } catch (e) { return 0; } };
    }
    function leeCurvas(cs) {
      const out = {}; curvas = {};
      for (const [k, c] of Object.entries(cs || {})) {
        if (!Array.isArray(c.nodes) || !c.nodes.length) continue; const x = expr(c.input), R = expr(c.horizontal_range != null ? c.horizontal_range : 1), ns = c.nodes.map(expr), n = ns.length, tipo = c.type;
        out[k.toLowerCase().replace(/^(variable|v)\./, '')] = P => {
          const u = Math.min(1, Math.max(0, x(P) / (R(P) || 1))), N = i => ns[Math.min(n - 1, Math.max(0, i))](P);
          if (tipo === 'bezier' && n === 4) { const w = 1 - u; return w * w * w * N(0) + 3 * w * w * u * N(1) + 3 * w * u * u * N(2) + u * u * u * N(3); }
          if (tipo === 'catmull_rom' && n > 3) { const s = u * (n - 3), i = Math.min(n - 4, Math.floor(s)), t = s - i, [a, b, d, e] = [0, 1, 2, 3].map(j => N(i + j)); return 0.5 * (2 * b + (d - a) * t + (2 * a - 5 * b + 4 * d - e) * t * t + (3 * b - a - 3 * d + e) * t * t * t); }
          const s = u * (n - 1), i = Math.min(n - 1, Math.floor(s)); return N(i) + (N(i + 1) - N(i)) * (s - i); };
      }
      return out;
    }
    const vec = (v, d) => (Array.isArray(v) ? v : (d || [0, 0, 0])).map(expr);
    const hex = h => { h = h.replace('#', ''); const n = h.length === 8 ? h : 'FF' + h; return [parseInt(n.slice(2, 4), 16) / 255, parseInt(n.slice(4, 6), 16) / 255, parseInt(n.slice(6, 8), 16) / 255, parseInt(n.slice(0, 2), 16) / 255]; };
    function color(def) {
      if (!def) return () => [1, 1, 1, 1];
      const c = def.color;
      if (typeof c === 'string') { const k = hex(c); return () => k; }
      if (Array.isArray(c)) { const f = c.map(expr); return P => [f[0](P), f[1](P), f[2](P), f[3] ? f[3](P) : 1]; }
      if (c && c.gradient) { const it = expr(c.interpolant);
        const pa = (Array.isArray(c.gradient) ? c.gradient.map((g, i, a) => [i / Math.max(1, a.length - 1), hex(g)]) : Object.keys(c.gradient).map(k => [parseFloat(k), hex(c.gradient[k])])).sort((a, b) => a[0] - b[0]);
        return P => { const x = it(P); if (x <= pa[0][0]) return pa[0][1];
          for (let i = 1; i < pa.length; i++) if (x <= pa[i][0]) { const [x0, c0] = pa[i - 1], [x1, c1] = pa[i], k = (x - x0) / ((x1 - x0) || 1); return c0.map((v, j) => v + (c1[j] - v) * k); }
          return pa[pa.length - 1][1]; }; }
      return () => [1, 1, 1, 1];
    }
    function rng(seed) { let a = seed >>> 0; return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
    const hash = s => { let h = 2166136261; for (const ch of String(s)) { h ^= ch.charCodeAt(0); h = Math.imul(h, 16777619); } return h >>> 0; };
    const S = { defs: {}, emisores: [], vivas: [], grupo: null, geom: null, escala: 1 };   // escala: la del Pokémon
    // el trozo de la textura que toca: fijo, o un fotograma de una tira (`flipbook`)
    function leeUV(u) {
      if (!u) return null; const W = u.texture_width || 1, A = u.texture_height || 1, f = u.flipbook;
      if (f) return { W, A, base: vec(f.base_UV, [0, 0]), tam: vec(f.size_UV, [W, A]), paso: vec(f.step_UV, [0, 0]), fps: expr(f.frames_per_second || 0), max: expr(f.max_frame || 1), vida: !!f.stretch_to_lifetime, bucle: !!f.loop };
      return u.uv || u.uv_size ? { W, A, base: vec(u.uv, [0, 0]), tam: vec(u.uv_size, [W, A]) } : null;
    }
    function geomDe(d, P) {   // una geometría por trozo, compartida por todas las que lo enseñan
      const q = d.uv; if (!q) return S.geom; let n = 0; if (q.paso) { const max = Math.max(1, Math.floor(q.max(P))); n = Math.floor(q.vida ? P.age / (P.life || 1) * max : P.age * q.fps(P)); n = q.bucle ? n % max : Math.min(max - 1, n); }
      const x = q.base[0](P) + (q.paso ? n * q.paso[0](P) : 0), y = q.base[1](P) + (q.paso ? n * q.paso[1](P) : 0), k = x + ',' + y + ',' + q.tam[0](P) + ',' + q.tam[1](P); let g = d.geoms.get(k);
      if (!g) { g = S.geom.clone(); const u0 = x / q.W, u1 = (x + q.tam[0](P)) / q.W, v0 = 1 - y / q.A, v1 = 1 - (y + q.tam[1](P)) / q.A; g.setAttribute('uv', new THREE.BufferAttribute(new Float32Array([u0, v0, u1, v0, u0, v1, u1, v1]), 2)); if (d.geoms.size > 256) return g; d.geoms.set(k, g); }
      return g;
    }
    const sueltaDef = d => { d.tex.dispose(); for (const g of d.geoms.values()) g.dispose(); d.geoms.clear(); };
    // (una textura de humo o vapor tiene mucho píxel a medio transparentar; una hoja o una chispa, no)
    function esSuave(tex) { const im = tex.image, c = document.createElement('canvas'); c.width = im.width; c.height = im.height; const g = c.getContext('2d'); g.drawImage(im, 0, 0);
      const d = g.getImageData(0, 0, c.width, c.height).data; let medio = 0, hay = 0; for (let i = 3; i < d.length; i += 4) { if (d[i] > 8) hay++; if (d[i] > 8 && d[i] < 230) medio++; } return hay > 0 && medio / hay > 0.3; }
    const normal = n => { const v = Array.isArray(n) ? new THREE.Vector3(...n.map(Number)) : new THREE.Vector3(+(n === 'x'), +(n !== 'x' && n !== 'z'), +(n === 'z')); return v.lengthSq() > 0 ? v.normalize() : new THREE.Vector3(0, 1, 0); };
    S.carga = async function (skin) {
      for (const d of Object.values(S.defs)) sueltaDef(d);
      S.defs = {};
      for (const [id, json] of Object.entries(skin.particulas)) {
        const pe = json.particle_effect, C = pe.components, R = pe.description.basic_render_parameters || {};
        const t = String(R.texture || '');
        let tex = null; for (const rel of [t.replace('textures/particles/', 'textures/particle/') + '.png', t + '.png']) { try { tex = await Estudio.Skin.cargaTex(await skin.fuente.imagen(rel)); break; } catch (e) {} }
        if (!tex) continue; curvas = leeCurvas(pe.curves);
        const lt = C['minecraft:emitter_lifetime_once'] || {}, st = C['minecraft:emitter_rate_steady'], ins = C['minecraft:emitter_rate_instant'];
        const sph = C['minecraft:emitter_shape_sphere'], disco = C['minecraft:emitter_shape_disc'], cj = C['minecraft:emitter_shape_box'], forma = sph || disco || cj || C['minecraft:emitter_shape_point'] || {}, par = C['minecraft:particle_motion_parametric'], dyn = C['minecraft:particle_motion_dynamic'] || {}, bb = C['minecraft:particle_appearance_billboard'] || {};
        const col = C['minecraft:particle_motion_collision'], spin = C['minecraft:particle_initial_spin'] || {};
        S.defs[id] = { tex, suave: esSuave(tex), aditivo: /add/.test(R.material || ''), recorte: /alpha/.test(R.material || ''),
          activo: expr(lt.active_time != null ? lt.active_time : 10), ritmo: st ? expr(st.spawn_rate) : null, maximo: st ? expr(st.max_particles) : null, instante: ins ? expr(ins.num_particles) : null,
          geoms: new Map(), uv: leeUV(bb.uv), superficie: !!forma.surface_only, disco: disco ? new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), normal(disco.plane_normal)) : null, caja: cj ? vec(cj.half_dimensions) : null,
          ruta: par && par.relative_position ? vec(par.relative_position) : null, rutaGiro: par && par.rotation != null ? expr(par.rotation) : null,
          esfera: !!sph, radio: expr((sph || disco || {}).radius || 0), offset: vec(forma.offset), dir: Array.isArray(forma.direction) ? vec(forma.direction) : null, hacia: typeof forma.direction === 'string' ? forma.direction : 'outwards',
          velocidad: expr(C['minecraft:particle_initial_speed'] != null ? C['minecraft:particle_initial_speed'] : 0), acel: vec(dyn.linear_acceleration), roce: expr(dyn.linear_drag_coefficient || 0),
          vida: expr((C['minecraft:particle_lifetime_expression'] || {}).max_lifetime != null ? C['minecraft:particle_lifetime_expression'].max_lifetime : 1),
          tam: vec(bb.size, [0.1, 0.1]), color: color(C['minecraft:particle_appearance_tinting']), giro0: expr(spin.rotation || 0), giroVel: expr(spin.rotation_rate || 0),
          local: !!(C['minecraft:emitter_local_space'] || {}).position, choca: col ? (col.collision_radius || 0) * U : null, cara: bb.facing_camera_mode || 'rotate_xyz' };
      }
    };
    S.reset = function () {
      if (!S.grupo) { S.grupo = new THREE.Group(); escena.add(S.grupo); S.geom = new THREE.PlaneGeometry(1, 1); }
      for (const p of S.vivas) { S.grupo.remove(p.mesh); p.mesh.material.dispose(); }
      S.vivas = []; S.emisores = [];
    };
    S.emite = function (id, donde, giro, t, semilla) {
      const d = S.defs[id]; if (!d) return;
      const r = rng(hash(semilla)), E = { d, donde, giro, t0: t, r, er: [r(), r(), r(), r()], acum: 0, vivas: 0, sale: 0 };
      E.P = { r: [0, 0, 0, 0], er: E.er, age: 0, life: 1, eage: 0, elife: 0 };
      E.activo = d.activo(E.P); E.P.elife = E.activo;
      if (d.instante) E.sale = Math.round(d.instante(E.P));
      S.emisores.push(E);
    };
    function nace(E, t) {
      const d = E.d, r = E.r, P = { r: [r(), r(), r(), r()], er: E.er, age: 0, life: 1, eage: t - E.t0, elife: E.activo };
      const c = E.donde(), off = d.offset.map(f => f(P));
      const lp = new THREE.Vector3(off[0], off[1], off[2]);
      if (d.esfera) { const rad = d.radio(P); let v; do { v = new THREE.Vector3(r() * 2 - 1, r() * 2 - 1, r() * 2 - 1); } while (v.lengthSq() > 1); if (d.superficie) v.normalize(); lp.addScaledVector(v, rad); }
      else if (d.disco) { const f = r() * 2 * Math.PI, q = (d.superficie ? 1 : Math.sqrt(r())) * d.radio(P); lp.add(new THREE.Vector3(Math.cos(f) * q, 0, Math.sin(f) * q).applyQuaternion(d.disco)); }
      else if (d.caja) { const v = [r() * 2 - 1, r() * 2 - 1, r() * 2 - 1]; if (d.superficie) { const k = Math.floor(r() * 3) % 3; v[k] = v[k] < 0 ? -1 : 1; } lp.add(new THREE.Vector3(...d.caja.map((h, i) => h(P) * v[i]))); }
      let dir; if (d.dir) dir = new THREE.Vector3(...d.dir.map(f => f(P))); else { dir = lp.clone().sub(new THREE.Vector3(off[0], off[1], off[2])); if (d.hacia === 'inwards') dir.negate(); }
      if (dir.lengthSq() > 1e-9) dir.normalize();
      const vel = dir.multiplyScalar(d.velocidad(P)); P.life = d.vida(P);
      // ⚠️ Cobblemon da la vuelta a la X y la Y del EMISOR (dirección y forma): en el modelo van a (−x, −y, z); la app
      // refleja la X → (x, −y, z). La aceleración va en el mundo. Y si el locator va girado, todo gira con él.
      const q = E.giro && E.giro();
      const o3 = new THREE.Vector3(lp.x * U, -lp.y * U, lp.z * U), v3 = new THREE.Vector3(vel.x * U, -vel.y * U, vel.z * U);
      o3.multiplyScalar(S.escala); v3.multiplyScalar(S.escala); if (q) { o3.applyQuaternion(q); v3.applyQuaternion(q); }
      const mat = new THREE.MeshBasicMaterial({ map: d.tex, transparent: true, depthWrite: false, side: THREE.DoubleSide, alphaTest: d.recorte ? 0.05 : 0, blending: d.aditivo ? THREE.AdditiveBlending : THREE.NormalBlending });
      const mesh = new THREE.Mesh(geomDe(d, P), mat); mesh.renderOrder = 5; S.grupo.add(mesh);
      const p = { E, P, mesh, pos: c.clone().add(o3), vel: v3, giro: d.giro0(P), giroVel: d.giroVel(P) };
      if (d.local) p.rel = o3.clone(); if (d.ruta) p.nace = o3.clone();
      S.vivas.push(p); E.vivas++;
    }
    S.avanza = function (t0, t1) {
      const n = Math.max(1, Math.ceil((t1 - t0) / 0.01)), dt = (t1 - t0) / n;
      for (let k = 1; k <= n; k++) {
        const t = t0 + dt * k;
        for (const E of S.emisores) {
          if (t < E.t0) continue;
          if (E.sale > 0) { for (let i = 0; i < E.sale; i++) nace(E, t); E.sale = 0; }
          if (E.d.ritmo && t - E.t0 <= E.activo) { E.acum += E.d.ritmo(E.P) * dt; const max = E.d.maximo(E.P); while (E.acum >= 1) { E.acum -= 1; if (E.vivas < max) nace(E, t); } }
        }
        for (const p of S.vivas) {
          const P = p.P, d = p.E.d; P.age += dt;
          if (d.ruta) {   // su sitio lo dice una fórmula, respecto al emisor
            const v = d.ruta.map(f => f(P)), w = new THREE.Vector3(v[0], -v[1], v[2]).multiplyScalar(U * S.escala), q = p.E.giro && p.E.giro(); if (q) w.applyQuaternion(q); p.pos.copy(p.E.donde()).add(p.nace).add(w); if (d.rutaGiro) p.giro = d.rutaGiro(P); continue; }
          const a = d.acel.map(f => f(P)), roce = d.roce(P), Ue = U * S.escala;
          p.vel.x += (-a[0] * Ue - roce * p.vel.x) * dt; p.vel.y += (a[1] * Ue - roce * p.vel.y) * dt; p.vel.z += (a[2] * Ue - roce * p.vel.z) * dt;
          if (p.rel) { p.rel.addScaledVector(p.vel, dt); p.pos.copy(p.E.donde()).add(p.rel); } else p.pos.addScaledVector(p.vel, dt);
          if (d.choca != null && p.pos.y <= d.choca) { p.pos.y = d.choca; p.vel.y = 0; p.vel.multiplyScalar(Math.max(0, 1 - 30 * dt)); p.giroVel = 0; }
          p.giro += p.giroVel * dt;
        }
        S.vivas = S.vivas.filter(p => { if (p.P.age < p.P.life) return true; S.grupo.remove(p.mesh); p.mesh.material.dispose(); p.E.vivas--; return false; });
      }
      S.emisores = S.emisores.filter(E => t1 - E.t0 <= E.activo || E.vivas > 0 || t1 < E.t0);
    };
    S.dibuja = function (cam) {
      for (const p of S.vivas) {
        const d = p.E.d, s = d.tam.map(f => f(p.P)), c = d.color(p.P);
        p.mesh.position.copy(p.pos); if (d.uv) p.mesh.geometry = geomDe(d, p.P);
        if (d.cara === 'rotate_y') { p.mesh.rotation.order = 'YXZ'; p.mesh.rotation.set(0, Math.atan2(cam.position.x - p.pos.x, cam.position.z - p.pos.z), -p.giro * DEG); }
        else if (/^emitter_transform_/.test(d.cara)) {
          // en un PLANO DEL EMISOR (el del localizador, ahora: el círculo de invocación del Zoltraak, de cara al rayo); la
          // geometría del plano ya va en XY
          const q = p.E.giro && p.E.giro(); if (q) p.mesh.quaternion.copy(q); else p.mesh.quaternion.identity();
          if (d.cara === 'emitter_transform_xz') p.mesh.rotateX(-Math.PI / 2); else if (d.cara === 'emitter_transform_yz') p.mesh.rotateY(Math.PI / 2);
          if (p.giro) p.mesh.rotateZ(-p.giro * DEG);
        }
        else if (/direction/.test(d.cara) && p.vel.lengthSq() > 1e-9) { const w = p.vel.clone().applyQuaternion(cam.quaternion.clone().invert()); p.mesh.quaternion.copy(cam.quaternion); p.mesh.rotateZ(Math.atan2(w.y, w.x) - Math.PI / 2 - p.giro * DEG); }   // alargadas hacia donde van
        else { p.mesh.quaternion.copy(cam.quaternion); if (p.giro) p.mesh.rotateZ(-p.giro * DEG); }
        p.mesh.scale.set(Math.max(1e-4, s[0] * 2 * U * S.escala), Math.max(1e-4, s[1] * 2 * U * S.escala), 1);
        p.mesh.material.color.setRGB(c[0], c[1], c[2]).convertSRGBToLinear(); p.mesh.material.opacity = c[3];
      }
    };
    S.soloBrillo = on => { for (const p of S.vivas) p.mesh.visible = on ? p.E.d.aditivo : true; };
    S.visible = on => { if (S.grupo) S.grupo.visible = on; };
    S.libera = () => { if (S.grupo) { S.reset(); escena.remove(S.grupo); S.geom.dispose(); S.grupo = null; } for (const d of Object.values(S.defs)) sueltaDef(d); S.defs = {}; };
    return S;
  } };
})();
