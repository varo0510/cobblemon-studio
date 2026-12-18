// Las fotos de referencia: las hace Cobblemon Studio v0.5.2 (su propio código, en un Chrome sin ventana) y deja la lista de escenas
// para que `foto lista` haga las mismas.
//   node --experimental-websocket --no-warnings pruebas/referencia.mjs <cobblemon-studio> <clon de cobblemon-assets> <skins> <salida> [modelos|skins|escenas] [filtro]
import fs from 'node:fs'; import path from 'node:path'; import { pathToFileURL } from 'node:url';
const [, , STUDIO, REPO, SKINS, SALIDA, SOLO, FILTRO] = process.argv;
const de = f => import(pathToFileURL(path.join(STUDIO, 'tools/pruebas', f)).href);
const { prueba, fin } = await de('arnes.mjs'), { nativo, deRepo } = await de('nativo.mjs');
const LADO = 512, HILOS = 4, filtro = new RegExp(FILTRO || '.');
const modelos = nativo().list_models().models, get_model = deRepo(REPO);
const cob = n => { const m = modelos.find(x => x.name === n); if (!m) throw new Error('no hay ' + n); return { tipo: 'cobblemon', geo: m.geo, nombre: n }; };
const actor = (fuente, mas) => ({ id: 1, fuente, escala: 1, t: 0.6, ...mas });
const escena = (actores, mas) => ({ v: 1, actores: [].concat(actores), elegido: 1, luz: { estilo: 'estudio' }, fondo: { tipo: 'transparente' }, camara: null, ...mas });

const tandas = {
  // todos los modelos, de pie y en combate
  modelos: () => modelos.flatMap((m, i) => ['standing', 'battle'].map(postura => ({ id: `${String(i).padStart(4, '0')}_${m.name}_${postura}`, escena: escena(actor({ tipo: 'cobblemon', geo: m.geo, nombre: m.name }, { postura })) }))),
  // todas las skins: de pie, shiny y con una acción que suelte partículas (lo dice el navegador, que sabe leerlas)
  skins: () => {
    const packs = []; const mira = (d, h) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { if (!e.isDirectory() || /^(descartadas|node_modules|\.git|__pycache__)$/.test(e.name)) continue; const p = path.join(d, e.name);
      if (fs.existsSync(path.join(p, 'assets/cobblemon/bedrock'))) packs.push(p.replace(/\\/g, '/')); else if (h < 5) mira(p, h + 1); } }; mira(SKINS, 0);
    return packs.map(raiz => ({ raiz }));
  },
  escenas: () => {
    const luces = ['estudio', 'suave', 'retrato', 'cine', 'dramatico', 'atardecer', 'noche', 'plano', 'envolvente'], foto = path.resolve(SALIDA, '..', 'fondo.png').replace(/\\/g, '/'), e = (id, actores, mas, tam) => ({ id, escena: escena(actores, mas), ...tam });
    return [...luces.map(l => e('luz_' + l, actor(cob('lucario')), { luz: { estilo: l }, fondo: { tipo: 'auto' } })),
      e('luz_a_mano', actor(cob('umbreon'), { shiny: true }), { luz: { estilo: 'cine', sol: { i: 2, color: '#ff8040', dir: [1, 0.4, -0.6] }, relleno: { i: 0.6 }, cielo: { i: 0.5, arriba: '#4060ff' }, expo: 1.3, calidez: 0.5, brillo: 1.4, sombra: 0.8, suavidad: 2.5 }, fondo: { tipo: 'liso', color: '#8a8e98' } }),
      e('luz_fija', actor(cob('charizard')), { luz: { estilo: 'retrato', fija: 60, propia: false }, fondo: { tipo: 'liso', color: '#ece7dc' }, camara: { giro: 120, elev: 20, dist: 160, centro: [0, 20, 0], fov: 32 } }),
      e('fondo_degradado', actor(cob('gengar')), { fondo: { tipo: 'degradado', color: '#6fb1e6', color2: '#e6f2fa' } }, { ancho: 640, alto: 360 }), e('fondo_foco', actor(cob('gengar')), { fondo: { tipo: 'foco' } }, { ancho: 640, alto: 360 }), e('fondo_foco_alto', actor(cob('gengar')), { fondo: { tipo: 'foco', color: '#ffc3d8', color2: '#d96fa0' } }, { ancho: 360, alto: 640 }),
      e('fondo_imagen', actor(cob('gengar')), { fondo: { tipo: 'imagen', url: foto } }, { ancho: 640, alto: 360 }), e('fondo_360', actor(cob('gengar')), { fondo: { tipo: 'pano', url: foto }, camara: { giro: -140, elev: 25, dist: 90, centro: [0, 10, 0], fov: 60 } }, { ancho: 640, alto: 360 }),
      e('grupo', [actor(cob('pikachu_cap_male'), { x: -20, z: -14, giro: 20 }), { ...actor(cob('gyarados_male'), { x: 34, z: 30, escala: 0.8, postura: 'battle' }), id: 2 }, { ...actor(cob('solosis'), { x: -44, y: 12, z: 10, escala: 1.5, giro: -40 }), id: 3 }], { fondo: { tipo: 'auto' } }, { ancho: 960, alto: 540 }),
      e('pose_a_mano', actor(cob('lucario'), { pose: { head: [10, 35, -8], arm_left: [-60, 0, 20], arm_right: [0, 0, 45] }, escala: 1.4, giro: 30 }), { fondo: { tipo: 'auto' } }),
      e('mezcla_y_cara', actor(cob('eevee_male'), { anim: 'animation.eevee.cry', t: 0.7, base: 'animation.eevee.sleep', baseT: 0.5, cara: 'animation.eevee.happy' }), { fondo: { tipo: 'auto' } }),
      e('lente_larga', actor(cob('bulbasaur_male'), { anim: 'animation.bulbasaur.faint', t: 0.9 }), { camara: { giro: -32, elev: 48, dist: 900, centro: [0, 8, 0], fov: 4 } }), e('por_trozos', actor(cob('vivillon')), { fondo: { tipo: 'foco' } }, { ancho: 2300, alto: 2100 })];
  },
};

// (el azar de las partículas, con semilla: el mismo que lleva la app nueva, y la misma semilla en cada escena)
const carga = `const azar=s=>{let a=s>>>0;return()=>{a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}};
for(const u of ['/vendor/three.min.js','/geo-three-reference.js','/anim-bedrock.js','/estudio/skin.js','/estudio/particulas.js','/estudio/ajustes.js','/estudio/motor.js']){let t=await fetch(u).then(r=>r.text());if(/particulas/.test(u)){const n=t.replace('Math.random()','window.azar()').replace('S.vivas = []; S.emisores = [];','S.vivas = []; S.emisores = []; window.azar = window.siembra(1);');if(n===t||!n.includes('siembra'))throw new Error('particulas.js ha cambiado');t=n}const s=document.createElement('script');s.textContent=t;document.head.append(s)}
window.siembra=azar;window.azar=azar(1);document.body.innerHTML='<canvas style="width:400px;height:400px"></canvas>';const lienzo=document.querySelector('canvas');window.m=Estudio.creaMotor(lienzo);m.animado(false);
window.hace=async c=>{const A=c.ancho||${LADO},B=c.alto||${LADO},k=400/Math.max(A,B);lienzo.style.width=Math.round(A*k)+'px';lienzo.style.height=Math.round(B*k)+'px';const e=JSON.parse(JSON.stringify(c.escena));
  if(e.fondo.url)e.fondo.url='/_fondo.png';await m.pon({v:1,actores:[],luz:{},fondo:{},camara:null});if(!e.camara)e.camara=null;await m.pon(e);if(!c.escena.camara)m.encuadra({forma:A/B});
  const im=await m.captura({ancho:A,alto:B,muestras:32}),x=document.createElement('canvas');x.width=A;x.height=B;x.getContext('2d').putImageData(im,0,0);return x.toDataURL()};
window.deSkins=async raiz=>{const fu=Estudio.Skin.fuenteCarpeta(raiz),o=[];for(const a of await Estudio.Skin.aspectos(fu,true)){const fuente={tipo:'pack',raiz,...a},n=raiz.split('/').slice(-3).join('_').replace(/_pack$/,'')+'_'+a.especie+(a.aspecto?'_'+a.aspecto:'');let s;try{s=await Estudio.Skin.abre(fuente,false)}catch(e){o.push({id:n,mal:e.message});continue}
  const an=s.anim.animations,con=Object.keys(an).filter(k=>an[k].particle_effects),accion=con.find(k=>/special$/.test(k))||con.find(k=>/physical|status/.test(k))||con[0];o.push({id:n,fuente,t:.6});if(s.texturaShiny)o.push({id:n+'_shiny',fuente,t:.6,shiny:true});o.push({id:n+'_combate',fuente,t:.6,postura:'battle'});
  if(accion)o.push({id:n+'_accion',fuente,anim:accion,t:+((Math.max(...Object.keys(an[accion].particle_effects).map(parseFloat),0)||0)+.35).toFixed(2)})}return o};`;

fs.mkdirSync(SALIDA, { recursive: true });
for (const [que, f] of Object.entries(tandas)) {
  if (SOLO && SOLO !== que) continue;
  const dir = path.join(SALIDA, que), t0 = Date.now(); fs.mkdirSync(dir, { recursive: true });
  let cola = f().filter(c => c.raiz || filtro.test(c.id)); const casos = [], mal = [];
  await Promise.all(Array.from({ length: Math.min(HILOS, cola.length) }, () => prueba('/vacia.html', async p => {
    await p.ev(carga); if (que === 'escenas') await p.ev(`const f=THREE.TextureLoader.prototype.load;THREE.TextureLoader.prototype.load=function(u,...r){return f.call(this,u==='/_fondo.png'?${JSON.stringify(fs.existsSync(path.join(SALIDA, '..', 'fondo.png')) ? 'data:image/png;base64,' + fs.readFileSync(path.join(SALIDA, '..', 'fondo.png')).toString('base64') : '')}:u,...r)}`);
    for (let c; (c = cola.shift());) {
      let suyos = [c]; if (c.raiz) suyos = (await p.ev(`return deSkins(${JSON.stringify(c.raiz)})`)).filter(x => filtro.test(x.id)).map(({ id, mal, fuente, ...mas }) => mal ? { id, mal } : { id: id.replace(/[^a-zA-Z0-9_+.-]/g, '_'), escena: escena(actor(fuente, mas)) });
      for (const x of suyos) { if (x.mal) { mal.push(x.id + ': ' + x.mal); continue; }
        try { const u = await p.ev(`return hace(${JSON.stringify(x)})`); fs.writeFileSync(path.join(dir, x.id + '.png'), Buffer.from(u.split(',')[1], 'base64')); casos.push({ ancho: LADO, alto: LADO, ...x }); } catch (e) { mal.push(x.id + ': ' + e.message.split('\n')[0]); } }
    }
  }, { invoke: { ...nativo(), get_model } })));
  casos.sort((a, b) => a.id < b.id ? -1 : 1); fs.writeFileSync(path.join(SALIDA, que + '.json'), JSON.stringify(casos));
  console.log(`${que}: ${casos.length} fotos de referencia en ${((Date.now() - t0) / 1000).toFixed(0)} s; no se han podido hacer ${mal.length}`, mal.slice(0, 12));
}
fin();
