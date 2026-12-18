// ============================================================================
// GUARDAR — foto, GIF, vídeo, galería de ángulos y sesión completa. Sale lo que se ve, al tamaño elegido, y si algo falla se dice.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, ui = Estudio.ui, M = ui.motor, H = ui.historial, { el } = ui, $ = id => document.getElementById(id);
  Estudio.TAMAÑOS = [['vista', 'Como lo ves', null], ['discord', 'Discord', [1600, 900]], ['kofi', 'Ko-fi', [1200, 1200]], ['movil', 'Móvil', [1080, 1920]], ['fondo', 'Fondo de pantalla', [3840, 2160]]];
  const CUALES = [['foto', 'Foto'], ['gif', 'GIF'], ['video', 'Vídeo'], ['galeria', 'Ángulos'], ['sesion', 'Sesión completa']];
  const LIMITES = [['kofi', 'Ko-fi: menos de 4 MB', 480, 3.9e6], ['discord', 'Discord: menos de 10 MB', 600, 9.6e6], ['libre', 'Sin límite', 720, 0]];
  const op = { que: 'foto', tam: 'vista', formato: 'png', mov: 'vuelta', limite: 'kofi', escala: 2, segundos: 5, fuera: new Set() };
  let señal = null, lado = 0;
  const limpio = s => String(s).normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_|_$/g, '') || 'foto';
  const nombre = () => { const e = H.estado, a = e.actores.find(x => x.id === e.elegido) || e.actores[0]; return a ? limpio(ui.enteroDe(a.fuente)) : 'foto'; };
  const aB64 = b => new Promise((r, j) => { const l = new FileReader(); l.onload = () => r(String(l.result).split(',')[1]); l.onerror = () => j(l.error); l.readAsDataURL(b); }), blobDe = (c, tipo, q) => new Promise((r, j) => c.toBlob(b => b ? r(b) : j(new Error('no se pudo preparar la imagen')), tipo, q));
  const avance = (v, txt) => { const b = $('salida').querySelector('.avance'); if (b) { b.firstChild.style.width = Math.round(v * 100) + '%'; b.lastChild.textContent = txt || Math.round(v * 100) + ' %'; } };
  const cancelada = () => { if (señal && señal.cancelada) throw new Error('cancelado'); };

  // la imagen final en un lienzo: lo que pinta el motor, con el texto y el logo encima
  async function lienzo(o) { const e = Estudio.copia(H.estado), im = await M.captura(o), c = document.createElement('canvas'); c.width = im.width; c.height = im.height; const g = c.getContext('2d'); g.putImageData(im, 0, 0); if (!o.sinTexto) { await Estudio.rotulo.espera(e); Estudio.rotulo.pinta(g, c.width, c.height, e); } return c; }
  const medida = () => { const t = Estudio.TAMAÑOS.find(x => x[0] === op.tam)[2]; if (t) return t; return deVista(op.escala); };
  const deVista = k => { const l = $('lienzo'), w = l.clientWidth, h = l.clientHeight, q = Math.min(k, 8192 / Math.max(w, h)); return [Math.round(w * q), Math.round(h * q)]; };
  // si la forma de la foto ya no es la del tamaño elegido (la cambiaste, o deshiciste), manda lo que se ve
  const revisa = () => { const t = Estudio.TAMAÑOS.find(x => x[0] === op.tam)[2]; if (t && Math.abs((H.estado.forma || 0) - t[0] / t[1]) > 0.005) op.tam = 'vista'; };
  async function guarda(blob, archivo) { cancelada(); const r = await Estudio.invoca('save_export', { name: archivo, b64: await aB64(blob) }); if (r) hecho('Guardado: ' + r.split(/[\\/]/).pop(), r.replace(/[\\/][^\\/]*$/, '')); return r; }
  function hecho(txt, carpeta) { ui.guardada(); ui.avisa(txt, { accion: 'Abrir carpeta', hace: () => Estudio.invoca('open_folder', { path: carpeta }).catch(x => ui.avisa('No se pudo abrir la carpeta: ' + x.message, { mal: true })) }); }

  // ---------------------------------------------------------------- movimiento
  const tamMovil = mayor => { const l = $('lienzo'), f = H.estado.forma || l.clientWidth / l.clientHeight; return (f >= 1 ? [mayor, mayor / f] : [mayor * f, mayor]).map(x => 2 * Math.round(x / 2)); };
  const huecoGif = () => H.estado.fondo.tipo === 'transparente';
  function duracion(anima) {   // ciclos enteros de la animación, para que el bucle no dé un salto; un ataque suelto, lo que dure
    const e = H.estado, vale = x => x.animado || (anima && x.anim), a = e.actores.find(x => x.id === e.elegido && vale(x)) || e.actores.find(vale); let L = 0; if (a) { const s = M.actores().find(x => x.id === a.id), p = a.anim ? [a.anim] : (Estudio.Skin.postura(s.skin, a.postura) || { clips: [] }).clips; L = Math.max(0, ...p.map(c => M.duracion(a.id, c))); }
    return L > 0.2 ? Math.max(L, Math.min(12, Math.round(op.segundos / L) * L)) : op.segundos;
  }
  async function graba([w, h], fps, muestras, extra, cada) {   // gira, se mece o solo anima; con el encuadre que cabe en toda la vuelta
    const vuelta = extra.mov === 'vuelta', vaiven = extra.mov === 'vaiven' ? 14 : 0, anima = extra.mov === 'nada', cam = M.estado.camara, seg = extra.segundos || duracion(anima), sinF = !!extra.hueco;
    if (vuelta && cam.auto) M.ponCamara(Object.assign(M.encuadreVuelta({ giro: cam.giro, elev: cam.elev, fov: cam.fov, forma: w / h }), { auto: true }));
    const e = Estudio.copia(H.estado), c = document.createElement('canvas'); c.width = w; c.height = h; const g = c.getContext('2d', { willReadFrequently: true }), rot = !extra.sinTexto && (e.texto.titulo || e.texto.sub || e.logo); if (rot) await Estudio.rotulo.espera(e);
    try { await M.graba({ ancho: w, alto: h, segundos: seg, fps, muestras, vuelta, vaiven, anima, opaco: !sinF, transparente: sinF, marca: !!extra.marca && !sinF, señal, progreso: v => avance(v * (extra.parte || 1)) }, async (im, i, n) => { if (rot && sinF) { g.clearRect(0, 0, w, h); g.putImageData(im, 0, 0); Estudio.rotulo.pinta(g, w, h, e); im = g.getImageData(0, 0, w, h); } else if (rot) { const o = new Uint8ClampedArray(im.data); g.putImageData(im, 0, 0); Estudio.rotulo.pinta(g, w, h, e); const q = g.getImageData(0, 0, w, h).data; for (let k = 0; k < o.length; k += 4) if (Math.abs(q[k] - o[k]) + Math.abs(q[k + 1] - o[k + 1]) + Math.abs(q[k + 2] - o[k + 2]) > 6) { o[k] = q[k]; o[k + 1] = q[k + 1]; o[k + 2] = q[k + 2]; o[k + 3] = 255; } im = new ImageData(o, w, h); } await cada(im, i, n); }); }
    finally { M.ponCamara(cam); }
  }
  async function gif(o) { const l = LIMITES.find(x => x[0] === op.limite), wh = o.lado || tamMovil(l[2]), hueco = huecoGif(), G = Estudio.Gif(wh, 25, { hueco, señal }); await graba(wh, 25, 6, Object.assign({ marca: true, parte: 0.7, hueco }, o), im => G.añade(im.data)); cancelada(); avance(0.75, 'Comprimiendo'); return G.saca(l[3]); }
  async function video() {   // primero los fotogramas, sin prisa; luego se graban a su ritmo exacto
    const wh = tamMovil(1280), fps = 30, fs = []; await graba(wh, fps, 6, { mov: op.mov, parte: 0.6 }, async im => { const c = new OffscreenCanvas(im.width, im.height); c.getContext('2d').putImageData(im, 0, 0); fs.push(await c.convertToBlob({ type: 'image/webp', quality: 0.95 })); });
    const c = document.createElement('canvas'); [c.width, c.height] = wh; const g = c.getContext('2d'), st = c.captureStream(0), pista = st.getVideoTracks()[0], tipo = ['video/webm;codecs=vp9', 'video/webm;codecs=vp8', 'video/webm'].find(t => MediaRecorder.isTypeSupported(t)), R = new MediaRecorder(st, { mimeType: tipo, videoBitsPerSecond: 14e6 }), ps = []; R.ondataavailable = e => { if (e.data.size) ps.push(e.data); };
    const listos = fs.map(() => null), trae = i => listos[i] || (listos[i] = createImageBitmap(fs[i])); for (let i = 0; i < Math.min(12, fs.length); i++) await trae(i); const fin = new Promise((r, j) => { R.onstop = r; R.onerror = e => j(e.error || new Error('no se pudo grabar el vídeo')); });
    g.drawImage(await trae(0), 0, 0); R.start(); const t0 = performance.now();
    try { for (let i = 0; i < fs.length; i++) { cancelada(); if (i + 12 < fs.length) trae(i + 12); const b = await trae(i); while (performance.now() - t0 < i * 1000 / fps) await new Promise(r => setTimeout(r, 1)); g.drawImage(b, 0, 0); pista.requestFrame(); b.close(); avance(0.6 + 0.4 * i / fs.length, 'Grabando'); } await new Promise(r => setTimeout(r, 1000 / fps)); } finally { R.stop(); await fin; pista.stop(); }
    return new Blob(ps, { type: 'video/webm' });
  }
  async function galeria() { const L = 640, vs = ['tres', 'frente', 'lado', 'espalda', 'arriba', 'abajo'].map(i => Estudio.VISTAS.find(v => v.id === i)), c = document.createElement('canvas'); c.width = L * 3; c.height = L * 2; const g = c.getContext('2d'); for (let i = 0; i < 6; i++) { cancelada(); const e = Estudio.copia(H.estado); e.camara = null; const im = new Image(); im.src = await M.miniatura(e, L, { señal, muestras: 24, encuadre: { giro: vs[i].giro, elev: vs[i].elev, frac: 0.8 } }); await im.decode(); g.drawImage(im, i % 3 * L, Math.floor(i / 3) * L); avance((i + 1) / 6); } Estudio.rotulo.pinta(g, c.width, c.height, H.estado); return blobDe(c, 'image/png'); }

  // ---------------------------------------------------------------- sesión completa: lo que vende una skin, solo lo que el Pokémon tiene
  function tomas() {
    const e = H.estado, a = e.actores.find(x => x.id === e.elegido) || e.actores[0], m = a && M.actores().find(x => x.id === a.id); if (!m) return []; const ps = Estudio.poses(m.skin, true), P = n => ps.find(p => p.nombre === n), T = [], cab = M.cabeza(a.id);
    const pon = (n, p, mas) => { if (p) T.push(Object.assign({ n, p, enc: { giro: -32, elev: 6, frac: 0.86 } }, mas)); }, pie = ps[0], cb = P('Combate') || pie, at = P('Ataque');
    pon('Portada', pie); pon('Combate', P('Combate'), { enc: { giro: -35, elev: 4, frac: 0.86 } }); pon('Ataque', at, { enc: { giro: -35, elev: 2, frac: 0.84 } }); pon('De espaldas', pie, { enc: { giro: 150, elev: 8, frac: 0.84 } }); if (cab) pon('Cabeza', pie, { enc: { cabeza: true, giro: -15, elev: 4, frac: 0.64 } }); if (m.skin.texturaShiny) pon('Shiny', pie, { shiny: true });
    pon('Vuelta', pie, { gif: 'vuelta' }); if (P('Combate')) pon('Combate en movimiento', cb, { gif: 'vaiven' }); for (const n of ['Ataque', 'Ataque especial', 'Estado']) pon(n + ' en movimiento', P(n), { gif: 'nada' }); pon('Grito', P('Grito'), { gif: 'nada', enc: cab ? { cabeza: true, giro: -15, elev: 4, frac: 0.5 } : undefined });
    return T.map((t, i) => Object.assign(t, { archivo: String(i + 1).padStart(2, '0') + '_' + limpio(t.n) + (t.gif ? '.gif' : '.png') }));
  }
  async function sesion() {
    const ts = tomas().filter(t => !op.fuera.has(t.n)); if (!ts.length) { ui.avisa('Elige al menos una toma.'); return; } const dir = await Estudio.invoca('pick_folder', { start: '' }); if (!dir) return; const base = nombre(); let van = 0;
    try { for (const t of ts) { cancelada(); avance(van / ts.length, t.n); const e = Estudio.copia(H.estado), a = e.actores.find(x => x.id === e.elegido) || e.actores[0]; Object.assign(a, { x: 0, y: 0, z: 0, giro: 0, postura: t.p.postura, anim: t.p.anim, t: t.gif ? 0 : t.p.t, animado: !!t.gif, shiny: t.shiny || a.shiny }); e.actores = [a]; e.elegido = a.id; e.camara = null; e.forma = null; await M.pon(e); M.ponCamara(Object.assign({ auto: true }, M.calculaEncuadre(Object.assign({ forma: 1 }, t.enc))));
        let b; if (t.gif) { const L = t.p.anim ? M.duracion(a.id, t.p.anim) : 0; b = await gif({ mov: t.gif, lado: [480, 480], sinTexto: true, segundos: t.gif === 'vuelta' ? 6 : L > 0.2 ? L : 4 }); } else b = await blobDe(await lienzo({ ancho: 1200, alto: 1200, señal, sinTexto: true, opaco: H.estado.fondo.tipo !== 'transparente' }), 'image/png');
        cancelada(); await Estudio.invoca('save_files', { dir, files: [{ name: base + '_' + t.archivo, base64: await aB64(b) }] }); van++; }
      hecho(`Guardadas las ${van} tomas en ${dir.split(/[\\/]/).pop()}`, dir);
    } catch (x) { if (van && x.message !== 'cancelado') throw new Error(`se guardaron ${van} de ${ts.length}, y ahí falló: ${x.message}`); if (van) ui.avisa(`Parado. Se han guardado ${van} de ${ts.length}.`, { accion: 'Abrir carpeta', hace: () => Estudio.invoca('open_folder', { path: dir }) }); else throw x; }
    finally { await M.pon(Estudio.copia(H.estado)); }
  }

  async function hazlo() {
    if (señal) return; revisa(); await ui.alDia(); if (señal) return; señal = { cancelada: false }; ui.bloquea(true); pinta(); avance(0);
    try {
      if (op.que === 'foto') { const [ancho, alto] = medida(), jpg = op.formato === 'jpg', c = await lienzo({ ancho, alto, señal, opaco: jpg, progreso: avance }); await guarda(await blobDe(c, jpg ? 'image/jpeg' : 'image/png', 0.95), nombre() + (jpg ? '.jpg' : '.png')); }
      else if (op.que === 'gif') await guarda(await gif({ mov: op.mov }), nombre() + '.gif'); else if (op.que === 'video') await guarda(await video(), nombre() + '.webm'); else if (op.que === 'galeria') await guarda(await galeria(), nombre() + '_angulos.png'); else await sesion();
    } catch (x) { if (x.message !== 'cancelado') ui.avisa('No se ha guardado: ' + x.message, { mal: true }); }
    finally { señal = null; ui.bloquea(false); M.invalida(); pinta(); }
  }

  // ---------------------------------------------------------------- la columna «Guardar»
  const grupo = (titulo, hijos, clase) => el('div', { class: 'opciones ' + (clase || ''), role: 'group', 'aria-label': titulo }, ...hijos), opcion = (at, on, f, ...h) => el('button', Object.assign({ 'aria-pressed': String(on), onclick: f, disabled: !!señal }, at), ...h), pon = (k, v) => () => { op[k] = v; pinta(); };
  function pinta() {
    const S = $('salida'); if (S.hidden) return; if (!señal) revisa(); const f = [op.que, op.tam, op.escala, op.formato, op.mov, op.limite, op.segundos, !!señal, op.que === 'sesion' ? tomas().map(t => t.n + op.fuera.has(t.n)) : '', $('lienzo').clientWidth, $('lienzo').clientHeight, H.estado.fondo.tipo].join(); if (S._firma === f) return; S._firma = f; const foco = document.activeElement && S.contains(document.activeElement) ? document.activeElement.id : '', que = op.que, mueve = que === 'gif' || que === 'video';
    const formaIco = r => { const i = el('i'); i.style.aspectRatio = r; return i; }, [vw, vh] = medida();
    S.replaceChildren(el('h2', {}, 'Guardar'), grupo('Qué', CUALES.map(([id, n]) => opcion({ 'data-que': id }, que === id, pon('que', id), n)), 'que'),
      ...(que === 'foto' ? [el('h3', {}, 'Tamaño'), grupo('Tamaño', Estudio.TAMAÑOS.map(([id, n, t]) => opcion({ 'data-tam': id }, op.tam === id, () => { op.tam = id; if (t) H.cambia(e => { e.forma = t[0] / t[1]; ui.reencuadra(e); }, 'forma para ' + n); pinta(); }, formaIco(t ? t[0] / t[1] : vw / vh), el('b', {}, n), el('small', {}, t ? t.join(' × ') : deVista(op.escala).join(' × ')))), 'tams'), ...(op.tam === 'vista' ? [grupo('Resolución', [1, 2, 4, 8].map(k => opcion({ 'data-escala': k, title: k + ' veces lo que ves en pantalla' }, op.escala === k, pon('escala', k), '×' + k)), 'cuatro')] : []), grupo('Formato', [['png', 'PNG'], ['jpg', 'JPG, pesa menos']].map(([id, n]) => opcion({ 'data-formato': id }, op.formato === id, pon('formato', id), n)), 'dos'), ...(H.estado.fondo.tipo === 'transparente' ? [el('p', {}, op.formato === 'jpg' ? 'Un JPG no puede ir sin fondo: saldrá con el color a juego.' : 'Saldrá con el fondo transparente.')] : [])] : []),
      ...(mueve ? [el('h3', {}, 'Movimiento'), grupo('Movimiento', [['vuelta', 'Una vuelta'], ['vaiven', 'Se mece'], ['nada', 'Solo su animación']].map(([id, n]) => opcion({ 'data-mov': id }, op.mov === id, pon('mov', id), n)), 'lista'), el('label', { class: 'campo' }, el('span', {}, 'Duración', el('output', {}, op.segundos + ' s')), el('input', { type: 'range', min: 2, max: 12, step: 1, value: op.segundos, disabled: !!señal, oninput: ev => { op.segundos = +ev.target.value; ev.target.previousSibling.lastChild.textContent = op.segundos + ' s'; } })), ...(que === 'gif' ? [el('h3', {}, 'Para'), grupo('Para', LIMITES.map(([id, n]) => opcion({ 'data-limite': id }, op.limite === id, pon('limite', id), n)), 'lista')] : []), ...(H.estado.fondo.tipo === 'transparente' ? [el('p', {}, que === 'gif' ? 'Saldrá sin fondo y sin la sombra del suelo: un GIF no tiene medias transparencias.' : 'Un vídeo no puede ir sin fondo: saldrá con el color a juego.')] : [])] : []),
      ...(que === 'galeria' ? [el('p', {}, 'Seis ángulos en una sola imagen, con tu luz y tu fondo.')] : []),
      ...(que === 'sesion' ? [el('p', {}, 'Fotos y GIF de presentación, con tu luz y tu fondo. Quita las que no quieras.'), el('div', { class: 'tomas' }, ...tomas().map(t => el('label', { class: 'toma marca' }, el('input', { type: 'checkbox', checked: !op.fuera.has(t.n), disabled: !!señal, onchange: ev => { if (ev.target.checked) op.fuera.delete(t.n); else op.fuera.add(t.n); S._firma = null; } }), t.n, t.gif ? el('small', {}, 'GIF') : null)))] : []),
      ...(señal ? [el('div', { class: 'avance' }, el('i'), el('span'))] : []), el('button', { class: 'principal', id: 'hazlo', hidden: !!señal, onclick: hazlo }, que === 'sesion' ? 'Elegir carpeta y hacerlas' : 'Guardar ' + { foto: 'la foto', gif: 'el GIF', video: 'el vídeo', galeria: 'los ángulos' }[que]), el('button', { class: 'llano', id: 'para', hidden: !señal, onclick: () => { if (señal) { señal.cancelada = true; avance(0, 'Parando'); } } }, 'Cancelar'));
    if (señal) $('para').focus(); else if (foco) { const x = $(foco); if (x && !x.hidden) x.focus(); else $('hazlo').focus(); }
  }
  Estudio.guardar = { pinta, opciones: op, get ocupado() { return !!señal; }, imagen: async o => { const c = await lienzo(Object.assign({ muestras: 8 }, o)); return c.getContext('2d').getImageData(0, 0, c.width, c.height); } };
})();
