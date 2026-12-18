// ============================================================================
// Reproductor de animación Bedrock (.animation.json) para el visor de Cobblemon Studio.
// Soporta: canales rotation/position/scale como (a) arrays [x,y,z] de números o
// expresiones MoLang, (b) keyframes {tiempo:[..]} con interpolación lineal o catmullrom y pre/post.
// MoLang: math.sin/cos (en GRADOS), math.* básicas, query.anim_time, variable.age_in_ticks, operadores y ternarios.
// Lo desconocido -> 0. Las expresiones vienen de packs ajenos: se ANALIZAN aquí, nunca se ejecutan como JavaScript.
// La animación se aplica ENCIMA de la pose de reposo (g.userData.rest) que deja
// geoToThreeGroup, con el mismo espejo X de handedness (negar X,Y de rotación y X de posición).
// ============================================================================
'use strict';
(function () {
  const DEG = Math.PI / 180;
  const M = {
    sin: d => Math.sin(d * DEG), cos: d => Math.cos(d * DEG),
    abs: Math.abs, sqrt: Math.sqrt, pow: Math.pow, exp: Math.exp, ln: Math.log,
    floor: Math.floor, round: Math.round, ceil: Math.ceil, trunc: Math.trunc,
    mod: (a, b) => a - b * Math.floor(a / b),
    clamp: (v, a, b) => Math.min(b, Math.max(a, v)),
    lerp: (a, b, k) => a + (b - a) * k,
    min: Math.min, max: Math.max, atan2: (a, b) => Math.atan2(a, b) / DEG,
    random: a => a || 0, die_roll: () => 0, pi: Math.PI,
  };

  // ANALIZADOR de MoLang: texto -> función(ctx) que da un número, o null si no se entiende. Solo acepta números, operadores,
  // math.* de la tabla `mates` y variables con prefijo (query. / variable. / temp.…); `vars(prefijo, nombre)` da la función que
  // la lee, o null (vale 0). Nada del texto llega a ejecutarse como código.
  const PREFIJOS = { query: 'query', q: 'query', variable: 'variable', v: 'variable', temp: 'temp', t: 'temp', context: 'context', c: 'context' };
  const propio = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
  const BINARIOS = [   // de menos a más prioridad
    { '||': (a, b) => c => (a(c) || b(c)) ? 1 : 0 }, { '&&': (a, b) => c => (a(c) && b(c)) ? 1 : 0 },
    { '==': (a, b) => c => a(c) === b(c) ? 1 : 0, '!=': (a, b) => c => a(c) !== b(c) ? 1 : 0 },
    { '<': (a, b) => c => a(c) < b(c) ? 1 : 0, '<=': (a, b) => c => a(c) <= b(c) ? 1 : 0, '>': (a, b) => c => a(c) > b(c) ? 1 : 0, '>=': (a, b) => c => a(c) >= b(c) ? 1 : 0 },
    { '+': (a, b) => c => a(c) + b(c), '-': (a, b) => c => a(c) - b(c) },
    { '*': (a, b) => c => a(c) * b(c), '/': (a, b) => c => a(c) / b(c), '%': (a, b) => c => a(c) % b(c) },
  ];
  function compilaMolang(src, vars, mates) {
    const s = String(src).toLowerCase(), re = /\s*(?:((?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)|([a-z_][a-z_0-9]*(?:\.[a-z_0-9]+)*)|(\|\||&&|[=!<>]=|[-+*/%<>!?:(),;]))/y;
    const tk = []; let fin = 0;
    for (let m; (m = re.exec(s)); fin = re.lastIndex) tk.push(m[1] !== undefined ? { n: parseFloat(m[1]) } : m[2] !== undefined ? { id: m[2] } : { op: m[3] });
    if (s.slice(fin).trim() || tk.length > 4000) return null;
    let i = 0, hondo = 0;
    const es = op => i < tk.length && tk[i].op === op, come = op => es(op) && !!++i, pide = op => { if (!come(op)) throw 0; };
    function atomo() {
      const x = tk[i++]; if (!x) throw 0;
      if (x.n !== undefined) { const n = x.n; return () => n; }
      if (x.op === '(') { const e = ternario(); pide(')'); return e; }
      if (!x.id) throw 0;
      const k = x.id.indexOf('.'), pre = x.id.slice(0, k), nom = x.id.slice(k + 1); if (k < 0) throw 0;
      let args = null; if (come('(')) { args = []; if (!come(')')) { do args.push(ternario()); while (come(',')); pide(')'); } }
      if (pre === 'math') {
        if (!propio(mates, nom)) throw 0;
        const f = mates[nom]; if (typeof f === 'number') { if (args) throw 0; return () => f; }
        if (!args) throw 0;
        const [a, b, d] = args; return args.length === 1 ? c => f(a(c)) : args.length === 2 ? c => f(a(c), b(c)) : args.length === 3 ? c => f(a(c), b(c), d(c)) : c => f(...args.map(g => g(c)));
      }
      if (!propio(PREFIJOS, pre)) throw 0;
      return (!args && vars(PREFIJOS[pre], nom)) || (() => 0);
    }
    function unario() {
      if (++hondo > 400) throw 0;
      try {
        if (come('-')) { const e = unario(); return c => -e(c); }
        if (come('+')) return unario();
        if (come('!')) { const e = unario(); return c => e(c) ? 0 : 1; }
        return atomo();
      } finally { hondo--; }
    }
    function binario(n) {
      if (n === BINARIOS.length) return unario();
      let a = binario(n + 1);
      while (i < tk.length && tk[i].op && propio(BINARIOS[n], tk[i].op)) { const f = BINARIOS[n][tk[i++].op]; a = f(a, binario(n + 1)); }
      return a;
    }
    function ternario() {
      const a = binario(0); if (!come('?')) return a;
      const b = ternario(), d = come(':') ? ternario() : () => 0; return c => a(c) ? b(c) : d(c);
    }
    try { const e = ternario(); come(';'); return i === tk.length ? e : null; } catch (_) { return null; }
  }

  // MoLang string -> función(t). Si no se entiende, 0 constante. `age_in_ticks` es la edad de la entidad (Cobblemon la da a toda
  // animación: 20 ticks por segundo); con 0, lo que gira con ella (órbitas, corros de mariposas) se quedaba quieto.
  const VARS = (pre, nom) => pre === 'query' && (nom === 'anim_time' || nom === 'life_time') ? t => t : (pre === 'variable' && nom === 'age_in_ticks' ? t => t * 20 : null);
  function compileExpr(src) {
    const fn = compilaMolang(src, VARS, M); if (!fn) return () => 0;
    return t => { try { const r = fn(t); return Number.isFinite(r) ? r : 0; } catch (_) { return 0; } };
  }

  // compila un valor de canal -> {const:bool, v:[fx,fy,fz]} donde cada f es número o función(t)
  const compileComp = c => (typeof c === 'string' ? compileExpr(c) : (typeof c === 'number' ? c : 0));
  const evalComp = (c, t) => (typeof c === 'function' ? c(t) : c);

  function compileVec(val) {
    if (Array.isArray(val)) return { kind: 'vec', v: [compileComp(val[0]), compileComp(val[1] ?? val[0]), compileComp(val[2] ?? 0)] };
    if (val && typeof val === 'object') {
      // keyframes: { "0.0":[..], "1.5":{post:[..]} , ... }
      const kf = Object.keys(val).map(k => {
        const raw = val[k], obj = raw && !Array.isArray(raw) && typeof raw === 'object';
        const lee = x => { if (x && !Array.isArray(x) && typeof x === 'object') x = x.vector || [0, 0, 0]; return Array.isArray(x) ? [compileComp(x[0]), compileComp(x[1] ?? x[0]), compileComp(x[2] ?? 0)] : [compileComp(x), 0, 0]; };
        const v = lee(obj ? (raw.post || raw.pre || raw.vector || [0, 0, 0]) : raw);
        // v = valor al SALIR del fotograma (post); p = al LLEGAR (pre), si es distinto; s = curva suave
        return { t: parseFloat(k), v, p: obj && raw.pre && raw.post ? lee(raw.pre) : v, s: !!obj && raw.lerp_mode === 'catmullrom' };
      }).sort((a, b) => a.t - b.t);
      return { kind: 'kf', kf };
    }
    if (typeof val === 'number' || typeof val === 'string') { const c = compileComp(val); return { kind: 'vec', v: [c, c, c] }; }
    return null;
  }

  function evalVec(ch, tWrap, tCont, len, loop) {
    if (!ch) return null;
    // MoLang (sin/cos sobre anim_time): tiempo CONTINUO → el seno fluye y se repite solo, sin corte al "reiniciar".
    if (ch.kind === 'vec') return [evalComp(ch.v[0], tCont), evalComp(ch.v[1], tCont), evalComp(ch.v[2], tCont)];
    // Keyframes: tiempo envuelto dentro de [0,len].
    const t = tWrap;
    const kf = ch.kf; if (!kf.length) return [0, 0, 0];
    const first = kf[0], last = kf[kf.length - 1];
    if (t <= first.t) return (t < first.t ? first.p : first.v).map(c => evalComp(c, t));
    if (t >= last.t) {
      // en loop, interpolar del ÚLTIMO keyframe de vuelta al PRIMERO (en t=len) → bucle sin corte
      if (loop && len > last.t) { const k = (t - last.t) / ((len - last.t) || 1); return [0, 1, 2].map(j => { const av = evalComp(last.v[j], t), bv = evalComp(first.v[j], t); return av + (bv - av) * k; }); }
      return last.v.map(c => evalComp(c, t));
    }
    let i = 0; while (i < kf.length - 1 && kf[i + 1].t < t) i++;
    const a = kf[i], b = kf[i + 1], k = (t - a.t) / ((b.t - a.t) || 1);
    if ((a.s || b.s) && !ch.lineal) {   // catmullrom, como Cobblemon y Blockbench: basta con que lo sea uno de los dos extremos
      const x = kf[i - 1], y = kf[i + 2];
      return [0, 1, 2].map(j => { const p1 = evalComp(a.v[j], t), p2 = evalComp(b.p[j], t), p0 = x ? evalComp(x.v[j], t) : p1, p3 = y ? evalComp(y.p[j], t) : p2;
        const v0 = (p2 - p0) / 2, v1 = (p3 - p1) / 2; return (2 * p1 - 2 * p2 + v0 + v1) * k * k * k + (-3 * p1 + 3 * p2 - 2 * v0 - v1) * k * k + v0 * k + p1; });
    }
    return [0, 1, 2].map(j => { const av = evalComp(a.v[j], t), bv = evalComp(b.p[j], t); return av + (bv - av) * k; });
  }
  // valor de un canal (el JSON de rotation/position/scale) en el instante t, sin bucle: para los editores
  const evalCanal = (val, t) => evalVec(compileVec(val), t, t, 0, false);

  // elige la animación idle preferida del .animation.json
  function pickIdle(names) {
    return names.find(n => /ground_idle/i.test(n))
        || names.find(n => /(^|[._])idle($|[._])/i.test(n))
        || names.find(n => /idle/i.test(n)) || names[0];
  }

  // animationJson -> clip listo para reproducir (o null). Como Cobblemon: solo hay bucle si `loop` es true, y una animación SIN
  // duración no se acaba nunca (`sinFin`: sus fórmulas siguen corriendo; sus keyframes duran hasta el último).
  // `opc.recetas`: el criterio de las recetas de foto-pro (bucle salvo que se diga que no, todo lineal), para que sigan saliendo igual.
  function buildAnimClip(animationJson, preferName, opc) {
    const anims = animationJson && animationJson.animations; if (!anims) return null;
    const names = Object.keys(anims); if (!names.length) return null;
    const name = (preferName && anims[preferName]) ? preferName : pickIdle(names);
    const a = anims[name]; if (!a) return null;
    const bonesSrc = a.bones || {}, bones = {};
    for (const bn in bonesSrc) {
      const b = bonesSrc[bn];
      bones[bn] = { rotation: compileVec(b.rotation), position: compileVec(b.position), scale: compileVec(b.scale) };
    }
    const canales = []; for (const bn in bones) for (const c of ['rotation', 'position', 'scale']) if (bones[bn][c]) canales.push(bones[bn][c]);
    if (opc && opc.recetas) { for (const c of canales) { c.lineal = true; if (c.kf) for (const k of c.kf) k.p = k.v; } return { name, length: a.animation_length || 0, loop: a.loop !== false && a.loop !== 'hold_on_last_frame', bones }; }
    const dicha = +a.animation_length > 0 ? +a.animation_length : 0;
    const ultimo = canales.reduce((m, c) => c.kind === 'kf' && c.kf.length ? Math.max(m, c.kf[c.kf.length - 1].t || 0) : m, 0);
    return { name, length: dicha || ultimo, sinFin: !dicha, loop: a.loop === true || a.loop === 'true', sinDecir: a.loop === undefined, bones };
  }

  function boneMap(root) {
    if (root.userData.boneMap) return root.userData.boneMap;
    const map = {}; root.traverse(o => { if (o.userData && o.userData.rest && o.name) map[o.name] = o; });
    root.userData.boneMap = map; return map;
  }

  // `fijo`: un instante CONGELADO (barra de frames): en un bucle, el último frame es el último y no vuelve al 0
  function applyAnimClip(root, clip, time, fijo) {
    if (!root || !clip) return;
    const len = clip.length || 1;
    const tWrap = clip.loop && !fijo ? (time % len) : Math.min(time, len);   // keyframes: ciclar dentro de [0,len]
    const tCont = clip.loop || clip.sinFin ? time : Math.min(time, len);           // MoLang: tiempo continuo (sin corte al reiniciar)
    const map = boneMap(root);
    for (const bn in clip.bones) {
      const g = map[bn]; if (!g) continue;
      const ch = clip.bones[bn], rest = g.userData.rest;
      const r = evalVec(ch.rotation, tWrap, tCont, len, clip.loop);   // grados, espejo X,Y
      g.rotation.set(rest.rx + (r ? -r[0] * DEG : 0), rest.ry + (r ? -r[1] * DEG : 0), rest.rz + (r ? r[2] * DEG : 0));
      const p = evalVec(ch.position, tWrap, tCont, len, clip.loop);   // unidades, espejo X
      g.position.set(rest.px + (p ? -p[0] : 0), rest.py + (p ? p[1] : 0), rest.pz + (p ? p[2] : 0));
      const s = evalVec(ch.scale, tWrap, tCont, len, clip.loop);   // distinguir escala 0 (válida) de canal ausente; finito o 1
      if (s) g.scale.set(Number.isFinite(s[0]) ? s[0] : 1, Number.isFinite(s[1]) ? s[1] : 1, Number.isFinite(s[2]) ? s[2] : 1); else g.scale.set(1, 1, 1);
    }
  }

  // restaura todos los huesos a su pose de reposo (al apagar la animación)
  function resetToRest(root) {
    if (!root) return;
    root.traverse(o => { const r = o.userData && o.userData.rest; if (r) { o.position.set(r.px, r.py, r.pz); o.rotation.set(r.rx, r.ry, r.rz); o.scale.set(1, 1, 1); } });
  }

  window.compilaMolang = compilaMolang;
  window.evalCanal = evalCanal;
  window.buildAnimClip = buildAnimClip;
  window.applyAnimClip = applyAnimClip;
  window.resetToRest = resetToRest;
})();
