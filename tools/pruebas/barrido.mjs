// Todos los modelos de Cobblemon por el motor, en hojas para mirarlas, y la lista de los que salen raros (no entra en la suite).
//   node --experimental-websocket --no-warnings tools/pruebas/barrido.mjs <clon de cobblemon-assets> <carpeta de salida>
import fs from 'node:fs'; import path from 'node:path'; import { prueba, fin } from './arnes.mjs'; import { nativo, deRepo } from './nativo.mjs';
const [, , REPO, SALIDA] = process.argv, modelos = nativo().list_models().models;
const get_model = deRepo(REPO);
fs.mkdirSync(SALIDA, { recursive: true }); const POR = 320, COL = 20, raros = [];
// cuatro navegadores a la vez, cada uno con su parte de la lista
const partes = []; for (let i = 0; i < modelos.length; i += POR) partes.push(modelos.slice(i, i + POR));
await Promise.all(partes.map((lista, n) => prueba('/vacia.html', async p => {
  await p.ev(`for(const u of ['/vendor/three.min.js','/geo-three-reference.js','/anim-bedrock.js','/estudio/skin.js','/estudio/particulas.js','/estudio/ajustes.js','/estudio/motor.js'])await new Promise((r,j)=>{const s=document.createElement('script');s.src=u;s.onload=r;s.onerror=j;document.head.appendChild(s)});const c=document.createElement('canvas');c.style.cssText='width:96px;height:96px';document.body.append(c);window.m=Estudio.creaMotor(c);window.hoja=document.createElement('canvas');hoja.width=${COL}*96;hoja.height=${Math.ceil(POR / COL)}*96;window.g=hoja.getContext('2d')`);
  for (let i = 0; i < lista.length; i += 16) raros.push(...await p.ev(`const o=[];for(const [k,f] of ${JSON.stringify(lista.slice(i, i + 16).map((m, k) => [i + k, { tipo: 'cobblemon', geo: m.geo, nombre: m.name }]))}){try{await m.pon({v:1,actores:[{id:1,fuente:f,escala:1,t:.6}],elegido:1,luz:{estilo:'estudio'},fondo:{tipo:'auto'},camara:null});
    const T=await m.captura({ancho:96,alto:96,muestras:2,transparente:true}),im=await m.captura({ancho:96,alto:96,muestras:4});g.putImageData(im,k%${COL}*96,Math.floor(k/${COL})*96);let a=96,b=-1,n=0;const filas=new Set();for(let y=0;y<96;y++)for(let x=0;x<96;x++)if(T.data[(y*96+x)*4+3]>200){a=Math.min(a,y);b=Math.max(b,y);n++;filas.add(y)}
    const av=m.actores()[0].skin.avisos,alto=b-a+1,mal=[];if(n<40)mal.push('casi vacío ('+n+' px)');if(alto-filas.size>2)mal.push('partido en vertical: '+(alto-filas.size)+' filas vacías');if(av.length)mal.push(av.join());if(mal.length)o.push(f.nombre+': '+mal.join('; '))}catch(e){o.push(f.nombre+': ERROR '+e.message)}}return o`));
  const u = await p.ev(`return hoja.toDataURL()`); fs.writeFileSync(path.join(SALIDA, `hoja${n + 1}.png`), Buffer.from(u.split(',')[1], 'base64'));
}, { invoke: { ...nativo(), get_model } })));
fs.writeFileSync(path.join(SALIDA, 'raros.txt'), raros.join('\n')); console.log(modelos.length + ' modelos, ' + raros.length + ' raros'); fin();
