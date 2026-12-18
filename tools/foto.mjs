#!/usr/bin/env node
// Fotos y GIF de presentación de una skin desde la consola, con el motor de la app (src/foto-pro.js).
// Sirve la app y el pack en local, abre Chrome/Edge sin ventana, hace las tomas y deja los PNG y GIF en la carpeta.
//
//   npm run foto -- <pack> [aspecto] [opciones]
//   node tools/foto.mjs <pack> [aspecto] [opciones]
//
// <pack>        el resourcepack (la carpeta con assets/) o la carpeta de la skin que tiene pack/ dentro
// [aspecto]     el aspecto de la skin (si el pack tiene varias); sin él, la primera que encuentre
// Opciones:
//   --salida <dir>      dónde dejar las fotos (por defecto, <carpeta de la skin>/fotos)
//   --receta <r.json>   las tomas a mano (ver tools/receta-ejemplo.json); sin ella, las de por defecto
//   --solo a,b          solo esas tomas (por nombre: 01_portada,07_vuelta…)
//   --especie <id>      si el pack trae varias especies
//   --fondo <#hex>      color del fondo (por defecto, el complementario del acento de la skin)
//   --luz estudio|dramatica
//   --ver               con la ventana del navegador a la vista (para ver qué hace)
//   --navegador <exe>   Chrome o Edge (por defecto, el que encuentre)
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const SRC = path.join(AQUI, '..', 'src');

// ---- argumentos
const args = process.argv.slice(2), opts = {}, libres = [];
for (let i = 0; i < args.length; i++) {
  const a = args[i];
  if (a === '--ver') opts.ver = true;
  else if (a.startsWith('--')) opts[a.slice(2)] = args[++i];
  else libres.push(a);
}
if (!libres.length && !opts.receta) {
  console.log(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').filter(l => l.startsWith('//')).map(l => l.slice(3)).join('\n'));
  process.exit(1);
}
const receta = opts.receta ? JSON.parse(fs.readFileSync(opts.receta, 'utf8').replace(/^\uFEFF/, '')) : {};
// (una foto de GRUPO trae sus packs en la receta: `packs`, uno por skin; se sirven juntos, como si fueran uno)
const raizPack = p => { p = path.resolve(p); return !fs.existsSync(path.join(p, 'assets')) && fs.existsSync(path.join(p, 'pack', 'assets')) ? path.join(p, 'pack') : p; };
const packs = (receta.packs && receta.packs.length ? receta.packs : [libres[0] || receta.pack || '.']).map(raizPack);
for (const p of packs) if (!fs.existsSync(path.join(p, 'assets'))) { console.error('No veo assets/ en ' + p); process.exit(1); }
let pack = packs[0];
if (libres[1]) receta.aspecto = libres[1];
for (const k of ['especie', 'fondo', 'luz']) if (opts[k]) receta[k] = opts[k];
if (opts.solo) receta.solo = opts.solo.split(',');
const salida = path.resolve(opts.salida || receta.salida || path.join(path.dirname(pack), 'fotos'));
fs.mkdirSync(salida, { recursive: true });

// ---- los ficheros del pack (relativos a assets/cobblemon)
const lista = [];
for (const p of packs) {
  const BASE_NS = path.join(p, 'assets', 'cobblemon');
  (function recorre(d) { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const f = path.join(d, e.name); if (e.isDirectory()) recorre(f); else { const rel = path.relative(BASE_NS, f).split(path.sep).join('/'); if (!lista.includes(rel)) lista.push(rel); } } })(BASE_NS);
}

// ---- el servidor
const TIPOS = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.json': 'application/json', '.png': 'image/png', '.css': 'text/css', '.svg': 'image/svg+xml', '.gif': 'image/gif', '.woff2': 'font/woff2' };
const dentro = (raiz, rel) => { const p = path.resolve(raiz, '.' + path.sep + rel); return p.startsWith(path.resolve(raiz)) ? p : null; };
let terminar;
const fin = new Promise(r => { terminar = r; });
const t0 = Date.now(), hechos = [];
const servidor = http.createServer((req, res) => {
  const u = new URL(req.url, 'http://x'), ruta = decodeURIComponent(u.pathname);
  const lee = () => new Promise(ok => { const c = []; req.on('data', d => c.push(d)); req.on('end', () => ok(Buffer.concat(c))); });
  const manda = (cuerpo, tipo, cod) => { res.writeHead(cod || 200, { 'Content-Type': tipo || 'text/plain; charset=utf-8', 'Cache-Control': 'no-store' }); res.end(cuerpo); };
  if (req.method === 'POST') {
    lee().then(b => {
      if (ruta === '/cli/salida') { const n = path.basename(u.searchParams.get('nombre') || 'foto.png'); fs.writeFileSync(path.join(salida, n), b); hechos.push(n); }
      else if (ruta === '/cli/log') console.log(b.toString('utf8'));
      else if (ruta === '/cli/fin') terminar(b.toString('utf8'));
      manda('ok');
    });
    return;
  }
  if (ruta === '/cli/receta') return manda(JSON.stringify(receta), 'application/json');
  if (ruta === '/cli/lista') return manda(JSON.stringify(lista), 'application/json');
  let fich = null;
  if (ruta.startsWith('/pack/')) fich = packs.map(p => dentro(p, ruta.slice(6))).find(f => f && fs.existsSync(f)) || null;
  else fich = dentro(SRC, ruta === '/' ? 'photo.html' : ruta.slice(1));
  if (!fich || !fs.existsSync(fich) || !fs.statSync(fich).isFile()) return manda('no está', 'text/plain', 404);
  manda(fs.readFileSync(fich), TIPOS[path.extname(fich).toLowerCase()] || 'application/octet-stream');
});
await new Promise(r => servidor.listen(0, '127.0.0.1', r));
const puerto = servidor.address().port;

// ---- el navegador (Chrome o Edge, sin ventana)
const candidatos = [opts.navegador, process.env.COBBLEMON_STUDIO_NAVEGADOR,
  'C:/Program Files/Google/Chrome/Application/chrome.exe', 'C:/Program Files (x86)/Google/Chrome/Application/chrome.exe',
  path.join(process.env.LOCALAPPDATA || '', 'Google/Chrome/Application/chrome.exe'),
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
  '/usr/bin/google-chrome', '/usr/bin/chromium', '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'].filter(Boolean);
const exe = candidatos.find(p => fs.existsSync(p));
if (!exe) { console.error('No encuentro Chrome ni Edge: pásalo con --navegador'); process.exit(1); }
const perfil = fs.mkdtempSync(path.join(os.tmpdir(), 'cs-foto-'));
const url = `http://127.0.0.1:${puerto}/photo.html?cli=1`;
const nav = spawn(exe, [...(opts.ver ? [] : ['--headless=new']), '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--mute-audio',
  '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--hide-scrollbars', '--window-size=1500,1100', '--user-data-dir=' + perfil, url], { stdio: 'ignore' });
console.log(`Cobblemon Studio · fotos\n  pack:   ${packs.join(', ')}\n  salida: ${salida}\n  ${path.basename(exe)} ${opts.ver ? '(a la vista)' : '(sin ventana)'}\n`);

const LIMITE = +(opts.limite || 45) * 60000;
const espera = setTimeout(() => terminar('error: se pasó de ' + LIMITE / 60000 + ' minutos'), LIMITE);
nav.on('exit', c => terminar('error: el navegador se cerró (' + c + ')'));
const r = await fin;
clearTimeout(espera); nav.removeAllListeners('exit');
try { nav.kill(); } catch (e) {}
servidor.close();
await new Promise(ok => setTimeout(ok, 800));
try { fs.rmSync(perfil, { recursive: true, force: true }); } catch (e) {}
console.log(`\n${r === 'ok' ? '✔' : '✖ ' + r}\n${hechos.length} ficheros en ${salida} (${((Date.now() - t0) / 1000).toFixed(0)} s)`);
process.exit(r === 'ok' ? 0 : 1);
