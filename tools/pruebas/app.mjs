// La app DE VERDAD (Tauri + WebView2), con sus datos aislados: la primera foto desde cero, una skin de un pack, Taller y la
// velocidad con la ventana a la vista. No entra en la suite: necesita el ejecutable compilado.
//   node --experimental-websocket --no-warnings tools/pruebas/app.mjs <cobblemon-studio.exe> <carpeta de trabajo> [pack con una skin]
import fs from 'node:fs'; import path from 'node:path'; import http from 'node:http'; import { spawn } from 'node:child_process'; import { ok, hasta, fin } from './arnes.mjs';
const [, , EXE, BASE, SKIN] = process.argv, T = path.resolve(BASE), DATOS = path.join(T, 'wv' + process.pid), FOTOS = path.join(T, 'fotos'), PACK = path.join(T, 'pack'), PORT = 9341;
for (const d of [FOTOS, PACK]) fs.rmSync(d, { recursive: true, force: true }); fs.mkdirSync(FOTOS, { recursive: true }); if (SKIN) fs.cpSync(SKIN, PACK, { recursive: true }); else fs.mkdirSync(PACK);   // (una copia: el original no se toca)
const app = spawn(EXE, [], { stdio: 'ignore', env: { ...process.env, WEBVIEW2_USER_DATA_FOLDER: DATOS, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=' + PORT } }), cerrada = new Promise(r => app.on('exit', r));
const lista = () => new Promise((r, j) => http.get(`http://127.0.0.1:${PORT}/json`, q => { let b = ''; q.on('data', d => b += d); q.on('end', () => r(JSON.parse(b))); }).on('error', j));
let ws, n = 0; const W = new Map(), cdp = (method, params = {}) => new Promise(r => { W.set(++n, r); ws.send(JSON.stringify({ id: n, method, params })); });
const ev = async js => { const d = await cdp('Runtime.evaluate', { expression: `(async()=>{${js}\n})()`, awaitPromise: true, returnByValue: true, userGesture: true }); const x = d.result && d.result.exceptionDetails; if (d.error || x) throw new Error(d.error ? d.error.message : x.exception?.description || String(x.exception?.value)); return d.result.result.value; };
const es = js => ev(`const W=document.querySelector('#estudioHost iframe').contentWindow;return await W.eval(${JSON.stringify(`(async()=>{${js}\n})()`)})`);
try {
  const pg = await hasta(async () => (await lista()).find(x => x.type === 'page' && /tauri/.test(x.url)), 'la ventana', 60000); ws = new WebSocket(pg.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = j; }); ws.onmessage = m => { const d = JSON.parse(m.data); if (W.has(d.id)) { W.get(d.id)(d); W.delete(d.id); } };
  await hasta(() => es(`return !!(window.Estudio&&Estudio.ui&&Estudio.ui.lista)`), 'el estudio', 60000);
  ok('abre en el estudio, sin pedir pack, con un Pokémon en escena', await es(`return parent.document.body.classList.contains('modo-estudio')&&Estudio.ui.motor.actores().length===1&&document.querySelector('#avisos').textContent===''`), await es(`return document.querySelector('#avisos').textContent`));
  ok('y trae su animación y su brillo', await es(`const s=Estudio.ui.motor.actores()[0].skin;return !s.avisos.length&&s.capas.length===1&&s.capas[0].frames.length===4`));
  // solo se cambian los diálogos de Windows: lo demás es la app real
  await es(`const de=Estudio.invoca;window.__elige=${JSON.stringify(PACK)};Estudio.invoca=async(o,a)=>{if(o==='pick_folder')return window.__elige;if(o==='save_export'){await de('save_files',{dir:${JSON.stringify(FOTOS)},files:[{name:a.name,base64:a.b64}]});return ${JSON.stringify(FOTOS + '\\')}+a.name}return de(o,a)}`);
  const t0 = Date.now(); await es(`const b=document.querySelector('#busca');b.value='umbreon';b.dispatchEvent(new Event('input'));document.querySelector('.ficha').click()`); await hasta(() => es(`return /Umbreon/.test(document.querySelector('#nombre').textContent)`), 'Umbreon');
  await es(`document.querySelector('#barra [data-id=luz]').click();document.querySelector('#apartado-luz .mini[data-id=cine]').click();await Estudio.ui.alDia();document.querySelector('#guardar').click();document.querySelector('#salida [data-tam=discord]').click();await Estudio.ui.alDia();document.querySelector('#hazlo').click()`);
  await hasta(() => es(`return /Guardado/.test(document.querySelector('#avisos').textContent)&&!Estudio.guardar.ocupado`), 'la foto', 60000); const f = path.join(FOTOS, 'umbreon.png'), b = fs.readFileSync(f);
  ok('la primera foto, en el disco: 1600×900', b.readUInt32BE(16) === 1600 && b.readUInt32BE(20) === 900 && b.length > 30000, [b.readUInt32BE(16), b.length]); console.log(`    (buscar, luz y guardar: ${Date.now() - t0} ms)`);
  if (SKIN) {
    await es(`if(Estudio.ui.abierto()!=='pokemon')document.querySelector('#barra [data-id=pokemon]').click();[...document.querySelectorAll('#origen button')].find(x=>/carpeta/.test(x.textContent)).click()`); await hasta(() => es(`return !!document.querySelector('#origen [aria-pressed=true][title*=pack]')&&document.querySelectorAll('.ficha').length>0&&!document.querySelector('.ficha i')`), 'las skins de la carpeta');
    await es(`document.querySelector('.ficha').click()`); await hasta(() => es(`return Estudio.ui.motor.actores()[0].fuente.tipo==='pack'`), 'la skin'); ok('skin de una carpeta, sin abrirla como proyecto', await es(`return !localStorage.getItem('cs_current')`), await es(`return document.querySelector('#nombre').textContent`));
  }
  // velocidad: animado, con la ventana a la vista y sin nada más en marcha
  await es(`Estudio.ui.alLado(null);if(Estudio.ui.abierto())Estudio.ui.abre(Estudio.ui.abierto());await Estudio.ui.alDia()`);
  const v = await es(`let n=0;Estudio.ui.motor.on('cuadro',()=>n++);await new Promise(r=>setTimeout(r,500));n=0;const t=performance.now();await new Promise(r=>setTimeout(r,4000));const l=document.querySelector('#lienzo');return [n/((performance.now()-t)/1000),l.width+'×'+l.height,devicePixelRatio,document.visibilityState]`); ok(`fluida: ${v[0].toFixed(0)} fotogramas por segundo a ${v[1]}`, v[0] >= 55, v);
  // Taller y vuelta
  await ev(`await irTaller()`); ok('Taller sin pack pide uno', await ev(`return !document.querySelector('#launcher').classList.contains('hide')`)); await ev(`await reopenRecent(${JSON.stringify(PACK)})`); ok('Taller abre el pack', await ev(`return lastRoot===${JSON.stringify(PACK)}&&document.querySelector('#launcher').classList.contains('hide')`), await ev(`return [lastRoot,document.querySelector('#lcErr').textContent]`));
  await ev(`irEstudio()`); ok('y al volver, la escena sigue', await es(`return Estudio.ui.motor.actores().length===1&&Estudio.ui.historial.puedeDeshacer`));
} catch (e) { ok(String(e.message).slice(0, 300), false); }
finally { try { ws && ws.close(); } catch (e) {} app.kill(); await cerrada; for (let i = 0; i < 40; i++) { try { fs.rmSync(DATOS, { recursive: true, force: true }); break; } catch (e) { await new Promise(r => setTimeout(r, 250)); } } }
fin();
