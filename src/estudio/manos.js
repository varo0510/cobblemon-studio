// ============================================================================
// MANOS — girar una parte del cuerpo tocándola (con Pose abierto) y colocar las luces arrastrándolas (con Luz abierto).
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, ui = Estudio.ui, M = ui.motor, H = ui.historial, { el, icono } = ui, $ = id => document.getElementById(id);

  // ---------------------------------------------------------------- partes del cuerpo
  let pieza = null, fija = false;   // {id, hueso}; `fija`: elegida con «Parte mayor», así que manda sobre lo que se toque dentro de ella
  const enPose = () => ui.abierto() === 'pose' && !H.cerrado, acento = () => ui.acento || '#ffffff';
  const actorDe = id => H.estado.actores.find(a => a.id === id), vale = p => p && actorDe(p.id) && M.actores().some(a => a.id === p.id && a.huesos.includes(p.hueso));
  function rotula(p) {
    $('pieza').hidden = ui.abierto() !== 'pose' || !H.estado.actores.length; if ($('pieza').hidden) return; const q = vale(p) ? p : vale(pieza) ? pieza : null, sube = q && M.padre(q.id, q.hueso);
    const f = JSON.stringify([q, q === pieza, sube, q && (actorDe(q.id).pose || {})[q.hueso]]); if ($('pieza')._firma === f) return; $('pieza')._firma = f;   // (sin rehacerlo si no cambia: al ir a pulsar un botón, se escaparía)
    $('pieza').replaceChildren(el('span', {}, q ? ui.bonitoHueso(q.hueso) : 'Arrastra una parte del cuerpo para girarla. Para mover al Pokémon entero, abre otro apartado'), ...(q && q === pieza ? [
      el('button', { 'data-hace': 'mayor', disabled: !sube, onclick: () => { elige({ id: q.id, hueso: sube }); fija = true; } }, 'Parte mayor'),
      el('button', { 'data-hace': 'comoEstaba', disabled: !(actorDe(q.id).pose || {})[q.hueso], onclick: () => H.cambia(e => { delete e.actores.find(a => a.id === q.id).pose[q.hueso]; }, 'dejar ' + ui.bonitoHueso(q.hueso).toLowerCase() + ' como estaba') }, 'Como estaba')] : []));
  }
  function elige(p) { pieza = p; fija = false; if (H.estado.elegido !== p.id) { H.anota(e => { e.elegido = p.id; }); ui.refresca(); } ui.eligeHueso(p.hueso); rotula(); }
  const tocada = t => { const h = M.huesoBueno(t.actor, t.hueso); return fija && vale(pieza) && pieza.id === t.actor && M.dentro(t.actor, h, pieza.hueso) ? pieza : { id: t.actor, hueso: h }; };
  ui.manos = {
    sobre(t) { if (!enPose() || !t || !t.hueso) { M.resalta(null); rotula(); return false; } const p = tocada(t); M.resalta(p.id, p.hueso, acento()); rotula(pieza && p.id === pieza.id && p.hueso === pieza.hueso ? pieza : p); return true; },
    // empieza a girar lo que hay bajo el ratón; null si ahí no toca girar nada
    agarra(t) { if (!enPose() || !t || !t.hueso) return null; const p = tocada(t), f = fija; elige(p); fija = f && p === pieza; const g = M.agarra(p.id, p.hueso); let o = null; M.resalta(p.id, p.hueso, acento());
      return { mueve(dx, dy) { o = g.gira(dx, dy); M.posaViva(p.id, p.hueso, o); }, acaba() { if (o) H.cambia(e => { const a = e.actores.find(x => x.id === p.id); a.pose = a.pose || {}; a.pose[p.hueso] = o; }, 'girar ' + ui.bonitoHueso(p.hueso).toLowerCase()); } }; },
    fuera() { M.resalta(null); rotula(); },
  };

  // ---------------------------------------------------------------- luces: en el centro vienen de la cámara; hacia el borde, de lado; más allá, por detrás
  const TOPE = 160 * Math.PI / 180, RADIO = 0.46, NOMBRES = { sol: 'Sol', contra: 'Contraluz' }, asas = {};
  const estilo = e => Estudio.LUCES.find(l => l.id === e.luz.estilo) || Estudio.LUCES[0], luz = (e, k) => Object.assign({}, estilo(e)[k], e.luz[k]);
  // las luces pueden estar sujetas a la cámara o a la escena (`fija`): se pasa de unos ejes a otros girando alrededor de la vertical
  const gira = ([x, y, z], g) => [x * Math.cos(g) - z * Math.sin(g), y, x * Math.sin(g) + z * Math.cos(g)], desfase = e => e.luz.fija == null || !e.camara ? 0 : (e.camara.giro - e.luz.fija) * Math.PI / 180;
  const aPantalla = d => { const n = Math.hypot(...d) || 1, [x, y, z] = d.map(v => v / n), t = Math.min(TOPE, Math.acos(Math.max(-1, Math.min(1, -z)))), f = Math.atan2(y, x), r = Math.sqrt(t / TOPE) * RADIO; return [Math.cos(f) * r, -Math.sin(f) * r]; };   // (la raíz los aparta del centro: no tapan la cara)
  const aDireccion = (x, y) => { const t = Math.min(TOPE, (Math.hypot(x, y) / RADIO) ** 2 * TOPE), f = Math.atan2(-y, x); return [Math.sin(t) * Math.cos(f), Math.sin(t) * Math.sin(f), -Math.cos(t)].map(v => +v.toFixed(4)); };
  function coloca() {
    const z = $('luces'), e = H.estado, l = $('lienzo'); z.hidden = ui.abierto() !== 'luz' || !e.actores.length; if (z.hidden) return; Object.assign(z.style, { left: l.offsetLeft + 'px', top: l.offsetTop + 'px', width: l.offsetWidth + 'px', height: l.offsetHeight + 'px' }); const m = Math.min(l.offsetWidth, l.offsetHeight);
    for (const k in asas) { const q = luz(e, k), b = asas[k]; b.hidden = !(q.i > 0); if (b.hidden) continue; const d = gira(q.dir, desfase(e)), [x, y] = aPantalla(d); b.style.left = l.offsetWidth / 2 + x * m + 'px'; b.style.top = l.offsetHeight / 2 + y * m + 'px'; b.style.setProperty('--luz', q.color); b.classList.toggle('detras', d[2] > 0); }
  }
  const pon = (k, x, y, junta) => H.cambia(e => { e.luz[k] = Object.assign({}, e.luz[k], { dir: gira(aDireccion(x, y), -desfase(e)) }); }, 'mover ' + (k === 'sol' ? 'el sol' : 'el contraluz'), { junta });
  for (const k in NOMBRES) {
    const b = asas[k] = el('button', { class: 'asa', 'data-luz': k, title: NOMBRES[k] + ': arrástralo', 'aria-label': NOMBRES[k] + '. Se mueve con las flechas' }, icono('luz'), el('span', {}, NOMBRES[k])); $('luces').append(b); let d = null;
    b.onpointerdown = ev => { if (H.cerrado || ev.button) return; b.setPointerCapture(ev.pointerId); const l = $('lienzo').getBoundingClientRect(); d = { cx: l.left + l.width / 2, cy: l.top + l.height / 2, m: Math.min(l.width, l.height), dx: ev.clientX - b.getBoundingClientRect().left - b.offsetWidth / 2, dy: ev.clientY - b.getBoundingClientRect().top - b.offsetHeight / 2 }; };
    b.onpointermove = ev => { if (d) pon(k, (ev.clientX - d.dx - d.cx) / d.m, (ev.clientY - d.dy - d.cy) / d.m, 'asa-' + k); };
    b.onpointerup = b.onpointercancel = () => { if (d) { d = null; H.suelta(); } };
    b.onkeydown = ev => { const p = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[ev.key]; if (!p) return; ev.preventDefault(); ev.stopPropagation(); const [x, y] = aPantalla(gira(luz(H.estado, k).dir, desfase(H.estado))); pon(k, x + p[0] * 0.02, y + p[1] * 0.02, 'asa-' + k); };
  }
  const todo = () => { if (ui.abierto() !== 'pose') M.resalta(null); if (pieza && !vale(pieza)) { pieza = null; fija = false; } rotula(); coloca(); };
  H.on(coloca); ui.alRefrescar.push(todo); ui.alColocar.push(coloca);
})();
