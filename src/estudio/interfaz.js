// ============================================================================
// INTERFAZ — la barra de apartados, las bandejas y los avisos. Todo cambio va por el historial; el motor pinta lo que diga.
// El texto que viene de fuera (nombres, packs) entra siempre con textContent, nunca como HTML.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, $ = id => document.getElementById(id);
  const M = Estudio.creaMotor($('lienzo')), H = Estudio.creaHistorial(Estudio.estadoVacio());
  // crea un elemento: el('button', {class, onclick…}, hijos o textos)
  function el(tag, at = {}, ...hijos) { const e = document.createElement(tag); for (const k in at) { if (at[k] == null || at[k] === false) continue; if (k.startsWith('on')) e[k] = at[k]; else e.setAttribute(k, at[k] === true ? '' : at[k]); } e.append(...hijos.filter(h => h != null)); return e; }
  const icono = n => { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), u = document.createElementNS('http://www.w3.org/2000/svg', 'use'); s.setAttribute('viewBox', '0 0 22 22'); s.setAttribute('aria-hidden', 'true'); u.setAttribute('href', '#i-' + n); s.append(u); return s; };

  // ---------------------------------------------------------------- avisos
  function avisa(texto, { mal, accion, hace, ms } = {}) {
    const a = el('div', { class: 'aviso' + (mal ? ' mal' : '') }, el('span', {}, texto)), fuera = () => a.remove();
    if (accion) a.append(el('button', { onclick: () => { fuera(); hace(); } }, accion));
    $('avisos').append(a); while ($('avisos').children.length > 3) $('avisos').firstChild.remove(); setTimeout(fuera, ms || (accion ? 12000 : mal ? 7000 : 4000)); return fuera;
  }
  function espera(texto) { $('espera').hidden = !texto; if (texto) $('espera').lastElementChild.textContent = texto; }

  // ---------------------------------------------------------------- nombres legibles
  const FORMAS = { male: 'macho', female: 'hembra', alolan: 'Alola', alola: 'Alola', galarian: 'Galar', galar: 'Galar', hisuian: 'Hisui', paldean: 'Paldea', mega: 'Mega', gmax: 'Gigamax', x: 'X', y: 'Y', normal: 'normal' };
  const ESPECIALES = { mr_mime: 'Mr. Mime', mr_rime: 'Mr. Rime', mime_jr: 'Mime Jr.', ho_oh: 'Ho-Oh', porygon_z: 'Porygon-Z', type_null: 'Código Cero', farfetchd: "Farfetch'd", sirfetchd: "Sirfetch'd", nidoranf: 'Nidoran ♀', nidoranm: 'Nidoran ♂', jangmoo: 'Jangmo-o', hakamoo: 'Hakamo-o', kommoo: 'Kommo-o' };
  const bonito = s => ESPECIALES[s] || String(s).replace(/[_-]+/g, ' ').trim().replace(/(^|\s)\S/g, c => c.toUpperCase());
  const llano = s => String(s).normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, ' ').trim();
  function deIndice(m) {   // 0037_vulpix/vulpix_alolan → {num:37, nombre:'Vulpix', forma:'Alola'}
    // (la carpeta dice la especie, pero pegada: 0122_mrmime/mr_mime_galarian; las palabras buenas son las del archivo)
    const c = (m.geo.split('/').slice(-2)[0].match(/^(\d+)_(.+)$/) || []), junta = s => s.replace(/[_-]/g, ''), ps = m.name.split('_'); let n = c[2] ? 0 : ps.length;
    if (c[2]) for (let i = 1; i <= ps.length; i++) if (junta(ps.slice(0, i).join('')) === junta(c[2])) n = i;
    const nombre = bonito(n ? ps.slice(0, n).join('_') : c[2]), forma = ps.slice(n).map(p => FORMAS[p] || p).join(' ');
    return { num: c[1] ? +c[1] : null, nombre, forma, busca: llano(nombre + ' ' + forma + ' ' + m.name), fuente: { tipo: 'cobblemon', geo: m.geo, nombre: m.name } };
  }
  let catalogo = [];
  function quien(f) {
    if (f.tipo === 'pack') return { nombre: bonito(f.especie), forma: f.aspecto.split('+').map(bonito).join(' + ') };
    if (f.tipo === 'archivo') return { nombre: f.nombre || 'Mi modelo', forma: '' };
    const c = catalogo.find(x => x.fuente.geo === f.geo); return c || (f.geo ? deIndice({ geo: f.geo, name: f.nombre || '' }) : { nombre: bonito(f.nombre || 'Modelo'), forma: '' });
  }
  const enteroDe = f => { const q = quien(f); return q.nombre + (q.forma ? ' ' + q.forma : ''); };

  // ---------------------------------------------------------------- del historial a la pantalla
  let guardado = JSON.stringify(H.estado), tocado = false;
  const firma = e => JSON.stringify(Object.assign({}, e, { elegido: null }));
  async function pinta() {
    const e = Estudio.copia(H.estado), sinCamara = !e.camara;
    try { await M.pon(e); } catch (x) { avisa(x.message, { mal: true }); return; }
    if (sinCamara && e.camara) H.anota(s => { if (!s.camara) s.camara = Estudio.copia(e.camara); });
    viste(); refresca();
  }
  function viste() {   // la interfaz se tiñe del Pokémon
    const c = M.colorAuto(), n = [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16) / 255), mx = Math.max(...n), mn = Math.min(...n), d = mx - mn;
    let h = d ? (mx === n[0] ? (n[1] - n[2]) / d : mx === n[1] ? 2 + (n[2] - n[0]) / d : 4 + (n[0] - n[1]) / d) * 60 : 220; h = Math.round((h + 360) % 360); const s = d / mx > 0.3 ? 1 : 0.35, r = document.documentElement.style;
    r.setProperty('--acento', `hsl(${h} ${Math.round(82 * s)}% 73%)`); r.setProperty('--tinte', `hsl(${h} ${Math.round(17 * s)}% 10.5%)`);
  }
  function refresca() {
    const e = H.estado, a = e.actores.find(x => x.id === e.elegido) || e.actores[0], n = $('nombre'); n.replaceChildren();
    if (a) { const q = quien(a.fuente), otros = e.actores.length - 1; n.append(q.nombre); if (q.forma || otros) n.append(el('small', {}, [q.forma, otros ? 'y ' + otros + ' más' : ''].filter(Boolean).join(' '))); }
    $('deshacer').disabled = !H.puedeDeshacer; $('rehacer').disabled = !H.puedeRehacer; $('deshacer').title = H.puedeDeshacer ? 'Deshacer: ' + H.deshara + ' (Ctrl+Z)' : 'Nada que deshacer'; $('rehacer').title = H.puedeRehacer ? 'Rehacer: ' + H.rehara + ' (Ctrl+Y)' : 'Nada que rehacer';
    $('guardar').disabled = !e.actores.length; if (abierto && APARTADOS[abierto].refresca) APARTADOS[abierto].refresca();
  }
  let pintando = Promise.resolve();
  H.on(() => { tocado = true; pintando = pinta(); try { parent.csNoteDirty && parent !== window && parent.csNoteDirty(); } catch (e) {} });
  window.csFrameDirty = () => tocado && firma(H.estado) !== guardado;
  window.alMostrar = si => M.muestra(si);

  // ---------------------------------------------------------------- poner Pokémon
  let peticion = 0, nuevoId = 1;
  function medioAncho(skin) {   // lo que ocupa a lo ancho sin posar, para no meter un Pokémon dentro de otro
    let m = 4; for (const b of skin.geo['minecraft:geometry'][0].bones) for (const c of b.cubes || []) if (c.origin && c.size) m = Math.max(m, Math.abs(c.origin[0]), Math.abs(c.origin[0] + c.size[0])); return Math.min(m, 60);
  }
  const actor = (fuente, mas) => Object.assign({ id: nuevoId++, fuente, shiny: false, x: 0, y: 0, z: 0, giro: 0, escala: 1, postura: 'standing', anim: null, t: 0.6, animado: true, base: null, baseT: 0, pose: {} }, mas);
  async function ponPokemon(fuente, { junto, callado } = {}) {   // primero se carga; si falla, la escena ni se entera. Gana el último clic
    const yo = ++peticion, nombre = enteroDe(fuente), tarda = setTimeout(() => { if (yo === peticion) espera('Trayendo a ' + nombre); }, 180);
    try {
      const skin = await Estudio.Skin.abre(fuente); if (yo !== peticion) return false;
      const poner = e => {
        if (junto && e.actores.length) { const b = M.caja(), der = e.actores.length % 2 === 1, w = medioAncho(skin) + 3; e.actores.push(actor(fuente, { x: Math.round(der ? b.max.x + w : b.min.x - w) })); e.elegido = e.actores[e.actores.length - 1].id; }
        else { const i = Math.max(0, e.actores.findIndex(a => a.id === e.elegido)), v = e.actores[i] || {}; e.actores[i] = actor(fuente, { x: v.x || 0, z: v.z || 0 }); e.elegido = e.actores[i].id; }
        e.camara = null;
      };
      if (callado) { H.anota(poner); await pinta(); } else { H.cambia(poner, (junto ? 'añadir a ' : 'poner a ') + nombre); await pintando; }
      const av = skin.avisos || []; if (av.includes('textura-rota')) avisa('La textura de ' + nombre + ' no se puede leer: va sin ella.', { mal: true }); else if (av.includes('sin-textura')) avisa(nombre + ' no trae textura: se ve en gris.');
      return true;
    } catch (x) {
      if (yo !== peticion) return false;
      avisa(/conexi|download|timed|dns|http|network/i.test(x.message) && fuente.tipo === 'cobblemon' ? 'No se pudo traer a ' + nombre + ': parece que no hay conexión.' : 'No se pudo abrir ' + nombre + ': ' + x.message, { mal: true, accion: 'Reintentar', hace: () => ponPokemon(fuente, { junto, callado }).catch(() => 0) });
      throw x;
    } finally { clearTimeout(tarda); if (yo === peticion) espera(''); }
  }

  // modelos sueltos: .geo.json y, si vienen, su .png, _shiny.png, _emissive.png y .animation.json
  async function ponArchivos(fs) {
    fs = [...fs]; const geo = fs.find(f => /\.geo\.json$/i.test(f.name)) || fs.find(f => /\.json$/i.test(f.name) && !/animation/i.test(f.name));
    if (!geo) { avisa('Hace falta el modelo: un archivo .geo.json (y si quieres, su .png y su .animation.json).', { mal: true }); return; }
    const url = f => f && new Promise((r, j) => { const l = new FileReader(); l.onload = () => r(l.result); l.onerror = () => j(l.error); l.readAsDataURL(f); }), raiz = geo.name.replace(/(\.geo)?\.json$/i, ''), png = fs.filter(f => /\.png$/i.test(f.name)), brillo = /(_emissive|_e)\.png$/i, sh = /_shiny\.png$/i;
    try {
      const anim = fs.find(f => /animation.*\.json$/i.test(f.name)), j = async f => JSON.parse((await f.text()).replace(/^\uFEFF/, '')), clave = raiz + ':' + Date.now();
      const base = png.find(f => f.name.toLowerCase() === raiz.toLowerCase() + '.png') || png.find(f => !brillo.test(f.name) && !sh.test(f.name)), em = png.find(f => brillo.test(f.name));
      Estudio.archivos[clave] = { nombre: raiz, geo: await j(geo), animacion: anim ? await j(anim) : null, textura: await url(base), shiny: await url(png.find(f => sh.test(f.name))), capas: em ? [{ frames: [await url(em)], shiny: null }] : [] };
      await ponPokemon({ tipo: 'archivo', clave, nombre: bonito(raiz) });
    } catch (x) { if (x instanceof SyntaxError) avisa('Uno de los archivos .json está mal escrito: ' + x.message, { mal: true }); }
  }
  let encima = 0; const conArchivos = e => e.dataTransfer && [...e.dataTransfer.types].includes('Files');
  addEventListener('dragenter', e => { if (conArchivos(e)) { encima++; $('soltar').hidden = false; } });
  addEventListener('dragleave', e => { if (conArchivos(e) && --encima <= 0) { encima = 0; $('soltar').hidden = true; } });
  addEventListener('dragover', e => { if (conArchivos(e)) e.preventDefault(); });
  addEventListener('drop', e => { if (!conArchivos(e)) return; e.preventDefault(); encima = 0; $('soltar').hidden = true; ponArchivos(e.dataTransfer.files); });

  // ---------------------------------------------------------------- apartado Pokémon
  const guarda = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch (e) {} }, lee = (k, d) => { try { return JSON.parse(localStorage.getItem(k)) || d; } catch (e) { return d; } };
  let origen = 'cobblemon', carpetas = lee('cs_estudio_carpetas', []), deCarpeta = [];
  const hoja = r => r.replace(/[\\/]+$/, '').split(/[\\/]/).pop();
  function pintaOrigen() {
    const b = (id, ico, txt, title, on) => el('button', { 'aria-pressed': on == null ? null : String(on), title, onclick: () => ponOrigen(id) }, icono(ico), el('span', {}, txt));
    $('origen').replaceChildren(b('cobblemon', 'pokemon', 'Cobblemon', 'Todos los Pokémon de Cobblemon', origen === 'cobblemon'), ...carpetas.map(r => b(r, 'carpeta', hoja(r), r, origen === r)), b('+carpeta', 'mas', 'Abrir una carpeta o pack', 'Las skins de un resource pack'), b('+archivo', 'archivo', 'Abrir un modelo', 'Un .geo.json suelto; también puedes arrastrarlo aquí'));
  }
  async function ponOrigen(id) {
    if (id === '+archivo') { const i = el('input', { type: 'file', multiple: true, accept: '.json,.png' }); i.onchange = () => ponArchivos(i.files); i.click(); return; }
    if (id === '+carpeta') { let r; try { r = await Estudio.invoca('pick_folder', { start: carpetas[0] || '' }); } catch (x) { avisa('No se pudo abrir el selector de carpetas: ' + x.message, { mal: true }); return; } if (!r) return; id = r; }
    if (id !== 'cobblemon') {
      espera('Buscando skins'); try {
        let hay = []; for (const s of ['', '/pack', '/resourcepack']) { const raiz = id + s; hay = (await Estudio.Skin.aspectos(Estudio.Skin.fuenteCarpeta(raiz))).map(a => { const fuente = { tipo: 'pack', raiz, especie: a.especie, aspecto: a.aspecto }, q = quien(fuente); return { num: null, nombre: q.nombre, forma: q.forma, busca: llano(q.nombre + ' ' + q.forma), fuente }; }); if (hay.length) break; }
        if (!hay.length) { avisa('En «' + hoja(id) + '» no hay skins de Cobblemon. Elige la carpeta que tiene «assets» dentro.', { mal: true }); return; }
        deCarpeta = hay; carpetas = [id, ...carpetas.filter(x => x !== id)].slice(0, 5); guarda('cs_estudio_carpetas', carpetas);
      } catch (x) { avisa('No se pudo leer la carpeta: ' + (x.message || x), { mal: true }); return; } finally { espera(''); }
    }
    origen = id; $('busca').value = ''; pintaOrigen(); pintaFichas();
  }
  function encuentra(lista, q) {   // primero lo que se llama así; luego lo que empieza así; luego lo que lo contiene
    q = llano(q); if (!q) return lista; const ps = q.split(' ');
    return lista.map((c, i) => { const n = llano(c.nombre); if (/^\d+$/.test(q)) return c.num === +q ? [0, i, c] : String(c.num || '').startsWith(q) ? [1, i, c] : null;
      if (!ps.every(p => c.busca.includes(p))) return null; return [n === q ? (c.forma ? 1 : 0) : n.startsWith(q) ? 2 : c.busca.startsWith(ps[0]) ? 3 : 4, i, c]; }).filter(Boolean).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map(x => x[2]);
  }
  const igual = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  function pintaFichas() {
    const q = $('busca').value, todos = encuentra(origen === 'cobblemon' ? catalogo : deCarpeta, q), e = H.estado, sel = e.actores.find(a => a.id === e.elegido);
    $('fichas').replaceChildren(...todos.slice(0, 120).map(c => el('div', { class: 'fichaw' },
      el('button', { class: 'ficha', 'aria-current': sel && igual(sel.fuente, c.fuente) ? 'true' : null, onclick: ev => ponPokemon(c.fuente, { junto: ev.shiftKey }).catch(() => 0) }, c.num ? el('i', { 'aria-hidden': 'true' }, String(c.num).padStart(3, '0')) : null, el('b', {}, c.nombre), c.forma ? el('small', {}, c.forma) : null),
      el('button', { class: 'junto', 'aria-label': 'Añadir a ' + c.nombre + ' junto a los que hay', title: 'Añadir junto a los que hay', onclick: () => ponPokemon(c.fuente, { junto: true }).catch(() => 0) }, icono('mas')))),
    ...(todos.length ? (todos.length > 120 ? [el('p', { class: 'nada' }, `Y ${todos.length - 120} más: escribe para encontrarlos.`)] : []) : [el('p', { class: 'nada' }, q ? `Ningún Pokémon se llama «${q}».` : 'Aquí no hay nada todavía.')]));
    $('fichas').scrollTop = 0;
  }
  const retratos = new Map(); let tandaRetratos = { cancelada: true };
  function pintaEnEscena() {
    const e = H.estado, u = document.querySelector('.enescena');
    u.replaceChildren(...e.actores.map(a => {
      const k = JSON.stringify(a.fuente) + a.shiny, nombre = enteroDe(a.fuente), act = M.actores().find(x => x.id === a.id), conShiny = !!(act && act.skin.texturaShiny), b = (hace, ico, txt, f, mas) => el('button', Object.assign({ 'data-hace': hace, 'aria-label': txt, title: txt, onclick: f }, mas), icono(ico));
      return el('li', { class: a.id === e.elegido ? 'on' : null }, retratos.has(k) ? el('img', { src: retratos.get(k), alt: '' }) : el('span', { class: 'sinfoto', 'data-k': k }), el('button', { class: 'elige', title: nombre, onclick: () => { H.anota(s => { s.elegido = a.id; }); pinta(); } }, nombre),
        el('span', { class: 'hace' }, b('shiny', 'shiny', conShiny ? 'Shiny' : 'No tiene shiny', () => H.cambia(s => { const x = s.actores.find(y => y.id === a.id); x.shiny = !x.shiny; }, 'shiny'), { 'aria-pressed': String(!!a.shiny), disabled: !conShiny }),
          b('duplica', 'duplica', 'Duplicar', () => { const c = M.caja(); H.cambia(s => { const x = Estudio.copia(s.actores.find(y => y.id === a.id)); x.id = nuevoId++; x.x = Math.round(c.max.x + 10); s.actores.push(x); s.elegido = x.id; s.camara = null; }, 'duplicar a ' + nombre); }),
          b('quita', 'quita', 'Quitar', () => H.cambia(s => { s.actores = s.actores.filter(y => y.id !== a.id); if (s.elegido === a.id) s.elegido = s.actores.length ? s.actores[0].id : null; s.camara = null; }, 'quitar a ' + nombre))));
    }));
    tandaRetratos.cancelada = true; const t = tandaRetratos = { cancelada: false };
    (async () => { for (const a of e.actores) { const k = JSON.stringify(a.fuente) + a.shiny; if (retratos.has(k)) continue;
      try { const x = Estudio.copia(H.estado); x.actores = x.actores.filter(y => y.id === a.id); x.elegido = a.id; x.camara = null; x.luz = { estilo: 'suave' }; x.fondo = { tipo: 'auto' }; retratos.set(k, await M.miniatura(x, 96, { señal: t })); for (const s of document.querySelectorAll('.sinfoto')) if (s.dataset.k === k) s.replaceWith(el('img', { src: retratos.get(k), alt: '' })); } catch (err) { if (t.cancelada) return; } } })();
  }

  // ---------------------------------------------------------------- tiras de miniaturas (con TU escena)
  function tira(caja, items, { elegido, con, elige }) {   // `con(estado, item)`: el estado que enseña cada miniatura
    let t = { cancelada: true }, hecha = '';
    return () => {
      const e = H.estado, act = elegido(e), f = JSON.stringify([e.actores.map(a => [a.fuente, a.shiny, a.anim, a.postura, a.pose]), e.fondo]);
      if (!caja.children.length) caja.append(...items.map(i => el('button', { class: 'mini', 'data-id': i.id, onclick: () => elige(i) }, el('span'), i.nombre)));
      for (const b of caja.children) b.setAttribute('aria-pressed', String(b.dataset.id === act)); if (f === hecha && !t.cancelada) return;
      t.cancelada = true; const yo = t = { cancelada: false }; hecha = f;
      (async () => { for (const b of [...caja.children]) { if (yo.cancelada) return; try { const x = Estudio.copia(H.estado); x.camara = null; con(x, items.find(i => i.id === b.dataset.id)); const u = await M.miniatura(x, 180, { señal: yo }); if (yo.cancelada) return; b.firstChild.style.backgroundImage = `url(${u})`; } catch (err) { if (yo.cancelada) return; } } })();
    };
  }

  // ---------------------------------------------------------------- apartados
  const APARTADOS = {
    pokemon: { nombre: 'Pokémon', ico: 'pokemon', abre() { pintaOrigen(); pintaFichas(); $('busca').focus({ preventScroll: true }); }, refresca() { pintaEnEscena(); const e = H.estado, s = e.actores.find(a => a.id === e.elegido); for (const f of document.querySelectorAll('.ficha')) f.removeAttribute('aria-current'); const i = encuentra(origen === 'cobblemon' ? catalogo : deCarpeta, $('busca').value).slice(0, 120).findIndex(c => s && igual(c.fuente, s.fuente)); if (i >= 0) document.querySelectorAll('.ficha')[i].setAttribute('aria-current', 'true'); } },
    luz: { nombre: 'Luz', ico: 'luz', refresca: tira($('tira-luz'), Estudio.LUCES, { elegido: e => e.luz.estilo, con: (e, i) => { e.luz = { estilo: i.id }; }, elige: i => H.cambia(e => { e.luz = { estilo: i.id }; }, 'luz ' + i.nombre) }) },
  };
  let abierto = null;
  function abre(id) {   // el mismo botón lo cierra: la foto gana sitio
    abierto = id === abierto ? null : id; for (const k in APARTADOS) $('apartado-' + k).hidden = k !== abierto; for (const b of $('barra').children) b.setAttribute('aria-expanded', String(b.dataset.id === abierto));
    if (abierto) { const a = APARTADOS[abierto]; if (a.abre) a.abre(); if (a.refresca) a.refresca(); }
  }
  $('barra').append(...Object.entries(APARTADOS).map(([id, a]) => el('button', { 'data-id': id, 'aria-expanded': 'false', onclick: () => abre(id) }, icono(a.ico), a.nombre)));

  // ---------------------------------------------------------------- mandos
  $('deshacer').onclick = () => H.deshaz(); $('rehacer').onclick = () => H.rehaz(); $('taller').onclick = () => { try { parent.irTaller(); } catch (e) {} };
  let tecleo = 0; $('busca').oninput = () => { clearTimeout(tecleo); pintaFichas(); };
  $('busca').onkeydown = e => { if (e.key === 'Enter') { const f = document.querySelector('.ficha'); if (f && $('busca').value.trim()) f.click(); } };
  addEventListener('keydown', e => { if (!(e.ctrlKey || e.metaKey) || e.altKey) return; const k = e.key.toLowerCase(); if (k === 'z' || k === 'y') { e.preventDefault(); if (k === 'y' || e.shiftKey) H.rehaz(); else H.deshaz(); } });

  // una pokéball de cubos, propia: lo que se ve si la primera vez no hay conexión
  function bola() {
    const cubos = [], n = 7; for (let y = -n; y <= n; y++) { const r = Math.round(Math.sqrt(n * n + 6 - y * y)); for (let x = -r; x <= r; x++) { const z = Math.round(Math.sqrt(Math.max(0, r * r - x * x))), boton = x * x + y * y, c = boton <= 3 ? 1 : boton <= 8 || y === 0 ? 2 : y > 0 ? 0 : 1; cubos.push({ origin: [x - 0.5, y + n, -z - (boton <= 8 ? 0.6 : 0)], size: [1, 1, 2 * z + 1], uv: Object.fromEntries(['north', 'south', 'east', 'west', 'up', 'down'].map(k => [k, { uv: [(k === 'south' && boton <= 8 && y ? (y > 0 ? 0 : 1) : c) * 4 + 1, 1], uv_size: [2, 2] }])) }); } }
    const k = document.createElement('canvas'); k.width = k.height = 16; const g = k.getContext('2d'); ['#e5403a', '#f1efe9', '#2a2b31'].forEach((c, i) => { g.fillStyle = c; g.fillRect(i * 4, 0, 4, 4); });
    return { nombre: 'bola', geo: { 'minecraft:geometry': [{ description: { texture_width: 16, texture_height: 16 }, bones: [{ name: 'body', pivot: [0, n, 0], cubes: cubos }] }] }, textura: k.toDataURL() };
  }

  Estudio.ui = { abre, ponPokemon, avisa, motor: M, historial: H, lista: false, guardada() { guardado = firma(H.estado); tocado = false; try { parent !== window && parent.csNoteDirty && parent.csNoteDirty(); } catch (e) {} } };
  (async () => {
    try { const r = await Estudio.invoca('list_models'); catalogo = (r.models || []).map(deIndice).sort((a, b) => (a.num || 9999) - (b.num || 9999) || a.forma.length - b.forma.length); } catch (x) { avisa('No se pudo leer la lista de Pokémon: ' + (x.message || x), { mal: true }); }
    const c = catalogo.find(x => x.fuente.nombre === 'charizard') || catalogo[0];
    try { if (!c) throw new Error('sin lista'); await ponPokemon(c.fuente, { callado: true }); }
    catch (x) { Estudio.archivos.bola = bola(); try { await ponPokemon({ tipo: 'archivo', clave: 'bola', nombre: 'Poké Ball' }, { callado: true }); } catch (y) {} }
    abre('pokemon'); Estudio.ui.lista = true;
  })();
})();
