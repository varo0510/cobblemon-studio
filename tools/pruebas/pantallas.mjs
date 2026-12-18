// Capturas del estudio con modelos de verdad, para mirarlas (no es una prueba; no entra en la suite).
//   node --experimental-websocket --no-warnings tools/pruebas/pantallas.mjs <clon de cobblemon-assets> <carpeta de salida> [13,14]
import path from 'node:path'; import { prueba, ok, fin } from './arnes.mjs'; import { nativo, deRepo, geoDe } from './nativo.mjs';
const [, , REPO, SALIDA, SOLO] = process.argv, f = n => JSON.stringify({ tipo: 'cobblemon', geo: geoDe(n), nombre: n });
// quieta, con las miniaturas hechas y las 32 muestras
const quieta = `const U=Estudio.ui,M=U.motor;M.animado(false);await U.alDia();const t=performance.now(),paso=()=>new Promise(r=>requestAnimationFrame(r));
 const faltan=()=>[...document.querySelectorAll('.apartado:not([hidden]) .mini:not([data-sinfoto]) span')].some(x=>!x.style.backgroundImage)||!!document.querySelector('.apartado:not([hidden]) .sinfoto');
 while((faltan()||M.muestras<32)&&performance.now()-t<40000)await paso();return [!faltan(),M.muestras]`;
const pon = n => `await Estudio.ui.ponPokemon(${f(n)});`, abre = a => `if(Estudio.ui.abierto()!=='${a}')Estudio.ui.abre('${a}');`, ajusta = `Estudio.ui.alLado('ajustes');`;
const casos = [
  ['1_pokemon', 1440, 920, 1, ''], ['2_pose', 1440, 920, 1, abre('pose')], ['3_pose_ajustar', 1440, 920, 1, pon('lucario') + abre('pose') + ajusta], ['4_luz_ajustar', 1440, 920, 1, pon('umbreon') + abre('luz') + ajusta],
  ['5_fondo', 1440, 920, 1, pon('gyarados_male') + abre('fondo')], ['6_camara', 1440, 920, 1, pon('lapras') + abre('camara')],
  ['7_texto', 1440, 920, 1, abre('texto') + `Estudio.ui.historial.cambia(e=>{e.forma=16/9;Estudio.ui.reencuadra(e);e.texto.titulo='CHARIZARD';e.texto.sub='Presentación de skin';e.fondo={tipo:'degradado',color:'#4a3a78',color2:'#ff9d6b'};e.luz={estilo:'atardecer'}},'x');`],
  ['8_guardar', 1440, 920, 1, pon('umbreon') + `Estudio.ui.alLado('salida');document.querySelector('#salida [data-tam=kofi]').click();`], ['9_sesion', 1440, 920, 1, `Estudio.ui.alLado('salida');document.querySelector('#salida [data-que=sesion]').click();`],
  ['10_ventana_minima', 1000, 640, 1, pon('lucario') + `await Estudio.ui.ponPokemon(${f('lapras')},{junto:true});` + abre('luz') + ajusta], ['11_escala_150', 1280, 720, 1.5, abre('texto')], ['12_pantalla_grande', 2560, 1440, 1, pon('rayquaza') + abre('pose')],
  ['13_manos', 1440, 920, 1, pon('lucario') + abre('pose') + `const a=Estudio.ui.historial.estado.actores[0].id,g=Estudio.ui.manos.agarra({actor:a,hueso:'head'});g.mueve(60,-25);g.acaba();`], ['14_luces', 1440, 920, 1, pon('umbreon') + abre('luz')],
  ['15_escenas', 1440, 920, 1, `await Estudio.ui.ponPokemon(${f('umbreon')});await Estudio.escenas.ya();document.querySelector('#nombre').click();await new Promise(r=>setTimeout(r,200));document.querySelector('#escenas [data-hace=nueva]').click();await new Promise(r=>setTimeout(r,500));` + pon('lapras') + `await Estudio.escenas.ya();Estudio.escenas.pinta();await new Promise(r=>setTimeout(r,300));`],
];
const hazlo = async ([nombre, ancho, alto, escala, pasos]) => prueba('/estudio.html', async p => {
  await p.hasta('window.Estudio&&Estudio.ui&&Estudio.ui.lista', 'el estudio'); await p.ev(pasos); const q = await p.ev(quieta); ok(nombre + ' lista', q[0] && q[1] >= 32, q);
  const mal = await p.ev(`return [...document.querySelectorAll('button,input,select')].filter(e=>e.offsetParent&&!e.closest('#fichas,.tira,.enescena,.lado,.cols,.origen')).filter(e=>{const r=e.getBoundingClientRect();return r.left<0||r.top<0||r.right>innerWidth+.5||r.bottom>innerHeight+.5||!(t=>t&&(e.contains(t)||t.contains(e)))(document.elementFromPoint(r.left+r.width/2,r.top+r.height/2))}).map(e=>e.id||e.dataset.id||e.textContent)`);
  ok(nombre + ': nada tapado ni cortado', !mal.length, mal); await p.foto(path.join(SALIDA, nombre + '.png'));
}, { invoke: { ...nativo(), get_model: deRepo(REPO) }, ancho, alto, escala });
const cola = casos.filter(c => !SOLO || SOLO.split(',').includes(c[0].split('_')[0]));   // tercer argumento: solo esas (13,14)
 await Promise.all([1, 2, 3].map(async () => { for (let c; (c = cola.shift());) await hazlo(c); }));
fin();
