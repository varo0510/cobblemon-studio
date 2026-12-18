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
    if (f.tipo === 'pack') return { nombre: bonito(f.especie), forma: f.aspecto.split('+').filter(Boolean).map(x => FORMAS[x] || bonito(x)).join(' + ') };
    if (f.tipo === 'archivo' || f.tipo === 'suelto') return { nombre: f.nombre || 'Mi modelo', forma: '' };
    const c = catalogo.find(x => x.fuente.geo === f.geo); return c || (f.geo ? deIndice({ geo: f.geo, name: f.nombre || '' }) : { nombre: bonito(f.nombre || 'Modelo'), forma: '' });
  }
  const enteroDe = f => { const q = quien(f); return q.nombre + (q.forma ? ' ' + q.forma : ''); };

  // ---------------------------------------------------------------- del historial a la pantalla
  // se compara con lo último PEDIDO, no con lo último pintado: así, deshacer antes de que termine de cargar también llega al motor
  let pedida = ''; const deMotor = e => JSON.stringify(Object.assign({}, e, { texto: null, logo: null }));
  async function pinta(que) {
    coloca(); const e = Estudio.copia(H.estado), k = deMotor(e), pedia = !e.camara || e.camara.pide; let bien = true;
    if (k !== pedida) {
      pedida = k;
      try { if (!await M.pon(e)) return true; }   // (la adelantó otra: esa se encarga de lo demás)
      catch (x) { if (pedida !== k) return false; avisa(x.message, { mal: true }); pedida = ''; bien = false; if (que === 'deshaz') H.rehaz(); else if (que === 'rehaz') H.deshaz(); else if (que === 'cambia') H.descarta(); return false; }
      if (pedida === k) { if (pedia && e.camara && !e.camara.pide) { H.anota(s => { if (!s.camara || s.camara.pide) s.camara = Estudio.copia(e.camara); }); pedida = deMotor(H.estado); } viste(); }
    }
    alDeshacer = que === 'deshaz' || que === 'rehaz' || que === 'carga' || que === 'descarta'; refresca(); alDeshacer = false; return bien;
  }
  let alDeshacer = false; const alRefrescar = [], alColocar = [];
  // tras cambiar la pose o la forma: si el usuario no ha movido la cámara, que el encuadre se ajuste solo
  const reencuadra = e => { if (e.camara && e.camara.auto) e.camara.pide = true; };
  function viste() {   // la interfaz se tiñe del Pokémon
    const c = M.colorAuto(), n = [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16) / 255), mx = Math.max(...n), mn = Math.min(...n), d = mx - mn;
    let h = d ? (mx === n[0] ? (n[1] - n[2]) / d : mx === n[1] ? 2 + (n[2] - n[0]) / d : 4 + (n[0] - n[1]) / d) * 60 : 220; h = Math.round((h + 360) % 360); const s = d / mx > 0.3 ? 1 : 0.35, r = document.documentElement.style;
    Estudio.ui.acento = '#' + new THREE.Color().setHSL(h / 360, 0.82 * s, 0.73).getHexString();
    r.setProperty('--acento', `hsl(${h} ${Math.round(82 * s)}% 73%)`); r.setProperty('--tinte', `hsl(${h} ${Math.round(17 * s)}% 10.5%)`);
  }
  function refresca() {
    const e = H.estado, a = e.actores.find(x => x.id === e.elegido) || e.actores[0], n = $('nombre'); n.replaceChildren();
    if (a) { const q = quien(a.fuente), otros = e.actores.length - 1; n.append(q.nombre); if (q.forma || otros) n.append(el('small', {}, [q.forma, otros ? 'y ' + otros + ' más' : ''].filter(Boolean).join(' '))); }
    $('deshacer').disabled = !H.puedeDeshacer; $('rehacer').disabled = !H.puedeRehacer; $('deshacer').title = H.puedeDeshacer ? 'Deshacer: ' + H.deshara + ' (Ctrl+Z)' : 'Nada que deshacer'; $('rehacer').title = H.puedeRehacer ? 'Rehacer: ' + H.rehara + ' (Ctrl+Y)' : 'Nada que rehacer';
    $('guardar').disabled = !e.actores.length; const va = e.actores.some(x => x.animado); $('reproduce').replaceChildren(icono(va ? 'para' : 'anda')); $('reproduce').title = va ? 'Parar (espacio)' : 'Animar (espacio)'; $('reproduce').hidden = !e.actores.length;
    if (abierto && APARTADOS[abierto].refresca) APARTADOS[abierto].refresca(); pintaAjustes(); if (lado === 'salida') Estudio.guardar.pinta(); for (const f of alRefrescar) f();
  }
  let pintando = Promise.resolve();
  H.on(que => { pintando = pinta(que); });
  window.alMostrar = si => M.muestra(si);

  // ---------------------------------------------------------------- poner Pokémon
  let peticion = 0, nuevoId = 1;
  function medioAncho(skin) {   // lo que ocupa a lo ancho sin posar, para no meter un Pokémon dentro de otro
    let m = 4; for (const b of skin.geo['minecraft:geometry'][0].bones) for (const c of b.cubes || []) if (c.origin && c.size) m = Math.max(m, Math.abs(c.origin[0]), Math.abs(c.origin[0] + c.size[0])); return Math.min(m, 60);
  }
  const actor = (fuente, mas) => Object.assign({ id: (nuevoId = Math.max(nuevoId, ...H.estado.actores.map(a => a.id + 1))), fuente, shiny: false, x: 0, y: 0, z: 0, giro: 0, escala: 1, postura: 'standing', anim: null, t: 0.6, animado: true, cara: null, base: null, baseT: 0, pose: {} }, mas);
  const olvidaPeticion = () => { peticion++; espera(''); };   // lo que se estuviera trayendo ya no es para esta escena
  async function ponPokemon(fuente, { junto, callado } = {}) {   // primero se carga; si falla, la escena ni se entera. Gana el último clic
    if (H.cerrado) return false; if (fuente.raiz) Estudio.Skin.olvida(fuente);
    const yo = ++peticion, nombre = enteroDe(fuente), tarda = setTimeout(() => { if (yo === peticion) espera('Trayendo a ' + nombre); }, 180);
    try {
      const skin = await Estudio.Skin.abre(fuente); if (yo !== peticion) return false;
      const poner = e => {
        if (junto && e.actores.length) { const b = M.caja(), der = e.actores.length % 2 === 1, w = medioAncho(skin) + 3; e.actores.push(actor(fuente, (x => ({ x, sitio: [x, 0] }))(Math.round(der ? b.max.x + w : b.min.x - w)))); e.elegido = e.actores[e.actores.length - 1].id; }
        else { const i = Math.max(0, e.actores.findIndex(a => a.id === e.elegido)), v = e.actores[i] || {}; e.actores[i] = actor(fuente, { x: v.x || 0, z: v.z || 0, sitio: v.sitio }); e.elegido = e.actores[i].id; }
        e.camara = null;
      };
      if (callado) { H.anota(poner); await pinta(); } else { H.cambia(poner, (junto ? 'añadir a ' : 'poner a ') + nombre); if (!await pintando) return false; }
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
  const hoja = r => { const ps = r.replace(/[\\/]+$/, '').split(/[\\/]/); while (ps.length > 1 && /^(pack|resourcepack|assets)$/i.test(ps[ps.length - 1])) ps.pop(); return ps.pop(); };   // («pack» no dice nada: mejor la carpeta de la skin)
  function pintaOrigen() {
    const b = (id, ico, txt, title, on) => el('button', { 'aria-pressed': on == null ? null : String(on), title, onclick: () => ponOrigen(id) }, icono(ico), el('span', {}, txt));
    $('origen').replaceChildren(b('cobblemon', 'pokemon', 'Cobblemon', 'Todos los Pokémon de Cobblemon', origen === 'cobblemon'), ...carpetas.map(r => el('div', { class: 'fila' }, b(r, 'carpeta', hoja(r), r, origen === r), el('button', { class: 'quita', 'aria-label': 'Quitar ' + hoja(r) + ' de la lista', title: 'Quitar de la lista (no borra nada del disco)', onclick: () => quitaCarpeta(r) }, icono('quita')))), b('+carpeta', 'mas', 'Abrir una carpeta o pack', 'Las skins de un resource pack'), b('+archivo', 'archivo', 'Abrir un modelo', 'Un .geo.json suelto; también puedes arrastrarlo aquí'));
  }
  function quitaCarpeta(r) { carpetas = carpetas.filter(x => x !== r); guarda('cs_estudio_carpetas', carpetas); if (origen === r) ponOrigen('cobblemon'); else pintaOrigen(); }
  async function ponOrigen(id) {
    if (id === '+archivo') { const i = el('input', { type: 'file', multiple: true, accept: '.json,.png' }); i.onchange = () => ponArchivos(i.files); i.click(); return; }
    if (id === '+carpeta') { let r; try { r = await Estudio.invoca('pick_folder', { start: carpetas[0] || '' }); } catch (x) { avisa('No se pudo abrir el selector de carpetas: ' + x.message, { mal: true }); return; } if (!r) return; id = r; }
    if (id !== 'cobblemon') {
      espera('Buscando skins'); try {
        let hay = []; for (const s of ['', '/pack', '/resourcepack']) { const raiz = id + s, fu = Estudio.Skin.fuenteCarpeta(raiz); hay = (await Estudio.Skin.aspectos(fu, true)).map(a => { const fuente = { tipo: 'pack', raiz, especie: a.especie, aspecto: a.aspecto }, q = quien(fuente); return { num: null, nombre: q.nombre, forma: q.forma, busca: llano(q.nombre + ' ' + q.forma), fuente }; });
          hay.push(...(await Estudio.Skin.sueltos(fu)).map(m => { const nombre = bonito(m.nombre); return { num: null, nombre, forma: 'modelo', busca: llano(nombre), fuente: { tipo: 'suelto', raiz, rel: m.rel, nombre } }; })); if (hay.length) break; }
        if (!hay.length) { avisa('En «' + hoja(id) + '» no hay skins ni modelos de Cobblemon. Elige la carpeta que tiene «assets» dentro.', { mal: true }); return; }
        deCarpeta = hay; carpetas = [id, ...carpetas.filter(x => x !== id)].slice(0, 5); guarda('cs_estudio_carpetas', carpetas);
      } catch (x) { avisa('No se pudo leer la carpeta: ' + (x.message || x), { mal: true }); return; } finally { espera(''); }
    }
    if (id !== 'cobblemon' && Estudio.iconos) for (const s of ['', '/pack', '/resourcepack']) Estudio.iconos.olvida(id + s);   // (por si la skin ha cambiado)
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
      el('button', { class: 'ficha', 'aria-current': sel && igual(sel.fuente, c.fuente) ? 'true' : null, onclick: ev => ponPokemon(c.fuente, { junto: ev.shiftKey }).catch(() => 0) }, el('span', { class: 'retrato', 'aria-hidden': 'true' }, c.num ? el('i', {}, String(c.num).padStart(3, '0')) : icono('pokemon')), el('b', {}, c.nombre), c.num || c.forma ? el('small', {}, [c.num ? String(c.num).padStart(3, '0') : '', c.forma].filter(Boolean).join(' · ')) : null),
      el('button', { class: 'junto', 'aria-label': 'Añadir a ' + c.nombre + ' junto a los que hay', title: 'Añadir junto a los que hay', onclick: () => ponPokemon(c.fuente, { junto: true }).catch(() => 0) }, icono('mas')))),
    ...(todos.length ? (todos.length > 120 ? [el('p', { class: 'nada' }, `Y ${todos.length - 120} más: escribe para encontrarlos.`)] : []) : [el('p', { class: 'nada' }, q ? `Ningún Pokémon se llama «${q}».` : 'Aquí no hay nada todavía.')]));
    $('fichas').scrollTop = 0; if (Estudio.iconos) { Estudio.iconos.limpia(); [...document.querySelectorAll('#fichas .ficha')].forEach((f, i) => Estudio.iconos.pon(f, todos[i].fuente)); }
  }
  const retratos = new Map(); let tandaRetratos = { cancelada: true };
  function pintaEnEscena() {
    const e = H.estado, u = document.querySelector('.enescena');
    u.replaceChildren(...e.actores.map(a => {
      const k = JSON.stringify(a.fuente) + a.shiny, nombre = enteroDe(a.fuente), act = M.actores().find(x => x.id === a.id), conShiny = !!(act && act.skin.texturaShiny), b = (hace, ico, txt, f, mas) => el('button', Object.assign({ 'data-hace': hace, 'aria-label': txt, title: txt, onclick: f }, mas), icono(ico));
      return el('li', { class: a.id === e.elegido ? 'on' : null }, retratos.has(k) ? el('img', { src: retratos.get(k), alt: '' }) : el('span', { class: 'sinfoto', 'data-k': k }), el('button', { class: 'elige', title: nombre, onclick: () => { H.anota(s => { s.elegido = a.id; }); pinta(); } }, nombre),
        el('span', { class: 'hace' }, b('shiny', 'shiny', conShiny ? 'Shiny' : 'No tiene shiny', () => H.cambia(s => { const x = s.actores.find(y => y.id === a.id); x.shiny = !x.shiny; }, 'shiny'), { 'aria-pressed': String(!!a.shiny), disabled: !conShiny }),
          b('duplica', 'duplica', 'Duplicar', () => { const c = M.caja(); H.cambia(s => { const x = Estudio.copia(s.actores.find(y => y.id === a.id)); x.id = Math.max(...s.actores.map(y => y.id)) + 1; x.x = Math.round(c.max.x + 10); x.sitio = [x.x, x.z]; s.actores.push(x); s.elegido = x.id; s.camara = null; }, 'duplicar a ' + nombre); }),
          b('quita', 'quita', 'Quitar', () => H.cambia(s => { s.actores = s.actores.filter(y => y.id !== a.id); if (s.elegido === a.id) s.elegido = s.actores.length ? s.actores[0].id : null; s.camara = null; }, 'quitar a ' + nombre))));
    }));
    tandaRetratos.cancelada = true; const t = tandaRetratos = { cancelada: false };
    (async () => { for (const a of e.actores) { const k = JSON.stringify(a.fuente) + a.shiny; if (retratos.has(k)) continue;
      try { const x = Estudio.copia(H.estado); x.actores = x.actores.filter(y => y.id === a.id); x.elegido = a.id; x.camara = null; x.luz = { estilo: 'suave' }; x.fondo = { tipo: 'auto' }; retratos.set(k, await M.miniatura(x, 96, { señal: t, encuadre: { masa: true } })); for (const s of document.querySelectorAll('.sinfoto')) if (s.dataset.k === k) s.replaceWith(el('img', { src: retratos.get(k), alt: '' })); } catch (err) { if (t.cancelada) return; } } })();
  }

  // ---------------------------------------------------------------- tiras de miniaturas (con TU escena)
  // items(estado) → [{id, nombre, …}]; con(estado, item): el estado que enseña cada una; clave(estado): lo que, si cambia, obliga a rehacerlas
  function tira(caja, { items, elegido, con, elige, clave, encuadre }) {
    let t = { cancelada: true }, hecha = '', puestos = '', reloj = 0;
    const haz = () => {
      t.cancelada = true; const yo = t = { cancelada: false }; hecha = clave(H.estado);
      (async () => { for (const b of [...caja.children]) { const it = b._it; if (yo.cancelada) return; if (!it || it.foto === false) continue;
        try { const x = Estudio.copia(H.estado); x.camara = null; con(x, it); const u = await M.miniatura(x, 180, { señal: yo, encuadre: encuadre && encuadre(it) }); if (yo.cancelada) return; b.firstChild.style.backgroundImage = `url(${u})`; } catch (err) { if (yo.cancelada) return; } } })();
    };
    return { refresca() {
      const e = H.estado, its = items(e), f = JSON.stringify(its.map(i => [i.id, i.nombre])), act = [].concat(elegido(e));
      if (f !== puestos) { puestos = f; hecha = ''; caja.replaceChildren(...its.map(i => { const b = el('button', { class: 'mini' + (i.grupo ? ' aparte' : ''), 'data-id': i.id, 'data-sinfoto': i.foto === false ? '1' : null, onclick: () => elige(b._it) }, el('span', {}, i.ico ? icono(i.ico) : null), i.nombre); b._it = i; return b; })); }
      else its.forEach((i, k) => { caja.children[k]._it = i; });
      for (const b of caja.children) if (!b.dataset.sinfoto) b.setAttribute('aria-pressed', String(act.includes(b.dataset.id)));
      if (clave(e) === hecha && !t.cancelada) return; clearTimeout(reloj); if (!hecha) haz(); else reloj = setTimeout(haz, 250);   // (mientras se arrastra un deslizador, no)
    }, cierra() { clearTimeout(reloj); if (!t.cancelada && [...caja.children].some(b => b._it && b._it.foto !== false && !b.firstChild.style.backgroundImage)) hecha = ''; t.cancelada = true; } };
  }

  // ---------------------------------------------------------------- controles de «Ajustar»
  // {t:'desliza'|'color'|'marca'|'lista'|'texto'|'boton'|'titulo', id, nombre, lee(estado), pon(estado, valor), …}. Arrastrar uno es un solo paso
  function controles(caja, lista) {
    const firmaL = JSON.stringify(lista.map(c => [c.t, c.id, c.nombre, c.min, c.max, (c.opciones || []).map(o => o[0])]));
    if (caja._firma !== firmaL) { caja._firma = firmaL; caja.replaceChildren(...lista.map(c => {
      const cambia = v => { const it = caja._lista.find(x => x.id === c.id); if (it.local) it.local(v); else H.cambia(e => it.pon(e, v), c.nombre.toLowerCase(), { junta: c.id }); }, suelta = () => H.suelta(), num = x => +x;
      if (c.t === 'titulo') return el('h3', {}, c.nombre);
      if (c.t === 'boton') return el('button', { class: 'llano', 'data-ajuste': c.id, disabled: !!c.apagado, onclick: () => caja._lista.find(x => x.id === c.id).hace() }, c.nombre);
      if (c.t === 'marca') return el('label', { class: 'marca' }, el('input', { type: 'checkbox', 'data-ajuste': c.id, onchange: ev => { cambia(ev.target.checked); suelta(); } }), c.nombre);
      if (c.t === 'lista') return el('label', { class: 'campo' }, el('span', {}, c.nombre), el('select', { 'data-ajuste': c.id, onchange: ev => { cambia(ev.target.value); suelta(); } }, ...c.opciones.map(([v, n]) => el('option', { value: v }, n))));
      if (c.t === 'texto') return el('label', { class: 'campo' }, el('span', {}, c.nombre), el('input', { type: 'text', 'data-ajuste': c.id, maxlength: 60, placeholder: c.pista, oninput: ev => cambia(ev.target.value), onchange: suelta }));
      if (c.t === 'color') return el('label', { class: 'campo fila' }, el('span', {}, c.nombre), el('input', { type: 'color', 'data-ajuste': c.id, oninput: ev => cambia(ev.target.value), onchange: suelta }));
      return el('label', { class: 'campo' }, el('span', {}, c.nombre, el('output')), el('input', { type: 'range', min: c.min, max: c.max, step: c.paso || 'any', 'data-ajuste': c.id, oninput: ev => cambia(num(ev.target.value)), onchange: suelta }));
    })); }
    caja._lista = lista; const e = H.estado;
    for (const c of lista) { const i = c.id && caja.querySelector(`[data-ajuste="${c.id}"]`); if (!i) continue; if (c.t === 'boton') { i.disabled = !!c.apagado; continue; } if (c.t === 'lista') c.opciones.forEach((o, n) => { if (i.options[n].textContent !== o[1]) i.options[n].textContent = o[1]; }); if (!c.lee) continue; const v = c.lee(e);
      if (c.t === 'marca') i.checked = !!v; else if (!(c.t === 'texto' && i === document.activeElement && !alDeshacer)) i.value = v == null ? '' : v; const o = i.parentElement.querySelector('output'); if (o) o.textContent = c.ver ? c.ver(+v) : Math.round(v * 100) / 100; }
  }

  // ---------------------------------------------------------------- apartados
  const APARTADOS = {}, caja = id => $('apartado-' + id) || $('bandeja').appendChild(el('div', { class: 'apartado', id: 'apartado-' + id, hidden: true }));
  function apartado(id, nombre, ico, d) { APARTADOS[id] = Object.assign({ nombre, ico }, d); }
  let abierto = null, lado = null;
  function abre(id) {   // el mismo botón lo cierra: la foto gana sitio
    if (abierto && APARTADOS[abierto].cierra) APARTADOS[abierto].cierra(); abierto = id === abierto ? null : id; for (const k in APARTADOS) caja(k).hidden = k !== abierto; for (const b of $('barra').children) b.setAttribute('aria-expanded', String(b.dataset.id === abierto));
    if (lado === 'ajustes') alLado(abierto && APARTADOS[abierto].ajustes ? 'ajustes' : null); coloca(); if (abierto) { const a = APARTADOS[abierto]; if (a.abre) a.abre(); if (a.refresca) a.refresca(); } for (const f of alRefrescar) f();
  }
  function alLado(que) {   // la columna de la derecha: «Ajustar» o «Guardar», una cada vez
    lado = que; $('ajustes').hidden = que !== 'ajustes'; $('salida').hidden = que !== 'salida'; $('escenas').hidden = que !== 'escenas'; $('nombre').setAttribute('aria-expanded', String(que === 'escenas')); $('guardar').setAttribute('aria-expanded', String(que === 'salida')); for (const b of document.querySelectorAll('.ajustar')) b.setAttribute('aria-expanded', String(que === 'ajustes')); pintaAjustes(); coloca(); if (que === 'salida' && Estudio.guardar) Estudio.guardar.pinta(); if (que === 'escenas') Estudio.escenas.pinta();
  }
  function pintaAjustes() { const a = lado === 'ajustes' && abierto && APARTADOS[abierto]; if (!a || !a.ajustes) return; if ($('ajustes')._de !== abierto) { $('ajustes')._de = abierto; $('ajustes')._firma = null; $('ajustes').scrollTop = 0; } controles($('ajustes'), a.ajustes(H.estado)); }
  const botonAjustar = () => el('button', { class: 'ajustar', 'aria-expanded': 'false', onclick: () => alLado(lado === 'ajustes' ? null : 'ajustes') }, icono('ajustar'), 'Ajustar');
  apartado('pokemon', 'Pokémon', 'pokemon', { abre() { pintaOrigen(); pintaFichas(); $('busca').focus({ preventScroll: true }); },
    refresca() { pintaEnEscena(); const e = H.estado, s = e.actores.find(a => a.id === e.elegido); for (const f of document.querySelectorAll('.ficha')) f.removeAttribute('aria-current'); const i = encuentra(origen === 'cobblemon' ? catalogo : deCarpeta, $('busca').value).slice(0, 120).findIndex(c => s && igual(c.fuente, s.fuente)); if (i >= 0) document.querySelectorAll('.ficha')[i].setAttribute('aria-current', 'true'); } });

  // ---------------------------------------------------------------- la foto en su sitio, con la forma elegida
  function coloca() {
    const z = $('escenario'), W = z.clientWidth - 28, A = z.clientHeight, f = H.estado.forma; let w = W, h = A; if (f) { w = Math.min(W, A * f); h = w / f; }
    for (const c of [$('lienzo'), $('rotulo')]) Object.assign(c.style, { left: 14 + (W - w) / 2 + 'px', top: (A - h) / 2 + 'px', width: w + 'px', height: h + 'px' }); Object.assign($('reproduce').style, { left: 28 + (W - w) / 2 + 'px', bottom: (A - h) / 2 + 14 + 'px' }); rotula(); for (const f of alColocar) f();
  }
  function rotula() { const c = $('rotulo'), k = Math.min(devicePixelRatio || 1, 2), w = Math.round(c.clientWidth * k), h = Math.round(c.clientHeight * k); if (!w || !h) return; if (c.width !== w || c.height !== h) { c.width = w; c.height = h; } const g = c.getContext('2d'); g.clearRect(0, 0, w, h); Estudio.rotulo.pinta(g, w, h, H.estado, rotula); }
  let relojTam = 0, formaVista = 0;
  new ResizeObserver(() => { coloca(); clearTimeout(relojTam); relojTam = setTimeout(() => { const l = $('lienzo'), f = l.clientWidth / Math.max(1, l.clientHeight), cambia = formaVista && Math.abs(f / formaVista - 1) > 0.01; formaVista = f; if (cambia && !H.cerrado && H.estado.camara && H.estado.camara.auto) { H.anota(reencuadra); pintando = pinta(); } }, 120); }).observe($('escenario'));

  // mientras se guarda, la escena no se toca: ni con el ratón, ni con el teclado, ni desde las bandejas
  function bloquea(si) { H.cerrado = si; for (const q of ['#bandeja', '#barra', '#ajustes', '#escenas', '#arriba .grupo:first-child', '#nombre', '#reproduce', '#pieza', '#luces']) document.querySelector(q).inert = si; document.body.classList.toggle('ocupada', si); }
  // ---------------------------------------------------------------- mandos
  // parar deja cada Pokémon en el instante en que se ve; animar lo retoma desde ahí
  function reproduce() { const va = H.estado.actores.some(a => a.animado); H.cambia(e => { for (const a of e.actores) { if (a.animado) a.t = +M.tiempo(a.id).toFixed(3); a.animado = !va; } }, va ? 'parar' : 'animar'); }
  $('reproduce').onclick = reproduce; $('guardar').onclick = () => alLado(lado === 'salida' ? null : 'salida');
  $('deshacer').onclick = () => H.deshaz(); $('rehacer').onclick = () => H.rehaz(); $('taller').onclick = () => { try { parent.irTaller(); } catch (e) {} };
  let tecleo = 0; $('busca').oninput = () => { clearTimeout(tecleo); pintaFichas(); };
  $('busca').onkeydown = e => { if (e.key === 'Enter') { const f = document.querySelector('.ficha'); if (f && $('busca').value.trim()) f.click(); } };
  addEventListener('keydown', e => { if (!(e.ctrlKey || e.metaKey) || e.altKey) return; const k = e.key.toLowerCase(); if (k === 'z' || k === 'y') { if (document.activeElement && document.activeElement.matches('#escenas input')) return; e.preventDefault(); if (k === 'y' || e.shiftKey) H.rehaz(); else H.deshaz(); } });

  // una pokéball de cubos, propia: lo que se ve si la primera vez no hay conexión
  function bola() {
    const cubos = [], n = 7; for (let y = -n; y <= n; y++) { const r = Math.round(Math.sqrt(n * n + 6 - y * y)); for (let x = -r; x <= r; x++) { const z = Math.round(Math.sqrt(Math.max(0, r * r - x * x))), boton = x * x + y * y, c = boton <= 3 ? 1 : boton <= 8 || y === 0 ? 2 : y > 0 ? 0 : 1; cubos.push({ origin: [x - 0.5, y + n, -z - (boton <= 8 ? 0.6 : 0)], size: [1, 1, 2 * z + 1], uv: Object.fromEntries(['north', 'south', 'east', 'west', 'up', 'down'].map(k => [k, { uv: [(k === 'south' && boton <= 8 && y ? (y > 0 ? 0 : 1) : c) * 4 + 1, 1], uv_size: [2, 2] }])) }); } }
    const k = document.createElement('canvas'); k.width = k.height = 16; const g = k.getContext('2d'); ['#e5403a', '#f1efe9', '#2a2b31'].forEach((c, i) => { g.fillStyle = c; g.fillRect(i * 4, 0, 4, 4); });
    return { nombre: 'bola', geo: { 'minecraft:geometry': [{ description: { texture_width: 16, texture_height: 16 }, bones: [{ name: 'body', pivot: [0, n, 0], cubes: cubos }] }] }, textura: k.toDataURL() };
  }

  Estudio.ui = { bloquea, abre, ponPokemon, avisa, espera, el, icono, tira, controles, apartado, caja, botonAjustar, alLado, coloca, rotula, reencuadra, reproduce, enteroDe, abierto: () => abierto, refresca, refrescaAjustes: pintaAjustes, refrescaApartado(id) { if (abierto === id) APARTADOS[id].refresca(); }, pon(id, d) { Object.assign(APARTADOS[id], d); }, alDia: () => pintando, rotulos: () => Estudio.rotulo.mide($('rotulo').width, $('rotulo').height, H.estado), motor: M, historial: H, lista: false, alRefrescar, alColocar, primero, olvidaPeticion };
  Estudio.ui.arranca = async () => {
    document.querySelector('.escena').append(botonAjustar());
    const ORDEN = ['pokemon', 'pose', 'luz', 'fondo', 'camara', 'texto'];
    $('barra').append(...ORDEN.map(id => el('button', { 'data-id': id, 'aria-expanded': 'false', onclick: () => abre(id) }, icono(APARTADOS[id].ico), APARTADOS[id].nombre)));
    try { const r = await Estudio.invoca('list_models'); catalogo = (r.models || []).map(deIndice).sort((a, b) => (a.num || 9999) - (b.num || 9999) || a.forma.length - b.forma.length); } catch (x) { avisa('No se pudo leer la lista de Pokémon: ' + (x.message || x), { mal: true }); }
    if (!await Estudio.escenas.sigue()) await primero();
    abre('pokemon'); Estudio.ui.lista = true;
  };
  async function primero() {   // algo en escena desde el primer momento
    const c = catalogo.find(x => x.fuente.nombre === 'charizard') || catalogo[0];
    try { if (!c) throw new Error('sin lista'); await ponPokemon(c.fuente, { callado: true }); }
    catch (x) { Estudio.archivos.bola = bola(); try { await ponPokemon({ tipo: 'archivo', clave: 'bola', nombre: 'Poké Ball' }, { callado: true }); } catch (y) {} }
  }
})();
