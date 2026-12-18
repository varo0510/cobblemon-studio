// Cubos y texturas como los pinta el juego: mapeado con su signo y sus decimales, espejo, opacidad mínima, capas y series animadas.
import { prueba, ok, fin } from './arnes.mjs'; import { nativo, deRepo, geoDe } from './nativo.mjs'; import fs from 'node:fs';
const carga = `for(const u of ['/vendor/three.min.js','/geo-three-reference.js','/anim-bedrock.js','/estudio/skin.js','/estudio/particulas.js','/estudio/ajustes.js','/estudio/motor.js'])await new Promise((r,j)=>{const s=document.createElement('script');s.src=u;s.onload=r;s.onerror=j;document.head.appendChild(s)});document.body.innerHTML='<canvas style="width:200px;height:200px"></canvas>';window.m=Estudio.creaMotor(document.querySelector('canvas'));
window.tex=f=>{const c=document.createElement('canvas');c.width=c.height=32;const g=c.getContext('2d');f(g);return c.toDataURL()};window.liso=(c,a)=>tex(g=>{g.globalAlpha=a==null?1:a;g.fillStyle=c;g.fillRect(0,0,32,32)});
window.geo=(...cubes)=>({'minecraft:geometry':[{description:{texture_width:32,texture_height:32},bones:[{name:'body',pivot:[0,0,0],cubes}]}]});
// las caras de un cubo: de cada una, su rectángulo en la textura (en píxeles), por el lado al que mira de verdad
window.caras=cubo=>{const G=geoToThreeGroup(geo(cubo),new THREE.Texture());let e;G.traverse(o=>{if(o.isMesh)e=o.geometry});const u=e.attributes.uv.array,o={};['este','oeste','arriba','abajo','sur','norte'].forEach((n,i)=>{const x=[],y=[];for(let k=0;k<4;k++){x.push(u[(i*4+k)*2]*32);y.push(32-u[(i*4+k)*2+1]*32)}o[n]=[x[0],Math.min(...y),x[1],Math.max(...y)].map(v=>Math.round(v*10)/10)});return o};
window.ve=async(d,mas)=>{Estudio.archivos.a=d;Estudio.Skin.olvida({tipo:'archivo',clave:'a'});await m.pon({v:1,actores:[],luz:{},fondo:{},camara:null});await m.pon({v:1,actores:[{id:1,fuente:{tipo:'archivo',clave:'a'},escala:1,t:0,...mas}],elegido:1,luz:{estilo:'envolvente',brillo:0,sombra:0},fondo:{tipo:'liso',color:'#000000'},camara:null});m.encuadra({giro:0,elev:0});const i=await m.captura({ancho:100,alto:100,muestras:2});return [...i.data.slice((50*100+50)*4,(50*100+50)*4+3)]}`;

await prueba('/vacia.html', async p => {
  await p.ev(carga); const c = q => p.ev(`return caras(${JSON.stringify(q)})`), cerca = (a, b) => a.every((v, i) => Math.abs(v - b[i]) < 0.15);
  const n = await c({ origin: [0, 0, 0], size: [4, 6, 2], uv: [0, 0] }); ok('un cubo normal, como siempre', cerca(n.norte, [2, 2, 6, 8]) && cerca(n.sur, [8, 2, 12, 8]) && cerca(n.este, [0, 2, 2, 8]) && cerca(n.oeste, [6, 2, 8, 8]), n);
  const e = await c({ origin: [0, 0, 0], size: [4, 6, 2], uv: [0, 0], mirror: true }); ok('espejado: cada cara al revés', cerca(e.norte, [6, 2, 2, 8]) && cerca(e.sur, [12, 2, 8, 8]), e); ok('y los dos lados, cambiados', cerca(e.este, [8, 2, 6, 8]) && cerca(e.oeste, [2, 2, 0, 8]), e);
  const g = await c({ origin: [4, 6, 2], size: [-4, -6, -2], uv: [20, 20] }); ok('tamaño negativo: la textura se lee hacia atrás', cerca(g.norte, [18, 12, 14, 18]) && cerca(g.sur, [12, 12, 8, 18]), g);
  const d = await c({ origin: [0, 0, 0], size: [4.5, 3.5, 1.5], uv: [0, 0] }); ok('con decimales, sin redondear', cerca(d.norte, [1.5, 1.5, 6, 5]) && cerca(d.sur, [7.5, 1.5, 12, 5]), d);

  const cubo = `geo({origin:[-8,0,-4],size:[16,16,8],uv:[0,0]})`, G = `{geo:${cubo},nombre:'x'`;
  const t = await p.ev(`return {poco:await ve(${G},textura:liso('#ff0000',.3)}),nada:await ve(${G},textura:liso('#ff0000',.05)}),corte:await ve(${G},textura:liso('#ff0000',.3),corte:.5})}`); ok('un píxel se ve desde el 10 % de opacidad, y entero', t.poco[0] > 120 && t.poco[0] - t.poco[1] > 100, t); ok('por debajo, no; ni cuando el modelo pide el 50 %', t.nada[0] < 10 && t.corte[0] < 10, t);
  const capa = (mas) => `await ve({geo:${cubo},nombre:'x',textura:liso('#ff0000'),capas:[{frames:[liso('#00ff00',.5)],shiny:null,${mas}}]})`;
  const k = await p.ev(`return {opaca:${capa('brilla:false,translucida:false')},cristal:${capa('brilla:false,translucida:true')},luz:${capa('brilla:true,translucida:false')},luzT:${capa('brilla:true,translucida:true')}}`);
  ok('una capa opaca tapa; una translúcida deja ver debajo', k.opaca[0] < 30 && k.opaca[1] > 100 && k.cristal[0] > 60 && k.cristal[1] > 40, k); ok('lo que brilla, igual: entero o a medias', k.luz[0] < 30 && k.luz[1] > 230 && k.luzT[0] > 60, k);
  const f = await p.ev(`const d=()=>({geo:${cubo},nombre:'x',textura:[liso('#ff0000'),liso('#0000ff')],fps:2,shiny:[liso('#00ff00')]});return [await ve(d(),{t:.1}),await ve(d(),{t:.6}),await ve(d(),{t:1.1}),await ve(d(),{t:.6,shiny:true})]`); ok('textura animada, a su ritmo', f[0][0] > 100 && f[1][2] > 100 && f[1][0] < 40 && f[2][0] > 100, f); ok('y su shiny', f[3][1] > 100, f);
  const a = await p.ev(`const plano=geo({origin:[-8,0,0],size:[16,16,0],uv:[0,0]}),ala=async c=>{Estudio.archivos.b={geo:geo({origin:[-8,0,4],size:[16,16,-8],uv:[16,8]}),nombre:'x',textura:liso('#ff0000',0),capas:[{frames:[liso('#00ff00',.5)],shiny:null,brilla:false,translucida:true,soloDelante:c}]};return ve(Estudio.archivos.b)};return [await ala(false),await ala(true)]`); ok('un ala translúcida se ve por las dos caras', a[0][1] > 60, a);
}, { invoke: nativo() });

// el índice: lo que el juego pone encima de cada modelo
const M = Object.fromEntries(nativo().list_models().models.map(m => [m.name, m])), de = n => (M[n].capas || []).map(c => c.t[0].split('/').pop() + (c.e ? '*' : '') + (c.tr ? '~' : ''));
ok('Vivillon lleva sus alas', de('vivillon').some(x => /wings_meadow/.test(x)), de('vivillon')); ok('Pikachu con gorra, su gorra', de('pikachu_cap_male').some(x => /cap_original/.test(x)), de('pikachu_cap_male')); ok('Solosis, su líquido translúcido', de('solosis').some(x => /liquid.*~/.test(x)), de('solosis'));
ok('y las que brillan siguen', de('umbreon').some(x => /\*/.test(x)) && M.armarouge.texs.length === 4, [de('umbreon'), M.armarouge.texs]);
ok('toda capa tiene sus fotogramas', Object.values(M).every(m => (m.capas || []).every(c => c.t.length && (c.t.length === 1 || c.fps > 0) && (!c.s || c.s.length))));
fin();
