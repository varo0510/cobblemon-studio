// ============================================================================
// SKIN — lee una skin de un pack como lo hace Cobblemon (resolver → modelo, texturas, capas; poser → posturas y
// acciones), o un modelo suelto. Sin globales: lo usan el estudio y foto-pro.js (consola).
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio = window.Estudio || {};
  // órdenes nativas (Tauri); en un iframe puede estar solo en la ventana de fuera
  Estudio.invoca = Estudio.invoca || (async (orden, args) => { let T = window.__TAURI__; try { T = T || (window.parent && window.parent.__TAURI__); } catch (e) {} const f = T && ((T.core && T.core.invoke) || T.invoke); if (!f) throw new Error('sin la app'); try { return await f(orden, args || {}); } catch (e) { throw e instanceof Error ? e : new Error(String(e)); } });   // (Tauri rechaza con un texto, no con un Error)
  const S = Estudio.Skin = {};
  // ---------------------------------------------------------------- FUENTES (de dónde se leen los ficheros del pack)
  // rutas relativas a assets/cobblemon/ (p. ej. 'bedrock/pokemon/resolvers/0937_ceruledge/10_x.json'); las de otro espacio de
  // nombres lo llevan delante: 'mipack:textures/x.png'
  S.fuenteHTTP = function (base, urlLista) {
    let lista = null;
    return { lista: async () => lista || (lista = await fetch(urlLista).then(r => r.json())),
      texto: async rel => { const r = await fetch(base + '/' + rel); if (!r.ok) throw new Error('no está: ' + rel); return r.text(); },
      imagen: async rel => base + '/' + rel };
  };
  S.fuenteCarpeta = function (root) {   // el proyecto abierto en la app (Tauri)
    const inv = Estudio.invoca;
    // una textura que el pack nombra y no trae, porque es la del propio Cobblemon (o su shiny)
    const texturaDeSerie = async rel => { const n = rel.split('/').pop(), base = n.replace(/_shiny(?=(_\d+)?\.png$)/, ''); if (!/^textures\/pokemon\//.test(rel)) return null;
      try { const m = (((await inv('list_models', {})) || {}).models || []).find(x => x.tex && x.tex.split('/').pop() === base), r = m && await inv('get_model', { geo: m.geo }); return r ? (n === base ? r.texture : r.shiny) || null : null; } catch (e) { return null; } };
    let cache = null;
    return { lista: async () => { if (cache) return cache;
        try { const l = await inv('list_pack_files', { path: root, sub: 'assets' }); if (Array.isArray(l)) return (cache = l.filter(r => !/^minecraft\//.test(r)).map(r => r.startsWith('cobblemon/') ? r.slice(10) : r.replace('/', ':'))); } catch (e) {}
        // (versiones de la app sin list_pack_files: la lista del explorador, que no trae las partículas)
        const d = await inv('pack_detail', { path: root }); const out = [];
        for (const g of Object.values(d.groups || {})) for (const it of Object.values(g)) for (const f of it) if (/^assets\/cobblemon\//.test(f.rel)) out.push(f.rel.slice(17));
        return (cache = out); },
      texto: async rel => { const r = await inv('read_pack_file', { path: root, rel: enAssets(rel) }); if (!r || r.error || r.text == null) throw new Error('no está: ' + rel); return r.text; },
      imagen: async rel => { const r = await inv('read_pack_image', { path: root, rel: enAssets(rel) }); if (!r || !r.base64) { const t = await texturaDeSerie(rel); if (t) return t; throw new Error('no está: ' + rel); } return 'data:image/png;base64,' + r.base64; },
      deSerie: async (especie, exacto) => { try { const l = ((await inv('list_models', {})) || {}).models || [], m = l.find(x => x.name === especie) || (exacto ? null : l.find(x => new RegExp('/\\d+_' + especie + '/').test(x.geo))); return m ? await inv('get_model', { geo: m.geo }) : null; } catch (e) { return null; } } };   // (modelo y animaciones de Cobblemon)
  };
  const enAssets = rel => 'assets/' + (/^[a-z0-9_.-]+:/.test(rel) ? rel.replace(':', '/') : 'cobblemon/' + rel);
  // la ruta de algo nombrado en un pack: lo de `cobblemon:` sin prefijo, lo de otros como está
  const ruta = s => String(s || '').replace(/^cobblemon:/, '');
  // las carpetas donde el juego busca cada cosa: bedrock/models/…, bedrock/pokemon/models/…, en cualquier espacio de nombres
  const esDe = (r, que) => new RegExp('^bedrock/([^/]+/)?' + que + '/').test(quitaNs(r)), esResolver = r => /^bedrock\/(pokemon\/resolvers|species)\/.+\.json$/.test(quitaNs(r));
  const quitaNs = s => String(s || '').replace(/^[a-z0-9_.-]+:/, '');
  const json5 = t => JSON.parse(String(t).replace(/^﻿/, ''));

  // ---------------------------------------------------------------- LA SKIN (resolver, modelo, poser, animaciones)
  // Busca en el pack el resolver de la especie con ese aspecto y todo lo que cuelga de él.
  Object.assign(S, { quitaNs, json5, partePoser });
  S.lee = async function (fuente, o) {
    o = Object.assign({}, o || {});
    if (o.aspecto && o.aspecto.includes('+')) { const [a, ...ex] = o.aspecto.split('+'); o.aspecto = a; o.extras = (o.extras || []).concat(ex); }
    const extras = o.extras || [];
    const todos = await fuente.lista();
    const resolvers = todos.filter(esResolver);
    let elegido = null;
    for (const rel of resolvers) {
      const r = json5(await fuente.texto(rel));
      if (o.especie && quitaNs(r.species) !== o.especie) continue;
      for (const v of r.variations || []) {
        const asp = (v.aspects || []).filter(a => a !== 'shiny');
        if (o.aspecto === '' ? (v.aspects || []).length : !asp.length || (o.aspecto && !asp.includes(o.aspecto))) continue;
        if (!v.model && !v.texture) continue;
        elegido = { res: r, rel, aspecto: o.aspecto === '' ? '' : o.aspecto || asp[0] }; break;
      }
      if (elegido) break;
    }
    if (!elegido) throw new Error('No encuentro un resolver' + (o.especie ? ' de ' + o.especie : '') + (o.aspecto ? ' con el aspecto «' + o.aspecto + '»' : '') + ' en el pack');
    const asp = elegido.aspecto, vars = elegido.res.variations || [];
    // (Cobblemon aplica, en orden, cada variación cuyos aspectos tenga TODOS el Pokémon: con «vudu» no entra la de
    // «vudu + mega»; con «vudu + mega», sí, y pisa a la normal)
    const junta = shiny => { const tiene = new Set([asp, ...extras, ...(shiny ? ['shiny'] : [])]), out = {};
      for (const v of vars) { const a = v.aspects || []; if ((!a.length && asp) || !a.every(x => tiene.has(x))) continue;
        for (const k of ['model', 'poser', 'texture']) if (v[k] != null) out[k] = v[k];
        // (las capas van por NOMBRE: una variación cambia solo las que nombra, y las demás siguen)
        if (v.layers) { const m = new Map((out.layers || []).map((l, i) => [l.name || 'capa' + i, l])); v.layers.forEach((l, i) => m.set(l.name || 'capa' + i, l)); out.layers = [...m.values()]; } } return out; };
    // (una shiny con MODELO PROPIO —la ropa de invierno de Frieren y Fern— no es otra textura sobre el mismo modelo: con
    // `o.shiny` se lee la variación shiny entera, y `shinyAparte` avisa a la receta de que sus tomas van con esa)
    const N0 = junta(false), conS = junta(true), N = o.shiny ? conS : N0;   // (no llamarla S: taparía al módulo)
    const skin = { especie: quitaNs(elegido.res.species), aspecto: asp, extras, fuente,
      shinyAparte: !o.shiny && !!(conS.model && N0.model && conS.model !== N0.model) };
    // (una skin que solo cambia la TEXTURA no dice el modelo: es el de la especie, que está en la variación sin aspectos del
    // pack o, si el pack no la trae, en el propio Cobblemon)
    if (!N.model) {
      for (const rel of resolvers) { let r = null; try { r = json5(await fuente.texto(rel)); } catch (e) { continue; }
        if (quitaNs(r.species) !== skin.especie) continue;
        for (const v of r.variations || []) if (!(v.aspects || []).length) for (const k of ['model', 'poser', 'texture']) if (N[k] == null && v[k] != null) N[k] = v[k]; }
    }
    // el modelo: por nombre de fichero (cobblemon:x.geo → .../x.geo.json) o por identificador
    const mod = quitaNs(N.model || '').replace(/\.geo$/, '');
    // lo de Cobblemon: el modelo que se nombra si es suyo (typhlosion_hisuian en un pack de typhlosion), o el de la especie
    const deserie = async () => skin._serie || (skin._serie = !fuente.deSerie ? null : (mod && mod !== skin.especie && await fuente.deSerie(mod, true)) || await fuente.deSerie(skin.especie));
    const geos = todos.filter(r => esDe(r, 'models') && /\.geo\.json$/.test(r));
    let geoRel = mod ? geos.find(r => r.endsWith('/' + mod + '.geo.json')) : null;
    if (!geoRel && mod) for (const r of geos) { const g = json5(await fuente.texto(r)); if ((((g['minecraft:geometry'] || [])[0] || {}).description || {}).identifier === 'geometry.' + mod) { geoRel = r; break; } }
    if (geoRel) skin.geo = json5(await fuente.texto(geoRel));
    else if ((!mod || mod === skin.especie || (fuente.deSerie && await fuente.deSerie(mod, true))) && await deserie()) skin.geo = skin._serie.geo;
    else throw new Error(mod ? 'No encuentro ' + mod + '.geo.json: ni en el pack ni entre los modelos de Cobblemon' : 'La variación ' + [asp, ...extras].join('+') + ' no tiene modelo');
    // texturas (fijas o animadas) y capas emisivas
    const tex = t => t == null ? null : (typeof t === 'string' ? { fps: 0, frames: [ruta(t)] } : { fps: t.fps || 8, frames: (t.frames || []).map(ruta) });
    // las que no brillan (un cristal translúcido, una prenda) también se pintan, con la luz de la escena; si su archivo no está, se dejan fuera
    const capas = ls => (ls || []).filter(l => l.texture && l.enabled !== false).map((l, i) => Object.assign(tex(l.texture), { nombre: l.name || 'capa' + i, translucida: !!l.translucent, brilla: String(l.emissive) === 'true', soloDelante: !!l.translucent_cull })).filter(c => c.frames.length && (c.brilla || todos.includes(c.frames[0])));
    const alinea = (de, con) => de.map(c => con.find(x => x.nombre === c.nombre) || c);   // (las shiny, en el mismo orden que las normales)
    skin.textura = tex(N.texture); skin.capas = capas(N.layers);
    if (conS.texture && conS.texture !== N.texture) { skin.texturaShiny = tex(conS.texture); skin.capasShiny = alinea(skin.capas, capas(conS.layers || N.layers)); }
    else if (skin.textura) { const sh = skin.textura.frames.map(f => f.replace(/(_\d+)?\.png$/, (m, n) => '_shiny' + (n || '') + '.png')); if (todos.includes(sh[0])) { skin.texturaShiny = { fps: skin.textura.fps, frames: sh }; skin.capasShiny = skin.capas; } }
    // el poser
    const pos = quitaNs(N.poser || '');
    const posRel = todos.find(r => esDe(r, 'posers') && r.endsWith('/' + pos + '.json'));
    skin.poser = posRel ? json5(await fuente.texto(posRel)) : null;
    // todas las animaciones del pack (las del poser pueden estar en cualquier fichero)
    skin.anim = { animations: {} };
    for (const r of todos.filter(r => esDe(r, 'animations') && /\.json$/.test(r))) { try { Object.assign(skin.anim.animations, json5(await fuente.texto(r)).animations || {}); } catch (e) {} }
    // (el poser no está en el pack: es el de Cobblemon, que la app no tiene. Postura de pie y de combate con sus animaciones)
    if (!skin.poser) {
      const suyas = () => Object.keys(skin.anim.animations).filter(n => n.split('.')[1] === skin.especie);
      if (!suyas().length && await deserie()) Object.assign(skin.anim.animations, (skin._serie.animation || {}).animations || {});
      // (las de un modelo de Cobblemon no siempre llevan el nombre de la especie: typhlosion_hisuian)
      S.poserDeSerie(skin, suyas().length ? suyas() : Object.keys(((skin._serie || {}).animation || {}).animations || {}), (skin._serie || {}).poses);
    }
    // las partículas del pack (por identificador)
    skin.particulas = {};
    for (const r of todos.filter(r => /^bedrock\/particles\/.+\.json$/.test(quitaNs(r)))) { try { const p = json5(await fuente.texto(r)); const id = quitaNs(p.particle_effect.description.identifier); skin.particulas[id] = p; } catch (e) {} }
    return skin;
  };

  S.aspectos = async function (fuente, todos) {   // `todos`: también las variaciones sin aspecto (un Pokémon nuevo)
    const out = [];
    for (const rel of (await fuente.lista()).filter(esResolver)) {
      try { const r = json5(await fuente.texto(rel)); for (const v of r.variations || []) { const a = (v.aspects || []).filter(x => x !== 'shiny').join('+');
          if ((a || (todos && !(v.aspects || []).length)) && (v.model || v.texture) && !out.some(x => x.especie === quitaNs(r.species) && x.aspecto === a)) out.push({ especie: quitaNs(r.species), aspecto: a }); } } catch (e) {}
    }
    return out;
  };

  // las cadenas del poser: q.bedrock('grupo','clip'), q.bedrock_primary(…, q.curve('one')), q.bedrock_stateful(…)
  function partePoser(s) {
    const m = String(s).match(/q\.bedrock(_primary|_stateful)?\(\s*'([^']+)'\s*,\s*'([^']+)'/); if (!m) return null;
    const curva = /symmetrical/.test(s) ? 'sym' : 'one';
    return { clip: 'animation.' + m[2] + '.' + m[3], tipo: m[1] === '_primary' ? curva : (m[1] === '_stateful' ? 'add' : 'base') };
  }
  // una postura: por nombre del poser o por tipo (standing, battle, walking, sleep)
  S.postura = function (skin, que) {
    const P = (skin.poser && skin.poser.poses) || {};
    let nombre = P[que] ? que : null;
    if (!nombre) {
      const tipos = { standing: ['STAND', 'NONE'], walking: ['WALK'], sleep: ['SLEEP'], battle: ['STAND'] }[que] || [];
      nombre = Object.keys(P).find(k => (que === 'battle') === !!P[k].isBattle && (P[k].poseTypes || []).some(t => tipos.includes(t)));
      if (!nombre && que === 'battle') nombre = Object.keys(P).find(k => P[k].isBattle);
    }
    if (!nombre) return null;
    const clips = (P[nombre].animations || []).map(partePoser).filter(x => x && skin.anim.animations[x.clip]).map(x => x.clip);
    return { nombre, clips, def: P[nombre] };
  };
  // una acción (physical, special, status, cry, faint, recoil… o un clip): {clip, tipo}
  S.accion = function (skin, postura, que) {
    const nombres = [postura && postura.def.namedAnimations && postura.def.namedAnimations[que], skin.poser && skin.poser.animations && skin.poser.animations[que]];
    for (const s of nombres) { const x = s && partePoser(s); if (x && skin.anim.animations[x.clip]) return x; }
    // un GESTO (quirk) se SUMA a su postura, como en el juego (tomado por primaria, sus deltas sustituían a la postura)
    const P = (skin.poser && skin.poser.poses) || {};
    for (const s of [].concat((postura && postura.def.quirks) || [], ...Object.values(P).map(p => p.quirks || []))) {
      const m = String(s).match(/q\.bedrock_quirk\(\s*'([^']+)'\s*,\s*'([^']+)'/), clip = m && 'animation.' + m[1] + '.' + m[2];
      if (m && m[2] === que && skin.anim.animations[clip]) return { clip, tipo: 'add' };
    }
    const k = Object.keys(skin.anim.animations).find(n => n.split('.').pop() === que);
    return k ? { clip: k, tipo: 'sym' } : null;
  };

  S.cargaTex = url => new Promise((ok, mal) => new THREE.TextureLoader().load(url, t => { t.magFilter = THREE.NearestFilter; t.minFilter = THREE.NearestFilter; t.generateMipmaps = false; t.encoding = THREE.sRGBEncoding; t.flipY = true; t.needsUpdate = true; ok(t); }, undefined, () => mal(new Error('no carga ' + url))));

  // postura de pie y de combate con las animaciones que haya (cuando no se tiene el poser de Cobblemon)
  // `poses`: lo que dice el juego de este modelo (tools/posturas-indice.py): {standing: {clips, ocultos, giros, sobran}, battle…}.
  // Lo que falte se adivina por el nombre, de más a menos parecido a estar de pie: nunca un parpadeo ni un grito (andando, si es lo único que trae: Poliwrath).
  const DE_PIE = [/\.ground_idle$/, /\.(idle|idle_ground|stand|standing)$/, /\.ground_idle/, /\.air_idle/, /\.water_idle/, /\.surfacewater_idle/, /\.(?!battle)[^.]*idle/, /\.battle_idle/, /\.(pose|render|demopose)$/, /_fetus\.sleep$/, /\.gooping$/, /\.ground_walk$/];
  S.poserDeSerie = function (skin, nombres, poses) {
    const busca = re => nombres.find(n => re.test(n)), q = n => { const [, g, ...x] = n.split('.'); return "q.bedrock('" + g + "','" + x.join('.') + "')"; };
    const de = (k, si) => { const x = (poses || {})[k] || {}, suyos = (x.clips || []).map(c => 'animation.' + c).filter(c => nombres.includes(c)), ns = suyos.length ? suyos : si ? [si] : [];
      return { animations: ns.map(q), sobran: x.sobran, transformedParts: [...(x.ocultos || []).map(part => ({ part, isVisible: false })), ...Object.entries(x.giros || {}).map(([part, rotation]) => ({ part, rotation }))] }; };
    const P = { standing: Object.assign({ poseTypes: ['STAND', 'NONE'] }, de('standing', DE_PIE.map(busca).find(Boolean))) }, lucha = de('battle', busca(/\.battle_idle$/));
    if (lucha.animations.length) P.battle = Object.assign({ isBattle: true, poseTypes: ['STAND'] }, lucha);
    for (const k of Object.keys(poses || {})) if (!P[k] && k !== 'battle') P[k] = Object.assign({ poseTypes: [] }, de(k));
    skin.poser = { poses: P };
  };
  // qué partes esconde o gira la postura (y, si suena una animación de otra, esa: volando salen las alas abiertas)
  S.partes = function (skin, postura, clip) {
    const P = (skin.poser && skin.poser.poses) || {}, tiene = p => (p.animations || []).some(s => (partePoser(s) || {}).clip === clip), def = postura && postura.def, d = (clip && !(def && tiene(def)) && Object.values(P).find(tiene)) || def || {}, ts = (d.transformedParts || []).filter(t => t && t.part);
    return { ocultos: ts.filter(t => t.isVisible === false).map(t => t.part), giros: ts.filter(t => Array.isArray(t.rotation)).map(t => [t.part, t.rotation.map(Number)]), sobran: d.sobran || [] };
  };
  // un modelo suelto (del repositorio de Cobblemon o arrastrado) como si fuera una skin. Las imágenes, en data URL.
  // Lo que falte no es un error: se avisa en `avisos` (sin-animacion, sin-textura, textura-rota) y se ve igualmente.
  // la textura gris que se pone cuando falta la buena
  S.relleno = geo => { const d = geo['minecraft:geometry'][0].description || {}, c = document.createElement('canvas'); c.width = Math.min(1024, d.texture_width || 64); c.height = Math.min(1024, d.texture_height || 64); const x = c.getContext('2d');
      x.fillStyle = '#b9bdc6'; x.fillRect(0, 0, c.width, c.height); x.fillStyle = '#a5aab5'; for (let i = 0; i < c.width; i += 4) for (let j = (i / 4 % 2) * 4; j < c.height; j += 8) x.fillRect(i, j, 4, 4); return c.toDataURL(); };
  S.deModelo = async function ({ geo, textura, shiny, capas, animacion, nombre, poses, fps, corte }) {
    const g = geo && geo['minecraft:geometry']; if (!Array.isArray(g) || !g[0] || !Array.isArray(g[0].bones)) throw new Error('El archivo no es un modelo de Cobblemon (.geo.json)');
    const avisos = [], imgs = {}, pon = u => { const k = 'i' + Object.keys(imgs).length; imgs[k] = u; return k; };
    const vale = async u => { try { (await S.cargaTex(u)).dispose(); return true; } catch (e) { return false; } };
    const relleno = () => S.relleno(geo);
    const valen = async fs => (await Promise.all(fs.map(vale))).every(Boolean); textura = textura ? [].concat(textura) : null; shiny = shiny ? [].concat(shiny) : null;   // (una imagen, o la serie de una animada)
    if (!textura) { avisos.push('sin-textura'); textura = [relleno()]; } else if (!await valen(textura)) { avisos.push('textura-rota'); textura = [relleno()]; }
    if (shiny && !await valen(shiny)) shiny = null;
    // una capa que no dice cómo es (un archivo _emissive suelto) brilla y deja ver lo de debajo
    const serie = (fs, n, c) => ({ fps: fs.length > 1 ? n || 8 : 0, frames: fs.map(pon), translucida: !c || c.translucida !== false, brilla: !c || c.brilla !== false, soloDelante: !!(c && c.soloDelante) }), buenas = [];
    for (const c of capas || []) { if (!await valen(c.frames)) continue; buenas.push(Object.assign({}, c, { shiny: c.shiny && await valen(c.shiny) ? c.shiny : null })); }
    const skin = { especie: nombre || 'modelo', aspecto: '', extras: [], avisos, geo, particulas: {}, poser: null, anim: { animations: (animacion && animacion.animations) || {} },
      fuente: { imagen: async k => imgs[k] }, corte, textura: serie(textura, fps), capas: buenas.map(c => serie(c.frames, c.fps, c)) };
    if (shiny) { skin.texturaShiny = serie(shiny, fps); skin.capasShiny = buenas.map((c, i) => c.shiny ? serie(c.shiny, c.fps, c) : skin.capas[i]); }
    const ns = Object.keys(skin.anim.animations).filter(n => n.split('.').length > 2);
    if (!ns.length) avisos.push('sin-animacion'); S.poserDeSerie(skin, ns, poses);
    return skin;
  };

  // los modelos de una carpeta a los que no apunta ningún resolver: con la textura y la animación que se llamen como ellos
  S.sueltos = async function (fuente) {
    const l = await fuente.lista(), usados = new Set(); for (const r of l.filter(esResolver)) { try { for (const v of json5(await fuente.texto(r)).variations || []) if (v.model) usados.add(quitaNs(v.model).replace(/\.geo$/, '')); } catch (e) {} }
    return l.filter(r => /\.geo\.json$/.test(r)).map(r => ({ rel: r, nombre: r.split('/').pop().replace(/\.geo\.json$/, '') })).filter(x => !usados.has(x.nombre));
  };
  async function leeSuelto(fu, rel) {
    const l = await fu.lista(), n = rel.split('/').pop().replace(/\.geo\.json$/, ''), busca = re => l.find(x => re.test(x.split('/').pop())), esc = n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), img = async r => { try { return r ? await fu.imagen(r) : null; } catch (e) { return null; } };
    const an = busca(new RegExp('^' + esc + '\\.animation\\.json$')); let animacion = null; try { if (an) animacion = json5(await fu.texto(an)); } catch (e) {}
    const em = await img(busca(new RegExp('^' + esc + '(_emissive|_e)\\.png$'))); return S.deModelo({ nombre: n, geo: json5(await fu.texto(rel)), animacion, textura: await img(busca(new RegExp('^' + esc + '\\.png$'))), shiny: await img(busca(new RegExp('^' + esc + '_shiny\\.png$'))), capas: em ? [{ frames: [em], shiny: null }] : [] });
  }
  // una textura sin nada pintado (los ojos alfa que no se usan): no merece dibujarse
  S.vacia = t => { const im = t.image, c = document.createElement('canvas'); c.width = im.width; c.height = im.height; const g = c.getContext('2d'); g.drawImage(im, 0, 0); const d = g.getImageData(0, 0, c.width, c.height).data; for (let i = 3; i < d.length; i += 4) if (d[i]) return false; return true; };
  // DE DÓNDE SALE UN POKÉMON: {tipo:'cobblemon', geo, nombre} · {tipo:'pack', raiz, especie, aspecto} · {tipo:'suelto', raiz, rel} · {tipo:'archivo', clave}
  // (los archivos sueltos se dejan en Estudio.archivos[clave], que puede ser una promesa)
  Estudio.archivos = Estudio.archivos || {};
  const abiertas = new Map();
  S.abre = function (f, shiny) {
    const k = JSON.stringify(f) + (shiny && f.tipo === 'pack' ? '*' : ''), ya = abiertas.get(k); if (ya) return ya;
    const p = (async () => {
      if (f.tipo === 'pack') { const fu = S.fuenteCarpeta(f.raiz), o = { especie: f.especie, aspecto: f.aspecto }, s = await S.lee(fu, o); return shiny && s.shinyAparte ? S.lee(fu, Object.assign({ shiny: true }, o)) : s; }
      if (f.tipo === 'suelto') return leeSuelto(S.fuenteCarpeta(f.raiz), f.rel);
      if (f.tipo === 'cobblemon') { const r = await Estudio.invoca('get_model', { geo: f.geo }); if (r && r.error) throw new Error(r.error); return S.deModelo({ geo: r.geo, textura: r.textures || r.texture, fps: r.fps, corte: r.corte, shiny: r.shinies || r.shiny, capas: r.capas, animacion: r.animation, poses: r.poses, nombre: f.nombre || r.name }); }
      const d = await Estudio.archivos[f.clave]; if (!d) throw new Error('El modelo ya no está: vuelve a añadirlo'); return S.deModelo(d);
    })();
    abiertas.set(k, p); p.catch(() => abiertas.delete(k));   // (un fallo no se recuerda: «Reintentar» vuelve a pedirlo)
    if (abiertas.size > 12) abiertas.delete(abiertas.keys().next().value);
    return p;
  };
  // lo de una carpeta se relee cada vez que se elige: el modelo puede haber cambiado en Blockbench o en el Taller
  S.olvida = f => { for (const k of [...abiertas.keys()]) if (k.startsWith(JSON.stringify(f))) abiertas.delete(k); };
})();
