// Lector de skins, partículas y GIF sin globales.
import fs from 'node:fs'; import { prueba, ok, fin } from './arnes.mjs';
const carga = `for(const u of ['/vendor/three.min.js','/geo-three-reference.js','/anim-bedrock.js','/estudio/skin.js','/estudio/particulas.js','/estudio/gif.js'])await new Promise((r,j)=>{const s=document.createElement('script');s.src=u;s.onload=r;s.onerror=()=>j(new Error('no carga '+u));document.head.appendChild(s)});
 window.png=(c,w=16,h=16)=>{const k=document.createElement('canvas');k.width=w;k.height=h;const g=k.getContext('2d');g.fillStyle=c;g.fillRect(0,0,w,h);return k.toDataURL()};
 window.geo={'minecraft:geometry':[{description:{texture_width:16,texture_height:16},bones:[{name:'head',pivot:[0,0,0],cubes:[{origin:[-4,0,-4],size:[8,8,8],uv:[0,0]}]}]}]};`;
await prueba('/estudio.html', async p => {
  await p.ev(carga);
  const s = await p.ev(`const s=await Estudio.Skin.deModelo({geo,textura:png('#f00'),shiny:png('#00f'),capas:[{frames:[png('#0f0'),png('#ff0')],shiny:null}],animacion:{animations:{'animation.x.ground_idle':{loop:true,bones:{}},'animation.x.battle_idle':{loop:true,bones:{}},'animation.x.cry':{bones:{}}}},nombre:'x_male'});
    const i=await Estudio.Skin.cargaTex(await s.fuente.imagen(s.textura.frames[0]));
    return {av:s.avisos,w:i.image.width,pie:Estudio.Skin.postura(s,'standing').clips,lucha:Estudio.Skin.postura(s,'battle').clips,grito:Estudio.Skin.accion(s,null,'cry').clip,sh:!!s.texturaShiny,capas:s.capas.map(c=>c.frames.length),capasSh:s.capasShiny.map(c=>c.frames.length)}`);
  ok('modelo suelto completo: posturas, acción, shiny y brillo', !s.av.length && s.w === 16 && s.pie[0] === 'animation.x.ground_idle' && s.lucha[0] === 'animation.x.battle_idle' && s.grito === 'animation.x.cry' && s.sh && s.capas[0] === 2 && s.capasSh[0] === 2, s);
  const r = await p.ev(`const a=await Estudio.Skin.deModelo({geo,textura:png('#f00'),nombre:'a'}),b=await Estudio.Skin.deModelo({geo,nombre:'b',animacion:{animations:{'animation.b.swim':{loop:true,bones:{}}}}}),c=await Estudio.Skin.deModelo({geo,nombre:'c',textura:'data:image/png;base64,AAAA'});
    const pinta=async s=>(await Estudio.Skin.cargaTex(await s.fuente.imagen(s.textura.frames[0]))).image.width>0;
    return [a.avisos,b.avisos,c.avisos,await pinta(b),await pinta(c),Estudio.Skin.postura(a,'standing'),Estudio.Skin.postura(b,'standing').clips]`);
  ok('sin animación: avisa y no falla', r[0].join() === 'sin-animacion' && r[5] && r[5].clips.length === 0, r);
  ok('sin textura o rota: avisa y pinta una de relleno', r[1].join() === 'sin-textura' && r[2].includes('textura-rota') && r[3] && r[4], r);
  ok('sin idle de pie: usa la primera animación', r[6][0] === 'animation.b.swim', r[6]);
  const e = await p.ev(`let m='';try{await Estudio.Skin.deModelo({geo:{},nombre:'z'})}catch(x){m=x.message}return m`); ok('un archivo que no es un modelo lo dice claro', /no es un modelo/i.test(e), e);
  const g = await p.ev(`const G=Estudio.Gif(32,10);for(let i=0;i<3;i++){const d=new Uint8ClampedArray(32*32*4);for(let k=0;k<d.length;k+=4){d[k]=i*80;d[k+1]=90;d[k+3]=255}await G.añade(d)}const b=new Uint8Array(await (await G.saca(0)).arrayBuffer());return String.fromCharCode(...b.slice(0,6))+b[6]+','+b[b.length-1]`); ok('GIF válido', g === 'GIF89a32,59', g);
  const q = await p.ev(`const e=new THREE.Scene(),P=Estudio.Particulas.crea({escena:e});const s={fuente:{imagen:async()=>png('#fff')},particulas:{chispa:{particle_effect:{description:{identifier:'cobblemon:chispa',basic_render_parameters:{texture:'textures/particles/c'}},components:{'minecraft:emitter_rate_instant':{num_particles:5},'minecraft:particle_lifetime_expression':{max_lifetime:1}}}}}};
    await P.carga(s);P.reset();P.emite('chispa',()=>new THREE.Vector3(),null,0,'a');P.avanza(0,.1);const v=P.vivas.length;P.avanza(.1,2);const c=new THREE.PerspectiveCamera();P.dibuja(c);const fin=P.vivas.length,en=e.children.length;P.libera();return [v,fin,en,e.children.length]`); ok('partículas en su propia escena: nacen, mueren y se liberan', q.join() === '5,0,1,0', q);
});
const PACK = 'D:/Kyobble2/herramientas/skins/acogedor/espeon_acogedor/pack';
if (fs.existsSync(PACK)) await prueba('/estudio.html', async p => {
  await p.ev(carga);
  const r = await p.ev(`const f=Estudio.Skin.fuenteCarpeta(${JSON.stringify(PACK)}),a=await Estudio.Skin.aspectos(f),s=await Estudio.Skin.lee(f,a[0]);return {a,e:s.especie,pie:!!Estudio.Skin.postura(s,'standing'),t:s.textura.frames[0],capas:s.capas.length}`);
  ok('skin de un pack real', r.a[0].especie === 'espeon' && r.a[0].aspecto === 'acogedor' && r.e === 'espeon' && r.pie && /\.png$/.test(r.t) && r.capas > 0, r);
}, { invoke: (await import('./nativo.mjs')).nativo() }); else console.log('  (sin la skin de muestra: se salta)');
fin();
