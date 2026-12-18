// ============================================================================
// RÓTULO — el título, el subtítulo y el logo. El mismo dibujo sirve para la vista y para la foto: todo va en proporción al
// alto de la imagen, así que cae en el mismo sitio a cualquier tamaño.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio, imagenes = new Map();
  function imagen(url, alCargar) { let i = imagenes.get(url); if (!i) { i = new Image(); i.onload = () => { i.lista = true; if (i.avisa) i.avisa(); }; i.src = url; imagenes.set(url, i); } if (!i.lista && alCargar) i.avisa = alCargar; return i.lista ? i : null; }
  const papel = document.createElement('canvas').getContext('2d');
  function lineas(g, w, h, t) {   // cada línea con su letra, y lo que ocupa; si no cabe a lo ancho, se encoge
    const L = Estudio.LETRAS.find(l => l[0] === t.letra) || Estudio.LETRAS[0], ls = [[t.titulo, 0.1], [t.sub, 0.045]].filter(x => x[0] && x[0].trim()); let k = t.tam || 1;
    const pon = () => ls.map(([s, n], i) => { const px = h * n * k; g.font = `${i || n < 0.1 ? 400 : L[2]} ${px}px ${L[3]}`; const m = g.measureText(s); return { s, font: g.font, px, w: m.width, sube: m.actualBoundingBoxAscent, baja: m.actualBoundingBoxDescent }; });
    let r = pon(); const mx = Math.max(0, ...r.map(x => x.w)); if (mx > w * 0.94) { k *= w * 0.94 / mx; r = pon(); } return r;
  }
  Estudio.rotulo = {
    // cajas en proporción a la foto (0…1): {titulo:{x,y,w,h}, logo:{x,y,w,h}}
    mide(w, h, e) {
      const out = {}, t = e.texto || {}, ls = lineas(papel, w, h, t);
      if (ls.length) { const aire = ls.length > 1 ? ls[1].px * 0.55 : 0, al = ls.reduce((s, l) => s + l.sube + l.baja, 0) + aire, an = Math.max(...ls.map(l => l.w)); out.titulo = { x: t.x - an / w / 2, y: t.y - al / h / 2, w: an / w, h: al / h }; }
      const l = e.logo, i = l && imagen(l.url); if (i) { const an = l.tam * Math.min(w, h * 1.4), al = an * i.naturalHeight / i.naturalWidth; out.logo = { x: l.x - an / w / 2, y: l.y - al / h / 2, w: an / w, h: al / h }; }
      return out;
    },
    pinta(g, w, h, e, alCargar) {
      const c = Estudio.rotulo.mide(w, h, e), t = e.texto || {}; g.save();
      if (e.logo) { const i = imagen(e.logo.url, alCargar); if (i && c.logo) { g.globalAlpha = e.logo.op; g.imageSmoothingQuality = 'high'; g.drawImage(i, c.logo.x * w, c.logo.y * h, c.logo.w * w, c.logo.h * h); g.globalAlpha = 1; } }
      if (c.titulo) { const ls = lineas(g, w, h, t); let y = c.titulo.y * h; g.textAlign = 'center'; g.textBaseline = 'alphabetic'; g.fillStyle = t.color || '#ffffff'; g.shadowColor = 'rgba(0,0,0,.45)'; g.shadowBlur = h * 0.012; g.shadowOffsetY = h * 0.002;
        ls.forEach((l, i) => { g.font = l.font; g.fillText(l.s, t.x * w, y + l.sube); y += l.sube + l.baja + (i ? 0 : (ls[1] ? ls[1].px * 0.55 : 0)); }); }
      g.restore();
    },
    espera: e => e.logo ? new Promise(r => { if (imagen(e.logo.url, r)) r(); }) : Promise.resolve(),
  };
})();
