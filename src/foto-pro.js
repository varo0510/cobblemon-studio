// ============================================================================
// FOTO PRO — fotos y GIF de presentación de skins (calidad «Sketchfab») para el modo foto.
// Lee el pack como lo lee Cobblemon (resolver → modelo, texturas, capas; poser → posturas y ataques) y pinta lo que el
// modo foto normal no pinta: capas emisivas, texturas animadas, PARTÍCULAS (Snowstorm, con el signo de X/Y del emisor
// y los locators girados, como el juego), varias animaciones sumadas como el poser y ataques encima (primarias con su
// curva o stateful sumadas). Cada fotograma sale de varias muestras (antialias por desplazamiento de medio píxel y
// desenfoque de movimiento), con la profundidad ajustada al encuadre (sin parpadeos) y se compone aquí mismo: fondo del
// tono de la skin, OCLUSIÓN AMBIENTAL calculada de la profundidad, halo de lo que brilla, viñeta y nitidez. Sale PNG o
// GIF (paleta común, solo lo que cambia, recortado; cabe en los 4 MB de Ko-fi).
// Se usa desde el panel «Presentación» o desde la consola: `npm run foto -- <pack> [aspecto]` (tools/foto.mjs).
// Depende de los globales de photo.html (THREE, scene, camera, renderer, controls, stage, actors, buildActor, luces…).
// ============================================================================
'use strict';
(function () {
  const DEG = Math.PI / 180, U = 16;
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const FP = window.FotoPro = { log: m => console.log('[foto] ' + m) };
  // (leer la skin, las partículas y el GIF son los del estudio: src/estudio/)
  const { Skin } = Estudio, quitaNs = Skin.quitaNs, partePoser = Skin.partePoser, cargaTex = Skin.cargaTex;
  Object.assign(FP, { fuenteHTTP: Skin.fuenteHTTP, fuenteProyecto: Skin.fuenteCarpeta, leeSkin: Skin.lee, aspectos: Skin.aspectos, postura: Skin.postura, accion: Skin.accion, png: Estudio.png, pngOpaco: Estudio.pngOpaco, Gif: Estudio.Gif });
  const PS = FP.PS = Estudio.Particulas.crea({ escena: scene });

  // ---------------------------------------------------------------- CARGA EN LA ESCENA
  async function texturas(skin, t) { return t ? Promise.all(t.frames.map(async f => cargaTex(await skin.fuente.imagen(f)))) : null; }

  FP.cargar = async function (skin, o) {
    if (!(o && o.añadir)) while (actors.length) removeActor(actors.length - 1);   // (con `añadir`, junto a los que hay: el grupo)
    const base = await texturas(skin, skin.textura);
    await buildActor(skin.especie + ' ' + skin.aspecto, skin.geo, null, skin.anim, null);
    const a = actors[actors.length - 1];
    // (como el juego: Cobblemon pinta los Pokémon con `entityCutout`, que NO dibuja las caras vistas por detrás. Con las
    // dos caras, por los huecos transparentes de una pieza —el flequillo recortado de Frieren— se veía su interior
    // oscuro en vez de la frente y los ojos de detrás. Los planos tienen sus dos caras, así que se siguen viendo.)
    a.mat.side = THREE.FrontSide;
    a.mat.map = base[0]; a.mat.needsUpdate = true;
    a.fp = { skin, tex: { normal: { base, fps: skin.textura.fps, capas: await Promise.all(skin.capas.map(c => texturas(skin, c))), capasFps: skin.capas.map(c => c.fps), translucidas: skin.capas.map(c => c.translucida) } } };
    if (skin.texturaShiny) a.fp.tex.shiny = { base: await texturas(skin, skin.texturaShiny), fps: skin.texturaShiny.fps,
      capas: await Promise.all((skin.capasShiny || []).map(c => texturas(skin, c))), capasFps: (skin.capasShiny || []).map(c => c.fps) };
    a.model.position.set(0, 0, 0);   // (en su origen: centrarlo con la caja metía lo que la animación esconde)
    a.t = { x: 0, y: 0, z: 0, rotY: 0, scale: 1 }; applyTransform(a);
    a.animOn = false;
    a.clips = {}; for (const n of Object.keys(skin.anim.animations)) a.clips[n] = buildAnimClip(skin.anim, n, { recetas: true });
    // las capas emisivas: mallas hijas de cada malla, con el color de su textura a plena luz y encima (como el juego:
    // sumarlas a lo ya iluminado lavaba el ojo rosa del Banette a blanco); las translúcidas, con su alfa
    a.fp.capas = a.fp.tex.normal.capas.map((texs, ci) => {
      const tr = a.fp.tex.normal.translucidas[ci];
      // (desplazamiento de profundidad MÍNIMO, sin el término de pendiente: Cobblemon esconde párpados y ojos de Ditto 0,1 px
      // DETRÁS del ojo, y con factor -2 su capa emisiva saltaba por delante en ángulos rasantes: el ojo parpadeaba)
      const brilla = skin.capas[ci].brilla !== false, mat = new (brilla ? THREE.MeshBasicMaterial : THREE.MeshLambertMaterial)({ map: texs[0], transparent: true, blending: THREE.NormalBlending, depthWrite: false, side: THREE.FrontSide, alphaTest: tr ? 0.02 : 0.5, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -2 });
      if (window.uvCentroid) uvCentroid(mat);
      const mallas = []; a.model.traverse(o => { if (o.isMesh && !o.userData.emisiva) mallas.push(o); });
      for (const o of mallas) { const e = new THREE.Mesh(o.geometry, mat); e.userData.emisiva = true; e.userData.velo = !brilla; e.renderOrder = brilla ? 2 : 3; o.add(e); }
      return mat;
    });
    a.model.traverse(o => { if (o.isMesh && !o.userData.emisiva) { o.castShadow = true; o.receiveShadow = false; } });
    locators(a);
    await PS.carga(skin);
    FP.variante(a, 'normal');
    return a;
  };
  FP.variante = function (a, v) { a.fp.v = a.fp.tex[v] ? v : 'normal'; FP.texEn(a, 0); };
  FP.texEn = function (a, t) {   // las texturas animadas en el instante t
    const X = a.fp.tex[a.fp.v], fr = (texs, fps) => texs[fps ? Math.floor(t * fps) % texs.length : 0];
    const m = fr(X.base, X.fps); if (a.mat.map !== m) { a.mat.map = m; a.mat.needsUpdate = true; }
    a.fp.capas.forEach((mat, i) => { const tx = X.capas[i] || a.fp.tex.normal.capas[i]; if (tx) { const n = fr(tx, X.capasFps[i] || a.fp.tex.normal.capasFps[i]); if (mat.map !== n) { mat.map = n; mat.needsUpdate = true; } } });
  };

  // los LOCATORS como puntos colgados de su hueso, con su giro (su −Z es adonde salen las partículas)
  function locators(a) {
    const out = {};
    for (const b of (a.fp.skin.geo['minecraft:geometry'][0].bones || [])) for (const [n, v] of Object.entries(b.locators || {})) {
      const L = Array.isArray(v) ? v : (v.offset || [0, 0, 0]), piv = b.pivot || [0, 0, 0], R = (!Array.isArray(v) && v.rotation) || [0, 0, 0];
      const o = new THREE.Object3D(); o.position.set(-L[0] + piv[0], L[1] - piv[1], L[2] - piv[2]);
      o.rotation.order = 'ZYX'; o.rotation.set(-R[0] * DEG, -R[1] * DEG, R[2] * DEG);
      const g = a.model.getObjectByName(b.name); if (g) { g.add(o); out[n] = o; }
    }
    a.locs = out;
  }

  // ---------------------------------------------------------------- POSAR (como el poser: clips sumados + acciones)
  const huesosDe = m => { if (!m.userData._hs) { const h = {}; m.traverse(o => { if (o.userData && o.userData.rest && o.name) h[o.name] = o; }); m.userData._hs = h; } return m.userData._hs; };
  function deltas(a, lista) {   // lo que mueve cada clip respecto al reposo, sumado: {hueso: [rx,ry,rz, px,py,pz, sx,sy,sz]}
    const H = huesosDe(a.model), D = {};
    for (const [clip, t] of lista) {
      if (!clip) continue;
      resetToRest(a.model); applyAnimClip(a.model, clip, t);
      for (const bn in clip.bones) { const g = H[bn]; if (!g) continue; const r = g.userData.rest, d = D[bn] || (D[bn] = [0, 0, 0, 0, 0, 0, 1, 1, 1]);
        d[0] += g.rotation.x - r.rx; d[1] += g.rotation.y - r.ry; d[2] += g.rotation.z - r.rz;
        d[3] += g.position.x - r.px; d[4] += g.position.y - r.py; d[5] += g.position.z - r.pz;
        d[6] *= g.scale.x; d[7] *= g.scale.y; d[8] *= g.scale.z; }
    }
    return D;
  }
  const CURVA = { one: () => 1, sym: u => { const x = Math.min(u, 1 - u) / 0.2; return x >= 1 ? 1 : 0.5 - 0.5 * Math.cos(Math.PI * Math.max(0, x)); } };
  // plan = { posturas: [[t, [clips]], …], acciones: [[clip, en, 'one'|'sym'|'add', dur?], …] }
  FP.posa = function (a, plan, t) {
    let seg = plan.posturas[0]; for (const s of plan.posturas) if (t >= s[0]) seg = s;
    let D = deltas(a, seg[1].map(n => [a.clips[n], t + 1000]));
    for (const [n, en, cv, dur] of plan.acciones || []) {
      const clip = a.clips[n]; if (!clip) continue; const len = (dur != null ? dur : clip.length) || 1; if (t < en || t >= en + len) continue;
      const A = deltas(a, [[clip, t - en]]);
      if (cv === 'add') { for (const bn in A) { const d = D[bn] || [0, 0, 0, 0, 0, 0, 1, 1, 1], x = A[bn]; D[bn] = d.map((v, i) => i < 6 ? v + x[i] : v * x[i]); } continue; }
      const w = (CURVA[cv] || CURVA.one)((t - en) / len), out = {};
      for (const bn of new Set([...Object.keys(D), ...Object.keys(A)])) { const p = D[bn] || [0, 0, 0, 0, 0, 0, 1, 1, 1], q = A[bn] || [0, 0, 0, 0, 0, 0, 1, 1, 1]; out[bn] = p.map((v, i) => v + (q[i] - v) * w); }
      D = out;
    }
    const H = huesosDe(a.model); resetToRest(a.model);
    for (const bn in D) { const g = H[bn], r = g.userData.rest, d = D[bn]; g.rotation.set(r.rx + d[0], r.ry + d[1], r.rz + d[2]); g.position.set(r.px + d[3], r.py + d[4], r.pz + d[5]); g.scale.set(d[6], d[7], d[8]); }
    applyTransform(a); stage.updateMatrixWorld(true);
  };
  // los disparos de partículas del plan entre t0 y t1 (los de las posturas en bucle, con la misma semilla cada vuelta)
  function disparos(a, plan, t0, t1) {
    const out = [], an = a.fp.skin.anim.animations;
    const de = (n, en, bucle, ini, fin) => {
      const A = an[n]; if (!A || !A.particle_effects) return; const L = A.animation_length || 1, pe = A.particle_effects;
      const claves = Object.keys(pe).map(k => [parseFloat(k), pe[k]]).sort((x, y) => x[0] - y[0]);
      const c0 = bucle ? Math.floor((ini - en) / L) - 1 : 0, c1 = bucle ? Math.ceil((fin - en) / L) + 1 : 0;
      for (let c = c0; c <= c1; c++) claves.forEach(([k, ev], i) => { const t = en + c * L + k; if (t < ini || t >= fin) return;
        (Array.isArray(ev) ? ev : [ev]).forEach((e, j) => out.push({ t, efecto: quitaNs(e.effect), locator: e.locator, semilla: n + ':' + i + ':' + j })); });
    };
    plan.posturas.forEach((s, i) => { const fin = i + 1 < plan.posturas.length ? plan.posturas[i + 1][0] : t1; for (const n of s[1]) de(n, 0, true, Math.max(t0, s[0]), Math.min(t1, fin)); });
    for (const [n, en] of plan.acciones || []) de(n, en, false, t0, t1);
    return out.sort((x, y) => x.t - y.t);
  }

  // ---------------------------------------------------------------- LUZ
  let hemi = null;
  FP.luz = function (estilo, o) {
    o = o || {};
    const E = estilo === 'dramatica'
      ? { cielo: 0.28, suelo: 0.12, amb: 0.04, sol: 1.7, relleno: 0.12, contra: 1.3, colSol: '#ffe2bd', colContra: '#a9c4ff', colCielo: '#9fb4ff', colSuelo: '#1a1a2a', aces: true, expo: 1.3, sombra: 0.55, propia: true }
      : { cielo: 0.35, suelo: 0.15, amb: 0.06, sol: 1.1, relleno: 0.18, contra: 0.45, colSol: '#fff4e6', colContra: '#ffffff', colCielo: '#fffaf4', colSuelo: '#9a9080', aces: false, expo: 1, sombra: 0.5, propia: false,
          rig: { key: [-1.0, 1.3, -0.2], fill: [1.0, 0.2, -0.4], back: [0.4, 0.8, 1.0] } };   // «estudio» (Sketchfab): el sol arriba a un lado
    Object.assign(E, o);
    L.env = false; omni.visible = false; omniLights.forEach(l => l.intensity = 0);
    renderer.outputEncoding = THREE.sRGBEncoding; renderer.toneMapping = E.aces ? THREE.ACESFilmicToneMapping : THREE.NoToneMapping; renderer.toneMappingExposure = E.expo;
    for (const a of actors) { if (a.mat) a.mat.needsUpdate = true; a.model.traverse(m => { if (m.isMesh && !m.userData.emisiva) { m.castShadow = true; m.receiveShadow = !!E.propia && !esPlano(m); } }); }
    if (!hemi) { hemi = new THREE.HemisphereLight(0xffffff, 0x000000, 0); scene.add(hemi); }
    hemi.color.set(E.colCielo).convertSRGBToLinear(); hemi.groundColor.set(E.colSuelo).convertSRGBToLinear(); hemi.intensity = E.cielo + E.suelo;
    amb.intensity = E.amb; amb.color.set('#ffffff');
    key.intensity = E.sol; key.color.set(E.colSol).convertSRGBToLinear();
    fill.intensity = E.relleno; fill.color.set('#eef2ff').convertSRGBToLinear();
    back.intensity = E.contra; back.color.set(E.colContra).convertSRGBToLinear();
    FP.RIG = E.rig || { key: [-0.55, 1.05, -0.75], fill: [0.95, 0.2, -0.35], back: [0.35, 0.8, 1.0] };
    key.castShadow = true; key.shadow.radius = 4; key.shadow.normalBias = 0.35; key.shadow.bias = -0.0004;
    key.shadow.mapSize.set(2048, 2048); if (key.shadow.map) { key.shadow.map.dispose(); key.shadow.map = null; }
    renderer.shadowMap.needsUpdate = true;
    if (typeof setBgMode === 'function') setBgMode('transparent');
    scene.background = null; renderer.setClearColor(0x000000, 0);
    shadowCatcher.visible = true; shadowCatcher.material.opacity = E.sombra;
    if (gridOn) toggleGrid(); if (typeof cycOn !== 'undefined' && cycOn) toggleCyc(false);
  };
  // (los planos —cubos de grosor 0: cordones, velos— se sombreaban a sí mismos y parpadeaban)
  function esPlano(m) { m.geometry.computeBoundingBox(); const s = m.geometry.boundingBox.getSize(new THREE.Vector3()); return Math.min(s.x, s.y, s.z) < 0.01; }
  // las luces van con la cámara; y la profundidad, ajustada al encuadre (con 0,1/5000 las caras casi superpuestas parpadean)
  function rig() {
    const cp = camera.position, ct = controls.target, fwd = new THREE.Vector3().subVectors(ct, cp).normalize();
    const rt = new THREE.Vector3().crossVectors(fwd, camera.up).normalize(), up = new THREE.Vector3().crossVectors(rt, fwd).normalize(), dist = cp.distanceTo(ct) || 16, R = FP.RIG;
    const pon = (l, v) => { l.position.copy(ct).addScaledVector(rt, dist * v[0]).addScaledVector(up, dist * v[1]).addScaledVector(fwd, dist * v[2]); l.target.position.copy(ct); l.target.updateMatrixWorld(); };
    pon(key, R.key); pon(fill, R.fill); pon(back, R.back);
    const sc = key.shadow.camera, ex = Math.max(60, dist * 0.8); sc.left = sc.bottom = -ex; sc.right = sc.top = ex; sc.near = 1; sc.far = dist * 4; sc.updateProjectionMatrix();
    camera.near = Math.max(1, dist / 8); camera.far = dist * 6; camera.updateProjectionMatrix();
  }

  // ---------------------------------------------------------------- CÁMARA Y ENCUADRE
  // mira a `obj` desde `giro` grados (0 = de frente, desde −Z) y `elev` grados; `alto` px del mundo ocupan la fracción `frac`
  function camara(obj, alto, frac, giro, elev, fov) {
    if (!camera.isPerspectiveCamera) setCamType('persp');
    setFOV(fov || 32);
    const d = alto / (frac * 2 * Math.tan((fov || 32) * DEG / 2)), el = elev * DEG, az = giro * DEG;
    camera.position.set(obj.x + Math.sin(az) * Math.cos(el) * d, obj.y + Math.sin(el) * d, obj.z - Math.cos(az) * Math.cos(el) * d);
    controls.target.copy(obj); camera.lookAt(obj); orbitBase = null;
  }
  // la caja del modelo a lo largo del plan (lo que la animación esconde con escala 0 no cuenta)
  function caja(a, plan, t0, t1) {
    const b = new THREE.Box3(), v = new THREE.Vector3(), n = Math.max(1, Math.ceil((t1 - t0) / 0.1));
    for (let i = 0; i <= n; i++) {
      FP.posa(a, plan, t0 + (t1 - t0) * i / n);
      a.model.traverse(o => { if (!o.isMesh || o.userData.emisiva) return; o.geometry.computeBoundingBox(); const bb = o.geometry.boundingBox.clone().applyMatrix4(o.matrixWorld);
        if (bb.getSize(v).lengthSq() > 1e-6) b.union(bb); });
    }
    return b;
  }
  // la caja de una toma SIN sus instantes extremos: por cada lado, el percentil 92 de las cajas de cada instante (un
  // golpe que estira un brazo un momento ya no deja al modelo a la mitad de tamaño todo el GIF)
  function cajaRobusta(a, plan, t0, t1, pc) {
    const n = Math.max(1, Math.ceil((t1 - t0) / 0.08)), bs = [];
    for (let i = 0; i <= n; i++) { const t = t0 + (t1 - t0) * i / n; bs.push(caja(a, plan, t, t)); }
    const q = (arr, p) => { arr.sort((x, y) => x - y); return arr[Math.min(arr.length - 1, Math.floor(p * (arr.length - 1)))]; };
    const b = new THREE.Box3();
    b.min.set(-q(bs.map(x => -x.min.x), pc), -q(bs.map(x => -x.min.y), pc), -q(bs.map(x => -x.min.z), pc));
    b.max.set(q(bs.map(x => x.max.x), pc), q(bs.map(x => x.max.y), pc), q(bs.map(x => x.max.z), pc));
    b.min.y = Math.min(b.min.y, 0);   // (los pies, siempre)
    return b;
  }
  function encuadra(a, plan, t0, t1, o) {
    const b = o.robusta ? cajaRobusta(a, plan, t0, t1, 0.92) : caja(a, plan, t0, t1), c = b.getCenter(new THREE.Vector3()), s = b.getSize(new THREE.Vector3());
    if (o.hueso && a.bones && a.bones[o.hueso]) {   // primer plano: la caja de las piezas del hueso (sin sus huesos hijos)
      const v = new THREE.Vector3(), n = Math.max(1, Math.ceil((t1 - t0) / 0.1));
      const propias = (g, bh) => { (function rec(x) { for (const ch of x.children) { if (ch.userData && ch.userData.rest && ch.name) continue;
          if (ch.isMesh && !ch.userData.emisiva) { ch.geometry.computeBoundingBox(); const bb = ch.geometry.boundingBox.clone().applyMatrix4(ch.matrixWorld); if (bb.getSize(v).lengthSq() > 1e-6) bh.union(bb); }
          rec(ch); } })(g); return bh; };
      // (si el hueso no tiene piezas —el «head» de Cobblemon suele ser un pivote y la cabeza va en «head_ai»—, su hijo con más)
      FP.posa(a, plan, t0);
      let hueso = a.bones[o.hueso];
      for (let k = 0; k < 3 && propias(hueso, new THREE.Box3()).isEmpty(); k++) {
        const hijos = hueso.children.filter(ch => ch.userData && ch.userData.rest && ch.name); if (!hijos.length) break;
        hueso = hijos.map(h => [h, propias(h, new THREE.Box3()).getSize(new THREE.Vector3())]).sort((x, y) => y[1].x * y[1].y * y[1].z - x[1].x * x[1].y * x[1].z)[0][0];
      }
      const bh = new THREE.Box3();
      for (let i = 0; i <= n; i++) { FP.posa(a, plan, t0 + (t1 - t0) * i / n); propias(hueso, bh); }
      // (con margen: una cabeza pequeña —Lopunny— salía recortada con lo que lleva encima, el lazo y el nacimiento de las
      // orejas; el cuadro abarca como poco el 40 % de la altura del modelo)
      if (!bh.isEmpty()) { const minimo = s.y * 0.4, hs = bh.getSize(new THREE.Vector3()), cc = bh.getCenter(new THREE.Vector3()), m = Math.max(hs.x, hs.y, hs.z, minimo) / 2;
        bh.min.set(cc.x - m, cc.y - m, cc.z - m); bh.max.set(cc.x + m, cc.y + m, cc.z + m);
        return ajusta(bh, o.frac || 0.6, o.giro, o.elev, o.fov || 32, false); }
    }
    // (en la vuelta, la caja se hace simétrica alrededor del eje: gire como gire, no se sale)
    let pts = null;
    if (o.vuelta) {   // (gire como gire: el cilindro que lo envuelve alrededor del eje)
      const r = Math.max(Math.hypot(b.min.x, b.min.z), Math.hypot(b.max.x, b.max.z), Math.hypot(b.min.x, b.max.z), Math.hypot(b.max.x, b.min.z)) * 0.85;
      pts = []; for (let k = 0; k < 16; k++) for (const y of [b.min.y, b.max.y]) pts.push(new THREE.Vector3(Math.cos(k * Math.PI / 8) * r, y, Math.sin(k * Math.PI / 8) * r));
    }
    ajusta(b, o.frac || 0.78, o.giro, o.elev, o.fov || 32, !!o.vuelta, pts);
  }
  // el encuadre que AJUSTA: proyecta las esquinas de la caja en la cámara (desde ese giro y esa altura), calcula la
  // distancia para que todas quepan en la fracción `frac` del cuadro y centra la silueta (no la caja)
  function ajusta(b, frac, giro, elev, fov, ejeFijo, puntos) {
    const az = giro * DEG, el = elev * DEG, t = Math.tan(fov * DEG / 2) * frac;
    const atras = new THREE.Vector3(Math.sin(az) * Math.cos(el), Math.sin(el), -Math.cos(az) * Math.cos(el));   // del objetivo a la cámara
    const der = new THREE.Vector3().crossVectors(atras.clone().negate(), new THREE.Vector3(0, 1, 0)).normalize(), arr = new THREE.Vector3().crossVectors(der, atras.clone().negate()).normalize();
    const esq = puntos || []; if (!puntos) for (const x of [b.min.x, b.max.x]) for (const y of [b.min.y, b.max.y]) for (const z of [b.min.z, b.max.z]) esq.push(new THREE.Vector3(x, y, z));
    let c = b.getCenter(new THREE.Vector3()), d = 0;
    if (ejeFijo) { c.x = 0; c.z = 0; }
    for (let it = 0; it < 4; it++) {
      d = 0; for (const p of esq) { const q = p.clone().sub(c), x = q.dot(der), y = q.dot(arr), z = q.dot(atras); d = Math.max(d, Math.abs(x) / t + z, Math.abs(y) / t + z); }
      let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9;
      for (const p of esq) { const q = p.clone().sub(c), k = d - q.dot(atras), x = q.dot(der) / k, y = q.dot(arr) / k; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
      const mx = (x0 + x1) / 2 * d, my = (y0 + y1) / 2 * d;
      if (Math.abs(mx) + Math.abs(my) < 0.01) break;
      c.addScaledVector(der, ejeFijo ? 0 : mx).addScaledVector(arr, my);
    }
    if (!camera.isPerspectiveCamera) setCamType('persp');
    setFOV(fov);
    camera.position.copy(c).addScaledVector(atras, d);
    controls.target.copy(c); camera.lookAt(c); orbitBase = null;
  }

  // ---------------------------------------------------------------- CAPTURA
  const halton = (i, b) => { let f = 1, r = 0; while (i > 0) { f /= b; r += f * (i % b); i = Math.floor(i / b); } return r; };
  let matNegro = null, matProf = null;
  const sinVelos = (a, on) => a.model.traverse(o => { if (o.userData.velo) o.visible = !on; });   // (un cristal no suelta resplandor)
  function pasadaBrillo(a) {   // todo negro (tapando lo de detrás) menos lo emisivo y las partículas que brillan
    if (!matNegro) matNegro = new THREE.MeshBasicMaterial({ color: 0x000000, alphaTest: 0.5, side: THREE.FrontSide });
    matNegro.map = a.mat.map; matNegro.needsUpdate = true;
    const cambios = []; a.model.traverse(o => { if (o.isMesh && !o.userData.emisiva) { cambios.push([o, o.material]); o.material = matNegro; } });
    const sc = shadowCatcher.visible; shadowCatcher.visible = false; PS.soloBrillo(true); sinVelos(a, true);
    renderer.setClearColor(0x000000, 1); renderer.render(scene, camera); renderer.setClearColor(0x000000, 0);
    shadowCatcher.visible = sc; PS.soloBrillo(false); sinVelos(a, false); for (const [o, m] of cambios) o.material = m;
  }
  function pasadaProfundidad(a, lado) {   // la distancia de cada píxel del modelo (para la oclusión ambiental)
    if (!matProf) matProf = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking, alphaTest: 0.5, side: THREE.FrontSide });
    matProf.map = a.mat.map; matProf.needsUpdate = true;
    const ocultas = []; scene.traverse(o => { if (o.isMesh && o.userData.emisiva && o.visible) { o.visible = false; ocultas.push(o); } });
    const sc = shadowCatcher.visible; shadowCatcher.visible = false; PS.visible(false);
    renderer.setClearColor(0xffffff, 1); scene.overrideMaterial = matProf; renderer.render(scene, camera); scene.overrideMaterial = null; renderer.setClearColor(0x000000, 0);
    const gl = renderer.getContext(), px = new Uint8Array(lado * lado * 4); gl.readPixels(0, 0, lado, lado, gl.RGBA, gl.UNSIGNED_BYTE, px);
    for (const o of ocultas) o.visible = true; shadowCatcher.visible = sc; PS.visible(true);
    const n = camera.near, f = camera.far, z = new Float32Array(lado * lado), hay = new Float32Array(lado * lado);
    for (let y = 0; y < lado; y++) for (let x = 0; x < lado; x++) {   // (readPixels sale boca abajo)
      const q = ((lado - 1 - y) * lado + x) * 4, d = (px[q] / 16777216 + px[q + 1] / 65536 + px[q + 2] / 256 + px[q + 3]) / 255 * (255 / 256);
      const i = y * lado + x; if (d < 0.9999) { hay[i] = 1; const zn = 2 * d - 1; z[i] = 2 * n * f / ((f + n) - zn * (f - n)); }
    }
    return { z, hay };
  }
  // acumula muestras premultiplicadas (los bordes sobre el fondo transparente no salen con halo oscuro)
  function acumulador(lado) {
    const n = lado * lado, sum = new Float32Array(n * 4); let k = 0;
    return { suma(d) { for (let p = 0; p < n; p++) { const q = p * 4, a = d[q + 3] / 255; sum[q] += d[q] * a; sum[q + 1] += d[q + 1] * a; sum[q + 2] += d[q + 2] * a; sum[q + 3] += a; } k++; },
      saca() { const out = new Float32Array(n * 4); for (let p = 0; p < n; p++) { const q = p * 4, a = sum[q + 3]; if (a > 0) { out[q] = sum[q] / a; out[q + 1] = sum[q + 1] / a; out[q + 2] = sum[q + 2] / a; } out[q + 3] = a / k; } sum.fill(0); k = 0; return out; } };
  }
  // graba una toma: cada fotograma, `muestras` renders (antialias + desenfoque de movimiento) y sus pasadas; `cada`
  // recibe {color (RGBA 0-255, alfa 0-1), brillo, prof} y devuelve una promesa
  async function graba(a, plan, o, cada) {
    const fps = o.fps || 25, frames = Math.max(1, Math.round(o.segundos * fps)), lado = o.lado, S = o.muestras || 8, obt = o.obturador != null ? o.obturador : 0.6;
    const ev = disparos(a, plan, o.inicio - o.previo - 0.001, o.inicio + o.segundos + 1 / fps);
    PS.reset();
    const cap = document.createElement('canvas'); cap.width = lado; cap.height = lado; const cx = cap.getContext('2d', { willReadFrequently: true });
    const leer = () => { cx.clearRect(0, 0, lado, lado); cx.drawImage(renderer.domElement, 0, 0, lado, lado); return cx.getImageData(0, 0, lado, lado).data; };
    const A1 = acumulador(lado), A2 = acumulador(lado), aoSum = new Float32Array(lado * lado);
    const savedPR = renderer.getPixelRatio();
    capturing = true; recording = true; tc.visible = false;
    renderer.setPixelRatio(1); renderer.setSize(lado, lado, false); updateCamAspect(1);
    const giroModelo = prog => { a.t.rotY = o.vuelta ? (o.giroInicial || 0) * DEG + 2 * Math.PI * prog : (o.vaiven ? o.vaiven * DEG * Math.sin(2 * Math.PI * prog) : 0); };
    giroModelo(0); rig();   // (las luces, una vez para toda la toma)
    const donde = loc => () => { const p = new THREE.Vector3(); a.locs[loc].getWorldPosition(p); return p; };
    const giro = loc => () => { const q = new THREE.Quaternion(); a.locs[loc].getWorldQuaternion(q); return q; };
    let tPrev = o.inicio - o.previo, e = 0;
    let sigue = null;
    if (o.sigue) {   // el centro del modelo a lo largo de la toma, suavizado (media de ±0,3 s), respecto al del principio
      const cs = []; for (let i = 0; i <= frames; i++) { giroModelo(i / frames); const b = caja(a, plan, o.inicio + i / fps, o.inicio + i / fps); cs.push(b.getCenter(new THREE.Vector3())); }
      giroModelo(0);
      const r = Math.round(0.3 * fps), med = cs.map((c, i) => { const v = new THREE.Vector3(); let k = 0; for (let j = Math.max(0, i - r); j <= Math.min(cs.length - 1, i + r); j++) { v.add(cs[j]); k++; } return v.multiplyScalar(1 / k); });
      sigue = { med, c0: med[0].clone(), t0: controls.target.clone(), cam: camera.position.clone() };
    }
    const avanza = t => { FP.posa(a, plan, t);
      while (e < ev.length && ev[e].t <= t) { const x = ev[e++]; if (a.locs[x.locator]) PS.emite(x.efecto, donde(x.locator), giro(x.locator), x.t, x.semilla); }
      PS.avanza(tPrev, t); tPrev = t; };
    try {
      for (let i = -Math.round(o.previo * fps); i < frames; i++) {
        if (i < 0) { giroModelo(0); avanza(o.inicio + i / fps); continue; }
        for (let s = 0; s < S; s++) {
          const f = i + (S > 1 ? s * obt / S : 0), t = o.inicio + f / fps, prog = f / frames;
          giroModelo(prog); avanza(t); FP.texEn(a, t);
          if (sigue) { const k = Math.min(sigue.med.length - 1, Math.max(0, f)), i0 = Math.floor(k), i1 = Math.min(sigue.med.length - 1, i0 + 1), c = sigue.med[i0].clone().lerp(sigue.med[i1], k - i0);
            const off = c.sub(sigue.c0); off.x *= 0.6; off.z *= 0.6;   // (lo vertical entero; lo de lado, a medias: que se note el movimiento)
            camera.position.copy(sigue.cam).add(off); controls.target.copy(sigue.t0).add(off); camera.lookAt(controls.target); rig(); }
          PS.dibuja(camera);
          if (S > 1) camera.setViewOffset(lado, lado, halton(s + 1, 2) - 0.5, halton(s + 1, 3) - 0.5, lado, lado);
          renderer.render(scene, camera); const col = leer(); A1.suma(col);
          if (o.brillo) { pasadaBrillo(a); A2.suma(leer()); }
          if (o.ao) { const pr = pasadaProfundidad(a, lado), alfa = new Float32Array(lado * lado); for (let p = 0; p < alfa.length; p++) alfa[p] = col[p * 4 + 3] / 255;
            const ao = oclusion(pr.z, pr.hay, alfa, lado, lado, lado / 480, o.aoFuerza || 1.7); for (let p = 0; p < ao.length; p++) aoSum[p] += ao[p]; }
          camera.clearViewOffset();
        }
        let aoMedia = null; if (o.ao) { aoMedia = new Float32Array(lado * lado); for (let p = 0; p < aoMedia.length; p++) aoMedia[p] = aoSum[p] / S; aoSum.fill(0); }
        await cada({ color: A1.saca(), brillo: o.brillo ? A2.saca() : null, ao: aoMedia, i, frames });
        if (i % 10 === 0) await sleep(0);
      }
    } finally {
      PS.reset(); camera.clearViewOffset(); orbitBase = null; recording = false; capturing = false; a.t.rotY = 0; applyTransform(a);
      renderer.setPixelRatio(savedPR); resize3(); tc.visible = true;
    }
    return frames;
  }

  // ---------------------------------------------------------------- COMPOSICIÓN (fondo, AO, halo, viñeta, nitidez)
  function caja1(src, w, h, r, dst) {   // media en una caja de 2r+1, separable, borde repetido
    const tmp = new Float32Array(w * h), out = dst || new Float32Array(w * h), k = 1 / (2 * r + 1);
    for (let y = 0; y < h; y++) { const o = y * w; let s = 0; for (let x = -r - 1; x < r; x++) s += src[o + Math.min(w - 1, Math.max(0, x))];
      for (let x = 0; x < w; x++) { s += src[o + Math.min(w - 1, x + r)] - src[o + Math.max(0, x - r - 1)]; tmp[o + x] = s * k; } }
    for (let x = 0; x < w; x++) { let s = 0; for (let y = -r - 1; y < r; y++) s += tmp[Math.min(h - 1, Math.max(0, y)) * w + x];
      for (let y = 0; y < h; y++) { s += tmp[Math.min(h - 1, y + r) * w + x] - tmp[Math.max(0, y - r - 1) * w + x]; out[y * w + x] = s * k; } }
    return out;
  }
  const gauss = (a, w, h, s) => { const r = Math.max(1, Math.round(s * 0.87)); let x = caja1(a, w, h, r); x = caja1(x, w, h, r); return caja1(x, w, h, r); };
  const rgb = h => { h = String(h).replace('#', ''); return [0, 2, 4].map(i => parseInt(h.slice(i, i + 2), 16)); };
  // lo que queda POR DETRÁS de lo que lo rodea (un hueco entre cubos, una axila) se oscurece; solo entre piezas del modelo
  function oclusion(z, hay, alfa, w, h, esc, fuerza) {
    const n = w * h, m = new Float32Array(n), zm = new Float32Array(n), occ = new Float32Array(n);
    for (let i = 0; i < n; i++) if (hay[i] && alfa[i] > 0.5) { m[i] = 1; zm[i] = z[i]; }
    for (const [radio, umbral, peso] of [[2, 0.8, 0.45], [5, 2.0, 0.35], [11, 4.5, 0.3]]) {
      const gz = gauss(zm, w, h, radio * esc), gm = gauss(m, w, h, radio * esc);
      for (let i = 0; i < n; i++) { if (!m[i]) continue; const dif = z[i] - gz[i] / Math.max(gm[i], 1e-4);
        occ[i] += peso * Math.min(1, Math.max(0, dif / umbral)) * Math.min(1, Math.max(0, 1 - (dif - 2 * umbral) / (4 * umbral))); }
    }
    const ao = new Float32Array(n); for (let i = 0; i < n; i++) ao[i] = m[i] ? 1 - Math.min(0.8, fuerza * occ[i]) : 1;
    return gauss(ao, w, h, 0.7 * esc);
  }
  FP.compone = function (fr, lado, o) {
    const w = lado, h = lado, n = w * h, esc = w / 480, C = rgb(o.fondo), B = rgb(o.borde), out = new Uint8ClampedArray(n * 4);
    const R = new Float32Array(n), G = new Float32Array(n), Bl = new Float32Array(n), alfa = new Float32Array(n), vin = new Float32Array(n);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const i = y * w + x, q = i * 4, r = Math.hypot((x - w * 0.5) / (w * 0.65), (y - h * 0.45) / (h * 0.65)), vert = o.degradado === 'vertical';
      // (vertical: de `fondo` arriba a `borde` abajo, en curva suave; circular: del centro a las esquinas, con viñeta)
      const k = o.plano ? 0 : vert ? Math.pow(y / Math.max(1, h - 1), 1.35) : Math.pow(Math.min(1, r), 1.6), a = fr.color[q + 3];
      alfa[i] = a; vin[i] = o.plano || vert ? 1 : 1 - o.vineta * Math.pow(Math.max(0, Math.min(1, r - 0.55)), 1.3);
      R[i] = fr.color[q] * a + (C[0] * (1 - k) + B[0] * k) * (1 - a); G[i] = fr.color[q + 1] * a + (C[1] * (1 - k) + B[1] * k) * (1 - a); Bl[i] = fr.color[q + 2] * a + (C[2] * (1 - k) + B[2] * k) * (1 - a);
    }
    if (fr.ao && o.ao) { const ao = fr.ao; for (let i = 0; i < n; i++) { const f = 1 - (1 - ao[i]) * alfa[i]; R[i] *= f; G[i] *= f; Bl[i] *= f; } }
    if (fr.brillo && o.halo) {   // el halo de lo que brilla: tres radios sumados, en modo trama
      for (const [ch, dst] of [[0, R], [1, G], [2, Bl]]) {
        const src = new Float32Array(n); for (let i = 0; i < n; i++) src[i] = fr.brillo[i * 4 + ch];
        const sum = new Float32Array(n); for (const [rad, peso] of [[2, 0.85], [5, 0.6], [11, 0.35]]) { const g = gauss(src, w, h, rad * esc); for (let i = 0; i < n; i++) sum[i] += g[i] * peso; }
        for (let i = 0; i < n; i++) { const q = i * 4, nitido = Math.max(fr.brillo[q], fr.brillo[q + 1], fr.brillo[q + 2]), fuera = 1 - Math.min(1, nitido / 140);
          const b = sum[i] < 16 ? 0 : Math.min(255, sum[i] * o.halo * fuera); dst[i] = 255 - (255 - dst[i]) * (255 - b) / 255; }
      }
    }
    for (const [ch, src] of [[0, R], [1, G], [2, Bl]]) {
      const bl = o.nitidez ? gauss(src, w, h, Math.max(1, esc * 0.8)) : null;
      for (let i = 0; i < n; i++) { let v = src[i]; if (bl) { const d = v - bl[i]; if (Math.abs(d) > 2) v += d * o.nitidez; } out[i * 4 + ch] = v * vin[i]; }
    }
    for (let i = 0; i < n; i++) out[i * 4 + 3] = alfa[i] > 0.02 ? 255 : (o.plano ? 253 : 254);   // (fondo: 254 degradado, que el GIF trama; 253 liso)
    return out;
  };
  // el fondo automático, ACORDE con la skin: el tono que más ocupa en ella (los colores con algo de saturación, por
  // superficie), apagado y bastante más oscuro que el modelo para que la silueta despegue; como en las fotos de
  // Sketchfab (el Lucario rojo sobre granate, el zorro naranja sobre un naranja tostado)
  FP.fondoAuto = function (a) {
    const img = a.mat.map.image, c = document.createElement('canvas'); c.width = img.width; c.height = img.height; const g = c.getContext('2d'); g.drawImage(img, 0, 0);
    const d = g.getImageData(0, 0, c.width, c.height).data, cubos = new Float32Array(36); let vSum = 0, vN = 0;
    for (let i = 0; i < d.length; i += 4) { if (d[i + 3] < 128) continue; const r = d[i] / 255, gg = d[i + 1] / 255, b = d[i + 2] / 255, mx = Math.max(r, gg, b), mn = Math.min(r, gg, b), s = mx ? (mx - mn) / mx : 0;
      vSum += mx; vN++; if (s < 0.18 || mx < 0.15) continue;
      let hh = mx === r ? (gg - b) / (mx - mn) : mx === gg ? 2 + (b - r) / (mx - mn) : 4 + (r - gg) / (mx - mn); hh = (hh * 60 + 360) % 360;
      cubos[Math.floor(hh / 10) % 36] += Math.sqrt(s); }
    let mejor = 0; for (let k = 0; k < 36; k++) { const v = cubos[k] + 0.5 * (cubos[(k + 35) % 36] + cubos[(k + 1) % 36]); if (v > cubos[mejor] + 0.5 * (cubos[(mejor + 35) % 36] + cubos[(mejor + 1) % 36])) mejor = k; }
    const tono = mejor * 10 + 5, claro = vN ? vSum / vN : 0.5;
    const hsv = (hh, s, v) => { const f = k => { const kk = (k + hh / 60) % 6; return v - v * s * Math.max(0, Math.min(kk, 4 - kk, 1)); }; return '#' + [f(5), f(3), f(1)].map(x => Math.round(x * 255).toString(16).padStart(2, '0')).join(''); };
    const v = claro > 0.45 ? 0.3 : 0.62;   // (modelo claro → fondo oscuro; modelo oscuro → fondo medio)
    return { fondo: hsv(tono, 0.5, v), borde: hsv(tono, 0.55, v * 0.4) };
  };

  // ---------------------------------------------------------------- SALIDA: PNG y GIF
  // ---------------------------------------------------------------- TOMAS Y RECETAS
  // una toma → un plan para FP.posa: { posturas, acciones, segundos }
  function planDe(a, toma) {
    const skin = a.fp.skin, P = s => FP.postura(skin, s);
    let pos = P(toma.pose || 'standing') || P('standing') || P('battle');
    if (!pos) throw new Error('El poser no tiene la postura ' + (toma.pose || 'standing'));
    const plan = { posturas: [[-1000, pos.clips]], acciones: [] };
    let t = toma.antes != null ? toma.antes : (toma.tipo === 'gif' ? 0.5 : 0);
    const pasos = toma.secuencia || (toma.acciones || (toma.accion ? [toma.accion] : [])).map(x => ({ accion: x }));
    for (const p of pasos) {
      if (p.pose) { const np = P(p.pose); if (np) { pos = np; plan.posturas.push([t, np.clips]); } t += p.s || 0; continue; }
      if (p.espera) { t += p.espera; continue; }
      if (p.transicion) { const np = P(p.transicion); const tr = pos.def.transitions && np && pos.def.transitions[np.nombre]; const x = tr && partePoser(tr);
        let cambio = t;   // (con curva simétrica, la postura nueva entra a mitad: al final ya no pesa la transición)
        if (x && a.clips[x.clip]) { const len = a.clips[x.clip].length || 1, tipo = x.tipo === 'base' ? 'one' : x.tipo; plan.acciones.push([x.clip, t, tipo]); cambio = t + (tipo === 'sym' ? len / 2 : len); t += len; }
        if (np) { pos = np; plan.posturas.push([cambio, np.clips]); } t += p.s || 0; continue; }
      const x = FP.accion(skin, pos, p.accion); if (!x) { FP.log('sin la acción ' + p.accion); continue; }
      const len = (a.clips[x.clip] && a.clips[x.clip].length) || 1;
      plan.acciones.push([x.clip, t, x.tipo === 'base' ? 'sym' : x.tipo]); t += len + (p.despues != null ? p.despues : 0.4);
    }
    plan.segundos = toma.segundos || (pasos.length ? t + (toma.tipo === 'gif' ? 0.2 : 0) : (toma.tipo === 'gif' ? 6 : 0.04));
    return plan;
  }
  // el instante de una foto «en plena acción»: donde el modelo ocupa más
  function momentoAccion(a, plan, clip, en) {
    const len = (a.clips[clip] && a.clips[clip].length) || 1; let mejor = en + len / 2, max = -1;
    for (let t = en + 0.05; t < en + len * 0.85; t += 0.05) { const b = caja(a, plan, t, t), s = b.getSize(new THREE.Vector3()), v = s.x * s.y + s.y * s.z; if (v > max) { max = v; mejor = t; } }
    return mejor;
  }
  // una toma: { tipo: 'foto'|'gif', nombre, pose, accion|acciones|secuencia, t, giro, elev, hueso, vuelta, vaiven,
  //             segundos, shiny, lado, sinParticulas: [ids] }
  FP.toma = async function (a, toma, ajustes) {
    // (sin oclusión ni enfoque por defecto: la oclusión dejaba sombras sucias en los bordes de las piezas y el enfoque, un
    // filo claro; el relieve lo da la luz, que marca cada cara del cubo con su tono, como en Sketchfab)
    const g = Object.assign({ luz: 'estudio', ao: 0, halo: 0.4, vineta: 0.15, nitidez: 0, plano: true, muestras: 8, limite: 3900000 }, ajustes || {}, toma);
    FP.variante(a, toma.shiny ? 'shiny' : 'normal');
    FP.luz(g.luz, g.luzAjustes);
    const plan = planDe(a, toma);
    const gif = toma.tipo === 'gif', lado = toma.lado || (gif ? 480 : 1200);
    let t0 = 0, dur = plan.segundos;
    if (!gif) { t0 = toma.t != null ? toma.t : (plan.acciones.length ? momentoAccion(a, plan, plan.acciones[0][0], plan.acciones[0][1]) : 2.0); dur = 0.04; }
    const planEnc = toma.sigue ? Object.assign({}, plan, { acciones: [] }) : plan;
    encuadra(a, planEnc, t0, t0 + (gif ? dur : 0), { giro: toma.giro != null ? toma.giro : -32, elev: toma.elev != null ? toma.elev : (gif ? 10 : 6), frac: toma.frac || (toma.sigue ? 0.62 : gif ? 0.86 : 0.92), hueso:   /* (de la caja proyectada: la silueta ocupa algo menos) */ toma.hueso, dy: toma.dy, alto: toma.alto, vuelta: toma.vuelta, fov: toma.fov, robusta: gif && !toma.vuelta && !toma.sigue && plan.acciones.length > 0 });
    if (toma.zoom) { const d = camera.position.clone().sub(controls.target).multiplyScalar(1 / toma.zoom); camera.position.copy(controls.target).add(d); }
    // (en una foto fija, el humo y el vapor a medio salir parecen una mancha: fuera, salvo toma.conHumo)
    const sin = (toma.sinParticulas || []).concat(gif || toma.conHumo ? [] : Object.keys(PS.defs).filter(id => PS.defs[id].suave));
    const quitadas = {}; for (const id of sin) { quitadas[id] = PS.defs[id]; delete PS.defs[id]; }
    const fondo = g.fondo && g.fondo !== 'auto' ? { fondo: g.fondo, borde: g.borde } : FP.fondoAuto(a);
    if (!fondo.borde) { const c = rgb(fondo.fondo); fondo.borde = '#' + c.map(v => Math.round(v * 0.22).toString(16).padStart(2, '0')).join(''); }
    const comp = { fondo: fondo.fondo, borde: fondo.borde, ao: g.ao, halo: g.halo, vineta: g.vineta, nitidez: g.nitidez, plano: g.plano, degradado: g.degradado };
    const opts = { aoFuerza: g.ao, sigue: !!toma.sigue, segundos: dur, inicio: t0, previo: 4, lado, fps: 25, muestras: g.muestras, obturador: gif ? 0.6 : 0, vuelta: toma.vuelta, vaiven: toma.vaiven != null ? toma.vaiven : (gif && !toma.vuelta ? 10 : 0), brillo: g.halo > 0, ao: g.ao > 0, giroInicial: 0 };
    let res;
    try {
      if (gif) { const G = FP.Gif(lado, 25);
        await graba(a, plan, opts, async fr => { await G.añade(FP.compone(fr, lado, comp)); if (FP.progreso) FP.progreso(toma.nombre, fr.i + 1, fr.frames); });
        res = await G.saca(g.limite);
      } else { let out = null; await graba(a, plan, opts, async fr => { out = FP.compone(fr, lado, comp); }); res = await FP.pngOpaco(out, lado); }
    } finally { Object.assign(PS.defs, quitadas); }
    return res;
  };
  // las tomas por defecto: lo que vende una skin (portada, combate, en plena acción, espalda, cabeza, shiny, vuelta,
  // entrada en combate, ataques, grito), solo las que la skin tiene
  FP.tomasPorDefecto = function (a) {
    const skin = a.fp.skin, st = FP.postura(skin, 'standing'), bt = FP.postura(skin, 'battle'), T = [];
    const tiene = (pos, x) => !!FP.accion(skin, pos, x);
    T.push({ tipo: 'foto', nombre: '01_portada', pose: 'standing' });
    if (bt && bt.nombre !== (st && st.nombre)) T.push({ tipo: 'foto', nombre: '02_combate', pose: 'battle', giro: -35 });
    if (bt && tiene(bt, 'physical')) T.push({ tipo: 'foto', nombre: '03_ataque', pose: 'battle', accion: 'physical', giro: -35, elev: 2, frac: 0.86 });
    T.push({ tipo: 'foto', nombre: '04_espalda', pose: 'standing', giro: 150 });
    if (a.bones && a.bones.head) T.push({ tipo: 'foto', nombre: '05_cabeza', pose: 'standing', hueso: 'head', frac: 0.62, giro: -15 });   // (más de frente: la cara)
    if (a.fp.tex.shiny) T.push({ tipo: 'foto', nombre: '06_shiny', pose: 'standing', shiny: true });
    T.push({ tipo: 'gif', nombre: '07_vuelta', pose: 'standing', vuelta: true, segundos: 6 });
    // la entrada en combate: la transición de la postura de reposo a una de combate (la que tenga)
    const P = (skin.poser && skin.poser.poses) || {}, destino = st && st.def.transitions && Object.keys(st.def.transitions).find(k => P[k] && P[k].isBattle);
    if (destino) T.push({ tipo: 'gif', nombre: '08_a_combate', pose: 'standing', secuencia: [{ espera: 1.2 }, { transicion: destino, s: 2.5 }] });
    // (un ataque que ocupa mucho más que la postura —un salto— va en su propio GIF: con los demás los dejaba pequeños)
    const ataques = bt ? ['physical', 'special', 'status'].filter(x => tiene(bt, x)) : [];
    const alto = acc => { const plan = planDe(a, { tipo: 'gif', pose: 'battle', acciones: acc ? [acc] : [] }); const b = caja(a, plan, 0, plan.segundos), s = b.getSize(new THREE.Vector3()); return Math.max(s.y, s.x * 0.85); };
    const base = bt ? alto(null) : 0, grandes = ataques.filter(x => alto(x) > base * 1.5), resto = ataques.filter(x => !grandes.includes(x));
    let n = 9;
    for (const x of grandes) T.push({ tipo: 'gif', nombre: String(n++).padStart(2, '0') + '_' + x, pose: 'battle', acciones: [x], vaiven: 6, sigue: true });
    if (resto.length) T.push({ tipo: 'gif', nombre: String(n++).padStart(2, '0') + '_ataques', pose: 'battle', acciones: resto });
    if (st && tiene(st, 'cry')) T.push({ tipo: 'gif', nombre: String(n++).padStart(2, '0') + '_grito', pose: 'standing', acciones: ['cry'], hueso: a.bones && a.bones.head ? 'head' : null, frac: 0.64, giro: -15 });
    return T;
  };
  // ---------------------------------------------------------------- GRUPO: varias skins en la misma escena
  // r.grupo = [{ especie, aspecto, pose, accion?, t?, x, z, giro, alto | escala, shiny? }, …]: cada una en su sitio (x, z en
  // px del mundo; giro en grados, 0 = de cara a la cámara de frente) y con su pose en su instante; `alto`, lo que mide en
  // esa pose. r.tomas = [{ nombre, giro, elev, frac, fov, lado, muestras }]: fotos de todas juntas, con UNA cámara, el
  // mismo suelo y las sombras de unas sobre otras (pegar fotos sueltas no da eso). Sin partículas: en una foto fija, a
  // medio salir, ensucian.
  function pasadaBrilloGrupo(as) {   // como `pasadaBrillo`, con todas: negro (con el recorte de cada textura) menos lo que brilla
    const cambios = [], mats = [];
    for (const a of as) { const mn = new THREE.MeshBasicMaterial({ color: 0x000000, alphaTest: 0.5, side: THREE.FrontSide, map: a.mat.map }); mats.push(mn);
      a.model.traverse(o => { if (o.isMesh && !o.userData.emisiva) { cambios.push([o, o.material]); o.material = mn; } }); sinVelos(a, true); }
    const sc = shadowCatcher.visible; shadowCatcher.visible = false;
    renderer.setClearColor(0x000000, 1); renderer.render(scene, camera); renderer.setClearColor(0x000000, 0);
    shadowCatcher.visible = sc; for (const a of as) sinVelos(a, false); for (const [o, m] of cambios) o.material = m; for (const m of mats) m.dispose();
  }
  // un GIF del GRUPO: todas a la vez, cada una con su postura animada (desde su `t`), con la misma cámara, el mismo suelo y
  // las luces quietas. toma = { tipo: 'gif', nombre, segundos, vaiven (grados: el grupo entero se mece alrededor de su
  // centro) | vuelta (el grupo da una vuelta entera), giro, elev, frac, fov, lado, muestras }. Sin partículas, como la foto.
  async function gifGrupo(M, r, toma, guarda) {
    const t00 = performance.now(), g = Object.assign({ luz: 'estudio', halo: 0.4, vineta: 0.15, nitidez: 0, plano: true, muestras: 8, limite: 3900000 }, r, toma);
    const lado = toma.lado || 480, fps = 25, seg = toma.segundos || 6, frames = Math.max(1, Math.round(seg * fps)), S = g.muestras, obt = 0.6;
    FP.luz(g.luz, g.luzAjustes);
    const base = M.map(x => Object.assign({}, x.a.t));
    const cx = base.reduce((s, t) => s + t.x, 0) / M.length, cz = base.reduce((s, t) => s + t.z, 0) / M.length;
    const angulo = prog => toma.vuelta ? 2 * Math.PI * prog : (toma.vaiven ? toma.vaiven * DEG * Math.sin(2 * Math.PI * prog) : 0);
    const gira = th => { const c = Math.cos(th), s = Math.sin(th);   // (como el rotY de three: x' = x·cos + z·sin, z' = −x·sin + z·cos)
      for (let k = 0; k < M.length; k++) { const t = base[k], dx = t.x - cx, dz = t.z - cz;
        Object.assign(M[k].a.t, { x: cx + dx * c + dz * s, z: cz - dx * s + dz * c, rotY: t.rotY + th }); applyTransform(M[k].a); } };
    const posa = t => { for (const x of M) { FP.posa(x.a, x.plan, x.t + t); FP.texEn(x.a, x.t + t); } };
    // la caja de toda la toma (con el giro del grupo); en la vuelta, el cilindro alrededor del centro
    const b = new THREE.Box3();
    for (let i = 0; i <= 16; i++) { gira(angulo(i / 16)); for (const x of M) b.union(caja(x.a, x.plan, x.t + seg * i / 16, x.t + seg * i / 16)); }
    gira(0); b.min.y = Math.min(b.min.y, 0);
    let pts = null;
    if (toma.vuelta) { const rr = Math.max(...[b.min.x, b.max.x].flatMap(x => [b.min.z, b.max.z].map(z => Math.hypot(x - cx, z - cz)))) * 0.85;
      pts = []; for (let k = 0; k < 16; k++) for (const y of [b.min.y, b.max.y]) pts.push(new THREE.Vector3(cx + Math.cos(k * Math.PI / 8) * rr, y, cz + Math.sin(k * Math.PI / 8) * rr)); }
    ajusta(b, toma.frac || 0.9, toma.giro != null ? toma.giro : -8, toma.elev != null ? toma.elev : 12, toma.fov || 30, false, pts);
    const cap = document.createElement('canvas'); cap.width = lado; cap.height = lado; const cxx = cap.getContext('2d', { willReadFrequently: true });
    const leer = () => { cxx.clearRect(0, 0, lado, lado); cxx.drawImage(renderer.domElement, 0, 0, lado, lado); return cxx.getImageData(0, 0, lado, lado).data; };
    let borde = g.borde; if (!borde) { const c = rgb(g.fondo || '#2a2440'); borde = '#' + c.map(v => Math.round(v * 0.22).toString(16).padStart(2, '0')).join(''); }
    const comp = { fondo: g.fondo || '#2a2440', borde, ao: 0, halo: g.halo, vineta: g.vineta, nitidez: g.nitidez, plano: g.plano, degradado: g.degradado };
    const A1 = acumulador(lado), A2 = acumulador(lado), savedPR = renderer.getPixelRatio(), G = FP.Gif(lado, fps);
    capturing = true; recording = true; tc.visible = false;
    renderer.setPixelRatio(1); renderer.setSize(lado, lado, false); updateCamAspect(1);
    try {
      rig();   // (las luces, una vez para toda la toma: gira el grupo, no la cámara)
      for (let i = 0; i < frames; i++) {
        for (let s = 0; s < S; s++) {
          const f = i + (S > 1 ? s * obt / S : 0);
          gira(angulo(f / frames)); posa(f / fps);
          if (S > 1) camera.setViewOffset(lado, lado, halton(s + 1, 2) - 0.5, halton(s + 1, 3) - 0.5, lado, lado);
          renderer.render(scene, camera); A1.suma(leer());
          if (g.halo > 0) { pasadaBrilloGrupo(M.map(x => x.a)); A2.suma(leer()); }
          camera.clearViewOffset();
        }
        await G.añade(FP.compone({ color: A1.saca(), brillo: g.halo > 0 ? A2.saca() : null }, lado, comp));
        if (FP.progreso) FP.progreso(toma.nombre, i + 1, frames);
        if (i % 10 === 0) await sleep(0);
      }
    } finally { gira(0); camera.clearViewOffset(); recording = false; capturing = false; renderer.setPixelRatio(savedPR); resize3(); tc.visible = true; orbitBase = null; }
    const blob = await G.saca(g.limite), nombre = (toma.nombre || 'grupo') + '.gif';
    await guarda(nombre, blob);
    FP.log('   ' + nombre + ' ' + (blob.size / 1e6).toFixed(2) + ' MB en ' + ((performance.now() - t00) / 1000).toFixed(1) + ' s');
  }
  FP.grupo = async function (fuente, r, guarda) {
    while (actors.length) removeActor(actors.length - 1);
    const M = [];
    for (const m of r.grupo) {
      const skin = await FP.leeSkin(fuente, m);
      FP.log('grupo: ' + skin.especie + ' / ' + skin.aspecto + ' · ' + (m.pose || 'standing') + (m.accion ? ' + ' + m.accion : ''));
      const a = await FP.cargar(skin, { añadir: true });
      FP.variante(a, m.shiny ? 'shiny' : 'normal');
      const plan = planDe(a, { tipo: 'foto', pose: m.pose || 'standing', accion: m.accion });
      const t = m.t != null ? m.t : (plan.acciones.length ? momentoAccion(a, plan, plan.acciones[0][0], plan.acciones[0][1]) : 2.0);
      const b = caja(a, plan, t, t), alto = Math.max(1e-3, b.max.y - Math.min(0, b.min.y));
      a.t = { x: m.x || 0, y: m.y || 0, z: m.z || 0, rotY: (m.giro || 0) * DEG, scale: m.escala || (m.alto ? m.alto / alto : 1) };
      applyTransform(a);
      M.push({ a, plan, t });
    }
    const posa = () => { for (const x of M) { FP.posa(x.a, x.plan, x.t); FP.texEn(x.a, x.t); } };
    const tomas = r.tomas && r.tomas.length ? r.tomas : [{ nombre: 'grupo' }];
    PS.reset(); PS.visible(false);
    try {
      for (const toma of tomas) {
        if (toma.tipo === 'gif') { await gifGrupo(M, r, toma, guarda); continue; }
        const t0 = performance.now(), g = Object.assign({ luz: 'estudio', halo: 0.4, vineta: 0.15, nitidez: 0, plano: true, muestras: 16 }, r, toma), lado = toma.lado || 1600;
        FP.luz(g.luz, g.luzAjustes);
        const b = new THREE.Box3(); for (const x of M) b.union(caja(x.a, x.plan, x.t, x.t));
        b.min.y = Math.min(b.min.y, 0);
        ajusta(b, toma.frac || 0.9, toma.giro != null ? toma.giro : -15, toma.elev != null ? toma.elev : 8, toma.fov || 30, false);
        const cap = document.createElement('canvas'); cap.width = lado; cap.height = lado; const cx = cap.getContext('2d', { willReadFrequently: true });
        const leer = () => { cx.clearRect(0, 0, lado, lado); cx.drawImage(renderer.domElement, 0, 0, lado, lado); return cx.getImageData(0, 0, lado, lado).data; };
        const A1 = acumulador(lado), A2 = acumulador(lado), S = g.muestras, savedPR = renderer.getPixelRatio();
        capturing = true; recording = true; tc.visible = false;
        renderer.setPixelRatio(1); renderer.setSize(lado, lado, false); updateCamAspect(1);
        try {
          posa(); rig();
          for (let k = 0; k < S; k++) {
            if (S > 1) camera.setViewOffset(lado, lado, halton(k + 1, 2) - 0.5, halton(k + 1, 3) - 0.5, lado, lado);
            renderer.render(scene, camera); A1.suma(leer());
            if (g.halo > 0) { pasadaBrilloGrupo(M.map(x => x.a)); A2.suma(leer()); }
            camera.clearViewOffset();
          }
        } finally { camera.clearViewOffset(); recording = false; capturing = false; renderer.setPixelRatio(savedPR); resize3(); tc.visible = true; orbitBase = null; }
        let borde = g.borde; if (!borde) { const c = rgb(g.fondo || '#2a2440'); borde = '#' + c.map(v => Math.round(v * 0.22).toString(16).padStart(2, '0')).join(''); }
        const out = FP.compone({ color: A1.saca(), brillo: g.halo > 0 ? A2.saca() : null }, lado,
          { fondo: g.fondo || '#2a2440', borde, ao: 0, halo: g.halo, vineta: g.vineta, nitidez: g.nitidez, plano: g.plano, degradado: g.degradado });
        const blob = await FP.pngOpaco(out, lado), nombre = (toma.nombre || 'grupo') + '.png';
        await guarda(nombre, blob);
        FP.log('   ' + nombre + ' ' + (blob.size / 1e6).toFixed(2) + ' MB en ' + ((performance.now() - t0) / 1000).toFixed(1) + ' s');
      }
    } finally { PS.visible(true); }
    return tomas.length;
  };

  // una RECETA: { especie?, aspecto?, fondo?, luz?, tomas?: [...] } con su fuente; `guarda(nombre, blob)` por fichero.
  // Con `grupo`, la foto de grupo (`FP.grupo`).
  FP.receta = async function (fuente, r, guarda) {
    if (r.grupo) return FP.grupo(fuente, r, guarda);
    const skin = await FP.leeSkin(fuente, r);
    FP.log('skin: ' + skin.especie + ' / ' + [skin.aspecto, ...skin.extras].join(' + '));
    const prefijo = skin.extras.length ? skin.extras.join('_') + '_' : '';
    const a = await FP.cargar(skin);
    if (!r.fondo || r.fondo === 'auto') { const f = FP.fondoAuto(a); r = Object.assign({}, r, f); FP.log('fondo ' + f.fondo + ' → ' + f.borde); }
    const tomas = (r.tomas && r.tomas.length) ? r.tomas : FP.tomasPorDefecto(a);
    const solo = r.solo ? new Set([].concat(r.solo)) : null;
    let a2 = null;   // (la shiny con modelo propio, cargada aparte —y AL FINAL: cargarla quita la normal de la escena—)
    const orden = skin.shinyAparte ? tomas.filter(t => !t.shiny).concat(tomas.filter(t => t.shiny)) : tomas;
    for (let t of orden) {
      if (solo && !solo.has(t.nombre)) continue;
      let ac = a;
      if (t.shiny && skin.shinyAparte) {
        if (!a2) { a2 = await FP.cargar(await FP.leeSkin(fuente, Object.assign({}, r, { shiny: true }))); FP.log('shiny con su modelo'); }
        ac = a2; t = Object.assign({}, t, { shiny: false });
      }
      const t0 = performance.now(); FP.log('→ ' + t.nombre + ' (' + t.tipo + ')');
      const blob = await FP.toma(ac, t, r);
      const nombre = prefijo + t.nombre + (t.tipo === 'gif' ? '.gif' : '.png');
      await guarda(nombre, blob);
      FP.log('   ' + nombre + ' ' + (blob.size / 1e6).toFixed(2) + ' MB en ' + ((performance.now() - t0) / 1000).toFixed(1) + ' s');
    }
    return tomas.length;
  };


  // ---------------------------------------------------------------- EL PANEL «Presentación» del modo foto
  const $p = id => document.getElementById(id);
  let panel = null;   // { fuente, root, a, tomas }
  const estado = m => { const e = $p('proEstado'); if (e) e.textContent = m; };
  const causa = e => (e && e.message) || String(e || 'error');
  const html = s => String(s).replace(/[&<>"']/g, c => '&#' + c.charCodeAt(0) + ';');
  // La skin de presentación se monta en una escena APARTE: lo que el usuario tenía (modelos, luces, fondo, cámara) se guarda
  // al cargarla y vuelve tal cual al salir de la pestaña.
  let guardada = null;
  function apartaEscena() {
    if (guardada) return;
    const S = key.shadow, C = S.camera, cam = c => [c, c.position.clone(), c.quaternion.clone(), c.zoom, c.near, c.far];
    guardada = { actores: actors.splice(0), sel, env: L.env, bgMode, gridOn, cycOn, autoOrbit, stageP: stage.position.clone(), stageR: stage.rotation.clone(),
      enc: renderer.outputEncoding, tono: renderer.toneMapping, expo: renderer.toneMappingExposure, opac: shadowCatcher.material.opacity,
      sombra: [S.radius, S.normalBias, S.bias, C.left, C.right, C.top, C.bottom, C.near, C.far],
      orto: camera.isOrthographicCamera, orthoSize, fov: PERSP.fov, cams: [cam(PERSP), cam(ORTHO)], centro: controls.target.clone() };
    for (const a of guardada.actores) stage.remove(a.group);
    sel = -1; tc.detach(); autoOrbit = false; stage.position.set(0, 0, 0); stage.rotation.set(0, 0, 0);
    renderActorList(); renderActorProps();
  }
  function devuelveEscena() {
    const g = guardada; if (!g) return; guardada = null;
    while (actors.length) removeActor(actors.length - 1);
    for (const a of g.actores) { actors.push(a); stage.add(a.group); }
    stage.position.copy(g.stageP); stage.rotation.copy(g.stageR); autoOrbit = g.autoOrbit;
    renderer.outputEncoding = g.enc; renderer.toneMapping = g.tono; renderer.toneMappingExposure = g.expo;
    for (const a of actors) if (a.mat) a.mat.needsUpdate = true;
    if (hemi) hemi.intensity = 0;
    const S = key.shadow, C = S.camera; [S.radius, S.normalBias, S.bias, C.left, C.right, C.top, C.bottom, C.near, C.far] = g.sombra; C.updateProjectionMatrix();
    for (const l of [key, fill, back]) { l.target.position.set(0, 0, 0); l.target.updateMatrixWorld(); }
    shadowCatcher.material.opacity = g.opac; L.env = g.env;
    if (gridOn !== g.gridOn) toggleGrid(); if (cycOn !== g.cycOn) toggleCyc(g.cycOn, true);
    applyLights(); setBgMode(g.bgMode);
    setCamType(g.orto ? 'ortho' : 'persp');
    for (const [c, p, q, z, n, f] of g.cams) { c.position.copy(p); c.quaternion.copy(q); c.zoom = z; c.near = n; c.far = f; }
    PERSP.fov = g.fov; orthoSize = g.orthoSize; controls.target.copy(g.centro); orbitBase = null;
    updateCamAspect((canvas.clientWidth || 1) / (canvas.clientHeight || 1)); tcResize(); controls.update();
    selectActor(actors[g.sel] ? g.sel : -1);
  }
  FP.haciendo = false;
  FP.aparte = () => !!guardada;
  // al cambiar a otra pestaña del panel: false si no se puede (fotos en marcha)
  FP.salir = function () {
    if (FP.haciendo) { toast('Espera a que terminen las fotos', 'info'); return false; }
    if (panel) { panel.turno = (panel.turno || 0) + 1; panel.a = null; $p('proTomas').innerHTML = ''; $p('proGo').disabled = true; if (guardada) estado(''); }
    devuelveEscena(); return true;
  };
  FP.panelLuz = function () { if (panel && panel.a && !FP.haciendo) FP.luz($p('proLuz').value); };
  FP.panelIniciar = async function () {
    const sel = $p('proAsp'); if (!sel || panel) return;
    if (typeof PROJECT === 'undefined' || !PROJECT || !PROJECT.root) { estado('Abre tu pack (proyecto) en la app para hacer la presentación de sus skins.'); sel.disabled = true; return; }
    panel = { fuente: FP.fuenteProyecto(PROJECT.root), root: PROJECT.root, turno: 0 };
    estado('Buscando skins en el pack…');
    try {
      const asp = await FP.aspectos(panel.fuente);
      sel.innerHTML = asp.map(x => '<option value="' + html(x.especie + '|' + x.aspecto) + '">' + html(x.especie + ' · ' + x.aspecto) + '</option>').join('');
      if (!asp.length) { estado('El pack no tiene skins (resolvers con aspecto).'); return; }
      $p('proCarga').disabled = false; estado('Elige una skin y pulsa «Cargar skin». Tu escena se guarda y vuelve al cambiar de pestaña.');
    } catch (e) { estado('Error: ' + causa(e)); panel = null; }
  };
  FP.panelSkin = async function () {
    if (!panel || FP.haciendo || !$p('proAsp').value) return;
    const [especie, aspecto] = $p('proAsp').value.split('|'), turno = ++panel.turno, vale = () => panel.turno === turno;
    estado('Cargando ' + especie + ' · ' + aspecto + '…'); $p('proGo').disabled = true; $p('proAsp').disabled = $p('proCarga').disabled = true; panel.a = null;
    try {
      const skin = await FP.leeSkin(panel.fuente, { especie, aspecto }); if (!vale()) return;
      apartaEscena();
      const a = await FP.cargar(skin); if (!vale()) { const i = actors.indexOf(a); if (i >= 0) removeActor(i); return; }
      panel.a = a; panel.tomas = FP.tomasPorDefecto(a);
      $p('proTomas').innerHTML = panel.tomas.map((t, i) => '<button class="btn small on" data-i="' + i + '" onclick="this.classList.toggle(\'on\')">' + (t.tipo === 'gif' ? 'GIF ' : '') + t.nombre.replace(/^\d+_/, '').replace(/_/g, ' ') + '</button>').join('');
      if ($p('proFondoAuto').checked) { const f = FP.fondoAuto(panel.a); $p('proFondo').value = f.fondo; }
      FP.luz($p('proLuz').value); encuadra(a, planDe(a, { tipo: 'foto' }), 2, 2, { giro: -32, elev: 6, frac: 0.8 }); updateCamAspect((canvas.clientWidth || 1) / (canvas.clientHeight || 1)); controls.update();
      estado(''); $p('proGo').disabled = false;
    } catch (e) { if (vale()) { panel.a = null; devuelveEscena(); estado('Error: ' + causa(e)); } }
    finally { $p('proAsp').disabled = $p('proCarga').disabled = false; }
  };
  FP.panelHacer = async function () {
    if (!panel || !panel.a || FP.haciendo) return;
    const a = panel.a, elegidas = [...document.querySelectorAll('#proTomas .btn.on')].map(b => panel.tomas[+b.dataset.i]);
    if (!elegidas.length) { estado('Elige alguna toma.'); return; }
    const quieto = on => { FP.haciendo = on; for (const id of ['proGo', 'proAsp', 'proCarga', 'proLuz']) $p(id).disabled = on; };
    quieto(true); let n = 0, dir = null;
    FP.progreso = (nombre, i, tot) => estado(nombre + ' · ' + i + '/' + tot);
    try {
      dir = await csInvoke('pick_folder', { start: panel.root }); if (!dir) return;
      const ajustes = { luz: $p('proLuz').value, fondo: $p('proFondoAuto').checked ? 'auto' : $p('proFondo').value };
      if (ajustes.fondo === 'auto') Object.assign(ajustes, FP.fondoAuto(a));
      for (const t of elegidas) {
        estado(t.nombre + '…');
        const blob = await FP.toma(a, t, ajustes), nombre = ((a.fp.skin.extras.length ? a.fp.skin.extras.join('_') + '_' : '') + t.nombre).replace(/[^\w.-]/g, '_') + (t.tipo === 'gif' ? '.gif' : '.png');
        const base64 = await blobToB64(blob); if (!base64) throw new Error('no se pudo preparar ' + nombre);
        const r = await csInvoke('save_files', { dir, files: [{ name: nombre, base64 }] });
        if (!r || r.error || r.saved !== 1) throw new Error('no se pudo guardar ' + nombre + (r && r.error ? ': ' + r.error : ''));
        n++;
      }
      estado('✔ ' + n + (n === 1 ? ' fichero en ' : ' ficheros en ') + dir); toast(n + ' fotos y GIF guardados', 'ok');
    } catch (e) { const m = 'Error: ' + causa(e) + (n ? ' (guardados antes: ' + n + ')' : ''); estado(m); toast(m, 'err'); }
    finally { quieto(false); FP.progreso = null; }
  };

  FP._interno = { graba, planDe, encuadra, caja, rig };   // (para depurar desde la consola del navegador)

  // ---------------------------------------------------------------- MODO CONSOLA (tools/foto.mjs)
  FP.cli = async function () {
    const post = (url, body) => fetch(url, { method: 'POST', body });
    FP.log = m => { console.log(m); post('/cli/log', String(m)); };
    FP.progreso = (n, i, tot) => { if (i % 25 === 0 || i === tot) post('/cli/log', '   ' + n + ' ' + i + '/' + tot); };
    try {
      const r = await fetch('/cli/receta').then(x => x.json());
      await FP.receta(FP.fuenteHTTP('/pack/assets/cobblemon', '/cli/lista'), r, (nombre, blob) => post('/cli/salida?nombre=' + encodeURIComponent(nombre), blob));
      await post('/cli/fin', 'ok');
    } catch (e) { await post('/cli/fin', 'error: ' + (e && e.stack || e)); }
  };
  const proSec = document.querySelector('#phTabWrap>section[data-tab="pro"]');
  if (proSec && !proSec.hidden && !/[?&]cli=1\b/.test(location.search)) FP.panelIniciar();   // (la pestaña recordada de la última vez)
  if (/[?&]cli=1\b/.test(location.search)) window.addEventListener('load', () => setTimeout(FP.cli, 300));
})();
