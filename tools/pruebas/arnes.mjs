// Arnés de las pruebas: sirve src/, abre un Chrome (o Edge) sin ventana con un Tauri simulado y maneja la página por su
// puerto de depuración. Cada prueba tiene su navegador y su perfil, y cierra solo lo suyo.
//   npm run prueba              todas
//   npm run prueba -- casa      solo tools/pruebas/casa.mjs
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import http from 'node:http';
import { spawn } from 'node:child_process'; import { fileURLToPath, pathToFileURL } from 'node:url';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
export const SRC = path.resolve(AQUI, '../../src');
const TIPOS = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.json': 'application/json', '.css': 'text/css', '.png': 'image/png', '.svg': 'image/svg+xml' };
const NAVEGADORES = [process.env.COBBLEMON_STUDIO_NAVEGADOR, 'C:/Program Files/Google/Chrome/Application/chrome.exe', 'C:/Program Files (x86)/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe', '/usr/bin/google-chrome', '/usr/bin/chromium'].filter(Boolean);

let fallos = 0;
export function ok(nombre, cond, dato) { if (!cond) fallos++; console.log((cond ? '  ok     ' : '  FALLA  ') + nombre + (cond || dato === undefined ? '' : '  → ' + JSON.stringify(dato))); return !!cond; }
export async function hasta(f, que, ms = 20000) {
  const t = Date.now(); for (;;) { let v; try { v = await f(); } catch (e) { if (Date.now() - t > ms) throw e; } if (v) return v; if (Date.now() - t > ms) throw new Error('no llega: ' + que); await new Promise(r => setTimeout(r, 40)); }
}

// `invoke`: {orden: (args) => resultado}, se ejecuta en node. Lo que no esté, falla como en Tauri.
export async function prueba(pagina, f, o = {}) {
  const invoke = Object.assign({ check_update: () => 'none', set_unsaved: () => null }, o.invoke);
  const llamadas = [];
  const servidor = http.createServer(async (q, r) => {
    const u = new URL(q.url, 'http://x'), rel = decodeURIComponent(u.pathname);
    if (rel === '/_inv') { const c = []; for await (const d of q) c.push(d); const { orden, args } = JSON.parse(Buffer.concat(c)); llamadas.push([orden, args]);
      let s; try { if (!invoke[orden]) throw new Error('orden desconocida: ' + orden); s = { v: (await invoke[orden](args || {})) ?? null }; } catch (e) { s = { e: String(e.message || e) }; }
      r.writeHead(200, { 'Content-Type': 'application/json' }); return r.end(JSON.stringify(s)); }
    if (rel === '/vacia.html') { r.writeHead(200, { 'Content-Type': TIPOS['.html'] }); return r.end('<!DOCTYPE html><html><head></head><body></body></html>'); }   // para probar módulos sueltos
    const p = path.join(SRC, rel); if (!p.startsWith(SRC) || !fs.existsSync(p) || !fs.statSync(p).isFile()) { r.writeHead(404); return r.end(); }
    r.writeHead(200, { 'Content-Type': TIPOS[path.extname(p)] || 'application/octet-stream', 'Cache-Control': 'no-store' }); r.end(fs.readFileSync(p));
  });
  await new Promise(r => servidor.listen(0, '127.0.0.1', r));
  const base = 'http://127.0.0.1:' + servidor.address().port, perfil = fs.mkdtempSync(path.join(os.tmpdir(), 'cs-prueba-'));
  const exe = NAVEGADORES.find(p => fs.existsSync(p)); if (!exe) throw new Error('No encuentro Chrome ni Edge');
  const nav = spawn(exe, ['--headless=new', '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--mute-audio', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader',
    '--remote-debugging-port=0', '--window-size=' + (o.ancho || 1440) + ',' + (o.alto || 920), '--user-data-dir=' + perfil, 'about:blank'], { stdio: 'ignore' });
  const cerrado = new Promise(r => nav.on('exit', r)); let ws;
  try {
    const puerto = await hasta(() => fs.readFileSync(path.join(perfil, 'DevToolsActivePort'), 'utf8').split('\n')[0], 'el navegador');
    const pg = await hasta(async () => (await fetch(`http://127.0.0.1:${puerto}/json`).then(r => r.json())).find(x => x.type === 'page'), 'la página');
    ws = new WebSocket(pg.webSocketDebuggerUrl); await new Promise((r, j) => { ws.onopen = r; ws.onerror = () => j(new Error('depurador')); });
    let n = 0; const esperan = new Map(), errores = [];
    ws.onmessage = m => { const d = JSON.parse(m.data);
      if (d.id) { const w = esperan.get(d.id); esperan.delete(d.id); if (w) d.error ? w[1](new Error(d.error.message)) : w[0](d.result); }
      else if (d.method === 'Runtime.exceptionThrown') errores.push(d.params.exceptionDetails.exception?.description || d.params.exceptionDetails.text); };
    ws.onclose = () => { for (const w of esperan.values()) w[1](new Error('se cerró el navegador')); };
    const cdp = (method, params = {}) => new Promise((r, j) => { esperan.set(++n, [r, j]); ws.send(JSON.stringify({ id: n, method, params })); });
    await cdp('Page.enable'); await cdp('Runtime.enable');
    await cdp('Emulation.setDeviceMetricsOverride', { width: o.ancho || 1440, height: o.alto || 920, deviceScaleFactor: o.escala || 1, mobile: false });
    await cdp('Page.addScriptToEvaluateOnNewDocument', { source: `window.__TAURI__={core:{invoke:async(orden,args)=>{const r=await (window.__fetch||fetch)('/_inv',{method:'POST',body:JSON.stringify({orden,args})}).then(r=>r.json());if('e' in r)throw r.e;return r.v}}};${o.antes || ''}` });
    await cdp('Page.navigate', { url: base + pagina });
    const ev = async js => { const r = await cdp('Runtime.evaluate', { expression: `(async()=>{${js}\n})()`, awaitPromise: true, returnByValue: true, userGesture: true });
      if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || String(r.exceptionDetails.exception?.value ?? r.exceptionDetails.text)); return r.result.value; };
    await hasta(() => ev(`return document.readyState==='complete' && location.href!=='about:blank'`), 'que cargue ' + pagina);
    const raton = (type, x, y, mas) => cdp('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1, ...mas });
    const pag = {
      ev, cdp, errores, llamadas, base, hasta: (js, que, ms) => hasta(() => ev('return ' + js), que || js, ms),
      foto: async destino => { const r = await cdp('Page.captureScreenshot', { format: 'png' }); fs.mkdirSync(path.dirname(destino), { recursive: true }); fs.writeFileSync(destino, Buffer.from(r.data, 'base64')); return destino; },
      clicEn: async (x, y, veces = 1) => { for (let i = 1; i <= veces; i++) { await raton('mousePressed', x, y, { clickCount: i }); await raton('mouseReleased', x, y, { clickCount: i }); } },
      clic: async sel => { const p = await ev(`const e=document.querySelector(${JSON.stringify(sel)});if(!e)return null;e.scrollIntoView({block:'nearest',inline:'nearest'});const r=e.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2,t=document.elementFromPoint(x,y);return {x,y,tapa:!(t&&(e.contains(t)||t.contains(e)))&&(t?t.outerHTML.slice(0,120):'nada')}`);
        if (!p) throw new Error('no existe ' + sel); if (p.tapa) throw new Error(sel + ' está tapado por ' + p.tapa); await pag.clicEn(p.x, p.y); },
      arrastra: async (x0, y0, x1, y1, pasos = 8) => { await raton('mousePressed', x0, y0); for (let i = 1; i <= pasos; i++) await raton('mouseMoved', x0 + (x1 - x0) * i / pasos, y0 + (y1 - y0) * i / pasos); await raton('mouseReleased', x1, y1); },
      rueda: (x, y, dy) => cdp('Input.dispatchMouseEvent', { type: 'mouseWheel', x, y, deltaX: 0, deltaY: dy }),
      tecla: async (key, mods = 0, code) => { const cod = { Delete: 46, Escape: 27, Enter: 13, Tab: 9, ArrowLeft: 37, ArrowRight: 39, ' ': 32 }[key] || key.toUpperCase().charCodeAt(0);
        const p = { key, code: code || (key.length === 1 && /[a-z]/i.test(key) ? 'Key' + key.toUpperCase() : key), modifiers: mods, windowsVirtualKeyCode: cod }; await cdp('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...p }); await cdp('Input.dispatchKeyEvent', { type: 'keyUp', ...p }); },
      escribe: t => cdp('Input.insertText', { text: t }),
      teclea: async t => { for (const c of t) { const v = c.toUpperCase().charCodeAt(0); await cdp('Input.dispatchKeyEvent', { type: 'keyDown', key: c, text: c, windowsVirtualKeyCode: v }); await cdp('Input.dispatchKeyEvent', { type: 'keyUp', key: c, windowsVirtualKeyCode: v }); await new Promise(r => setTimeout(r, 25)); } },   // tecla a tecla, como una persona
    };
    await f(pag);
    ok('sin errores de JavaScript en ' + pagina, !errores.length, errores.slice(0, 3));
  } catch (e) { ok(pagina + ': ' + e.message.split('\n').slice(0, 3).join(' '), false); }
  finally { try { ws && ws.close(); } catch (e) {} nav.kill(); await cerrado; servidor.closeAllConnections(); servidor.close();
    for (let i = 0; i < 25; i++) { try { fs.rmSync(perfil, { recursive: true, force: true }); break; } catch (e) { await new Promise(r => setTimeout(r, 200)); } } }   // (Windows tarda en soltar el perfil)
}
export function fin() { process.exitCode = fallos ? 1 : 0; if (fallos) console.log(`  ${fallos} fallo(s)`); }

// ---- lanzador: las pruebas, de tres en tres; lo que midan velocidad va aparte, sola
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const pide = process.argv.slice(2), todas = fs.readdirSync(AQUI).filter(f => f.endsWith('.mjs') && !/^(arnes|nativo|app|velocidad|pantallas|barrido|barrido-iconos)\.mjs$/.test(f)).map(f => f.slice(0, -4));
  const cola = pide.length ? pide.slice() : todas, malas = []; const t0 = Date.now();
  const corre = async () => { for (let p; (p = cola.shift());) { let s = ''; const h = spawn(process.execPath, ['--experimental-websocket', '--no-warnings', path.join(AQUI, p + '.mjs')]); h.stdout.on('data', d => s += d); h.stderr.on('data', d => s += d);
    const c = await new Promise(r => h.on('close', r)); if (c) malas.push(p); console.log((c ? 'FALLA ' : 'PASA  ') + p + '\n' + s.trimEnd()); } };
  await Promise.all([corre(), corre(), corre()]);
  console.log(`\n${malas.length ? 'FALLAN: ' + malas.join(', ') : 'TODO PASA'} (${((Date.now() - t0) / 1000).toFixed(0)} s)`); process.exit(malas.length ? 1 : 0);
}
