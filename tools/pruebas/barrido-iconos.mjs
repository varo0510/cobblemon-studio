// Los iconos de todos los modelos de Cobblemon, tal como los hace la app, en hojas para mirarlos, y cuánto ocupa cada uno (no entra en la suite).
//   node --experimental-websocket --no-warnings tools/pruebas/barrido-iconos.mjs <clon de cobblemon-assets> <carpeta de salida>
import fs from 'node:fs'; import path from 'node:path'; import { prueba, fin } from './arnes.mjs'; import { nativo, deRepo } from './nativo.mjs';
const [, , REPO, SALIDA, SOLO] = process.argv, modelos = nativo().list_models().models.filter(m => !SOLO || new RegExp(SOLO).test(m.name)), get_model = deRepo(REPO), COL = 18, POR = 306, medidas = [];
fs.mkdirSync(SALIDA, { recursive: true }); const partes = []; for (let i = 0; i < modelos.length; i += POR) partes.push(modelos.slice(i, i + POR));
await Promise.all(partes.map((lista, n) => prueba('/estudio.html', async p => {
  await p.hasta('window.Estudio&&Estudio.iconos&&Estudio.iconos.retrata', 'el estudio');
  await p.ev(`Estudio.iconos.limpia();Estudio.iconos.pon=()=>{};window.hoja=document.createElement('canvas');hoja.width=${COL}*96;hoja.height=${Math.ceil(lista.length / COL)}*110;window.g=hoja.getContext('2d');g.fillStyle='#14161c';g.fillRect(0,0,hoja.width,hoja.height);g.fillStyle='#ccc';g.font='9px sans-serif'`);
  for (let i = 0; i < lista.length; i += 12) medidas.push(...await p.ev(`const o=[];for(const [k,f] of ${JSON.stringify(lista.slice(i, i + 12).map((m, k) => [i + k, { tipo: 'cobblemon', geo: m.geo, nombre: m.name }]))}){try{const u=await Estudio.iconos.retrata(f),im=new Image();im.src=u;await im.decode();const X=k%${COL}*96,Y=Math.floor(k/${COL})*110;g.drawImage(im,X,Y);g.fillText(f.nombre.slice(0,18),X+2,Y+105);
    const d=g.getImageData(X,Y,96,96).data,r=d[0],v=d[1],z=d[2];let a=96,b=-1,c=96,e=-1,m=0;for(let y=0;y<96;y++)for(let x=0;x<96;x++){const q=(y*96+x)*4;if(Math.abs(d[q]-r)+Math.abs(d[q+1]-v)+Math.abs(d[q+2]-z)>45){m++;a=Math.min(a,x);b=Math.max(b,x);c=Math.min(c,y);e=Math.max(e,y)}}o.push([f.nombre,m/9216,(b-a+1)/96,(e-c+1)/96])}catch(e){o.push([f.nombre,0,0,0,e.message])}}return o`));
  const u = await p.ev(`return hoja.toDataURL()`); fs.writeFileSync(path.join(SALIDA, `iconos${n + 1}.png`), Buffer.from(u.split(',')[1], 'base64'));
}, { invoke: { ...nativo(), get_model } })));
medidas.sort((a, b) => a[1] - b[1]); fs.writeFileSync(path.join(SALIDA, 'medidas.json'), JSON.stringify(medidas)); const q = k => [0.02, 0.1, 0.5, 0.9, 0.98].map(x => medidas[Math.floor(x * medidas.length)][k].toFixed(2)).join(' ');
console.log(medidas.length, 'iconos; superficie que ocupan (2, 10, 50, 90, 98 %):', q(1)); console.log('los más pequeños:', medidas.slice(0, 25).map(m => m[0] + ' ' + m[1].toFixed(2) + (m[4] ? ' ERROR ' + m[4] : '')).join(', ')); fin();
