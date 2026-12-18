// Historial (deshacer en todo) y elegir Pokémon.
import { prueba, ok, fin } from './arnes.mjs'; import { nativo } from './nativo.mjs';
const indice = nativo().list_models().models, geoDe = n => indice.find(m => m.name === n).geo;
const modelo = (color, alto = 16) => ({ geo: { 'minecraft:geometry': [{ description: { texture_width: 16, texture_height: 16 }, bones: [{ name: 'head', pivot: [0, 0, 0], cubes: [{ origin: [-6, 0, -6], size: [12, alto, 12], uv: [0, 0] }] }] }] },
  texture: `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="${color}"/></svg>`)}`, shiny: null, capas: [], animation: { animations: { 'animation.x.ground_idle': { loop: true, animation_length: 1, bones: { head: { rotation: [0, 'math.sin(q.anim_time*360)*10', 0] } } } } } });
const pausa = ms => new Promise(r => setTimeout(r, ms));
let falla = false;
const invoke = { ...nativo(), get_model: async ({ geo }) => { if (falla) throw new Error('sin conexión'); if (geo === geoDe('mew')) await pausa(700); return geo === geoDe('charizard') ? modelo('#e07020', 24) : modelo('#40a0e0'); }, pick_folder: () => 'C:/nada', save_export: () => null };
const listo = `window.Estudio&&Estudio.ui&&Estudio.ui.lista`, nombre = `document.querySelector('#nombre').textContent`;

await prueba('/estudio.html', async p => {
  await p.hasta(listo, 'el estudio');
  const a = await p.ev(`const e0={v:1,n:0,lista:[1,2],o:{a:1}},H=Estudio.creaHistorial(e0),ini=JSON.stringify(H.estado);for(let i=1;i<=100;i++)H.cambia(e=>{e.n=i;e.lista.push(i);e.o['k'+i%7]=i},'paso');const full=JSON.stringify(H.estado);for(let i=0;i<100;i++)H.deshaz();const vuelta=JSON.stringify(H.estado)===ini,mas=H.puedeDeshacer;for(let i=0;i<100;i++)H.rehaz();return [vuelta,mas,JSON.stringify(H.estado)===full,H.puedeRehacer,e0.n]`);
  ok('100 cambios, 100 deshacer y 100 rehacer: estado idéntico', a[0] && !a[1] && a[2] && !a[3] && a[4] === 0, a);
  const b = await p.ev(`const H=Estudio.creaHistorial({x:0,y:0});for(let i=1;i<30;i++)H.cambia(e=>{e.x=i},'girar',{junta:'x'});H.cambia(e=>{e.y=1},'otra');H.cambia(e=>{e.x=99},'girar',{junta:'x'});H.cambia(()=>{},'nada');H.deshaz();const p1=H.estado.x+','+H.estado.y;H.deshaz();H.deshaz();return [p1,H.estado.x,H.puedeDeshacer]`);
  ok('arrastrar un deslizador es un solo paso, y lo que no cambia nada no cuenta', b.join() === '29,1,0,false', b);
  ok('la primera vez ya hay un Pokémon en escena', await p.ev(`return Estudio.ui.motor.actores().length===1&&/Charizard/.test(${nombre})`), await p.ev(`return ${nombre}`));
  ok('y el buscador abierto, con el cursor dentro', await p.ev(`return document.querySelector('#apartado-pokemon').hidden===false&&document.activeElement.id==='busca'`));
  ok('nada que deshacer todavía, ni aviso al cerrar', await p.ev(`return document.querySelector('#deshacer').disabled&&!csFrameDirty()`));
  for (const [q, primero] of [['charizard', 'Charizard'], ['mr mime', 'Mr. Mime'], ['25', 'Pikachu'], ['vulpix alola', 'Vulpix']]) { await p.ev(`const b=document.querySelector('#busca');b.value=${JSON.stringify(q)};b.dispatchEvent(new Event('input'))`); ok('buscar «' + q + '»: primero ' + primero, await p.ev(`return document.querySelector('.ficha b').textContent===${JSON.stringify(primero)}`), await p.ev(`return [...document.querySelectorAll('.ficha')].slice(0,4).map(x=>x.textContent)`)); }
  await p.ev(`const b=document.querySelector('#busca');b.value='zzzz';b.dispatchEvent(new Event('input'))`); ok('sin resultados: lo dice', await p.ev(`return /Ningún Pokémon/.test(document.querySelector('#fichas').textContent)`));

  const g = n => `{tipo:'cobblemon',geo:${JSON.stringify(geoDe(n))},nombre:'${n}'}`;
  await p.ev(`const A=Estudio.ui.ponPokemon(${g('mew')});const B=Estudio.ui.ponPokemon(${g('lapras')});await Promise.allSettled([A,B])`); await pausa(900);
  ok('elegir uno lento y luego otro deja el último', await p.ev(`return /Lapras/.test(${nombre})&&Estudio.ui.motor.actores()[0].fuente.nombre==='lapras'`), await p.ev(`return ${nombre}`));
  await p.tecla('z', 2); await p.hasta(`/Charizard/.test(${nombre})`, 'Ctrl+Z'); ok('Ctrl+Z vuelve al anterior', true);
  await p.tecla('y', 2); await p.hasta(`/Lapras/.test(${nombre})`, 'Ctrl+Y'); ok('Ctrl+Y lo rehace', true);
  falla = true; await p.ev(`await Estudio.ui.ponPokemon(${g('snorlax')}).catch(()=>0)`);
  ok('sin conexión: la escena sigue y ofrece reintentar', await p.ev(`return /Lapras/.test(${nombre})&&Estudio.ui.motor.actores()[0].fuente.nombre==='lapras'&&/Snorlax/.test(document.querySelector('.aviso').textContent)&&!!document.querySelector('.aviso button')`), await p.ev(`return document.querySelector('#avisos').textContent`));
  falla = false; await p.clic('.aviso button'); await p.hasta(`/Snorlax/.test(${nombre})`, 'reintentar'); ok('Reintentar funciona', true);

  await p.ev(`await Estudio.ui.ponPokemon(${g('lapras')},{junto:true})`);
  const c = await p.ev(`const a=Estudio.ui.historial.estado.actores;return [a.length,Math.abs(a[0].x-a[1].x)>=12,document.querySelectorAll('.enescena li').length]`); ok('añadir otro lo pone al lado, sin meterlo dentro', c[0] === 2 && c[1] && c[2] === 2, c);
  await p.clic('.enescena li:last-child [data-hace=duplica]'); await p.hasta(`document.querySelectorAll('.enescena li').length===3`, 'duplicar'); ok('duplicar', true);
  await p.clic('.enescena li:last-child [data-hace=quita]'); await p.hasta(`document.querySelectorAll('.enescena li').length===2`, 'quitar'); ok('quitar', true);
  ok('un cambio recién hecho avisaría al cerrar', await p.ev(`Estudio.ui.historial.cambia(e=>{e.luz={estilo:'noche'}},'x');return csFrameDirty()`));

  const d = await p.ev(`const t=new DataTransfer(),geo=${JSON.stringify(JSON.stringify(modelo('#fff').geo))},k=document.createElement('canvas');k.width=k.height=16;k.getContext('2d').fillRect(0,0,16,16);const png=await new Promise(r=>k.toBlob(r));
    t.items.add(new File([geo],'mi dragon.geo.json'));t.items.add(new File([png],'mi dragon.png',{type:'image/png'}));t.items.add(new File(['{"animations":{"animation.d.ground_idle":{"loop":true,"bones":{}}}}'],'mi dragon.animation.json'));
    for(const n of ['dragenter','dragover','drop'])window.dispatchEvent(new DragEvent(n,{dataTransfer:t,bubbles:true,cancelable:true}));await new Promise(r=>setTimeout(r,600));const a=Estudio.ui.motor.actores();return [${nombre},a.map(x=>x.fuente.tipo),a.find(x=>x.fuente.tipo==='archivo')?.skin.avisos]`);
  ok('soltar .geo.json + .png + .animation.json', /Mi dragon/i.test(d[0]) && d[1].includes('archivo') && d[2].length === 0, d);
  await p.ev(`const t=new DataTransfer();t.items.add(new File(['hola'],'x.txt'));window.dispatchEvent(new DragEvent('drop',{dataTransfer:t,bubbles:true,cancelable:true}));await new Promise(r=>setTimeout(r,100))`); ok('soltar otra cosa: explica qué hace falta', await p.ev(`return /\\.geo\\.json/.test(document.querySelector('#avisos').textContent)`));
  const m = await p.ev(`const x=document.createElement('div');Estudio.ui.avisa('<img src=x onerror=window.__mal=1>');await new Promise(r=>setTimeout(r,100));return [!!window.__mal,document.querySelector('#avisos img')]`); ok('el texto de fuera nunca entra como HTML', !m[0] && !m[1], m);
}, { invoke });

falla = true;
await prueba('/estudio.html', async p => { await p.hasta(listo, 'el estudio'); ok('primera vez sin conexión: hay algo en escena y explica qué pasa', await p.ev(`return Estudio.ui.motor.actores().length===1&&/conexión/.test(document.querySelector('#avisos').textContent)`), await p.ev(`return [Estudio.ui.motor.actores().length,document.querySelector('#avisos').textContent,await Estudio.ui.ponPokemon({tipo:'archivo',clave:'bola',nombre:'x'}).catch(e=>e.stack)]`)); }, { invoke });
falla = false;
for (const [ancho, alto] of [[1000, 640], [1440, 920], [2560, 1440]]) await prueba('/estudio.html', async p => {
  await p.hasta(listo, 'el estudio');
  const f = await p.ev(`const c=document.querySelector('#lienzo').getBoundingClientRect(),mal=[...document.querySelectorAll('button,input')].filter(e=>e.offsetParent&&!e.closest('#fichas,.tira,.enescena')).filter(e=>{const r=e.getBoundingClientRect();return r.left<0||r.top<0||r.right>innerWidth+.5||r.bottom>innerHeight+.5||!(t=>t&&(e.contains(t)||t.contains(e)))(document.elementFromPoint(r.left+r.width/2,r.top+r.height/2))}).map(e=>e.id||e.textContent);return {mal,foto:c.height/innerHeight,sc:document.documentElement.scrollHeight<=innerHeight&&document.documentElement.scrollWidth<=innerWidth}`);
  ok(`a ${ancho}×${alto} nada queda tapado ni cortado, y la foto manda`, !f.mal.length && f.sc && f.foto > 0.45, f);
}, { invoke, ancho, alto });
fin();
