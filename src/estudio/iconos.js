// ============================================================================
// ICONOS de las fichas: el Pokémon de cada una, retratado por el propio motor. Solo los que se están viendo, de uno en uno y
// en un lienzo aparte (la foto no se entera). Los de Cobblemon se guardan para la próxima vez; los de una carpeta se rehacen,
// porque la skin puede haber cambiado.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, ui = Estudio.ui, VER = 'v3|', LADO = 96, hechos = new Map(), quieren = new Set(), clave = f => VER + JSON.stringify(f), $ = id => document.getElementById(id);
  let motor = null, va = false, fallos = 0, descanso = 0, bd = null;
  const abreBD = () => bd || (bd = new Promise((r, j) => { const q = indexedDB.open('cs-iconos', 1); q.onupgradeneeded = () => q.result.createObjectStore('i'); q.onsuccess = () => r(q.result); q.onerror = () => j(q.error); }));
  const lee = async k => { try { const q = (await abreBD()).transaction('i').objectStore('i').get(k); return await new Promise(r => { q.onsuccess = () => r(q.result); q.onerror = () => r(null); }); } catch (e) { return null; } };
  const guarda = async (k, v) => { try { (await abreBD()).transaction('i', 'readwrite').objectStore('i').put(v, k); } catch (e) {} };
  const viste = (ficha, src) => { const c = ficha.querySelector('.retrato'); if (c && !c.querySelector('img')) { const i = new Image(); i.alt = ''; i.src = src; c.replaceChildren(i); } }, espera = ms => new Promise(r => setTimeout(r, ms));
  async function retrata(f) {
    if (!motor) { motor = Estudio.creaMotor(document.createElement('canvas')); motor.muestra(false); }
    return motor.miniatura({ v: 1, actores: [{ id: 1, fuente: f, escala: 1, t: 0.6, particulas: false }], elegido: 1, luz: { estilo: 'suave' }, fondo: { tipo: 'auto' }, camara: null }, LADO, { muestras: 6, encuadre: { masa: true } });
  }
  async function corre() {
    if (va) return; va = true;
    try {
      while (quieren.size) {
        await espera(quieren.size > 30 ? 60 : 0); if (ui.historial.cerrado || !$('espera').hidden || Date.now() < descanso) { await espera(250); continue; }   // (lo que el usuario ha pedido, primero)
        const ficha = [...quieren][0]; quieren.delete(ficha); if (!ficha || !ficha.isConnected) continue; const f = ficha._fuente, k = clave(f); let u = hechos.get(k) || (f.tipo === 'cobblemon' && await lee(k));
        if (!u) { try { u = await retrata(f); fallos = 0; if (f.tipo === 'cobblemon') guarda(k, u); } catch (e) { if (++fallos >= 3) { descanso = Date.now() + 30000; fallos = 0; } continue; } }   // (sin conexión: se deja descansar y se queda el número)
        hechos.set(k, u); if (ficha.isConnected) { viste(ficha, u); ojo.unobserve(ficha); }
      }
    } finally { va = false; }
  }
  const ojo = new IntersectionObserver(es => { for (const e of es) { if (e.isIntersecting) quieren.add(e.target); else quieren.delete(e.target); } corre(); }, { root: $('fichas'), rootMargin: '40px' });
  Estudio.iconos = { retrata,
    pon(ficha, fuente) { ficha._fuente = fuente; const u = hechos.get(clave(fuente)); if (u) viste(ficha, u); else ojo.observe(ficha); },
    limpia() { ojo.disconnect(); quieren.clear(); },
    olvida(raiz) { for (const k of [...hechos.keys()]) if (JSON.parse(k.slice(VER.length)).raiz === raiz) hechos.delete(k); },
  };
})();
