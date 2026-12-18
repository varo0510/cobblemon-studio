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
  let mia = null; const borradas = new Set();   // `mia`: la fecha de lo último que esta ventana leyó o escribió de la escena abierta
  async function escribe() {
    const v = vez, e = Estudio.copia(H.estado), yo = id || (id = 'e' + Date.now() + Math.floor(Math.random() * 1e3)), blobs = [], archivos = {};
    for (const u of [e.fondo.url, e.logo && e.logo.url]) if (u && u.startsWith('blob:') && !blobs.some(b => b.url === u)) blobs.push({ url: u, blob: await (await fetch(u)).blob() });
    for (const a of e.actores) if (a.fuente.tipo === 'archivo') archivos[a.fuente.clave] = await Estudio.archivos[a.fuente.clave];
    let mini = null; try { mini = await M.miniatura(Estudio.copia(e), 240); } catch (x) {}
    const r = { id: yo, nombre, auto: deQuien(e), fecha: Date.now(), estado: e, blobs, archivos, mini }, t = (await abreBD()).transaction('escenas', 'readwrite'), s = t.objectStore('escenas'); let doble = false;
    // se mira y se escribe de una vez: si otra ventana la ha cambiado mientras tanto, se guardan las dos
    await new Promise((bien, mal) => { t.oncomplete = bien; t.onerror = t.onabort = () => mal(t.error || new Error('no se pudo escribir')); const g = s.get(yo);
      g.onsuccess = () => { try { if (borradas.has(yo)) return; if (g.result && mia != null && g.result.fecha !== mia) { doble = true; r.id = 'e' + Date.now() + 'b'; r.nombre = (nombre || r.auto) + ' (esta ventana)'; } s.put(r); } catch (x) { mal(x); try { t.abort(); } catch (y) {} } }; });
    if (borradas.has(yo)) return; id = r.id; nombre = r.nombre; mia = r.fecha; apunta(id); quejado = false;
    if (doble) ui.avisa('Esta escena también se ha cambiado en otra ventana: se han guardado las dos.');
    if (v === vez) { pendiente = false; avisaFuera(); } if (!$('escenas').hidden) pinta();
  }
  // devuelve si ha quedado todo escrito. Una escritura cada vez; si mientras tanto hay más cambios, otra detrás
  function ya() {
    clearTimeout(reloj); if (escribiendo) return escribiendo.then(ya); if (!pendiente) return Promise.resolve(true); if (H.cerrado) { reloj = setTimeout(ya, 800); return Promise.resolve(false); }
    escribiendo = escribe().then(() => true, x => { if (!quejado) ui.avisa('La escena no se ha podido guardar sola: ' + (x && x.message || x), { mal: true }); quejado = true; reloj = setTimeout(ya, 15000); return false; }).then(b => { escribiendo = null; return b; });
    return escribiendo.then(b => b && pendiente ? ya() : b);
  }
  H.on(que => { if (que === 'carga') return; vez++; pendiente = true; clearTimeout(reloj); reloj = setTimeout(ya, 900); avisaFuera(); });
  window.csFrameDirty = () => pendiente;

  // ---------------------------------------------------------------- cambiar de escena: el ÚNICO camino, para abrir, crear y recuperar
  // Primero se trae todo lo de la nueva; luego se espera a que la de ahora esté escrita (con lo que hayas cambiado entretanto) y a
  // que no se esté guardando ninguna foto; y solo entonces se cambia, de golpe. Si pides otra por el camino, gana la última.
  let turno = 0;
  async function cambiaA(trae) {
    const yo = ++turno, tarda = setTimeout(() => { if (yo === turno) ui.espera('Abriendo la escena'); }, 150);
    try {
      ui.olvidaPeticion(); const n = await trae(); let pierde = false;
      for (;;) { if (yo !== turno) return false; if (H.cerrado) { await new Promise(r => setTimeout(r, 120)); continue; } if (escribiendo) { await escribiendo; continue; }
        if (!pendiente || pierde) break; if (await ya() || H.cerrado || yo !== turno) continue; if (!confirm('Esta escena no se ha podido guardar.\n¿Cambiar a la otra y perder lo último que has hecho?')) return false; pierde = true; }
      ui.olvidaPeticion(); clearTimeout(reloj); id = n.id; nombre = n.nombre || null; mia = n.fecha != null ? n.fecha : null; pendiente = false; quejado = false; if (id) apunta(id); H.carga(n.estado); avisaFuera(); await ui.alDia(); return true;
    } finally { clearTimeout(tarda); if (yo === turno) ui.espera(''); pinta(); }
  }
  const quedate = () => { turno++; ui.espera(''); };   // pulsar la que ya está abierta cancela la que venía de camino
  const abre = i => cambiaA(async () => {
    const r = await en('readonly', s => s.get(i)); if (!r) throw new Error('Esa escena ya no está.');
    let txt = JSON.stringify(r.estado); for (const b of r.blobs || []) txt = txt.split(b.url).join(URL.createObjectURL(b.blob)); const e = Object.assign(Estudio.estadoVacio(), JSON.parse(txt)); for (const c in r.archivos || {}) Estudio.archivos[c] = r.archivos[c];
    await Promise.all(e.actores.map(a => { if (a.fuente.raiz) Estudio.Skin.olvida(a.fuente); return Estudio.Skin.abre(a.fuente, a.shiny).catch(x => { throw new Error(ui.enteroDe(a.fuente) + ': ' + x.message); }); }));
    return { id: i, nombre: r.nombre, fecha: r.fecha, estado: e };
  });
  const conAviso = f => async (...a) => { try { await f(...a); } catch (x) { ui.avisa('No se pudo abrir la escena. ' + x.message, { mal: true }); } };
  async function nueva() { if (await cambiaA(async () => ({ id: null, estado: Estudio.estadoVacio() }))) await ui.primero(); pinta(); }
  async function borra(i) {
    const abierta = i === id; if (abierta) await ya(); const r = await en('readonly', s => s.get(i)); if (!r) { pinta(); return; }
    borradas.add(i); if (abierta) { clearTimeout(reloj); if (escribiendo) await escribiendo; pendiente = false; id = null; } await en('readwrite', s => s.delete(i));
    if (abierta) { apunta(null); let van = false; for (const q of await todas()) { try { van = await abre(q.id); break; } catch (x) {} } if (!van && !id) await nueva(); } pinta();
    ui.avisa('Escena borrada.', { accion: 'Deshacer', hace: conAviso(async () => { borradas.delete(i); await en('readwrite', s => s.put(r)); if (abierta) await abre(i); pinta(); }) });
  }
  const todas = async () => (await en('readonly', s => s.getAll())).sort((a, b) => b.fecha - a.fecha);

  // ---------------------------------------------------------------- «Mis escenas»
  const cuando = f => { const d = new Date(f), h = new Date(), dia = x => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime(), n = Math.round((dia(h) - dia(d)) / 864e5); return (n === 0 ? 'Hoy' : n === 1 ? 'Ayer' : d.toLocaleDateString('es', { day: 'numeric', month: 'short' })) + ', ' + d.toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' }); };
  // (con el botón del ratón pulsado no se rehace la lista: el clic caería en una fila que ya no existe)
  let pulsado = false, espera = false; $('escenas').addEventListener('pointerdown', () => { pulsado = true; }, true); for (const n of ['pointerup', 'pointercancel']) addEventListener(n, () => { if (pulsado) { pulsado = false; if (espera) { espera = false; setTimeout(pinta, 30); } } }, true);
  async function pinta() {
    const S = $('escenas'); if (S.hidden || editando) return; if (pulsado) { espera = true; return; } try { lista = await todas(); } catch (x) { S.replaceChildren(el('h2', {}, 'Mis escenas'), el('p', {}, 'No se pueden leer: ' + (x.message || x))); return; } if (editando) return; if (pulsado) { espera = true; return; }
    const boton = (hace, ico, txt, f) => el('button', { 'data-hace': hace, title: txt, 'aria-label': txt, onclick: f }, icono(ico)), suNombre = r => r.nombre || r.auto;
    S.replaceChildren(el('h2', {}, 'Mis escenas'), el('p', {}, 'Se guardan solas mientras trabajas.'), el('button', { class: 'llano', 'data-hace': 'nueva', onclick: conAviso(nueva) }, 'Escena nueva'),
      ...lista.map(r => el('div', { class: 'escenita' + (r.id === id ? ' on' : '') }, el('button', { class: 'abre', 'aria-current': r.id === id ? 'true' : null, onclick: conAviso(() => r.id === id ? quedate() : abre(r.id)) }, r.mini ? el('img', { src: r.mini, alt: '' }) : el('span', { class: 'sinfoto' }), el('b', {}, suNombre(r)), el('small', {}, cuando(r.fecha))),
        el('span', { class: 'hace' }, boton('nombra', 'texto', 'Cambiar el nombre', ev => renombra(r, ev.currentTarget.closest('.escenita'))), boton('copia', 'duplica', 'Duplicar', async () => { await ya(); const o = await en('readonly', s => s.get(r.id)); await en('readwrite', s => s.put(Object.assign({}, o, { id: 'e' + Date.now(), nombre: suNombre(o) + ' (copia)', fecha: Date.now() }))); pinta(); }), boton('borra', 'quita', 'Borrar', () => borra(r.id))))));
    if (!lista.length) S.append(el('p', {}, 'Aún no hay ninguna: aparecerá aquí en cuanto cambies algo.'));
  }
  function renombra(r, caja) {
    const b = caja.querySelector('b'), i = el('input', { type: 'text', maxlength: 50, 'aria-label': 'Nombre de la escena' }); i.value = b.textContent; editando = r.id; b.parentElement.after(i); caja.classList.add('nombrando'); i.focus(); i.select(); let hecho = false;
    const fin = async vale => { if (hecho) return; hecho = true; const n = i.value.trim(); if (vale && n && n !== b.textContent) { if (r.id === id) { await ya(); nombre = n; } const o = await en('readonly', s => s.get(r.id)); if (o) await en('readwrite', s => s.put(Object.assign(o, { nombre: n }))); } editando = null; pinta(); };
    i.onblur = () => fin(true); i.onkeydown = ev => { if (ev.key === 'Enter') fin(true); else if (ev.key === 'Escape') { ev.stopPropagation(); fin(false); } };
  }
  $('nombre').onclick = () => ui.alLado($('escenas').hidden ? 'escenas' : null);
  Estudio.escenas = { pinta, ya,
    async sigue() { let i = null; try { i = localStorage.getItem(ULTIMA); } catch (e) {} if (!i) return false; try { return await abre(i); } catch (x) { ui.avisa('No se pudo abrir tu última escena. ' + x.message.replace(/\.$/, '') + '. Sigue guardada en «Mis escenas».', { mal: true }); return false; } } };
})();
