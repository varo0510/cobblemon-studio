// Pose, Luz y Fondo: se elige mirando, se afina en «Ajustar» y todo se deshace.
import { prueba, ok, fin } from './arnes.mjs'; import { nativo, inventado, geoDe } from './nativo.mjs';
const invoke = { ...nativo(), pick_folder: () => 'C:/fondos', save_files: ({ files }) => ({ saved: files.length }), get_model: ({ geo }) => inventado(geo === geoDe('charizard') ? '#e07020' : '#40a0e0') };
const listo = `window.Estudio&&Estudio.ui&&Estudio.ui.lista`, e = `Estudio.ui.historial.estado`, a0 = `${e}.actores[0]`;
const minis = ap => `(l=>l.length>0&&l.every(x=>x.firstChild.style.backgroundImage))([...document.querySelectorAll('#apartado-${ap} .mini')].filter(x=>!x.dataset.sinfoto))`;
const mueve = (id, v) => `(i=>{i.value=${JSON.stringify(v)};i.dispatchEvent(new Event(i.tagName==='SELECT'||i.type==='checkbox'?'change':'input',{bubbles:true}));if(i.type==='range')i.dispatchEvent(new Event('change',{bubbles:true}))})(document.querySelector('[data-ajuste="${id}"]'))`;

await prueba('/estudio.html', async p => {
  await p.hasta(listo, 'el estudio');
  // ---- pose
  await p.clic('#barra [data-id=pose]'); await p.hasta(minis('pose'), 'miniaturas de pose');
  const n = await p.ev(`return [...document.querySelectorAll('#apartado-pose .mini')].map(x=>x.textContent)`);
  ok('las poses, con nombre en español', ['De pie', 'Combate', 'Grito', 'Ataque', 'Dormido'].every(x => n.includes(x)) && n.includes('Wing flap') && new Set(n).size === n.length, n);
  ok('cada miniatura es distinta', await p.ev(`const s=[...document.querySelectorAll('#apartado-pose .mini span')].map(x=>x.style.backgroundImage);return new Set(s).size===s.length`));
  await p.ev(`[...document.querySelectorAll('#apartado-pose .mini')].find(x=>x.textContent==='Grito').click()`);
  ok('elegir «Grito» cambia la escena y marca la miniatura', await p.ev(`return /\\.cry$/.test(${a0}.anim)&&document.querySelector('#apartado-pose .mini[aria-pressed=true]').textContent==='Grito'`));
  ok('la cámara se reencuadra sola si no la has tocado', await p.ev(`await new Promise(r=>setTimeout(r,200));return ${e}.camara.auto===true`));
  await p.tecla('z', 2); ok('y se deshace en un paso', await p.ev(`return ${a0}.anim===null&&!Estudio.ui.historial.puedeDeshacer`));
  await p.ev(`[...document.querySelectorAll('#apartado-pose .mini')].find(x=>x.textContent==='Grito').click()`);
  await p.clic('#apartado-pose .ajustar');
  ok('Ajustar se abre al lado y no tapa la foto', await p.ev(`await new Promise(r=>setTimeout(r,80));const a=document.querySelector('#ajustes').getBoundingClientRect(),c=document.querySelector('#lienzo').getBoundingClientRect();return a.width>200&&a.left>=c.right-1&&a.right<=innerWidth`));
  await p.ev(`const i=document.querySelector('[data-ajuste=fotograma]');for(const v of ['0.1','0.3','0.7','0.9']){i.value=v;i.dispatchEvent(new Event('input',{bubbles:true}));await new Promise(r=>setTimeout(r,30))}i.dispatchEvent(new Event('change',{bubbles:true}))`);
  ok('mover el fotograma para la animación y cuenta como un paso', await p.ev(`const x=${a0};Estudio.ui.historial.deshaz();const y=Estudio.ui.historial.estado.actores[0].t;Estudio.ui.historial.rehaz();return x.t===.9&&x.animado===false&&y!==.1&&y!==.3&&y!==.7`));
  await p.ev(mueve('base', 'animation.x.physical')); ok('animación base', await p.ev(`return ${a0}.base==='animation.x.physical'&&!!document.querySelector('[data-ajuste=baseT]')`));
  await p.ev(mueve('hueso', 'head')); await p.ev(mueve('giroX', '35')); ok('girar un hueso', await p.ev(`return ${a0}.pose.head[0]===35`));
  await p.clic('[data-ajuste=quitaPose]'); ok('y quitar lo girado', await p.ev(`return !Object.keys(${a0}.pose).length`));
  // ---- cambiar de Pokémon a media tanda
  const antes = await p.ev(`return [...document.querySelectorAll('#apartado-pose .mini span')].map(x=>x.style.backgroundImage)`);
  await p.ev(`Estudio.ui.ponPokemon({tipo:'cobblemon',geo:${JSON.stringify(geoDe('lapras'))},nombre:'lapras'});await new Promise(r=>setTimeout(r,60));await Estudio.ui.ponPokemon({tipo:'cobblemon',geo:${JSON.stringify(geoDe('snorlax'))},nombre:'snorlax'})`);
  await p.hasta(minis('pose') + `&&![...document.querySelectorAll('#apartado-pose .mini span')].some(x=>${JSON.stringify(antes)}.includes(x.style.backgroundImage))`, 'miniaturas del nuevo');
  ok('al cambiar de Pokémon, todas las miniaturas son del nuevo', await p.ev(`return /Snorlax/.test(document.querySelector('#nombre').textContent)`));

  // ---- luz
  await p.clic('#barra [data-id=luz]'); await p.hasta(minis('luz'), 'miniaturas de luz');
  const foto = `Estudio.ui.motor.captura({ancho:120,alto:120,muestras:2}).then(i=>{let s=0;for(const v of i.data)s+=v;return s})`;
  const f0 = await p.ev(`Estudio.ui.motor.animado(false);return await ${foto}`);
  await p.clic('#apartado-luz .mini[data-id=cine]'); const f1 = await p.ev(`await Estudio.ui.alDia();return await ${foto}`); ok('la luz cambia la foto', f0 !== f1 && await p.ev(`return ${e}.luz.estilo==='cine'`));
  if (!await p.ev(`return !document.querySelector('#ajustes').hidden`)) await p.clic('#apartado-luz .ajustar');
  const ids = await p.ev(`return [...document.querySelectorAll('#ajustes [data-ajuste]')].map(x=>x.dataset.ajuste)`);
  ok('a mano: lo que se podía hacer en el modo foto', ['expo', 'calidez', 'solI', 'solColor', 'solGiro', 'solAltura', 'rellenoI', 'rellenoColor', 'contraI', 'contraColor', 'cieloI', 'cieloColor', 'sombra', 'suavidad', 'brillo', 'sigue'].every(x => ids.includes(x)), ids);
  for (const [id, v] of [['solGiro', '60'], ['calidez', '0.8'], ['solI', '0.2'], ['solColor', '#ff0000'], ['sombra', '0'], ['expo', '0.5']]) { const x = await p.ev(`await Estudio.ui.alDia();return await ${foto}`); await p.ev(mueve(id, v)); const y = await p.ev(`await Estudio.ui.alDia();return await ${foto}`); ok('  «' + id + '» se nota', x !== y); }
  // ---- fondo
  await p.clic('#barra [data-id=fondo]'); await p.hasta(minis('fondo'), 'miniaturas de fondo');
  await p.clic('#apartado-fondo .mini[data-id=sinfondo]'); ok('sin fondo', await p.ev(`await Estudio.ui.alDia();const i=await Estudio.ui.motor.captura({ancho:60,alto:60,muestras:1});return i.data[3]===0`));
  const px = `Estudio.ui.motor.captura({ancho:60,alto:60,muestras:1}).then(i=>[...i.data.slice(0,4)])`;
  await p.ev(`const k=document.createElement('canvas');k.width=40;k.height=20;const g=k.getContext('2d');g.fillStyle='#12c840';g.fillRect(0,0,40,20);const b=await new Promise(r=>k.toBlob(r)),t=new DataTransfer();t.items.add(new File([b],'prado.png',{type:'image/png'}));const i=document.querySelector('#sube-fondo');i.files=t.files;i.dispatchEvent(new Event('change'));`);
  await p.hasta(`${e}.fondo.tipo==='imagen'`, 'el fondo propio'); const c = await p.ev(`await Estudio.ui.alDia();return await ${px}`); ok('fondo con tu imagen, con su color exacto', Math.abs(c[0] - 0x12) < 3 && Math.abs(c[1] - 0xc8) < 3 && Math.abs(c[2] - 0x40) < 3, c);
  ok('y se guarda en «Mis fondos», junto a los que ya tenías', await p.ev(`return [...document.querySelectorAll('#apartado-fondo .mini')].filter(x=>/prado|viejo/.test(x.textContent)).length===2`), await p.ev(`return [...document.querySelectorAll('#apartado-fondo .mini')].map(x=>x.textContent)`));
  const saca = await p.hasta(`document.querySelector('[data-ajuste=sacaMios]')||[...document.querySelectorAll('button')].some(b=>/Mis fondos.*carpeta/.test(b.textContent))`, 'el botón de sacar los fondos'); await p.ev(`[...document.querySelectorAll('button')].find(b=>/Mis fondos.*carpeta/.test(b.textContent)).click()`); await p.hasta(`/Guardados 2 fondos/.test(document.body.textContent)`, 'que se guarden');
  const g = p.llamadas.filter(x => x[0] === 'save_files').flatMap(x => x[1].files); ok('«Mis fondos» se pueden sacar a una carpeta, con su nombre y enteros', saca && g.length === 2 && g.some(f => /^fondo_0\d_prado\.png$/.test(f.name)) && new Set(g.map(f => f.name)).size === 2 && g.every(f => Buffer.from(f.base64, 'base64').length > 0), g.map(f => [f.name, f.base64.length]));
  await p.ev(mueve('pano', '') + `;const q=document.querySelector('[data-ajuste=pano]');q.checked=true;q.dispatchEvent(new Event('change',{bubbles:true}))`); ok('envolver en 360°', await p.ev(`return ${e}.fondo.tipo==='pano'`));
  await p.clic('#apartado-fondo .mini[data-id=cielo]'); await p.ev(`await Estudio.ui.alDia()`); await p.ev(mueve('color', '#ff0000')); const d = await p.ev(`await Estudio.ui.alDia();return await ${px}`); ok('cambiar el color del fondo', d[0] > 200 && d[1] < 60, d);
}, { invoke, antes: `const r=indexedDB.open('cs-photo',1);r.onupgradeneeded=()=>r.result.createObjectStore('bg',{keyPath:'id'});r.onsuccess=()=>{r.result.transaction('bg','readwrite').objectStore('bg').put({id:'v1',name:'viejo.png',blob:new Blob(['x']),thumb:'data:image/gif;base64,R0lGODlhAQABAAAAACH5BAEKAAEALAAAAAABAAEAAAICTAEAOw=='})}` });
fin();
