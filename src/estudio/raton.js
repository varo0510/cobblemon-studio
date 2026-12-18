// ============================================================================
// RATÓN Y TECLADO sobre la foto: el fondo gira la cámara, un Pokémon se mueve por el suelo, el texto y el logo se colocan.
// Mientras se arrastra se ve en vivo; al soltar queda apuntado como UN paso.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, ui = Estudio.ui, M = ui.motor, H = ui.historial, L = document.getElementById('lienzo'), DEG = Math.PI / 180;
  const pos = e => { const r = L.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top, r.width, r.height]; }, lim = (v, a, b) => Math.min(b, Math.max(a, v));
  const mia = c => { const x = Object.assign({}, c); delete x.auto; delete x.pide; return x; };
  const ponCam = (c, etiqueta, junta) => H.cambia(e => { e.camara = mia(c); }, etiqueta, { junta });
  const rotuloEn = (x, y, w, h) => { const c = ui.rotulos(), en = r => r && x / w >= r.x - 0.01 && x / w <= r.x + r.w + 0.01 && y / h >= r.y - 0.015 && y / h <= r.y + r.h + 0.015; return en(c.logo) ? 'logo' : en(c.titulo) ? 'texto' : null; };
  let d = null;   // lo que se arrastra
  L.addEventListener('pointerdown', ev => {
    if (d || H.cerrado || !H.estado.camara) return; const [x, y, w, h] = pos(ev), c = H.estado.camara; L.setPointerCapture(ev.pointerId);
    d = { x, y, w, h, c: Estudio.copia(c), movido: false, que: 'gira' };
    if (ev.button === 1 || ev.button === 2 || ev.shiftKey) d.que = 'desplaza';
    else { const r = rotuloEn(x, y, w, h); if (r) { const o = H.estado[r]; Object.assign(d, { que: r, ox: o.x, oy: o.y }); }
      else { const t = M.toca(x, y), mano = t && ui.manos.agarra(t); if (mano) Object.assign(d, { que: 'parte', mano }); else if (t) { const a = H.estado.actores.find(q => q.id === t.actor); Object.assign(d, { que: 'pokemon', id: t.actor, ax: a.x, az: a.z, u: 2 * Math.tan(c.fov * DEG / 2) * M.camara.position.distanceTo(t.punto) / h }); } } }
  });
  L.addEventListener('pointermove', ev => {
    const [x, y, w, h] = pos(ev);
    if (!d) { const r = rotuloEn(x, y, w, h), t = r ? null : M.toca(x, y), gira = !r && ui.manos.sobre(t); L.style.cursor = !H.estado.actores.length ? '' : r || (t && !gira) ? 'move' : 'grab'; return; }
    const dx = x - d.x, dy = y - d.y; if (!d.movido && Math.hypot(dx, dy) < 4) return; d.movido = true; L.style.cursor = 'grabbing'; const c = d.c, g = c.giro * DEG;
    if (d.que === 'gira') { d.n = Object.assign({}, c, { giro: c.giro + dx * 0.35, elev: lim(c.elev + dy * 0.3, -40, 89) }); M.ponCamara(Estudio.copia(d.n)); }
    else if (d.que === 'desplaza') { const u = 2 * Math.tan(c.fov * DEG / 2) * c.dist / h, E = c.elev * DEG, der = [-Math.cos(g), 0, -Math.sin(g)], arr = [-Math.sin(g) * Math.sin(E), Math.cos(E), Math.cos(g) * Math.sin(E)]; d.n = Object.assign({}, c, { centro: c.centro.map((v, i) => v - der[i] * dx * u + arr[i] * dy * u) }); M.ponCamara(Estudio.copia(d.n)); }
    else if (d.que === 'parte') d.mano.mueve(dx, dy);
    else if (d.que === 'pokemon') { const f = dy * d.u * 2; d.n = { x: +(d.ax - Math.cos(g) * dx * d.u + Math.sin(g) * f).toFixed(2), z: +(d.az - Math.sin(g) * dx * d.u - Math.cos(g) * f).toFixed(2) }; M.mueve(d.id, d.n); }   // (arrastrar hacia abajo lo trae hacia la cámara)
    else { const k = d.que; H.cambia(e => { e[k].x = lim(d.ox + dx / w, 0, 1); e[k].y = lim(d.oy + dy / h, 0, 1); }, 'mover ' + (k === 'logo' ? 'el logo' : 'el texto'), { junta: 'mueve-' + k }); }
  });
  const acaba = () => {
    const q = d; d = null; if (!q) return; H.suelta();
    if (!q.movido) { if (q.que === 'pokemon' && H.estado.elegido !== q.id) { H.anota(e => { e.elegido = q.id; }); ui.refresca(); } return; }
    if (q.que === 'parte') q.mano.acaba(); else if (q.que === 'gira') ponCam(q.n, 'girar la cámara'); else if (q.que === 'desplaza') ponCam(q.n, 'desplazar la cámara');
    else if (q.que === 'pokemon') H.cambia(e => { Object.assign(e.actores.find(a => a.id === q.id), q.n); e.elegido = q.id; }, 'mover un Pokémon');
  };
  L.addEventListener('pointerup', acaba); L.addEventListener('pointercancel', acaba); L.addEventListener('pointerleave', () => { if (!d) ui.manos.fuera(); }); L.addEventListener('contextmenu', e => e.preventDefault());
  L.addEventListener('wheel', ev => { ev.preventDefault(); const c = H.estado.camara; if (!c || H.cerrado) return; ponCam(Object.assign({}, c, { dist: c.dist * Math.exp(lim(ev.deltaY, -400, 400) * 0.001) }), 'acercar', 'rueda'); }, { passive: false });
  L.addEventListener('dblclick', ev => { if (H.cerrado) return; const [x, y] = pos(ev), t = M.toca(x, y); ui.encuadra(t ? t.actor : null); });
  const escribiendo = () => { const a = document.activeElement; return a && (a.tagName === 'SELECT' || a.tagName === 'INPUT' && !/^(range|checkbox|color)$/.test(a.type)); };
  addEventListener('keydown', ev => {
    if (H.cerrado || ev.ctrlKey || ev.metaKey || ev.altKey || escribiendo()) return; const k = ev.key, c = H.estado.camara, en = document.activeElement && document.activeElement.tagName, enBoton = en === 'BUTTON' || en === 'INPUT';
    if (k === 'Escape') { if (['salida', 'ajustes', 'escenas'].some(i => !document.getElementById(i).hidden)) ui.alLado(null); else if (ui.abierto()) ui.abre(ui.abierto()); return; }
    if (k === 'Delete' && H.estado.actores.length && !(document.activeElement && document.activeElement.closest('#escenas'))) { const id = H.estado.elegido; H.cambia(e => { e.actores = e.actores.filter(a => a.id !== id); e.elegido = e.actores.length ? e.actores[0].id : null; ui.reencuadra(e); }, 'quitar'); return; }
    if (k === ' ' && !enBoton) { ev.preventDefault(); ui.reproduce(); return; } if (!c || en === 'INPUT') return;   // (con un botón pulsado, las flechas siguen girando; en un deslizador, lo mueven a él)
    if (k.toLowerCase() === 'f') { ui.encuadra(); return; }
    const p = { ArrowLeft: ['giro', 5], ArrowRight: ['giro', -5], ArrowUp: ['elev', 4], ArrowDown: ['elev', -4] }[k], z = { '+': 0.92, '-': 1.08 }[k];
    if (p) { ev.preventDefault(); ponCam(Object.assign({}, c, { [p[0]]: p[0] === 'elev' ? lim(c.elev + p[1], -40, 89) : c.giro + p[1] }), 'girar la cámara', 'flechas'); } else if (z) ponCam(Object.assign({}, c, { dist: c.dist * z }), 'acercar', 'rueda');
  });
})();
