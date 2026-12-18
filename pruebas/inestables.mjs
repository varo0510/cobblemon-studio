// Los casos que no valen, otra vez en la app actual pero con el Pokémon movido una pizca: lo que cambie contra sí misma no es una medida fiable.
//   node … pruebas/inestables.mjs <cobblemon-studio> <clon> <tanda>    (lee salida/<tanda>.informe.json y deja salida/ref2/<tanda>/<n>)
import fs from 'node:fs'; import path from 'node:path'; import { pathToFileURL } from 'node:url';
const [, , STUDIO, REPO, TANDA] = process.argv, de = f => import(pathToFileURL(path.join(STUDIO, 'tools/pruebas', f)).href);
const { prueba, fin } = await de('arnes.mjs'), { nativo, deRepo } = await de('nativo.mjs'), LADO = 512;
const fuente = fs.readFileSync(new URL('./referencia.mjs', import.meta.url), 'utf8'), carga = eval(fuente.slice(fuente.indexOf('const carga = `') + 14, fuente.indexOf('return o};`;') + 11));
const malos = new Set(JSON.parse(fs.readFileSync(`salida/${TANDA}.informe.json`, 'utf8')).filter(j => !j.vale).map(j => j.id)), casos = JSON.parse(fs.readFileSync(`salida/ref/${TANDA}.json`, 'utf8')).filter(c => malos.has(c.id));
const pizcas = [0.0007, -0.0011, 0.0023], cola = casos.flatMap(c => pizcas.map((p, n) => [c, p, n])); pizcas.forEach((_, n) => fs.mkdirSync(`salida/ref2/${TANDA}/${n}`, { recursive: true }));
await Promise.all([1, 2, 3, 4].map(() => prueba('/vacia.html', async p => { await p.ev(carga); for (let x; (x = cola.shift());) { const [c, d, n] = x, e = JSON.parse(JSON.stringify(c)); for (const a of e.escena.actores) { a.x = (a.x || 0) + d; a.z = (a.z || 0) + d * 1.7; }
  fs.writeFileSync(`salida/ref2/${TANDA}/${n}/${c.id}.png`, Buffer.from((await p.ev(`return hace(${JSON.stringify(e)})`)).split(',')[1], 'base64')); } }, { invoke: { ...nativo(), get_model: deRepo(REPO) } })));
console.log(TANDA, casos.length, 'casos repetidos'); fin();
