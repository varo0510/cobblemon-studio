// ============================================================================
// GIF y PNG — paleta por fotograma, solo lo que cambia, y más pequeño si pasa del límite.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio = window.Estudio || {};
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  // `lado`: un número (cuadrado) o [ancho, alto]
  const wh = l => Array.isArray(l) ? l : [l, l];
  Estudio.png = function (rgba, lado) {
    const [w, h] = wh(lado), c = document.createElement('canvas'); c.width = w; c.height = h; c.getContext('2d').putImageData(new ImageData(rgba, w, h), 0, 0);
    return new Promise(ok => c.toBlob(ok, 'image/png'));
  };
  Estudio.pngOpaco = function (rgba, lado) { for (let i = 3; i < rgba.length; i += 4) rgba[i] = 255; return Estudio.png(rgba, lado);
  };
  // GIF: cada fotograma se guarda en PNG (color completo y poca memoria); al final, una paleta común sacada de
  // muestras de toda la toma (corte por la mediana, partiendo la caja de más varianza × píxeles: el degradado del fondo,
  // que ocupa casi todo, se lleva los tonos que necesita y no sale a anillos); cada fotograma solo lleva lo que cambia
  // (lo demás, transparente) y recortado a su rectángulo; si pasa del límite, con menos colores.
  // `hueco`: sin fondo (lo transparente del GIF es todo o nada, así que cada fotograma va entero y borra el anterior)
  Estudio.Gif = function (lado, fps, { hueco, señal } = {}) {
    const blobs = [];
    return {
      async añade(rgba) { blobs.push(await Estudio.png(rgba, lado)); },
      async saca(limite) {
        let blob = null;
        for (const [l, colores, tol] of [[1, 255, 7], [1, 255, 10], [1, 200, 13], [0.92, 200, 12], [0.84, 160, 12], [0.76, 128, 14], [0.62, 96, 16], [0.48, 64, 18]]) {
          blob = await codifica(blobs, lado, fps, colores, wh(lado).map(x => Math.round(x * l)), tol, hueco, señal); if (!limite || blob.size < limite) break; }
        return blob;
      },
    };
  };
  async function pixeles(blob, lado) {   // (al lado pedido: si es menor que el del PNG, se reescala con suavizado)
    const bm = await createImageBitmap(blob), c = document.createElement('canvas'), [W, A] = wh(lado); c.width = W; c.height = A;
    const g = c.getContext('2d', { willReadFrequently: true }); g.imageSmoothingQuality = 'high'; g.drawImage(bm, 0, 0, W, A); if (bm.close) bm.close(); return g.getImageData(0, 0, W, A).data;
  }
  function paleta(hist, colores) {
    // (cada color pesa como mucho 1/48 del total: un color que lo ocupa casi todo —el fondo liso— descompensaba el reparto
    // y cada corte se llevaba una astilla oscura pegada a él; la paleta acababa en negros y rojos sin un rojo vivo)
    let total = 0; for (const n of hist.values()) total += n;
    const tope = Math.max(1, total / 48), bins = []; for (const [k, n] of hist) bins.push([(k >> 14) & 127, (k >> 7) & 127, k & 127, Math.min(n, tope)]);
    const stats = b => { let n = 0; const s = [0, 0, 0], q = [0, 0, 0]; for (const x of b) { n += x[3]; for (let k = 0; k < 3; k++) { s[k] += x[k] * x[3]; q[k] += x[k] * x[k] * x[3]; } }
      const v = [0, 1, 2].map(k => q[k] / n - (s[k] / n) ** 2); return { b, n, m: s.map(x => x / n), v }; };
    const cajas = [stats(bins)];
    while (cajas.length < colores) {
      let mejor = -1, sc = 0, eje = 0;
      cajas.forEach((c, i) => { if (c.b.length < 2) return; const k = c.v.indexOf(Math.max(...c.v)), x = c.v[k] * c.n; if (x > sc) { sc = x; mejor = i; eje = k; } });
      if (mejor < 0) break;
      const c = cajas[mejor]; c.b.sort((x, y) => x[eje] - y[eje]);
      let acc = 0, corte = 1; for (let i = 0; i < c.b.length - 1; i++) { acc += c.b[i][3]; if (acc >= c.n / 2) { corte = i + 1; break; } }
      cajas.splice(mejor, 1, stats(c.b.slice(0, corte)), stats(c.b.slice(corte)));
    }
    // y unas vueltas de k-medias (cada color de la paleta, al centro de lo que le toca; con el peso real): el corte por la
    // mediana deja algún color raro lejos de todos (la X roja de un fotograma salía salmón)
    let cen = cajas.map(c => c.m.slice());
    const real = []; for (const [k, n] of hist) real.push([(k >> 14) & 127, (k >> 7) & 127, k & 127, n]);
    for (let it = 0; it < 5; it++) {
      const sum = cen.map(() => [0, 0, 0, 0]);
      for (const x of real) { let m = 1e9, j = 0; for (let c = 0; c < cen.length; c++) { const p = cen[c], e = 2 * (p[0] - x[0]) ** 2 + 4 * (p[1] - x[1]) ** 2 + 3 * (p[2] - x[2]) ** 2; if (e < m) { m = e; j = c; } }
        const w = Math.sqrt(x[3]); sum[j][0] += x[0] * w; sum[j][1] += x[1] * w; sum[j][2] += x[2] * w; sum[j][3] += w; }   // (raíz del peso: lo raro también cuenta)
      cen = cen.map((p, c) => sum[c][3] ? [sum[c][0] / sum[c][3], sum[c][1] / sum[c][3], sum[c][2] / sum[c][3]] : p);
    }
    return cen.map(c => c.map(x => Math.min(255, Math.round(x * 2 + 1))));
  }
  // El GIF, como los buenos codificadores (gifski): cada fotograma lleva SU paleta (255 colores sacados solo de lo que
  // cambia) y un píxel solo se repinta si su color de verdad se ha alejado de lo que ya se ve más de la TOLERANCIA. Con
  // una paleta común, un sombreado que cambia despacio saltaba entre dos tonos de la paleta y volvía (parpadeo); así,
  // lo que apenas cambia no se toca (y pesa menos). El fondo (alfa 254) se trama con un Bayer fijo: no cambia nunca.
  async function codifica(blobs, ladoOrig, fps, colores, lado, tol, hueco, señal) {
    const [W, A] = wh(lado || ladoOrig); tol = tol || 7;
    const T = 255, n = W * A, cs = Math.round(100 / fps), tol2 = 9 * tol * tol;
    const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map(v => (v + 0.5) / 16 - 0.5);
    const cl = v => v < 0 ? 0 : v > 255 ? 255 : v;
    const bytes = [], w8 = b => bytes.push(b & 255), w16 = v => { w8(v); w8(v >> 8); };
    for (const ch of 'GIF89a') w8(ch.charCodeAt(0));
    w16(W); w16(A); w8(0x70); w8(0); w8(0);   // (sin paleta global: cada fotograma lleva la suya)
    w8(0x21); w8(0xFF); w8(11); for (const ch of 'NETSCAPE2.0') w8(ch.charCodeAt(0)); w8(3); w8(1); w16(0); w8(0);
    const visto = new Int16Array(n * 3).fill(-1000), obj = new Uint8Array(n * 3), cambia = new Uint8Array(n);
    let pendiente = null;
    const vuelca = () => { if (!pendiente) return; const { x0, y0, w, h, idx, cs, pal } = pendiente;
      w8(0x21); w8(0xF9); w8(4); w8(((hueco ? 2 : 1) << 2) | 1); w16(cs); w8(T); w8(0);
      w8(0x2C); w16(x0); w16(y0); w16(w); w16(h); w8(0x87);   // (con paleta local de 256)
      for (let i = 0; i < 256; i++) { const c = pal[i] || [0, 0, 0]; w8(c[0]); w8(c[1]); w8(c[2]); }
      lzw(idx, 8, bytes); pendiente = null; };
    for (const blob of blobs) {
      if (señal && señal.cancelada) throw new Error('cancelado');
      const d = await pixeles(blob, [W, A]); if (hueco) visto.fill(-1000);
      let x0 = W, y0 = A, x1 = -1, y1 = -1; const hist = new Map(), fondos = new Map();
      for (let i = 0; i < n; i++) {
        const q = i * 4, o = i * 3; let r = d[q], g = d[q + 1], b = d[q + 2];
        if (hueco && d[q + 3] < 150) { cambia[i] = 0; continue; }   // (también se va la sombra del suelo: a medias no puede ser)
        const fondo = !hueco && d[q + 3] >= 253 && d[q + 3] < 255;
        if (fondo && d[q + 3] === 254) { const t = BAYER[((i / W | 0) & 3) * 4 + (i % W & 3)] * 9; r = cl(r + t) | 0; g = cl(g + t) | 0; b = cl(b + t) | 0; }
        obj[o] = r; obj[o + 1] = g; obj[o + 2] = b;
        const dr = r - visto[o], dg = g - visto[o + 1], db = b - visto[o + 2];
        // (el fondo, sin tolerancia: es fijo y no parpadea, y con ella quedaban fantasmas donde había estado el modelo)
        if (2 * dr * dr + 4 * dg * dg + 3 * db * db > (fondo ? 9 : tol2)) {
          cambia[i] = 1; const x = i % W, y = i / W | 0; if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
          const k = ((r >> 1) << 14) | ((g >> 1) << 7) | (b >> 1); hist.set(k, (hist.get(k) || 0) + (fondo ? 0.3 : 1));
          if (fondo) { const kf = (r << 16) | (g << 8) | b; fondos.set(kf, (fondos.get(kf) || 0) + 1); if (d[q + 3] === 253) hist.set(k, hist.get(k) - 0.3); }   // (el fondo liso va reservado aparte)
        } else cambia[i] = 0;
      }
      if (hueco) { x0 = y0 = 0; x1 = W - 1; y1 = A - 1; }
      if (x1 < 0) { if (pendiente) pendiente.cs += cs; continue; }   // (nada cambia: el anterior dura más)
      vuelca();
      // (los colores EXACTOS del fondo, reservados: si la paleta los redondea, el fotograma siguiente repinta todo el
      // fondo y el GIF destella al empezar)
      const exactos = [...fondos.entries()].sort((x, y) => y[1] - x[1]).slice(0, 4).map(([k]) => [k >> 16 & 255, k >> 8 & 255, k & 255]);
      const pal = paleta(hist, Math.min(colores, 255) - exactos.length).concat(exactos), cache = new Map();
      const indice = (r, g, b) => { const k = (r << 16) | (g << 8) | b; let c = cache.get(k); if (c !== undefined) return c;
        let mejor = 1e9; c = 0; for (let j = 0; j < pal.length; j++) { const p = pal[j], dr = p[0] - r, dg = p[1] - g, db = p[2] - b, dd = 2 * dr * dr + 4 * dg * dg + 3 * db * db; if (dd < mejor) { mejor = dd; c = j; } }
        cache.set(k, c); return c; };
      const w = x1 - x0 + 1, h = y1 - y0 + 1, idx = new Uint8Array(w * h);
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const i = (y + y0) * W + x + x0, o = i * 3;
        if (!cambia[i]) { idx[y * w + x] = T; continue; }
        const c = indice(obj[o], obj[o + 1], obj[o + 2]), p = pal[c]; idx[y * w + x] = c; visto[o] = p[0]; visto[o + 1] = p[1]; visto[o + 2] = p[2];
      }
      pendiente = { x0, y0, w, h, idx, cs, pal };
      await sleep(0);
    }
    vuelca(); w8(0x3B);
    return new Blob([new Uint8Array(bytes)], { type: 'image/gif' });
  }
  function lzw(idx, min, out) {
    out.push(min);
    const CLEAR = 1 << min, EOI = CLEAR + 1, tabla = new Map();
    let tam = min + 1, sig = EOI + 1, acc = 0, nb = 0, blk = [];
    const emite = c => { acc |= c << nb; nb += tam; while (nb >= 8) { blk.push(acc & 255); acc >>>= 8; nb -= 8; if (blk.length === 255) { out.push(255); for (const b of blk) out.push(b); blk = []; } } };
    emite(CLEAR);
    let pre = idx[0];
    for (let i = 1; i < idx.length; i++) {
      const k = idx[i], clave = pre * 256 + k, c = tabla.get(clave);
      if (c !== undefined) { pre = c; continue; }
      emite(pre);
      if (sig < 4096) { tabla.set(clave, sig++); if (sig > (1 << tam) && tam < 12) tam++; }
      else { emite(CLEAR); tabla.clear(); tam = min + 1; sig = EOI + 1; }
      pre = k;
    }
    emite(pre); emite(EOI);
    if (nb > 0) blk.push(acc & 255);
    if (blk.length) { out.push(blk.length); for (const b of blk) out.push(b); }
    out.push(0);
  }
})();
