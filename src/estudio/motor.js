// ============================================================================
// MOTOR — pinta la escena del estudio. La vista y la foto salen del MISMO pintado: en movimiento, una pasada con los
// bordes suavizados; en cuanto todo está quieto se van sumando pasadas (la cámara movida una fracción de píxel, el sol
// movido un poco) hasta 32, y bordes y sombras convergen a la foto final. `captura` es eso mismo, al tamaño que se pida.
// Sin globales: recibe un lienzo y un estado (ver estado.js).
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio = window.Estudio || {};
  const DEG = Math.PI / 180, MAX_MUESTRAS = 32, TROZO = 2048, ALTO_HALO = 480, REPOSO = 140;
  const halton = (i, b) => { let f = 1, r = 0; while (i > 0) { f /= b; r += f * (i % b); i = Math.floor(i / b); } return r; };
  const V = (x, y, z) => new THREE.Vector3(x, y, z);
  const lineal = hex => new THREE.Color(hex).convertSRGBToLinear();
  const respira = () => new Promise(r => setTimeout(r, 0));

  const VERT = 'varying vec2 vUv; void main(){ vUv=uv; gl_Position=vec4(position.xy,0.,1.); }';
  const SUMA = 'varying vec2 vUv; uniform sampler2D antes,nueva; uniform float k; void main(){ gl_FragColor=mix(texture2D(antes,vUv),texture2D(nueva,vUv),k); }';
  const BORRON = `varying vec2 vUv; uniform sampler2D img; uniform vec2 paso; uniform float s;
    void main(){ vec3 c=vec3(0.); float t=0.;
      for(int i=-33;i<=33;i++){ float x=float(i); if(abs(x)>3.*s) continue; float w=exp(-.5*x*x/(s*s)); c+=w*texture2D(img,vUv+paso*x).rgb; t+=w; }
      gl_FragColor=vec4(c/t,1.); }`;
  const HALO = 'varying vec2 vUv; uniform sampler2D a,b,c; void main(){ gl_FragColor=vec4(texture2D(a,vUv).rgb*.85+texture2D(b,vUv).rgb*.6+texture2D(c,vUv).rgb*.35,1.); }';
  // el fondo se calcula aquí (no en la escena): así es igual en la vista, en la foto y en cada trozo de una foto gigante
  const COMPONE = `varying vec2 vUv; uniform sampler2D img,halo,nitido,foto; uniform vec4 trozo; uniform int tipo; uniform vec3 c1,c2,ojo;
    uniform float brillo,formaFoto,forma,marca; uniform mat4 rayo; uniform vec2 px;
    float azar(vec2 p){ return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715)))); }
    void main(){
      vec4 m=texture2D(img,vUv); vec2 u=trozo.xy+vUv*trozo.zw; vec3 f=c1; float a=1.;
      if(tipo==0){ f=vec3(0.); a=0.; }
      else if(tipo==2){ f=mix(c1,c2,pow(1.-u.y,1.35)); }
      else if(tipo==3){ vec2 d=(u-vec2(.5,.55))*vec2(forma,1.)/max(1.,forma); f=mix(c1,c2,pow(min(1.,length(d)/.65),1.6)); }
      else if(tipo==4){ vec2 q=u-.5; if(forma>formaFoto) q.y*=formaFoto/forma; else q.x*=forma/formaFoto; f=texture2D(foto,q+.5).rgb; }
      else if(tipo==5){ vec4 w=rayo*vec4(u*2.-1.,1.,1.); vec3 d=normalize(w.xyz/w.w-ojo); f=texture2D(foto,vec2(atan(d.x,-d.z)/6.2831853+.5,asin(clamp(d.y,-1.,1.))/3.14159265+.5)).rgb; }
      if(tipo==2||tipo==3) f+=(azar(u/px)-.5)/255.;
      vec3 c=f*a*(1.-m.a)+m.rgb; float al=m.a+a*(1.-m.a);
      if(brillo>0.){
        vec3 n=texture2D(nitido,u).rgb, h=texture2D(halo,u).rgb; float fuera=1.-min(1.,max(n.r,max(n.g,n.b))/.55);
        h=clamp(h*smoothstep(.03,.1,max(h.r,max(h.g,h.b)))*brillo*fuera,0.,1.); c=c+h-c*h; al=max(al,1.-(1.-al)*(1.-max(h.r,max(h.g,h.b)))); }
      gl_FragColor=vec4(clamp(c,0.,1.),marca>0.&&m.a<.02?(tipo==1?253.:254.)/255.:clamp(al,0.,1.)); }`;   // marca: el GIF necesita saber qué es fondo (liso 253, degradado 254)

  Estudio.creaMotor = function (canvas, opc = {}) {
    const renderer = new THREE.WebGLRenderer({ canvas, antialias: false, alpha: true, powerPreference: 'high-performance' });
    renderer.setPixelRatio(1); renderer.outputEncoding = THREE.sRGBEncoding; renderer.setClearColor(0x000000, 0);
    renderer.shadowMap.enabled = true; renderer.shadowMap.type = THREE.PCFShadowMap; renderer.shadowMap.autoUpdate = false;
    const gl2 = renderer.capabilities.isWebGL2, conFloat = !opc.sinFloat && gl2 && !!renderer.extensions.get('EXT_color_buffer_float');
    const escena = new THREE.Scene(), camara = new THREE.PerspectiveCamera(32, 1, 1, 1000);
    const cielo = new THREE.HemisphereLight(0xffffff, 0x888888, 1), sol = new THREE.DirectionalLight(0xffffff, 1);
    const relleno = new THREE.DirectionalLight(0xffffff, 0), contra = new THREE.DirectionalLight(0xffffff, 0);
    sol.castShadow = true; sol.shadow.mapSize.set(2048, 2048);
    const suelo = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.ShadowMaterial({ opacity: 0.5, depthWrite: false }));
    suelo.rotation.x = -Math.PI / 2; suelo.receiveShadow = true; suelo.renderOrder = -1;
    escena.add(cielo, suelo); for (const l of [sol, relleno, contra]) escena.add(l, l.target);

    // ---------------------------------------------------------------- pasadas a pantalla completa
    const plano = new THREE.Mesh(new THREE.PlaneGeometry(2, 2)), capa = new THREE.Scene(), ojoPlano = new THREE.Camera();
    plano.frustumCulled = false; capa.add(plano);
    const negro1 = new THREE.DataTexture(new Uint8Array([0, 0, 0, 255]), 1, 1, THREE.RGBAFormat); negro1.needsUpdate = true;
    const u = v => ({ value: v }), sh = (fragmentShader, uniforms) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader, uniforms, depthTest: false, depthWrite: false, blending: THREE.NoBlending, toneMapped: false });
    const mSuma = sh(SUMA, { antes: u(null), nueva: u(null), k: u(1) });
    const mBorron = sh(BORRON, { img: u(null), paso: u(new THREE.Vector2()), s: u(2) });
    const mHalo = sh(HALO, { a: u(null), b: u(null), c: u(null) });
    const mCompone = sh(COMPONE, { img: u(null), halo: u(negro1), nitido: u(negro1), foto: u(negro1), trozo: u(new THREE.Vector4(0, 0, 1, 1)), tipo: u(1), c1: u(new THREE.Color()), c2: u(new THREE.Color()),
      brillo: u(0), formaFoto: u(1), forma: u(1), marca: u(0), rayo: u(new THREE.Matrix4()), ojo: u(V(0, 0, 0)), px: u(new THREE.Vector2(1, 1)) });
    const pasada = (mat, destino) => { plano.material = mat; renderer.setRenderTarget(destino); renderer.render(capa, ojoPlano); };

    const rt = (w, h, o) => new THREE.WebGLRenderTarget(w, h, Object.assign({ minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, depthBuffer: false, stencilBuffer: false }, o));
    function juego(w, h) {   // los destinos de un tamaño: la pasada (con MSAA) y dos para ir sumando
      const T = gl2 ? THREE.WebGLMultisampleRenderTarget : THREE.WebGLRenderTarget;
      const p = new T(w, h, { minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, encoding: THREE.sRGBEncoding, stencilBuffer: false }); if (gl2) p.samples = 4;
      const s = [0, 1].map(() => rt(w, h, { type: conFloat ? THREE.FloatType : THREE.UnsignedByteType }));
      return { w, h, p, s, cual: 0, n: 0, fino: false, tS: -1, libera() { p.dispose(); s.forEach(x => x.dispose()); } };
    }
    let halos = null, vivo = null;

    // ---------------------------------------------------------------- los Pokémon de la escena
    // lo muy iluminado se comprime con suavidad (por debajo de 0,93) conservando su tono, en vez de cortarse en blanco
    function hombro(m) {
      const antes = m.onBeforeCompile;
      m.onBeforeCompile = (x, rr) => { if (antes) antes(x, rr); x.fragmentShader = x.fragmentShader.replace('gl_FragColor = vec4( outgoingLight, diffuseColor.a );',
        'float tope_ = max( outgoingLight.r, max( outgoingLight.g, outgoingLight.b ) ); if ( tope_ > .7 ) outgoingLight *= ( .7 + .23 * ( 1. - exp( ( .7 - tope_ ) / .23 ) ) ) / tope_;\n gl_FragColor = vec4( outgoingLight, diffuseColor.a );'); };
    }
    // como el juego: desde el 10 % de opacidad un píxel se ve, y si la capa no es translúcida, entero
    function entera(m) { const antes = m.onBeforeCompile; m.onBeforeCompile = (x, rr) => { if (antes) antes(x, rr); x.fragmentShader = x.fragmentShader.replace('#include <alphatest_fragment>', '#include <alphatest_fragment>\n diffuseColor.a = 1.;'); }; }
    const actores = new Map();   // id → {clave, skin, grupo, modelo, …}
    const huesosDe = m => { const h = {}; m.traverse(o => { if (o.userData.rest && o.name) h[o.name] = o; }); return h; };
    const esPlano = m => { m.geometry.computeBoundingBox(); const s = m.geometry.boundingBox.getSize(V()); return Math.min(s.x, s.y, s.z) < 0.06; };
    async function carga(def) {
      const skin = await Estudio.Skin.abre(def.fuente, def.shiny), basura = [];
      const serie = t => t ? Promise.all(t.frames.map(async f => { const x = await Estudio.Skin.cargaTex(await skin.fuente.imagen(f)); basura.push(x); return x; })) : Promise.resolve(null);
      const aviso = q => { skin.avisos = skin.avisos || []; if (!skin.avisos.includes(q)) skin.avisos.push(q); };
      // una skin de un pack puede nombrar una textura que no está, o no nombrar ninguna: se ve en gris y se avisa. Una capa rota se quita
      const capaO = async c => { try { const t = await serie(c); return t && t.length === 1 && Estudio.Skin.vacia(t[0]) ? null : t; } catch (e) { return null; } }, juegoTex = async (t, cs) => ({ base: await serie(t), fps: t.fps, capas: await Promise.all(cs.map(capaO)), capasFps: cs.map(c => c.fps) });
      const normal = async () => { try { if (skin.textura) return await juegoTex(skin.textura, skin.capas); aviso('sin-textura'); } catch (e) { aviso(/no está/.test(e.message) ? 'sin-textura' : 'textura-rota'); } const x = await Estudio.Skin.cargaTex(Estudio.Skin.relleno(skin.geo)); basura.push(x); return { base: [x], fps: 0, capas: skin.capas.map(() => null), capasFps: skin.capas.map(() => 0) }; };
      const a = { skin, fuente: def.fuente, tex: {}, capas: [], locs: {}, clips: {}, auto: {}, t: 0, tPrev: null };
      try {
        a.tex.normal = await normal(); const van = skin.capas.map((c, i) => i).filter(i => a.tex.normal.capas[i]), cuales = X => ({ base: X.base, fps: X.fps, capas: van.map(i => X.capas[i]), capasFps: van.map(i => X.capasFps[i]) }), capasV = van.map(i => skin.capas[i]);
        if (skin.texturaShiny) { try { a.tex.shiny = cuales(await juegoTex(skin.texturaShiny, skin.capasShiny || [])); } catch (e) {} } a.tex.normal = cuales(a.tex.normal);
        a.modelo = window.geoToThreeGroup(skin.geo, a.tex.normal.base[0]); a.grupo = new THREE.Group(); a.grupo.add(a.modelo); a.huesos = huesosDe(a.modelo);
        const mallas = a.mallas = []; a.modelo.traverse(o => { if (o.isMesh) { mallas.push(o); a.mat = o.material; } });
        if (!a.mat) a.mat = new THREE.MeshLambertMaterial({ map: a.tex.normal.base[0] });
        hombro(a.mat); entera(a.mat); a.mat.alphaTest = skin.corte || 0.1; a.mat.side = THREE.FrontSide; a.mat.shadowSide = THREE.FrontSide;   // como el juego (`entityCutout`): no se dibujan las caras vistas por detrás
        // lo que brilla: mallas hijas con su color a plena luz, encima (desplazamiento de profundidad mínimo: con más, los párpados escondidos asoman)
        // y lo que no brilla (cristales, velos), igual pero con la luz de la escena
        a.capas = capasV.map((c, i) => { const m = new (c.brilla ? THREE.MeshBasicMaterial : THREE.MeshLambertMaterial)({ map: a.tex.normal.capas[i][0], transparent: true, depthWrite: false, side: c.translucida && !c.brilla && !c.soloDelante ? THREE.DoubleSide : THREE.FrontSide, alphaTest: 0.1, polygonOffset: true, polygonOffsetFactor: 0, polygonOffsetUnits: -2 });
          if (window.uvCentroid) window.uvCentroid(m); if (!c.brilla) hombro(m); if (!c.translucida) entera(m); m.userData.brilla = c.brilla; return m; }); a.velos = [];
        a.negro = new THREE.MeshBasicMaterial({ color: 0x000000, map: a.tex.normal.base[0], alphaTest: skin.corte || 0.1, side: THREE.FrontSide });
        for (const o of mallas) { o.castShadow = true; o.userData.plano = esPlano(o); for (const m of a.capas) { const e = new THREE.Mesh(o.geometry, m); e.userData.emisiva = true; e.renderOrder = m.userData.brilla ? 2 : 3; o.add(e); if (!m.userData.brilla) a.velos.push(e); } }
        for (const n of Object.keys(skin.anim.animations)) a.clips[n] = window.buildAnimClip(skin.anim, n);
        // los localizadores (de donde salen las partículas), colgados de su hueso
        for (const b of skin.geo['minecraft:geometry'][0].bones || []) for (const [n, v] of Object.entries(b.locators || {})) {
          const L = Array.isArray(v) ? v : (v.offset || [0, 0, 0]), q = b.pivot || [0, 0, 0], G = (!Array.isArray(v) && v.rotation) || [0, 0, 0], g = a.huesos[b.name]; if (!g) continue;
          const o = new THREE.Object3D(); o.position.set(-L[0] + q[0], L[1] - q[1], L[2] - q[2]); o.rotation.order = 'ZYX'; o.rotation.set(-G[0] * DEG, -G[1] * DEG, G[2] * DEG); g.add(o); a.locs[n] = o; }
        if (Object.keys(skin.particulas).length) { a.ps = Estudio.Particulas.crea({ escena }); await a.ps.carga(skin); a.ps.reset(); }
        a.libera = () => { escena.remove(a.grupo); for (const o of mallas) o.geometry.dispose(); [a.mat, a.negro, a.claro, ...a.capas].forEach(m => m && m.dispose()); basura.forEach(t => t.dispose()); if (a.ps) a.ps.libera(); };
        return a;
      } catch (e) { basura.forEach(t => t.dispose()); if (a.ps) a.ps.libera(); throw e; }
    }

    // ---------------------------------------------------------------- posar, como Cobblemon: las animaciones de la postura sumadas
    function deltas(a, lista) {
      const D = {};
      for (const [n, t, fijo] of lista) {
        const clip = a.clips[n]; if (!clip) continue; window.resetToRest(a.modelo);
        const L = clip.length || 1, tt = !fijo && !clip.loop && !clip.sinFin ? ((t % L) + L) % L : t; window.applyAnimClip(a.modelo, clip, tt, fijo);
        for (const bn in clip.bones) {
          const g = a.huesos[bn]; if (!g) continue; const r = g.userData.rest, d = D[bn] || (D[bn] = [0, 0, 0, 0, 0, 0, 1, 1, 1]);
          d[0] += g.rotation.x - r.rx; d[1] += g.rotation.y - r.ry; d[2] += g.rotation.z - r.rz;
          d[3] += g.position.x - r.px; d[4] += g.position.y - r.py; d[5] += g.position.z - r.pz; d[6] *= g.scale.x; d[7] *= g.scale.y; d[8] *= g.scale.z;
        }
      }
      return D;
    }
    const posturaDe = a => Estudio.Skin.postura(a.skin, a.def.postura || 'standing') || Estudio.Skin.postura(a.skin, 'standing') || Estudio.Skin.postura(a.skin, 'battle');
    function posa(a, t) {
      const d = a.def, P = posturaDe(a), clips = P ? P.clips : [], gesto = d.anim && (Estudio.Skin.accion(a.skin, P, d.anim.split('.').pop()) || {}).tipo === 'add';
      let D = d.anim && a.clips[d.anim] && !gesto ? deltas(a, [[d.anim, t, !a.corre]]) : deltas(a, clips.map(n => [n, t + 1000]).concat(gesto ? [[d.anim, t]] : []));
      if (d.base && a.clips[d.base]) D = Object.assign(deltas(a, [[d.base, d.baseT || 0, true]]), D);   // la base, congelada y por debajo: se nota en lo que la otra no mueve
      if (d.cara && a.clips[d.cara]) D = Object.assign({}, D, deltas(a, [[d.cara, (a.clips[d.cara].length || 0) * 0.5, true]]));   // la expresión manda en los huesos de la cara
      const pt = Estudio.Skin.partes(a.skin, P, d.anim && !gesto ? d.anim : null); for (const [bn, r] of pt.giros) if (a.huesos[bn]) { const x = D[bn] || (D[bn] = [0, 0, 0, 0, 0, 0, 1, 1, 1]); x[0] -= r[0] * DEG; x[1] -= r[1] * DEG; x[2] += r[2] * DEG; }
      // lo que esta postura esconde; y lo que «sobra» (las lianas recogidas de Bulbasaur), mientras nada lo mueva
      const mueve = h => [...Object.keys(D), ...Object.keys(d.pose || {})].some(b => a.huesos[b] && bajo(a.huesos[b], a.huesos[h]));
      for (const h of a.ocultos || []) a.huesos[h].visible = true; a.ocultos = [...pt.ocultos, ...pt.sobran.filter(h => a.huesos[h] && !mueve(h))].filter(h => a.huesos[h]); for (const h of a.ocultos) a.huesos[h].visible = false;
      window.resetToRest(a.modelo);
      for (const bn in D) { const g = a.huesos[bn], r = g.userData.rest, x = D[bn]; g.rotation.set(r.rx + x[0], r.ry + x[1], r.rz + x[2]); g.position.set(r.px + x[3], r.py + x[4], r.pz + x[5]); g.scale.set(x[6], x[7], x[8]); }
      for (const bn in d.pose || {}) { const g = a.huesos[bn], p = d.pose[bn]; if (g) { g.rotation.x += p[0] * DEG; g.rotation.y += p[1] * DEG; g.rotation.z += p[2] * DEG; } }
      a.grupo.position.set(d.x || 0, d.y || 0, d.z || 0); a.grupo.rotation.y = (d.giro || 0) * DEG; a.grupo.scale.setScalar(d.escala || 1); a.grupo.updateMatrixWorld(true);
      const X = a.tex[d.shiny && a.tex.shiny ? 'shiny' : 'normal'], fr = (ts, fps) => ts[fps ? Math.floor(Math.max(0, t) * fps) % ts.length : 0];
      a.mat.map = a.negro.map = fr(X.base, X.fps);
      a.capas.forEach((m, i) => { const ts = X.capas[i] || a.tex.normal.capas[i]; m.map = fr(ts, X.capasFps[i] || a.tex.normal.capasFps[i]); });
    }
    function disparos(a, t0, t1) {   // las partículas que sueltan las animaciones entre t0 y t1
      const out = [], d = a.def, P = posturaDe(a), an = a.skin.anim.animations, ns = d.anim ? [d.anim] : (P ? P.clips : []);
      for (const n of ns) {
        const pe = an[n] && an[n].particle_effects; if (!pe) continue; const L = (a.clips[n] && a.clips[n].length) || 1;
        for (let c = Math.floor(t0 / L) - 1; c <= Math.ceil(t1 / L); c++) Object.keys(pe).forEach((k, i) => { const t = c * L + parseFloat(k); if (t < t0 || t >= t1) return;
          [].concat(pe[k]).forEach((e, j) => { if (a.locs[e.locator]) out.push({ t, e, s: n + ':' + i + ':' + j }); }); });
      }
      return out.sort((x, y) => x.t - y.t);
    }
    function lleva(a, t) {   // el Pokémon y sus partículas, al instante t
      const de = a.tPrev; a.tPrev = t; if (a.ps) a.ps.escala = a.def.escala || 1;
      if (!a.ps || a.def.particulas === false) { if (a.ps) a.ps.reset(); posa(a, t); return; }
      const tramo = (t0, t1) => { posa(a, t1);
        for (const x of disparos(a, t0, t1)) { const L = a.locs[x.e.locator]; a.ps.emite(Estudio.Skin.quitaNs(x.e.effect), () => L.getWorldPosition(V()), () => L.getWorldQuaternion(new THREE.Quaternion()), x.t, x.s); }
        a.ps.avanza(t0, t1); };
      if (de === t && !a.rehaz) { posa(a, t); return; }
      if (de != null && t > de && t - de < 0.5 && !a.rehaz) { tramo(de, t); return; }
      a.rehaz = false; a.ps.reset(); for (let i = 30; i > 0; i--) tramo(t - i / 10, t - (i - 1) / 10);   // salto en el tiempo: se rehacen los 3 s de antes
    }

    // ---------------------------------------------------------------- luz
    let estado = null, R = 10, piso = 0; const centro = V(0, 8, 0);
    const luzDe = () => (estado && estado.luz) || {};
    function luz() {
      const e = luzDe(), E = Estudio.LUCES.find(l => l.id === e.estilo) || Estudio.LUCES[0], mez = k => Object.assign({}, E[k], e[k]);
      const S = mez('sol'), F = mez('relleno'), C = mez('contra'), H = mez('cielo'), cal = e.calidez || 0;   // calidez: −1 fría … 1 cálida
      const tinte = hex => { const c = lineal(hex); c.r *= 1 + 0.22 * cal; c.b *= 1 - 0.28 * cal; return c; };
      const giro = (e.fija != null ? e.fija : (estado && estado.camara ? estado.camara.giro : 0)) * DEG;   // `fija`: las luces no acompañan a la cámara
      const fondo = V(-Math.sin(giro), 0, Math.cos(giro)), der = V(-Math.cos(giro), 0, -Math.sin(giro));
      const dir = v => V(0, v[1], 0).addScaledVector(der, v[0]).addScaledVector(fondo, v[2]).normalize();
      const L = [[sol, S], [relleno, F], [contra, C]].map(([l, d]) => { const n = dir(d.dir); l.target.position.copy(centro); l.target.updateMatrixWorld(); l.position.copy(centro).addScaledVector(n, R * 8); return { l, n, c: tinte(d.color), i: +d.i }; });
      const hA = tinte(H.arriba), hB = tinte(H.abajo);
      // la exposición: lo que recibe la cara mejor orientada, mirando en todas las direcciones. Como las luces van con la cámara,
      // no cambia al girar (ni la vista ni un GIF de una vuelta parpadean); lo que se pase del tope lo recoge `hombro`
      let tope = 1e-4; for (let n = 0; n < 220; n++) { const y = 1 - 2 * (n + 0.5) / 220, r = Math.sqrt(1 - y * y), f = n * 2.399963 + giro, v = V(Math.cos(f) * r, y, Math.sin(f) * r), w = 0.5 * y + 0.5;
        for (const ch of ['r', 'g', 'b']) { let q = H.i * (hB[ch] + (hA[ch] - hB[ch]) * w); for (const x of L) q += x.i * x.c[ch] * Math.max(0, v.dot(x.n)); tope = Math.max(tope, q); } }
      const k = 1.3 / tope * (e.expo != null ? e.expo : 1);
      cielo.color.copy(hA); cielo.groundColor.copy(hB); cielo.intensity = H.i * k; cielo.position.set(0, 1, 0);
      for (const x of L) { x.l.color.copy(x.c); x.l.intensity = x.i * k; }   // (siempre encendidas, aunque valgan 0: apagarlas recompila los materiales)
      const som = e.sombra != null ? e.sombra : E.sombra; suelo.visible = som > 0 && S.i > 0; suelo.material.opacity = som; suelo.scale.setScalar(R * 40); suelo.position.y = piso - 0.01;
      const n0 = L[0].n, uu = V().crossVectors(n0, Math.abs(n0.y) > 0.9 ? V(1, 0, 0) : V(0, 1, 0)).normalize(); sol.userData = { base: sol.position.clone(), u: uu, v: V().crossVectors(n0, uu) };
      const c = sol.shadow.camera, x = R * 3.2; c.left = c.bottom = -x; c.right = c.top = x; c.near = R; c.far = R * 20; c.updateProjectionMatrix();
      sol.shadow.normalBias = Math.max(0.02, R * 0.006); sol.shadow.bias = -0.0005; sol.shadow.radius = 2.5;
      const propia = E.propia && e.propia !== false; for (const a of actores.values()) for (const m of a.mallas) m.receiveShadow = propia && !m.userData.plano;
    }
    function ponSol(k) {   // el sol es un disco: cada pasada lo mira desde un punto, y la sombra sale con su penumbra
      const d = sol.userData, s = luzDe().suavidad; sol.position.copy(d.base);
      if (k > 0) { const r = Math.sqrt(halton(k, 5)) * 0.06 * R * 8 * (s != null ? s : 1), f = halton(k, 7) * 2 * Math.PI; sol.position.addScaledVector(d.u, Math.cos(f) * r).addScaledVector(d.v, Math.sin(f) * r); }
      sol.updateMatrixWorld(); renderer.shadowMap.needsUpdate = true;
    }

    // ---------------------------------------------------------------- cámara
    const ochoDe = b => { const v = []; for (const x of [b.min.x, b.max.x]) for (const y of [b.min.y, b.max.y]) for (const z of [b.min.z, b.max.z]) v.push(V(x, y, z)); return v; };
    const cabezaDe = a => Object.keys(a.huesos).find(n => n === 'head') || Object.keys(a.huesos).find(n => /^head(_ai)?\d*$/.test(n));
    const aLaVista = m => { for (let o = m; o; o = o.parent) if (!o.visible) return false; return true; };
    const bajo = (m, g) => { for (let o = m; o; o = o.parent) if (o === g) return true; return false; };
    const esquinas = (solo, hueso) => { const ps = []; for (const a of actores.values()) { if (solo && a !== solo) continue; for (const m of a.mallas) { if ((hueso && !bajo(m, a.huesos[hueso])) || !aLaVista(m)) continue; const v = ochoDe(m.geometry.boundingBox).map(p => p.applyMatrix4(m.matrixWorld)); if (v[0].distanceToSquared(v[7]) > 1e-6) ps.push(...v); } } return ps; };   // (lo que la animación esconde con escala 0 no cuenta)
    const caja = () => { const b = new THREE.Box3().setFromPoints(esquinas()); return b.isEmpty() ? new THREE.Box3(V(-8, 0, -8), V(8, 16, 8)) : b; };
    const mide = () => { const b = caja(); R = Math.max(1e-3, b.getSize(V()).length() / 2); b.getCenter(centro); piso = Math.min(0, b.min.y); };   // (quien baja del suelo, como Gyarados, lo lleva consigo: la sombra cae a sus pies)
    const ejes = (giro, elev) => { const az = giro * DEG, el = elev * DEG, atras = V(Math.sin(az) * Math.cos(el), Math.sin(el), -Math.cos(az) * Math.cos(el)), ad = atras.clone().negate(), der = V().crossVectors(ad, V(0, 1, 0)).normalize(); return { atras, der, arr: V().crossVectors(der, ad).normalize() }; };
    function aplicaCamara(c) {   // giro 0 = de frente (los modelos miran a −Z)
      const { atras } = ejes(c.giro, Math.max(-89, Math.min(89, c.elev))), o = V(...c.centro);
      camara.fov = c.fov; camara.position.copy(o).addScaledVector(atras, c.dist); camara.up.set(0, 1, 0); camara.lookAt(o);
      const d = camara.position.distanceTo(centro); camara.near = Math.max(c.dist / 200, d - R * 2.5); camara.far = d + R * 12;   // (profundidad ajustada: con mucho margen, las caras casi juntas parpadean)
      camara.updateProjectionMatrix(); camara.updateMatrixWorld();
    }
    // todo el modelo, proyectado, cabe en la fracción `frac` del cuadro, y la silueta queda centrada
    function calculaEncuadre({ giro = -32, elev = 6, frac = 0.8, fov = 32, forma, actor, cabeza } = {}) {
      const c0 = cabeza && (actor || actores.get(estado && estado.elegido) || actores.values().next().value), h0 = c0 && cabezaDe(c0);
      const ps = h0 ? esquinas(c0, h0) : esquinas(actor), { atras, der, arr } = ejes(giro, elev), tan = Math.tan(fov * DEG / 2), ty = tan * frac, tx = tan * (forma || camara.aspect) * (frac > 1 ? frac : Math.min(0.92, frac * 1.1));
      const q = (ps.length ? ps : ochoDe(caja())).map(p => [p.dot(der), p.dot(arr), p.dot(atras)]);
      const med = k => { let a = 1e9, b = -1e9; for (const p of q) { a = Math.min(a, p[k]); b = Math.max(b, p[k]); } return (a + b) / 2; }, c = [med(0), med(1), med(2)]; let d = 0;
      for (let it = 0; it < 12; it++) {
        d = 0; for (const p of q) d = Math.max(d, Math.abs(p[0] - c[0]) / tx + p[2] - c[2], Math.abs(p[1] - c[1]) / ty + p[2] - c[2]);
        let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9; for (const p of q) { const k = d - (p[2] - c[2]), x = (p[0] - c[0]) / k, y = (p[1] - c[1]) / k; x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
        c[0] += (x0 + x1) / 2 * d; c[1] += (y0 + y1) / 2 * d; if (Math.abs(x0 + x1) + Math.abs(y0 + y1) < 1e-4) break;
      }
      const o = V(0, 0, 0).addScaledVector(der, c[0]).addScaledVector(arr, c[1]).addScaledVector(atras, c[2]); return { giro, elev, dist: Math.max(1e-3, d), centro: o.toArray(), fov };
    }
    // ICONOS: todos igual de grandes a la vista. Se mira la silueta pintada, no la caja: lo muy fino (una antena, una liana) no manda,
    // y lo alargado llena el cuadro mientras que lo macizo deja más aire
    async function centraMasa() {
      const N = 96, FINO = 0.1, ALA = 0.18, LLENO = 0.9, MACIZO = 0.74;
      for (let it = 0; it < 4; it++) {
        const d = (await foto({ ancho: N, alto: N, muestras: 1, transparente: true, sinPausas: true })).data, col = new Uint16Array(N), fil = new Uint16Array(N);
        for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) if (d[(y * N + x) * 4 + 3] > 150) { col[x]++; fil[y]++; }
        const tramo = v => { const tope = Math.max(...v), en = min => { let a = 0, b = N - 1; while (a < N && v[a] < min) a++; while (b > a && v[b] < min) b--; return [a, b + 1]; }; if (!tope) return null; const [a, b] = en(1), [c, e] = en(Math.max(1, tope * FINO)), m = (e - c) * ALA; return [Math.max(a, c - m) / N, Math.min(b, e + m) / N]; };
        const X = tramo(col), Y = tramo(fil); if (!X || !Y) return; const w = X[1] - X[0], h = Y[1] - Y[0], s = Math.max(w / LLENO, h / LLENO, Math.sqrt(w * h) / MACIZO), dx = X[0] + X[1] - 1, dy = 1 - Y[0] - Y[1];
        const c = estado.camara, { der, arr } = ejes(c.giro, c.elev), medio = c.dist * Math.tan(c.fov * DEG / 2), o = V(...c.centro).addScaledVector(der, dx * medio).addScaledVector(arr, dy * medio); estado.camara = Object.assign({}, c, { centro: o.toArray(), dist: c.dist * s });
        if (Math.abs(s - 1) < 0.03 && Math.abs(dx) < 0.03 && Math.abs(dy) < 0.03) return;
      }
    }
    // para dar la vuelta: gire como gire, cabe, y el eje queda quieto
    function encuadreVuelta({ giro = -32, elev = 8, frac = 0.84, fov = 32, forma } = {}) {
      const b = caja(), c = b.getCenter(V()), tan = Math.tan(fov * DEG / 2), ps = esquinas().map(p => p.sub(c)); let d = 1e-3;
      for (let g = 0; g < 360; g += 15) { const { atras, der, arr } = ejes(g, elev); for (const p of ps) d = Math.max(d, Math.abs(p.dot(der)) / (tan * (forma || 1) * Math.min(0.94, frac * 1.1)) + p.dot(atras), Math.abs(p.dot(arr)) / (tan * frac) + p.dot(atras)); }
      return { giro, elev, dist: d, centro: c.toArray(), fov };
    }

    // ---------------------------------------------------------------- pintar
    const hayBrillo = () => [...actores.values()].some(a => a.capas.some(m => m.userData.brilla) || (a.ps && a.ps.vivas.some(p => p.E.d.aditivo)));
    const nivelHalo = () => { const b = luzDe().brillo; return b != null ? b : 0.6; };
    function pintaHalo(forma) {   // todo negro menos lo que brilla, difuminado a tres radios
      if (nivelHalo() <= 0 || !hayBrillo()) return false;
      const h = ALTO_HALO, w = Math.max(1, Math.round(h * forma)); if (halos && halos.w !== w) { halos.todos.forEach(x => x.dispose()); halos = null; }
      if (!halos) { const f = { minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter };
        halos = { w, n: rt(w, h, Object.assign({ depthBuffer: true, encoding: THREE.sRGBEncoding }, f)), t: rt(w, h, f), b: [0, 1, 2].map(() => rt(w, h, f)), s: rt(w, h, Object.assign({ type: conFloat ? THREE.HalfFloatType : THREE.UnsignedByteType }, f)) };
        halos.todos = [halos.n, halos.t, ...halos.b, halos.s]; }
      const sv = suelo.visible, cambia = on => { for (const a of actores.values()) { for (const m of a.mallas) m.material = on ? a.negro : a.mat; for (const v of a.velos) v.visible = !on; if (a.ps) { if (on) a.ps.dibuja(camara); a.ps.soloBrillo(on); } } };
      camara.clearViewOffset(); camara.aspect = forma; camara.updateProjectionMatrix(); suelo.visible = false; cambia(true); renderer.setClearColor(0x000000, 1);
      renderer.setRenderTarget(halos.n); renderer.render(escena, camara); renderer.setClearColor(0x000000, 0); cambia(false); suelo.visible = sv;
      const U = mBorron.uniforms; [2, 5, 11].forEach((s, i) => { U.s.value = s; U.img.value = halos.n.texture; U.paso.value.set(1 / w, 0); pasada(mBorron, halos.t); U.img.value = halos.t.texture; U.paso.value.set(0, 1 / h); pasada(mBorron, halos.b[i]); });
      ['a', 'b', 'c'].forEach((k, i) => { mHalo.uniforms[k].value = halos.b[i].texture; }); pasada(mHalo, halos.s); return true;
    }
    function muestra(J, k, T) {   // una pasada más. T = {W, H, x, y}: el trozo dentro de la foto entera; k = 0, sin desplazar
      ponSol(k); camara.setViewOffset(T.W, T.H, T.x + (k ? halton(k, 2) - 0.5 : 0), T.y + (k ? halton(k, 3) - 0.5 : 0), J.w, J.h);
      for (const a of actores.values()) if (a.ps && a.ps.vivas.length) a.ps.dibuja(camara);
      renderer.setRenderTarget(J.p); renderer.render(escena, camara); camara.clearViewOffset();
      const otro = 1 - J.cual, U = mSuma.uniforms; U.antes.value = J.s[J.cual].texture; U.nueva.value = J.p.texture; U.k.value = 1 / (J.n + 1); pasada(mSuma, J.s[otro]); J.cual = otro; J.n++;
    }
    const fondo = { tipo: 1, c1: '#2b2f3a', c2: '#101218', foto: null, url: null, forma: 1 };
    function compone(J, T, brillo, destino, transparente, opaco, marca) {
      const U = mCompone.uniforms; camara.aspect = T.W / T.H; camara.updateProjectionMatrix();
      U.img.value = J.s[J.cual].texture; U.trozo.value.set(T.x / T.W, 1 - (T.y + J.h) / T.H, J.w / T.W, J.h / T.H); U.tipo.value = transparente ? 0 : opaco && !fondo.tipo ? 1 : fondo.tipo; U.marca.value = marca ? 1 : 0; U.c1.value.set(fondo.tipo ? fondo.c1 : colorAuto()); U.c2.value.set(fondo.c2);
      U.foto.value = fondo.foto || negro1; U.formaFoto.value = fondo.forma; U.forma.value = T.W / T.H; U.px.value.set(1 / T.W, 1 / T.H); U.rayo.value.multiplyMatrices(camara.matrixWorld, camara.projectionMatrixInverse); U.ojo.value.copy(camara.position);
      U.brillo.value = brillo ? nivelHalo() : 0; U.halo.value = brillo ? halos.s.texture : negro1; U.nitido.value = brillo ? halos.n.texture : negro1; pasada(mCompone, destino); renderer.setRenderTarget(null);
    }

    // ---------------------------------------------------------------- la vista
    let sucio = true, tSucio = 0, corre = true, oculto = false, muerto = false, ocupado = 0, raf = 0, reloj = performance.now(), haloVivo = false; const oyen = {};
    const avisa = (e, d) => (oyen[e] || []).forEach(f => f(d)), ensucia = () => { sucio = true; tSucio = performance.now(); };
    const animados = () => corre && [...actores.values()].some(a => a.def.animado);
    const enteroDe = J => ({ W: J.w, H: J.h, x: 0, y: 0 });
    function tamaño() {
      const pr = Math.min(window.devicePixelRatio || 1, 2), w = Math.floor(canvas.clientWidth * pr), h = Math.floor(canvas.clientHeight * pr); if (w < 1 || h < 1) return false;
      if (!vivo || vivo.w !== w || vivo.h !== h) { if (vivo) vivo.libera(); vivo = juego(w, h); renderer.setSize(w, h, false); ensucia(); } return true;
    }
    const alDia = () => vivo && vivo.fino && vivo.tS === tSucio;
    function cuadro() {
      if (muerto) return; raf = requestAnimationFrame(cuadro); const ahora = performance.now(), dt = Math.min(0.1, (ahora - reloj) / 1000); reloj = ahora;
      if (oculto || ocupado || !estado || !tamaño()) return;
      const anim = animados(); for (const a of actores.values()) { a.corre = corre && !!a.def.animado; if (a.corre) { a.t += dt; lleva(a, a.t); } }
      const T = enteroDe(vivo);
      if (sucio || anim) { sucio = false; vivo.fino = false; vivo.n = 0; luz(); aplicaCamara(estado.camara); haloVivo = pintaHalo(vivo.w / vivo.h); conResalte(() => muestra(vivo, 0, T)); compone(vivo, T, haloVivo, null, false); avisa('cuadro'); return; }
      if (ahora - tSucio < REPOSO || (alDia() && vivo.n >= MAX_MUESTRAS)) return;
      if (!alDia()) { vivo.fino = true; vivo.tS = tSucio; vivo.n = 0; }
      conResalte(() => muestra(vivo, vivo.n + 1, T)); compone(vivo, T, haloVivo, null, false); avisa('muestra', vivo.n);
    }

    // ---------------------------------------------------------------- la foto
    const leeRT = (d, w, h) => { const b = new Uint8Array(w * h * 4); renderer.readRenderTargetPixels(d, 0, 0, w, h, b); return b; };
    function copia(b, w, h, im, X, Y, tal) {   // del revés (WebGL empieza por abajo) y con el color sin multiplicar por el alfa
      const W = im.width, o = im.data;
      for (let y = 0; y < h; y++) { const s = (h - 1 - y) * w * 4, d = ((Y + y) * W + X) * 4; o.set(b.subarray(s, s + w * 4), d); if (tal) continue;
        for (let i = d; i < d + w * 4; i += 4) { const a = o[i + 3]; if (a && a < 255) { o[i] = o[i] * 255 / a; o[i + 1] = o[i + 1] * 255 / a; o[i + 2] = o[i + 2] * 255 / a; } } }
    }
    async function foto({ ancho, alto, muestras = MAX_MUESTRAS, transparente = false, opaco, marca, señal, progreso, sinPausas }) {
      const im = new ImageData(ancho, alto), xs = [], lado = Math.min(TROZO, renderer.capabilities.maxTextureSize);
      for (let y = 0; y < alto; y += lado) for (let x = 0; x < ancho; x += lado) xs.push([x, y, Math.min(lado, ancho - x), Math.min(lado, alto - y)]);
      camara.aspect = ancho / alto; luz(); aplicaCamara(estado.camara); const br = pintaHalo(ancho / alto); let J = null, fin = null, hecho = 0, t = performance.now();
      const suelta = () => { if (J) { J.libera(); fin.dispose(); J = null; } };
      try {
        for (const [x, y, w, h] of xs) {
          if (!J || J.w !== w || J.h !== h) { suelta(); J = juego(w, h); fin = rt(w, h); } J.n = 0; const T = { W: ancho, H: alto, x, y };
          for (let k = 1; k <= muestras; k++) {
            if (señal && señal.cancelada) throw new Error('cancelado'); muestra(J, muestras === 1 ? 0 : k, T); hecho++;
            if (!sinPausas && performance.now() - t > 40) { if (progreso) progreso(hecho / (xs.length * muestras)); await respira(); t = performance.now(); }
          }
          compone(J, T, br, fin, transparente, opaco, marca); copia(leeRT(fin, w, h), w, h, im, x, y, marca);
        }
      } finally { suelta(); renderer.setRenderTarget(null); if (vivo) camara.aspect = vivo.w / vivo.h; }
      return im;
    }
    // ---------------------------------------------------------------- manos: partes del cuerpo
    const DETALLE = /eye|pupil|lid|iris|brow|teeth|tooth|fang|tongue|mouth|cheek|nostril|expression|_ai\d*$/i, padreDe = (a, h) => { let o = a.huesos[h] && a.huesos[h].parent; while (o && !(o.userData.rest && o.name)) o = o.parent; return o ? o.name : null; };
    // lo señalado se aclara, pero solo en la vista: se cambia el material justo mientras se pinta, y la foto ni se entera
    let luce = null;
    function conResalte(f) {
      const a = luce && actores.get(luce.id), g = a && a.huesos[luce.hueso]; if (!g) return f();
      if (!a.claro) { a.claro = a.mat.clone(); if (window.uvCentroid) window.uvCentroid(a.claro); hombro(a.claro); } a.claro.map = a.mat.map; a.claro.emissive.set(luce.color).convertSRGBToLinear().multiplyScalar(0.16);
      const ms = a.mallas.filter(m => bajo(m, g)); for (const m of ms) m.material = a.claro; try { return f(); } finally { for (const m of ms) m.material = a.mat; }
    }
    // gira un hueso como una bola que se empuja: de lado, alrededor de la vertical; arriba y abajo, alrededor del eje horizontal de la cámara
    function agarra(id, h) {
      const a = actores.get(id), g = a.huesos[h], qw = g.getWorldQuaternion(new THREE.Quaternion()), qp = g.parent.getWorldQuaternion(new THREE.Quaternion()).invert(), p = (a.def.pose || {})[h] || [0, 0, 0], base = ['x', 'y', 'z'].map((k, i) => g.rotation[k] - p[i] * DEG), { der } = ejes(estado.camara.giro, estado.camara.elev);
      const corto = v => ((v + 180) % 360 + 360) % 360 - 180;
      return { gira(dx, dy) { const q = new THREE.Quaternion().setFromAxisAngle(V(0, 1, 0), dx * 0.01).multiply(new THREE.Quaternion().setFromAxisAngle(der, dy * 0.01)), e = new THREE.Euler().setFromQuaternion(qp.clone().multiply(q).multiply(qw), 'ZYX');
        // (los mismos giros se pueden escribir de dos maneras: la de números más pequeños, para que los deslizadores no den saltos)
        const c = [[e.x, e.y, e.z], [e.x + Math.PI, Math.PI - e.y, e.z + Math.PI]].map(v => v.map((x, i) => +corto((x - base[i]) / DEG).toFixed(1))), t = v => v.reduce((s, x) => s + Math.abs(x), 0); return t(c[0]) <= t(c[1]) ? c[0] : c[1]; } };
    }
    // una cosa cada vez: capturas, miniaturas y cambios de escena hacen cola, y la vista espera
    let cola = Promise.resolve();
    const enCola = f => { const p = cola.then(async () => { if (muerto) throw new Error('cerrado'); ocupado++; try { return await f(); } finally { ocupado--; ensucia(); } }); cola = p.catch(() => {}); return p; };

    // ---------------------------------------------------------------- el estado manda
    let turno = 0; const claveDe = d => JSON.stringify(d.fuente) + (d.shiny && d.fuente.tipo === 'pack' ? '*' : '');
    async function prepara(e) {   // carga lo que falte SIN tocar la escena
      const nuevos = [], f = e.fondo || {}; let img = null;
      const trabajos = e.actores.map(async d => { const a = actores.get(d.id); if (a && a.clave === claveDe(d)) return; const n = await carga(d); n.clave = claveDe(d); nuevos.push([d.id, n]); });
      if (f.url && fondo.url !== f.url) trabajos.push(new Promise((r, j) => new THREE.TextureLoader().load(f.url, t => { img = t; r(); }, undefined, () => j(new Error('No se pudo abrir la imagen del fondo')))));
      const hechos = await Promise.allSettled(trabajos), tira = () => { nuevos.forEach(x => x[1].libera()); if (img) img.dispose(); }, mal = hechos.find(x => x.status === 'rejected');
      if (mal) { tira(); throw mal.reason; } return { nuevos, img, tira };
    }
    const TIPOS = { transparente: 0, liso: 1, auto: 1, degradado: 2, foco: 3, imagen: 4, pano: 5 };
    function aplica(e, { nuevos, img }) {
      const quedan = new Set(e.actores.map(d => d.id)); for (const [id, a] of [...actores]) if (!quedan.has(id) || nuevos.some(n => n[0] === id)) { a.libera(); actores.delete(id); }
      for (const [id, a] of nuevos) { actores.set(id, a); escena.add(a.grupo); }
      for (const d of e.actores) {
        const a = actores.get(d.id), x = a.def; a.def = d; a.corre = corre && !!d.animado;
        a.rehaz = !x || x.anim !== d.anim || x.cara !== d.cara || x.postura !== d.postura || x.x !== d.x || x.z !== d.z || x.escala !== d.escala || x.particulas !== d.particulas;
        if (!x || !a.corre || x.t !== d.t || x.anim !== d.anim) a.t = d.t != null ? d.t : 0; lleva(a, a.t);
      }
      estado = e; mide(); const f = e.fondo || {};
      if (img || (!f.url && fondo.foto)) { if (fondo.foto) fondo.foto.dispose(); fondo.foto = null; fondo.url = null; }
      if (img) { img.minFilter = img.magFilter = THREE.LinearFilter; img.generateMipmaps = false; if (f.tipo === 'pano' && gl2) img.wrapS = THREE.RepeatWrapping; fondo.foto = img; fondo.forma = img.image.width / img.image.height; fondo.url = f.url; }
      fondo.tipo = TIPOS[f.tipo] != null ? TIPOS[f.tipo] : 1; fondo.c1 = f.tipo === 'auto' || !f.color ? colorAuto() : f.color; fondo.c2 = f.color2 || '#101218';
      // sin cámara, o con una que pide reencuadre (cambió la pose o la forma y el usuario no la ha movido): se calcula
      const c = e.camara; if (!c || c.pide) { if (tamaño()) camara.aspect = vivo.w / vivo.h; e.camara = Object.assign({ auto: true }, calculaEncuadre(c ? { giro: c.giro, elev: c.elev, fov: c.fov, frac: c.frac, cabeza: c.cabeza } : {}), c ? { frac: c.frac, cabeza: c.cabeza } : {}); } ensucia();
    }
    async function pon(e) {   // gana la última petición; si la carga falla, la escena se queda como estaba
      const yo = ++turno; let c; try { c = await prepara(e); } catch (x) { if (yo !== turno) return false; throw x; }
      return enCola(async () => { if (yo !== turno) { c.tira(); return false; } if (c.nuevos.length) aplica(e, c); else aplica(e, await prepara(e)); return true; });   // true: se aplicó; false: la adelantó otra
    }

    // el fondo acorde: el tono que más ocupa en la skin, apagado y lejos de la claridad del modelo
    function colorAuto() {
      const a = actores.get(estado && estado.elegido) || actores.values().next().value; if (!a || !a.mat.map || !a.mat.map.image) return '#2b2f3a';
      const q = a.def.shiny ? 's' : 'n'; if (a.auto[q]) return a.auto[q];
      const img = a.mat.map.image, c = document.createElement('canvas'); c.width = img.width; c.height = img.height; const g = c.getContext('2d'); g.drawImage(img, 0, 0);
      const d = g.getImageData(0, 0, c.width, c.height).data, cubos = new Float32Array(36); let vS = 0, vN = 0, cr = 0;
      for (let i = 0; i < d.length; i += 4) {
        if (d[i + 3] < 128) continue; const r = d[i] / 255, gg = d[i + 1] / 255, b = d[i + 2] / 255, mx = Math.max(r, gg, b), mn = Math.min(r, gg, b), s = mx ? (mx - mn) / mx : 0; vS += mx; vN++; if (s < 0.18 || mx < 0.15) continue; cr++;
        let h = mx === r ? (gg - b) / (mx - mn) : mx === gg ? 2 + (b - r) / (mx - mn) : 4 + (r - gg) / (mx - mn); h = (h * 60 + 360) % 360; cubos[Math.floor(h / 10) % 36] += Math.sqrt(s);
      }
      const peso = k => cubos[k] + 0.5 * (cubos[(k + 35) % 36] + cubos[(k + 1) % 36]); let m = 0; for (let k = 1; k < 36; k++) if (peso(k) > peso(m)) m = k;
      const tono = cr ? m * 10 + 5 : 225, sat = cr / Math.max(1, vN) > 0.08 ? 0.46 : 0.22, v = (vN ? vS / vN : 0.5) > 0.45 ? 0.32 : 0.6, f = k => { const w = (k + tono / 60) % 6; return v - v * sat * Math.max(0, Math.min(w, 4 - w, 1)); };
      return a.auto[q] = '#' + [f(5), f(3), f(1)].map(x => Math.round(x * 255).toString(16).padStart(2, '0')).join('');
    }

    // ---------------------------------------------------------------- tocar
    const rayo = new THREE.Raycaster(), alfas = new WeakMap();
    function opaco(h) {
      const t = h.object.material.map; if (!t || !t.image || !h.uv) return true; let d = alfas.get(t.image);
      if (!d) { const c = document.createElement('canvas'); c.width = t.image.width; c.height = t.image.height; const g = c.getContext('2d'); g.drawImage(t.image, 0, 0); d = g.getImageData(0, 0, c.width, c.height); alfas.set(t.image, d); }
      const x = Math.min(d.width - 1, Math.max(0, Math.floor(h.uv.x * d.width))), y = Math.min(d.height - 1, Math.max(0, Math.floor((1 - h.uv.y) * d.height))); return d.data[(y * d.width + x) * 4 + 3] > 127;
    }
    const apunta = (x, y) => { camara.aspect = canvas.clientWidth / canvas.clientHeight; camara.updateProjectionMatrix(); rayo.setFromCamera({ x: x / canvas.clientWidth * 2 - 1, y: 1 - y / canvas.clientHeight * 2 }, camara); return rayo; };

    const M = {
      camara, pon, caja, colorAuto, calculaEncuadre,
      get estado() { return estado; }, get quieto() { return !sucio && !ocupado && !animados(); }, get muestras() { return alDia() ? vivo.n : 0; },
      actores: () => [...actores.values()].map(a => ({ id: a.def.id, fuente: a.fuente, skin: a.skin, t: a.t, huesos: Object.keys(a.huesos) })),
      tiempo: id => { const a = actores.get(id); return a ? a.t : 0; }, duracion: (id, clip) => { const a = actores.get(id), c = a && a.clips[clip]; return c ? c.length || 0 : 0; },
      encuadra(o = {}) { const c = calculaEncuadre(Object.assign({}, o, { actor: o.id != null ? actores.get(o.id) : undefined })); M.ponCamara(Object.assign({}, estado.camara, c)); return estado.camara; },
      ponCamara(c) { estado.camara = c; aplicaCamara(c); ensucia(); },
      agarra, posaViva(id, h, p) { const a = actores.get(id); if (!a) return; a.def.pose = Object.assign({}, a.def.pose, { [h]: p }); posa(a, a.t); ensucia(); },
      huesoBueno(id, h) { const a = actores.get(id); while (DETALLE.test(h)) { const p = padreDe(a, h); if (!p) break; h = p; } return h; },   // un párpado o la boca llevan a la cabeza
      padre: (id, h) => { const a = actores.get(id); return a ? padreDe(a, h) : null; }, dentro: (id, h, mayor) => { const a = actores.get(id); return !!a && bajo(a.huesos[h], a.huesos[mayor]); },
      resalta(id, hueso, color) { const n = id == null ? null : { id, hueso, color }; if (JSON.stringify(n) === JSON.stringify(luce)) return; luce = n; ensucia(); },
      // dónde cae en pantalla (−1…1) un punto del modelo pegado a un hueso
      puntoDe(id, h, p) { const g = actores.get(id).huesos[h], q = g.userData.bone.pivot || [0, 0, 0]; return g.localToWorld(V(-(p[0] - q[0]), p[1] - q[1], p[2] - q[2])).project(camara).toArray(); },
      cabeza: id => { const a = actores.get(id); return a ? cabezaDe(a) || null : null; }, encuadreVuelta,
      mueve(id, d) { const a = actores.get(id); if (!a) return; Object.assign(a.def, d); a.grupo.position.set(a.def.x || 0, a.def.y || 0, a.def.z || 0); a.grupo.updateMatrixWorld(true); ensucia(); },   // en vivo, mientras se arrastra
      // fotograma a fotograma, a su ritmo exacto (no al de la pantalla). La vuelta gira la cámara CON sus luces: es como girar al Pokémon
      graba: (o, cada) => enCola(async () => {
        const ts = [...actores.values()].map(a => [a, a.t]), cam = estado.camara, N = Math.max(1, Math.round(o.segundos * o.fps));
        try { for (let i = 0; i < N; i++) {
          if (o.señal && o.señal.cancelada) throw new Error('cancelado');
          for (const [a, t] of ts) { const desde0 = o.anima && a.def.anim && !a.def.animado; a.corre = !!a.def.animado || !!o.anima; lleva(a, desde0 ? i / o.fps : a.corre ? t + i / o.fps : t); }   // `anima`: un ataque parado se graba entero, desde el principio
          estado.camara = Object.assign({}, cam, { giro: cam.giro + (o.vuelta ? 360 * i / N : o.vaiven ? o.vaiven * Math.sin(2 * Math.PI * i / N) : 0) });
          await cada(await foto(Object.assign({}, o, { progreso: null, sinPausas: true })), i, N); if (o.progreso) o.progreso((i + 1) / N); await respira(); } }
        finally { estado.camara = cam; aplicaCamara(cam); for (const [a, t] of ts) lleva(a, t); }
      }),
      toca(x, y) {
        const ms = []; for (const a of actores.values()) ms.push(...a.mallas.filter(aLaVista)); const h = apunta(x, y).intersectObjects(ms, false).find(opaco); if (!h) return null;
        let o = h.object; while (o && !(o.userData.rest && o.name)) o = o.parent; let g = h.object; while (g.parent && g.parent !== escena) g = g.parent;
        return { actor: [...actores.values()].find(q => q.grupo === g).def.id, hueso: o ? o.name : null, punto: h.point };
      },
      suelo(x, y, alto = 0) { const p = V(); return apunta(x, y).ray.intersectPlane(new THREE.Plane(V(0, 1, 0), -alto), p) ? p : null; },
      animado(si) { corre = si; ensucia(); }, muestra(si) { oculto = !si; ensucia(); },
      captura: o => enCola(async () => {
        const ts = [...actores.values()].map(a => [a, a.t]); for (const [a, t] of ts) { a.corre = !!a.def.animado || o.t != null; lleva(a, o.t != null ? o.t : t); }
        try { return await foto(o); } finally { if (o.t != null && !o.sigue) for (const [a, t] of ts) lleva(a, t); }
      }),
      vista: () => enCola(async () => {
        if (!tamaño()) throw new Error('sin lienzo'); const J = vivo, T = enteroDe(J); luz(); aplicaCamara(estado.camara); const br = pintaHalo(J.w / J.h); if (!alDia() || !J.n) { J.n = 0; J.fino = false; conResalte(() => muestra(J, 0, T)); }
        const f = rt(J.w, J.h), im = new ImageData(J.w, J.h); compone(J, T, br, f, false); copia(leeRT(f, J.w, J.h), J.w, J.h, im, 0, 0); f.dispose(); return im;
      }),
      miniatura: (e, lado = 160, o = {}) => enCola(async () => {
        const señal = o.señal || {}; if (señal.cancelada) throw new Error('cancelado'); const c = await prepara(e); if (señal.cancelada) { c.tira(); throw new Error('cancelado'); }
        // los que no salen en la miniatura se apartan un momento, sin soltarlos: recargarlos dejaba la escena sin ellos medio segundo
        const antes = estado, ts = new Map([...actores].map(([i, a]) => [i, a.t])), asp = camara.aspect, orden = [...actores.keys()], aparte = orden.filter(i => !e.actores.some(d => d.id === i)).map(i => [i, actores.get(i)]); let im;
        for (const [i, a] of aparte) { actores.delete(i); escena.remove(a.grupo); if (a.ps) a.ps.visible(false); }
        try {
          const x = Object.assign({}, e, { actores: e.actores.map(d => Object.assign({}, d, { animado: false })), camara: e.camara || { giro: 0, elev: 0, dist: 1, centro: [0, 0, 0], fov: 32 } }); aplica(x, c);
          if (!e.camara) estado.camara = calculaEncuadre(Object.assign({ forma: 1, frac: 0.84 }, o.encuadre)); if (!e.camara && o.encuadre && o.encuadre.masa) await centraMasa(); im = await foto({ ancho: lado, alto: lado, muestras: o.muestras || 4, sinPausas: true });
        } finally { for (const [i, a] of aparte) { actores.set(i, a); escena.add(a.grupo); if (a.ps) a.ps.visible(true); } for (const i of orden) { const a = actores.get(i); if (a) { actores.delete(i); actores.set(i, a); } } if (antes) { aplica(antes, await prepara(antes)); for (const [i, t] of ts) { const a = actores.get(i); if (a && a.t !== t) { a.t = t; lleva(a, t); } } } camara.aspect = asp; }
        const k = document.createElement('canvas'); k.width = k.height = lado; k.getContext('2d').putImageData(im, 0, 0); return k.toDataURL();
      }),
      memoria: () => ({ geometries: renderer.info.memory.geometries, textures: renderer.info.memory.textures }),
      on(e, f) { (oyen[e] = oyen[e] || []).push(f); return M; }, invalida: ensucia,
      libera() { muerto = true; cancelAnimationFrame(raf); for (const a of actores.values()) a.libera(); actores.clear(); if (vivo) vivo.libera(); if (halos) halos.todos.forEach(x => x.dispose()); if (fondo.foto) fondo.foto.dispose(); renderer.dispose(); renderer.forceContextLoss(); },
    };
    canvas.addEventListener('webglcontextlost', e => e.preventDefault()); canvas.addEventListener('webglcontextrestored', ensucia);
    raf = requestAnimationFrame(cuadro); return M;
  };
})();
