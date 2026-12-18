// ============================================================================
// APARTADOS — Pose, Luz, Fondo, Cámara y Texto: se elige mirando, y lo fino está en «Ajustar».
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, ui = Estudio.ui, { el, icono, tira, controles, apartado, caja, botonAjustar, reencuadra } = ui, M = ui.motor, H = ui.historial;
  const sel = e => e.actores.find(a => a.id === e.elegido) || e.actores[0], enMotor = e => { const s = sel(e); return s && M.actores().find(a => a.id === s.id); };
  const quienes = e => JSON.stringify(e.actores.map(a => [a.id, a.fuente, a.shiny, a.postura, a.anim, a.cara, a.base, a.baseT, a.pose, a.giro, a.escala, a.animado ? 0 : a.t]));
  const conTira = (id, d) => { const t = el('div', { class: 'tira' }); caja(id).append(...(d.antes ? [d.antes] : []), t, botonAjustar()); const x = tira(t, d); return { refresca: x.refresca, cierra: x.cierra, ajustes: d.ajustes }; };
  const grados = v => Math.round(v) + '°', porc = v => Math.round(v * 100) + ' %';

  // ---------------------------------------------------------------- pose
  let huesoSel = '';
  const bonitoHueso = b => Estudio.legible(b).replace(/\bl(eft)?\b/gi, 'izq.').replace(/\br(ight)?\b/gi, 'der.').replace(/\bhead\b/i, 'Cabeza').replace(/\bbody\b/i, 'Cuerpo').replace(/\btorso\b/i, 'Torso').replace(/\barm\b/i, 'brazo').replace(/\bleg\b/i, 'pierna').replace(/\bwing\b/i, 'ala').replace(/\btail\b/i, 'Cola').replace(/\bear\b/i, 'oreja').replace(/\bjaw\b/i, 'Mandíbula').replace(/^\S/, c => c.toUpperCase());
  ui.bonitoHueso = bonitoHueso; ui.eligeHueso = h => { huesoSel = h; ui.refrescaAjustes(); };
  apartado('pose', 'Pose', 'pose', conTira('pose', {
    items(e) { const a = enMotor(e); if (!a) return []; const c = Estudio.caras(a.skin); return [...Estudio.poses(a.skin), ...c.map((x, i) => Object.assign(x, { grupo: i === 0 }))]; },
    elegido(e) { const s = sel(e); return s ? [s.anim || (s.postura === 'battle' ? 'combate' : 'pie'), s.cara ? 'cara:' + s.cara : ''] : []; },
    clave: e => { const s = sel(e) || {}; return JSON.stringify([s.id, s.fuente, s.shiny, s.pose, s.base, s.baseT, s.cara, e.fondo, e.luz.estilo]); },
    con(e, i) { const s = sel(e); e.actores = [s]; s.x = s.z = s.giro = 0; if (i.cara) s.cara = i.cara; else Object.assign(s, { postura: i.postura, anim: i.anim, t: i.t }); },
    encuadre: i => i.cara ? { cabeza: true, giro: -15, frac: 0.7 } : null,
    elige(i) { H.cambia(e => { const s = sel(e); if (i.cara) { s.cara = s.cara === i.cara ? null : i.cara; return; } Object.assign(s, { postura: i.postura, anim: i.anim, t: i.t, animado: i.bucle }); reencuadra(e); }, (i.cara ? 'cara: ' : 'pose: ') + i.nombre); },
    ajustes(e) {
      const s = sel(e), a = enMotor(e); if (!s || !a) return []; const clips = Object.keys(a.skin.anim.animations), corto = n => Estudio.legible(n.split('.').slice(1).join(' ')), L = s.anim ? M.duracion(s.id, s.anim) : 3;
      const pon = f => (x, v) => f(sel(x), v), hs = a.huesos, h = hs.includes(huesoSel) ? huesoSel : '', eje = (k, nombre, i) => ({ t: 'desliza', id: k, nombre, min: -180, max: 180, paso: 1, ver: grados, lee: x => ((sel(x).pose || {})[h] || [0, 0, 0])[i], pon: pon((y, v) => { const p = y.pose[h] || [0, 0, 0]; p[i] = v; if (p.some(Boolean)) y.pose[h] = p; else delete y.pose[h]; }) });
      return [
        { t: 'titulo', nombre: 'Animación' },
        { t: 'lista', id: 'anim', nombre: 'Cuál', opciones: [['', s.postura === 'battle' ? 'La de combate' : 'La de estar de pie'], ...clips.map(c => [c, corto(c)])], lee: x => sel(x).anim || '', pon: (x, v) => { sel(x).anim = v || null; reencuadra(x); } },
        { t: 'desliza', id: 'fotograma', nombre: 'Momento', min: 0, max: Math.max(0.1, +L.toFixed(2)), paso: 0.01, ver: v => v.toFixed(2) + ' s', lee: x => { const y = sel(x); return y.animado ? M.tiempo(y.id) % Math.max(0.1, L) : y.t; }, pon: pon((y, v) => { y.t = v; y.animado = false; }) },
        { t: 'marca', id: 'animado', nombre: 'En movimiento', lee: x => sel(x).animado, pon: pon((y, v) => { if (!v) y.t = +M.tiempo(y.id).toFixed(3); y.animado = v; }) },
        ...(Object.keys(a.skin.particulas).length ? [{ t: 'marca', id: 'particulas', nombre: 'Partículas', lee: x => sel(x).particulas !== false, pon: pon((y, v) => { y.particulas = v; }) }] : []),
        { t: 'titulo', nombre: 'Mezclar otra por debajo' },
        { t: 'lista', id: 'base', nombre: 'Se nota en lo que la otra no mueve', opciones: [['', 'Ninguna'], ...clips.map(c => [c, corto(c)])], lee: x => sel(x).base || '', pon: pon((y, v) => { y.base = v || null; y.baseT = v ? +(M.duracion(y.id, v) / 2).toFixed(2) : 0; }) },
        ...(s.base ? [{ t: 'desliza', id: 'baseT', nombre: 'Momento de la mezcla', min: 0, max: Math.max(0.1, M.duracion(s.id, s.base)), paso: 0.01, ver: v => v.toFixed(2) + ' s', lee: x => sel(x).baseT, pon: pon((y, v) => { y.baseT = v; }) }] : []),
        { t: 'titulo', nombre: 'Girar una parte' },
        { t: 'lista', id: 'hueso', nombre: 'Parte del cuerpo', opciones: [['', 'Elige una'], ...hs.map(b => [b, ((s.pose || {})[b] ? '• ' : '') + bonitoHueso(b)])], lee: () => h, local: v => { huesoSel = v; ui.refrescaAjustes(); } },
        ...(h ? [eje('giroX', 'Arriba y abajo', 0), eje('giroY', 'A los lados', 1), eje('giroZ', 'Ladear', 2)] : []),
        { t: 'boton', id: 'quitaPose', nombre: 'Quitar todo lo girado', apagado: !Object.keys(s.pose || {}).length, hace: () => H.cambia(x => { sel(x).pose = {}; }, 'quitar lo girado') },
      ];
    },
  }));

  // ---------------------------------------------------------------- luz
  const estiloDe = e => Estudio.LUCES.find(l => l.id === e.luz.estilo) || Estudio.LUCES[0], una = (e, k) => Object.assign({}, estiloDe(e)[k], e.luz[k]);
  const toca = (k, p) => (e, v) => { e.luz[k] = Object.assign({}, e.luz[k], { [p]: v }); }, suelta = (id, nombre, min, max, d, ver = porc) => ({ t: 'desliza', id, nombre, min, max, paso: 0.01, ver, lee: e => e.luz[id] != null ? e.luz[id] : typeof d === 'function' ? d(e) : d, pon: (e, v) => { e.luz[id] = v; } });
  const angulos = d => { const r = Math.hypot(...d) || 1; return [Math.atan2(d[0], -d[2]) * 180 / Math.PI, Math.asin(d[1] / r) * 180 / Math.PI]; }, deAngulos = (g, a) => { const G = g * Math.PI / 180, A = a * Math.PI / 180; return [Math.sin(G) * Math.cos(A), Math.sin(A), -Math.cos(G) * Math.cos(A)].map(x => +x.toFixed(4)); };
  const luzYcolor = (k, nombre, max) => [{ t: 'desliza', id: k + 'I', nombre, min: 0, max, paso: 0.01, ver: v => v.toFixed(2), lee: e => una(e, k).i, pon: toca(k, 'i') }, { t: 'color', id: k + 'Color', nombre: 'Color', lee: e => una(e, k).color, pon: toca(k, 'color') }];
  apartado('luz', 'Luz', 'luz', conTira('luz', {
    items: () => Estudio.LUCES, elegido: e => e.luz.estilo, clave: e => quienes(e) + JSON.stringify([e.fondo, e.camara && [e.camara.giro, e.camara.elev]]),
    con(e, i) { e.luz = { estilo: i.id }; }, elige: i => H.cambia(e => { e.luz = { estilo: i.id }; }, 'luz ' + i.nombre),
    ajustes: () => [
      { t: 'titulo', nombre: 'En general' }, suelta('expo', 'Claridad', 0.3, 2, 1), { t: 'desliza', id: 'calidez', nombre: 'Fría o cálida', min: -1, max: 1, paso: 0.02, ver: v => (v > 0 ? '+' : '') + Math.round(v * 100), lee: e => e.luz.calidez || 0, pon: (e, v) => { e.luz.calidez = v; } }, suelta('brillo', 'Resplandor de lo que brilla', 0, 2, 0.6),
      { t: 'titulo', nombre: 'Sol' }, ...luzYcolor('sol', 'Fuerza', 3),
      { t: 'desliza', id: 'solGiro', nombre: 'Alrededor', min: -180, max: 180, paso: 1, ver: grados, lee: e => angulos(una(e, 'sol').dir)[0], pon: (e, v) => toca('sol', 'dir')(e, deAngulos(v, angulos(una(e, 'sol').dir)[1])) },
      { t: 'desliza', id: 'solAltura', nombre: 'Altura', min: -10, max: 89, paso: 1, ver: grados, lee: e => angulos(una(e, 'sol').dir)[1], pon: (e, v) => toca('sol', 'dir')(e, deAngulos(angulos(una(e, 'sol').dir)[0], v)) },
      { t: 'titulo', nombre: 'Sombras' }, suelta('sombra', 'En el suelo', 0, 1, e => estiloDe(e).sombra), suelta('suavidad', 'Suavidad', 0, 3, 1), { t: 'marca', id: 'propia', nombre: 'El Pokémon se da sombra a sí mismo', lee: e => e.luz.propia !== false && estiloDe(e).propia, pon: (e, v) => { e.luz.propia = v; } },
      { t: 'titulo', nombre: 'Relleno' }, ...luzYcolor('relleno', 'Fuerza', 2), { t: 'titulo', nombre: 'Contraluz' }, ...luzYcolor('contra', 'Fuerza', 3),
      { t: 'titulo', nombre: 'Ambiente' }, { t: 'desliza', id: 'cieloI', nombre: 'Fuerza', min: 0, max: 2, paso: 0.01, ver: v => v.toFixed(2), lee: e => una(e, 'cielo').i, pon: toca('cielo', 'i') }, { t: 'color', id: 'cieloColor', nombre: 'Color', lee: e => una(e, 'cielo').arriba, pon: toca('cielo', 'arriba') },
      { t: 'marca', id: 'sigue', nombre: 'Las luces acompañan a la cámara', lee: e => e.luz.fija == null, pon: (e, v) => { if (v) delete e.luz.fija; else e.luz.fija = e.camara ? e.camara.giro : 0; } },
      { t: 'boton', id: 'luzAlOrigen', nombre: 'Volver a como venía', hace: () => H.cambia(e => { e.luz = { estilo: e.luz.estilo }; }, 'luz como venía') },
    ],
  }));

  // ---------------------------------------------------------------- fondo («Mis fondos» es la biblioteca de siempre)
  let mios = [], bd = null;
  const abreBD = () => bd || (bd = new Promise((r, j) => { const q = indexedDB.open('cs-photo', 1); q.onupgradeneeded = () => { if (!q.result.objectStoreNames.contains('bg')) q.result.createObjectStore('bg', { keyPath: 'id' }); }; q.onsuccess = () => r(q.result); q.onerror = () => j(q.error); }));
  const enBD = async (modo, f) => { const t = (await abreBD()).transaction('bg', modo), q = f(t.objectStore('bg')); return new Promise((r, j) => { t.oncomplete = () => r(q && q.result); t.onerror = () => j(t.error); }); };
  async function leeMios() { try { mios = (await enBD('readonly', s => s.getAll())).filter(x => x.blob).map(x => ({ id: 'mio:' + x.id, clave: x.id, nombre: String(x.name || 'Mi fondo').replace(/\.[a-z]+$/i, ''), blob: x.blob })); } catch (e) { mios = []; } ui.refrescaApartado('fondo'); }
  const urls = new Map(), urlDe = m => { if (!urls.has(m.id)) urls.set(m.id, URL.createObjectURL(m.blob)); return urls.get(m.id); };
  async function subeFondo(f) {
    if (!f) return; const m = { id: 'mio:' + Date.now(), clave: String(Date.now()), nombre: f.name.replace(/\.[a-z]+$/i, ''), blob: f };
    try { await createImageBitmap(f); } catch (e) { ui.avisa('Esa imagen no se puede abrir.', { mal: true }); return; }
    mios.push(m); H.cambia(e => { e.fondo = { tipo: 'imagen', url: urlDe(m), mio: m.id }; }, 'fondo: ' + m.nombre); try { await enBD('readwrite', s => s.put({ id: m.clave, name: f.name, blob: f, thumb: '' })); } catch (e) { ui.avisa('El fondo se ve, pero no se ha podido guardar para otro día.', { mal: true }); }
  }
  // las imágenes de «Mis fondos» viven dentro de la app: aquí se sacan a una carpeta, para guardarlas o llevarlas a otro sitio
  async function sacaMios() {
    let dir; try { dir = await Estudio.invoca('pick_folder', { start: '' }); } catch (x) { ui.avisa('No se pudo abrir el selector de carpetas: ' + x.message, { mal: true }); return; } if (!dir) return;
    const b64 = b => new Promise((r, j) => { const l = new FileReader(); l.onload = () => r(String(l.result).split(',')[1]); l.onerror = () => j(l.error); l.readAsDataURL(b); }), mal = []; let n = 0;
    for (const m of mios) { n++; const ext = { 'image/jpeg': 'jpg', 'image/webp': 'webp', 'image/gif': 'gif' }[m.blob.type] || 'png', limpio = m.nombre.replace(/[\\/:*?"<>|\u0000-\u001f]+/g, ' ').trim().slice(0, 80) || 'fondo';
      try { await Estudio.invoca('save_files', { dir, files: [{ name: 'fondo_' + String(n).padStart(2, '0') + '_' + limpio + '.' + ext, base64: await b64(m.blob) }] }); } catch (x) { mal.push(m.nombre + ': ' + x.message); } }
    if (mal.length) ui.avisa('No se han podido guardar ' + mal.length + ' de ' + mios.length + ' fondos. ' + mal[0], { mal: true }); else ui.avisa(mios.length === 1 ? 'Guardado 1 fondo en la carpeta.' : 'Guardados ' + mios.length + ' fondos en la carpeta.');
  }
  const sube = (id, f) => { const i = el('input', { type: 'file', id, accept: 'image/png,image/jpeg,image/webp', hidden: true }); i.onchange = () => { f(i.files[0]); i.value = ''; }; document.body.append(i); return i; }, inFondo = sube('sube-fondo', subeFondo);
  apartado('fondo', 'Fondo', 'fondo', Object.assign(conTira('fondo', {
    items: () => [...Estudio.FONDOS, ...mios, { id: 'nuevo', nombre: 'Tu imagen', ico: 'imagen', foto: false }],
    elegido: e => e.fondo.mio || (Estudio.FONDOS.find(f => f.fondo.tipo === e.fondo.tipo && f.fondo.color === e.fondo.color) || {}).id || (Estudio.FONDOS.find(f => f.id === e.fondo.de) || {}).id,
    clave: e => quienes(e) + JSON.stringify([e.luz, mios.length]), con(e, i) { e.fondo = i.blob ? { tipo: 'imagen', url: urlDe(i) } : Estudio.copia(i.fondo); },
    elige(i) { if (i.id === 'nuevo') { inFondo.click(); return; } H.cambia(e => { e.fondo = i.blob ? { tipo: 'imagen', url: urlDe(i), mio: i.id } : Object.assign({ de: i.id }, Estudio.copia(i.fondo)); }, 'fondo: ' + i.nombre); },
    ajustes(e) {
      const f = e.fondo, img = f.tipo === 'imagen' || f.tipo === 'pano', dos = f.tipo === 'degradado' || f.tipo === 'foco';
      return [{ t: 'titulo', nombre: 'Fondo' },
        ...(img ? [{ t: 'marca', id: 'pano', nombre: 'Es una foto de 360°: que envuelva la escena', lee: x => x.fondo.tipo === 'pano', pon: (x, v) => { x.fondo.tipo = v ? 'pano' : 'imagen'; } }, { t: 'boton', id: 'olvida', nombre: 'Quitar de «Mis fondos»', apagado: !f.mio, hace: async () => { const m = mios.find(x => x.id === f.mio); if (!m) return; mios = mios.filter(x => x !== m); H.cambia(x => { x.fondo = { tipo: 'auto' }; }, 'quitar fondo'); try { await enBD('readwrite', s => s.delete(m.clave)); } catch (x) {} } }]
          : [{ t: 'lista', id: 'tipoFondo', nombre: 'Cómo es', opciones: [['liso', 'Liso'], ['degradado', 'Degradado, de arriba a abajo'], ['foco', 'Foco en el centro'], ['transparente', 'Sin fondo']], lee: x => x.fondo.tipo === 'auto' ? 'liso' : x.fondo.tipo, pon: (x, v) => { x.fondo = { tipo: v, color: x.fondo.color || M.colorAuto(), color2: x.fondo.color2 || '#101218' }; } },
            ...(f.tipo === 'transparente' ? [] : [{ t: 'color', id: 'color', nombre: dos ? (f.tipo === 'foco' ? 'Centro' : 'Arriba') : 'Color', lee: x => x.fondo.color || M.colorAuto(), pon: (x, v) => { if (x.fondo.tipo === 'auto') x.fondo.tipo = 'liso'; x.fondo.color = v; } }]),
            ...(dos ? [{ t: 'color', id: 'color2', nombre: f.tipo === 'foco' ? 'Bordes' : 'Abajo', lee: x => x.fondo.color2 || '#101218', pon: (x, v) => { x.fondo.color2 = v; } }] : [])]),
        { t: 'boton', id: 'aJuego', nombre: 'Volver al que va a juego', apagado: f.tipo === 'auto', hace: () => H.cambia(x => { x.fondo = { tipo: 'auto' }; }, 'fondo a juego') },
        ...(mios.length ? [{ t: 'boton', id: 'sacaMios', nombre: 'Guardar «Mis fondos» en una carpeta', hace: sacaMios }] : [])];
    },
  }), { abre: leeMios }));

  // ---------------------------------------------------------------- cámara
  const formas = el('div', { class: 'formas', role: 'group', 'aria-label': 'Forma de la foto' }, ...Estudio.FORMAS.map(([n, f]) => { const i = el('i'); i.style.aspectRatio = f || 1.5; if (!f) i.className = 'libre'; return el('button', { 'data-forma': n, onclick: () => H.cambia(e => { e.forma = f; reencuadra(e); }, 'forma ' + n) }, i, n); }));
  const mano = f => (e, v) => { f(e.camara, v); delete e.camara.auto; delete e.camara.pide; }, cam = e => e.camara || {};
  const tCam = conTira('camara', {
    antes: formas, items: e => { const s = sel(e); return Estudio.VISTAS.filter(v => !v.cabeza || (s && M.cabeza(s.id))); },
    elegido: e => { const c = cam(e), v = Estudio.VISTAS.find(x => c.auto && Math.abs(x.giro - c.giro) < 0.5 && Math.abs(x.elev - c.elev) < 0.5 && !!x.cabeza === !!c.cabeza); return v ? v.id : ''; },
    clave: e => quienes(e) + JSON.stringify([e.luz, e.fondo, e.elegido]), con() {}, encuadre: i => ({ giro: i.giro, elev: i.elev, cabeza: i.cabeza, frac: i.frac || 0.84 }),
    elige: i => H.cambia(e => { e.camara = Object.assign({}, e.camara, { giro: i.giro, elev: i.elev, frac: i.frac, cabeza: i.cabeza, auto: true, pide: true }); }, 'vista: ' + i.nombre),
    ajustes: () => [
      { t: 'titulo', nombre: 'Cámara' },
      { t: 'desliza', id: 'camGiro', nombre: 'Alrededor', min: -180, max: 180, paso: 1, ver: grados, lee: e => ((cam(e).giro + 180) % 360 + 360) % 360 - 180, pon: mano((c, v) => { c.giro = v; }) },
      { t: 'desliza', id: 'camElev', nombre: 'Altura', min: -40, max: 89, paso: 1, ver: grados, lee: e => cam(e).elev, pon: mano((c, v) => { c.elev = v; }) },
      { t: 'desliza', id: 'camDist', nombre: 'Distancia', min: 2, max: 9, paso: 0.01, ver: () => '', lee: e => Math.log(cam(e).dist || 100), pon: mano((c, v) => { c.dist = Math.exp(v); }) },
      // al cambiar la lente, la cámara se acerca o se aleja para que el Pokémon siga midiendo lo mismo
      { t: 'desliza', id: 'lente', nombre: 'Profundidad', min: 3, max: 80, paso: 1, ver: v => v <= 4 ? 'plana' : grados(v), lee: e => cam(e).fov, pon: mano((c, v) => { const T = x => Math.tan(x * Math.PI / 360); c.dist *= T(c.fov) / T(v); c.fov = v; }) },
      { t: 'boton', id: 'encuadra', nombre: 'Encuadrar', hace: () => ui.encuadra() },
      { t: 'titulo', nombre: 'Con el ratón' }, { t: 'titulo', nombre: 'Arrastra el fondo para girar, usa la rueda para acercar y el botón derecho para desplazar.' },
    ],
  });
  apartado('camara', 'Cámara', 'camara', Object.assign({}, tCam, { refresca() { tCam.refresca(); for (const b of formas.children) b.setAttribute('aria-pressed', String((Estudio.FORMAS.find(f => f[0] === b.dataset.forma) || [])[1] === H.estado.forma)); } }));
  ui.encuadra = id => H.cambia(e => { const c = e.camara || { giro: -32, elev: 6, fov: 32 }; e.camara = Object.assign({}, c, { auto: true, pide: true, cabeza: false, frac: undefined }); if (id != null) e.elegido = id; }, 'encuadrar');

  // ---------------------------------------------------------------- texto y logo
  const cText = caja('texto'), inLogo = sube('sube-logo', async f => { if (!f) return; try { await createImageBitmap(f); } catch (e) { ui.avisa('Esa imagen no se puede abrir.', { mal: true }); return; } const url = URL.createObjectURL(f); H.cambia(e => { e.logo = { url, x: 0.88, y: 0.1, tam: 0.16, op: 1 }; }, 'poner logo'); });
  cText.append(el('div', { class: 'cols' })); const enTexto = (id, d) => Object.assign({ id, lee: e => e.texto[id], pon: (e, v) => { e.texto[id] = v; } }, d), enLogo = (id, d) => Object.assign({ lee: e => e.logo && e.logo[id], pon: (e, v) => { if (e.logo) e.logo[id] = v; } }, d);
  apartado('texto', 'Texto', 'texto', { refresca() {
    const e = H.estado;
    controles(cText.firstChild, [enTexto('titulo', { t: 'texto', nombre: 'Título', pista: 'Nombre, diseño…' }), enTexto('sub', { t: 'texto', nombre: 'Debajo', pista: 'Autor, detalle…' }),
      enTexto('letra', { t: 'lista', nombre: 'Letra', opciones: Estudio.LETRAS.map(l => [l[0], l[1]]) }), enTexto('tam', { t: 'desliza', nombre: 'Tamaño del texto', min: 0.3, max: 2.5, paso: 0.01, ver: porc }), enTexto('color', { t: 'color', nombre: 'Color del texto' }),
      { t: 'boton', id: 'ponLogo', nombre: e.logo ? 'Cambiar el logo' : 'Poner un logo', hace: () => inLogo.click() },
      ...(e.logo ? [enLogo('tam', { t: 'desliza', id: 'logoTam', nombre: 'Tamaño del logo', min: 0.04, max: 0.6, paso: 0.01, ver: porc }), enLogo('op', { t: 'desliza', id: 'logoOp', nombre: 'Opacidad', min: 0.1, max: 1, paso: 0.01, ver: porc }), { t: 'boton', id: 'quitaLogo', nombre: 'Quitar el logo', hace: () => H.cambia(x => { x.logo = null; }, 'quitar logo') }] : []),
      { t: 'titulo', nombre: 'El texto y el logo se arrastran sobre la foto.' }]);   // (siempre puesto: si apareciera al escribir, se reharían las cajas)
  } });

  // ---------------------------------------------------------------- ajustes del Pokémon
  const enActor = (id, nombre, k, min, max, paso, ver) => ({ t: 'desliza', id, nombre, min, max, paso, ver, lee: e => (sel(e) || {})[k] || 0, pon: (e, v) => { const s = sel(e); if (s) s[k] = v; } });
  ui.pon('pokemon', { ajustes: e => sel(e) ? [{ t: 'titulo', nombre: ui.enteroDe(sel(e).fuente) }, enActor('giro', 'Girar', 'giro', -180, 180, 1, grados), enActor('escala', 'Tamaño', 'escala', 0.2, 3, 0.01, porc), enActor('altura', 'Altura', 'y', -40, 80, 0.5, v => String(v)), enActor('posX', 'De lado a lado', 'x', -120, 120, 0.5, v => String(v)), enActor('posZ', 'Cerca o lejos', 'z', -120, 120, 0.5, v => String(v)),
    { t: 'boton', id: 'colocaBien', nombre: 'Volver a su sitio', hace: () => H.cambia(x => { const s = sel(x), [a, b] = s.sitio || [0, 0]; Object.assign(s, { x: a, y: 0, z: b, giro: 0, escala: 1 }); }, 'volver a su sitio') }] : [] });
})();
