// ============================================================================
// ESCENAS — cada escena se guarda sola, con las imágenes y los modelos sueltos que use dentro. Pulsando el nombre de arriba
// se ven todas. Lo que no se pueda abrir (un pack que ya no está) se dice, y la escena se queda como estaba.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, ui = Estudio.ui, M = ui.motor, H = ui.historial, { el, icono } = ui, $ = id => document.getElementById(id), ULTIMA = 'cs_estudio_ultima';
  let id = null, nombre = null, pendiente = false, vez = 0, reloj = 0, escribiendo = null, quejado = false, lista = [], editando = null;

  // ---------------------------------------------------------------- almacén
  let bd = null; const abreBD = () => bd || (bd = new Promise((r, j) => { const q = indexedDB.open('cs-estudio', 1); q.onupgradeneeded = () => q.result.createObjectStore('escenas', { keyPath: 'id' }); q.onsuccess = () => r(q.result); q.onerror = () => { bd = null; j(q.error); }; }));
  const en = async (modo, f) => { const t = (await abreBD()).transaction('escenas', modo), q = f(t.objectStore('escenas')); return new Promise((r, j) => { t.oncomplete = () => r(q.result); t.onerror = t.onabort = () => j(t.error || new Error('no se pudo guardar')); }); };
  const apunta = i => { try { if (i) localStorage.setItem(ULTIMA, i); else localStorage.removeItem(ULTIMA); } catch (e) {} }, avisaFuera = () => { try { if (parent !== window && parent.csNoteDirty) parent.csNoteDirty(); } catch (e) {} };
  const deQuien = e => { const a = e.actores.find(x => x.id === e.elegido) || e.actores[0]; return a ? ui.enteroDe(a.fuente) : 'Escena vacía'; };

  // ---------------------------------------------------------------- guardarse sola
  async function escribe() {
    const v = vez, e = Estudio.copia(H.estado), yo = id || (id = 'e' + Date.now() + Math.floor(Math.random() * 1e3)), blobs = [], archivos = {};
    for (const u of [e.fondo.url, e.logo && e.logo.url]) if (u && u.startsWith('blob:') && !blobs.some(b => b.url === u)) blobs.push({ url: u, blob: await (await fetch(u)).blob() });
    for (const a of e.actores) if (a.fuente.tipo === 'archivo') archivos[a.fuente.clave] = await Estudio.archivos[a.fuente.clave];
    let mini = null; try { const x = Estudio.copia(e); mini = await M.miniatura(x, 240); } catch (x) {}
    if (yo !== id) return; await en('readwrite', s => s.put({ id: yo, nombre, auto: deQuien(e), fecha: Date.now(), estado: e, blobs, archivos, mini })); apunta(yo); quejado = false;
    if (v === vez) { pendiente = false; avisaFuera(); } if (!$('escenas').hidden) pinta();
  }
  function ya() {   // una escritura cada vez; si mientras tanto hay más cambios, otra detrás
    clearTimeout(reloj); if (!pendiente) return Promise.resolve(); if (escribiendo) return escribiendo.then(ya); if (H.cerrado) { reloj = setTimeout(ya, 800); return Promise.resolve(); }
    escribiendo = escribe().catch(x => { if (!quejado) ui.avisa('La escena no se ha podido guardar sola: ' + (x && x.message || x), { mal: true }); quejado = true; pendiente = true; reloj = setTimeout(ya, 15000); }).then(() => { escribiendo = null; }); return escribiendo;
  }
  H.on(que => { if (que === 'carga') return; vez++; pendiente = true; clearTimeout(reloj); reloj = setTimeout(ya, 900); avisaFuera(); });
  window.csFrameDirty = () => pendiente;

  // ---------------------------------------------------------------- abrir
  async function abre(i) {
    await ya(); const r = await en('readonly', s => s.get(i)); if (!r) throw new Error('esa escena ya no está');
    let txt = JSON.stringify(r.estado); for (const b of r.blobs || []) txt = txt.split(b.url).join(URL.createObjectURL(b.blob)); const e = Object.assign(Estudio.estadoVacio(), JSON.parse(txt)); for (const c in r.archivos || {}) Estudio.archivos[c] = r.archivos[c];
    await Promise.all(e.actores.map(a => { if (a.fuente.raiz) Estudio.Skin.olvida(a.fuente); return Estudio.Skin.abre(a.fuente, a.shiny).catch(x => { throw new Error(ui.enteroDe(a.fuente) + ': ' + x.message); }); }));   // (todo, antes de tocar lo que hay)
    id = i; nombre = r.nombre || null; pendiente = false; clearTimeout(reloj); apunta(i); H.carga(e); await ui.alDia(); avisaFuera(); pinta();
  }
  const conAviso = f => async (...a) => { try { await f(...a); } catch (x) { ui.avisa('No se pudo abrir la escena. ' + x.message, { mal: true }); } };
  async function nueva() { await ya(); id = null; nombre = null; pendiente = false; H.carga(Estudio.estadoVacio()); await ui.primero(); pinta(); }
  async function borra(r) {
    if (r.id === id) { clearTimeout(reloj); pendiente = false; if (escribiendo) await escribiendo; id = null; } await en('readwrite', s => s.delete(r.id)); const quedan = (await todas()).filter(x => x.id !== r.id);
    if (!id) { apunta(null); let van = false; for (const q of quedan) { try { await abre(q.id); van = true; break; } catch (x) {} } if (!van) await nueva(); } pinta();
    ui.avisa('Escena borrada.', { accion: 'Deshacer', hace: async () => { await en('readwrite', s => s.put(r)); pinta(); } });
  }
  const todas = async () => (await en('readonly', s => s.getAll())).sort((a, b) => b.fecha - a.fecha);

  // ---------------------------------------------------------------- «Mis escenas»
  const cuando = f => { const d = new Date(f), h = new Date(), dia = x => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime(), n = Math.round((dia(h) - dia(d)) / 864e5); return (n === 0 ? 'Hoy' : n === 1 ? 'Ayer' : d.toLocaleDateString('es', { day: 'numeric', month: 'short' })) + ', ' + d.toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' }); };
  async function pinta() {
    const S = $('escenas'); if (S.hidden || editando) return; try { lista = await todas(); } catch (x) { S.replaceChildren(el('h2', {}, 'Mis escenas'), el('p', {}, 'No se pueden leer: ' + (x.message || x))); return; } if (editando) return;
    const boton = (hace, ico, txt, f) => el('button', { 'data-hace': hace, title: txt, 'aria-label': txt, onclick: f }, icono(ico)), suNombre = r => r.nombre || r.auto;
    S.replaceChildren(el('h2', {}, 'Mis escenas'), el('p', {}, 'Se guardan solas mientras trabajas.'), el('button', { class: 'llano', 'data-hace': 'nueva', onclick: conAviso(nueva) }, 'Escena nueva'),
      ...lista.map(r => el('div', { class: 'escenita' + (r.id === id ? ' on' : '') }, el('button', { class: 'abre', 'aria-current': r.id === id ? 'true' : null, onclick: conAviso(() => r.id === id ? null : abre(r.id)) }, r.mini ? el('img', { src: r.mini, alt: '' }) : el('span', { class: 'sinfoto' }), el('b', {}, suNombre(r)), el('small', {}, cuando(r.fecha))),
        el('span', { class: 'hace' }, boton('nombra', 'texto', 'Cambiar el nombre', ev => renombra(r, ev.currentTarget.closest('.escenita'))), boton('copia', 'duplica', 'Duplicar', async () => { await ya(); const o = await en('readonly', s => s.get(r.id)); await en('readwrite', s => s.put(Object.assign({}, o, { id: 'e' + Date.now(), nombre: suNombre(o) + ' (copia)', fecha: Date.now() }))); pinta(); }), boton('borra', 'quita', 'Borrar', async () => borra(await en('readonly', s => s.get(r.id))))))));
    if (!lista.length) S.append(el('p', {}, 'Aún no hay ninguna: aparecerá aquí en cuanto cambies algo.'));
  }
  function renombra(r, caja) {
    const b = caja.querySelector('b'), i = el('input', { type: 'text', maxlength: 50, 'aria-label': 'Nombre de la escena' }); i.value = b.textContent; editando = r.id; b.parentElement.after(i); caja.classList.add('nombrando'); i.focus(); i.select(); let hecho = false;
    const fin = async vale => { if (hecho) return; hecho = true; const n = i.value.trim(); if (vale && n) { if (r.id === id) { await ya(); nombre = n; } const o = await en('readonly', s => s.get(r.id)); if (o) await en('readwrite', s => s.put(Object.assign(o, { nombre: n }))); } editando = null; pinta(); };
    i.onblur = () => fin(true); i.onkeydown = ev => { if (ev.key === 'Enter') fin(true); else if (ev.key === 'Escape') { ev.stopPropagation(); fin(false); } };
  }
  $('nombre').onclick = () => ui.alLado($('escenas').hidden ? 'escenas' : null);
  Estudio.escenas = { pinta, ya,
    async sigue() { let i = null; try { i = localStorage.getItem(ULTIMA); } catch (e) {} if (!i) return false; try { await abre(i); return true; } catch (x) { id = null; nombre = null; ui.avisa('No se pudo abrir tu última escena. ' + x.message + '. Sigue guardada en «Mis escenas».', { mal: true }); return false; } } };
})();
