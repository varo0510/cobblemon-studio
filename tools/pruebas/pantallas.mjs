// Capturas del estudio con modelos de verdad, para mirarlas (no es una prueba; no entra en la suite).
//   node --experimental-websocket --no-warnings tools/pruebas/pantallas.mjs <clon de cobblemon-assets> <carpeta de salida>
import fs from 'node:fs'; import path from 'node:path'; import { prueba, fin } from './arnes.mjs'; import { nativo, deRepo } from './nativo.mjs';
const [, , REPO, SALIDA] = process.argv, modelos = nativo().list_models().models;
const get_model = deRepo(REPO);
const f = n => JSON.stringify({ tipo: 'cobblemon', geo: modelos.find(m => m.name === n).geo, nombre: n });
const quieta = `Estudio.ui.motor.animado(false);await new Promise(r=>setTimeout(r,200));const t=performance.now();while(Estudio.ui.motor.muestras<32&&performance.now()-t<15000)await new Promise(r=>requestAnimationFrame(r));const fin=performance.now();while([...document.querySelectorAll('.apartado:not([hidden]) .mini span')].some(x=>!x.style.backgroundImage)&&performance.now()-fin<20000)await new Promise(r=>setTimeout(r,60));while(Estudio.ui.motor.muestras<32&&performance.now()-fin<30000)await new Promise(r=>requestAnimationFrame(r));`;
const saca = async (nombre, ancho, alto, pasos) => prueba('/estudio.html', async p => { await p.hasta('window.Estudio&&Estudio.ui&&Estudio.ui.lista', 'el estudio'); await p.ev(pasos + ';' + quieta); await p.foto(path.join(SALIDA, nombre + '.png')); }, { invoke: { ...nativo(), get_model }, ancho, alto });
await saca('1_pokemon', 1440, 920, '');
await saca('2_luz', 1440, 920, `await Estudio.ui.ponPokemon(${f('umbreon')});Estudio.ui.abre('luz')`);
await saca('3_grupo', 1000, 640, `await Estudio.ui.ponPokemon(${f('lucario')});await Estudio.ui.ponPokemon(${f('lapras')},{junto:true});`);
await saca('4_cerrado', 1440, 920, `await Estudio.ui.ponPokemon(${f('gyarados_male')});Estudio.ui.abre('pokemon')`);
fin();
