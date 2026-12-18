// El motor: lo que se ve es lo que se guarda, de frente, sin rayas ni blancos quemados.
import fs from 'node:fs'; import path from 'node:path'; import { prueba, ok, fin } from './arnes.mjs'; import { nativo } from './nativo.mjs';
const PACK = 'D:/Kyobble2/herramientas/skins/acogedor/espeon_acogedor/pack', hay = fs.existsSync(PACK), FOTOS = process.env.CS_FOTOS;
const prep = `for(const u of ['/vendor/three.min.js','/geo-three-reference.js','/anim-bedrock.js','/estudio/skin.js','/estudio/particulas.js','/estudio/ajustes.js','/estudio/motor.js'])if(!document.querySelector('script[src="'+u+'"]'))await new Promise((r,j)=>{const s=document.createElement('script');s.src=u;s.onload=r;s.onerror=()=>j(new Error('no carga '+u));document.head.appendChild(s)});
 document.body.innerHTML='';document.body.style.margin=0;window.lienzo=()=>{const c=document.createElement('canvas');c.style.cssText='display:block;width:800px;height:600px';document.body.replaceChildren(c);return c};
 window.png=f=>{const k=document.createElement('canvas');k.width=k.height=64;f(k.getContext('2d'));return k.toDataURL()};
 window.caras={north:'#ff0000',south:'#00ff00',east:'#0000ff',west:'#ffff00',up:'#ff00ff',down:'#00ffff'};
 window.archivo=(clave,d)=>{Estudio.archivos[clave]=d;return {tipo:'archivo',clave}};
 window.geo=(cubos,mas)=>({'minecraft:geometry':[{description:{texture_width:64,texture_height:64},bones:[{name:'body',pivot:[0,0,0],cubes:cubos},...(mas||[])]}]});
 window.est=(fs,x)=>Object.assign({v:1,actores:[].concat(fs).map((f,i)=>({id:i+1,fuente:f,x:i*20,y:0,z:0,giro:0,escala:1})),elegido:1,luz:{estilo:'estudio'},fondo:{tipo:'liso',color:'#203040'},camara:null},x);
 window.seis=archivo('seis',{nombre:'seis',geo:geo([{origin:[-8,0,-8],size:[16,16,16],uv:Object.fromEntries(Object.keys(caras).map((k,i)=>[k,{uv:[i*8,0],uv_size:[8,8]}]))}]),textura:png(g=>Object.values(caras).forEach((c,i)=>{g.fillStyle=c;g.fillRect(i*8,0,8,8)}))});
 window.blanco=archivo('blanco',{nombre:'blanco',geo:geo([{origin:[-8,0,-8],size:[16,16,16],uv:[0,0]},{origin:[-3,16,-3],size:[6,12,6],uv:[0,0],rotation:[20,30,10],pivot:[0,16,0]}]),textura:png(g=>{g.fillStyle='#fff';g.fillRect(0,0,64,64)})});
 window.alto=im=>{const f=im.data.slice(0,3);let a=im.height,b=-1;for(let y=0;y<im.height;y++)for(let x=0;x<im.width;x++){const q=(y*im.width+x)*4;if(im.data[q+3]>250){a=Math.min(a,y);b=Math.max(b,y)}}return (b-a+1)/im.height};
 window.dif=(a,b)=>{let s=0;for(let i=0;i<a.length;i++)s+=Math.abs(a[i]-b[i]);return s/a.length};
 window.lee=(c)=>{const k=document.createElement('canvas');k.width=c.width;k.height=c.height;const g=k.getContext('2d');g.drawImage(c,0,0);return g.getImageData(0,0,k.width,k.height)};
 window.espera=async(f,ms=15000)=>{const t=performance.now();while(!f()){if(performance.now()-t>ms)throw new Error('no llega: '+f);await new Promise(r=>requestAnimationFrame(r))}};`;

await prueba('/vacia.html', async p => {
  await p.ev(prep);
  const a = await p.ev(`window.m=Estudio.creaMotor(lienzo());await m.pon(est(seis));const im=await m.captura({ancho:500,alto:500,muestras:8,transparente:true});
    const n={};for(let i=0;i<im.data.length;i+=4){if(im.data[i+3]<250)continue;const [r,g,b]=[0,1,2].map(k=>im.data[i+k]>60);const k=r&&!g&&!b?'north':g&&!r&&!b?'south':b&&!r&&!g?'east':r&&g&&!b?'west':r&&b&&!g?'up':'otra';n[k]=(n[k]||0)+1}return {n,alto:alto(im)}`);
  ok('el modelo sale de frente', a.n.north > 5000 && !a.n.south && a.n.north > (a.n.east || 0) + (a.n.west || 0), a);
  ok('y encuadrado: del 70 al 85 % del alto', a.alto >= 0.7 && a.alto <= 0.85, a.alto);
  const b = await p.ev(`const o={};for(const l of Estudio.LUCES){await m.pon(est(blanco,{luz:{estilo:l.id}}));const im=await m.captura({ancho:400,alto:400,muestras:8,transparente:true});let n=0,q=0,mx=0;for(let i=0;i<im.data.length;i+=4)if(im.data[i+3]>250){n++;const v=Math.min(im.data[i],im.data[i+1],im.data[i+2]);mx=Math.max(mx,im.data[i],im.data[i+1],im.data[i+2]);if(v>=250)q++}o[l.id]=[+(100*q/n).toFixed(2),mx]}return o`);
  ok('ninguna luz quema los blancos (menos del 1 %)', Object.keys(b).length >= 8 && Object.values(b).every(x => x[0] < 1), b);
  ok('y ninguna los deja apagados', Object.values(b).every(x => x[1] > 175), b);
  const c = await p.ev(`const pl=archivo('plano',{nombre:'plano',geo:geo([{origin:[-12,0,0],size:[24,24,0],uv:[0,0]}]),textura:png(g=>{g.fillStyle='#a0a0a0';g.fillRect(0,0,64,64)})});const o={};
    for(const l of Estudio.LUCES)for(const giro of [-32,20]){await m.pon(est(pl,{luz:{estilo:l.id}}));m.encuadra({giro});const im=await m.captura({ancho:400,alto:400,muestras:4,transparente:true});const v=[];for(let y=150;y<250;y++)for(let x=150;x<250;x++)v.push(im.data[(y*400+x)*4]);const md=v.reduce((x,y)=>x+y)/v.length;o[l.id+giro]=+Math.sqrt(v.reduce((x,y)=>x+(y-md)**2,0)/v.length).toFixed(2)}return o`);
  ok('los planos finos no salen a rayas', Object.values(c).every(x => x <= 2), c);
  const d = await p.ev(`await m.pon(est(seis,{fondo:{tipo:'degradado',color:'#3a4a7a',color2:'#0e1014'}}));m.encuadra({});await espera(()=>m.quieto&&m.muestras>=32);const v=await m.vista();const im=await m.captura({ancho:v.width,alto:v.height,muestras:32});return {w:v.width,h:v.height,d:dif(v.data,im.data)}`);
  ok('lo que se ve es lo que se guarda', d.w === 800 && d.h === 600 && d.d <= 2, d);
  const e = await p.ev(`const s=est(seis,{fondo:{tipo:'foco',color:'#ffffff',color2:'#000000'}});await m.pon(s);m.encuadra({frac:1.15});const G=await m.captura({ancho:8192,alto:8192,muestras:2}),P=await m.captura({ancho:1024,alto:1024,muestras:16});const r=[];
    for(const [X,Y] of [[0,0],[1,0],[0,1],[1,1],[.5,.5],[.5,0]]){const x0=Math.round(X*1016),y0=Math.round(Y*1016);let s1=0,s2=0;for(let y=0;y<8;y++)for(let x=0;x<8;x++){s2+=P.data[((y0+y)*1024+x0+x)*4];for(const k of [1,4,6])s1+=G.data[(((y0+y)*8+k)*8192+(x0+x)*8+k)*4]/3}r.push(+(Math.abs(s1-s2)/64).toFixed(2))}return {r,w:G.width}`);
  ok('la foto gigante, por trozos, coincide con la pequeña', e.w === 8192 && e.r.every(x => x <= 3), e);
  const f = await p.ev(`await m.pon(est(seis,{fondo:{tipo:'transparente'}}));m.encuadra({});const im=await m.captura({ancho:200,alto:200,muestras:4,transparente:true});return [im.data[3],im.data[(100*200+100)*4+3]]`); ok('sin fondo: alfa de verdad', f[0] === 0 && f[1] === 255, f);
  const hu = await p.ev(`const x=archivo('hundido',{nombre:'h',geo:geo([{origin:[-4,-30,-4],size:[8,45,8],uv:[0,0]}]),textura:png(g=>{g.fillStyle='#999';g.fillRect(0,0,64,64)})});const o=[];for(const elev of [6,40,-10]){await m.pon(est(x));m.encuadra({elev});const im=await m.captura({ancho:300,alto:300,muestras:2,transparente:true});let a=-1,b=-1,n=0;for(let y=0;y<300;y++)if(im.data[(y*300+150)*4+3]>250){if(a<0)a=y;b=y;n++}o.push(b-a+1-n)}return o`);
  ok('un modelo que baja del suelo (Gyarados) no sale partido', hu.every(x => x === 0), hu);
  const t = await p.ev(`const g2=archivo('dos',{nombre:'dos',geo:geo([{origin:[-8,0,-8],size:[16,16,16],uv:[0,0]}],[{name:'head',parent:'body',pivot:[0,16,0],cubes:[{origin:[-4,18,-4],size:[8,8,8],uv:[0,0]}]}]),textura:png(g=>{g.fillStyle='#888';g.fillRect(0,0,64,64)})});await m.pon(est(g2));m.encuadra({giro:0,elev:0});const pos=y=>{const v=new THREE.Vector3(0,y,0).project(m.camara);return [(v.x+1)*400,(1-v.y)*300]};return [m.toca(...pos(22)),m.toca(...pos(8)),m.toca(3,3)]`);
  ok('tocar dice qué Pokémon y qué hueso', t[0].hueso === 'head' && t[1].hueso === 'body' && t[0].actor === 1 && t[2] === null, t);
  const h = await p.ev(`const ar=[archivo('sinanim',{nombre:'a',geo:geo([{origin:[-200,0,-200],size:[400,900,400],uv:[0,0]}])}),archivo('diminuto',{nombre:'b',geo:geo([{origin:[0,0,0],size:[.2,.2,.2],uv:[0,0]}])})],o=[];for(const x of ar){await m.pon(est(x));m.encuadra({});o.push(alto(await m.captura({ancho:200,alto:200,muestras:2,transparente:true})))}
    const vacio=archivo('vacio',{nombre:'c',geo:geo([])});await m.pon(est(vacio));m.encuadra({});await m.captura({ancho:50,alto:50,muestras:1});return o`);
  ok('modelos enormes, diminutos, sin textura o vacíos: se encuadran y no fallan', h.every(x => x > 0.6 && x < 0.9), h);
  const i = await p.ev(`await m.pon(est([]));await new Promise(r=>requestAnimationFrame(r));const a={...m.memoria()};for(let k=0;k<10;k++){await m.pon(est([seis,blanco]));await m.captura({ancho:64,alto:64,muestras:1});await m.pon(est([]))}return [a,m.memoria()]`);
  ok('poner y quitar 10 veces no deja memoria ocupada', i[1].geometries <= i[0].geometries && i[1].textures <= i[0].textures, i);
  const j = await p.ev(`const s0=est(seis);await m.pon(s0);const lento=archivo('lento',new Promise(r=>setTimeout(()=>r({nombre:'l',geo:geo([])}),200)));const A=m.pon(est(lento)).catch(()=>0),B=m.pon(est(blanco));await Promise.all([A,B]);const g=m.actores().map(a=>a.fuente.clave);let e='';try{await m.pon(est({tipo:'archivo',clave:'noexiste'}))}catch(x){e=x.message}return [g,e,m.actores().map(a=>a.fuente.clave)]`);
  ok('gana el último que se pide, y si uno falla queda la escena anterior', j[0].join() === 'blanco' && j[1] && j[2].join() === 'blanco', j);
  const k = await p.ev(`m.libera();const n=Estudio.creaMotor(lienzo(),{sinFloat:true});await n.pon(est(seis));n.encuadra({});const im=await n.captura({ancho:200,alto:200,muestras:32});const c=(100*200+100)*4,r=[...im.data.slice(c,c+3)];const f=[...im.data.slice(0,3)];n.libera();return [r,f]`);
  ok('con una gráfica sin texturas float, la foto también sale', k[0][0] > 100 && k[0][1] < 60 && Math.abs(k[1][0] - 0x20) <= 3 && Math.abs(k[1][2] - 0x40) <= 3, k);
});

if (hay) await prueba('/vacia.html', async p => {
  await p.ev(prep);
  const r = await p.ev(`window.m=Estudio.creaMotor(lienzo());window.esp={tipo:'pack',raiz:${JSON.stringify(PACK)},especie:'espeon',aspecto:'acogedor'};const s=est(esp,{fondo:{tipo:'auto'}});await m.pon(s);m.encuadra({});const im=await m.captura({ancho:500,alto:500,muestras:16,transparente:true});return {alto:alto(im),color:m.colorAuto()}`);
  ok('skin real: encuadrada, con su fondo acorde', r.alto >= 0.7 && r.alto <= 0.88 && /^#[0-9a-f]{6}$/.test(r.color), r);
  const q = await p.ev(`m.animado(true);const s=est(esp);s.actores[0].animado=true;await m.pon(s);const v=async()=>(await m.vista()).data,a=await v();await new Promise(r=>setTimeout(r,400));const b=await v();const mu=m.muestras,qu=m.quieto;s.actores[0].animado=false;s.actores[0].t=1.2;await m.pon(s);const c=await m.captura({ancho:300,alto:300,muestras:4}),d=await m.captura({ancho:300,alto:300,muestras:4});return {mueve:dif(a,b),qu,mu,igual:dif(c.data,d.data)}`);
  ok('animado se mueve; parado, dos fotos iguales', q.mueve > 0.05 && !q.qu && q.igual < 0.01, q);
  const n = await p.ev(`const a=await m.miniatura(est(esp)),b=await m.miniatura(est(esp,{luz:{estilo:'dramatico'}}));return [a.length,a!==b,/^data:image/.test(a),m.actores().length]`); ok('miniaturas', n[0] > 2000 && n[1] && n[2], n);
  if (FOTOS) for (const l of await p.ev(`return Estudio.LUCES.map(l=>l.id)`)) { const u = await p.ev(`await m.pon(est(esp,{luz:{estilo:'${l}'},fondo:{tipo:'auto'}}));m.encuadra({});const im=await m.captura({ancho:600,alto:600,muestras:32});const k=document.createElement('canvas');k.width=k.height=600;k.getContext('2d').putImageData(im,0,0);return k.toDataURL()`); fs.mkdirSync(FOTOS, { recursive: true }); fs.writeFileSync(path.join(FOTOS, 'luz_' + l + '.png'), Buffer.from(u.split(',')[1], 'base64')); }
}, { invoke: nativo() }); else console.log('  (sin la skin de muestra: se salta)');
fin();
