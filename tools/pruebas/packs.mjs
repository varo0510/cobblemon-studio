// Packs de otras personas: las carpetas donde el juego busca, otros espacios de nombres, modelos del propio Cobblemon, y quitar una carpeta de la lista.
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { prueba, ok, fin } from './arnes.mjs'; import { nativo, inventado, geoDe } from './nativo.mjs';
const T = fs.mkdtempSync(path.join(os.tmpdir(), 'cs-packs-')), P = path.join(T, 'navidad ñ'), pon = (r, d) => { const f = path.join(P, 'assets', r); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, typeof d === 'string' || Buffer.isBuffer(d) ? d : JSON.stringify(d)); };
const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64');
const geo = w => ({ 'minecraft:geometry': [{ description: { texture_width: 16, texture_height: 16 }, bones: [{ name: 'body', cubes: [{ origin: [0, 0, 0], size: [w, 8, 8], uv: [0, 0] }] }] }] }), anim = n => ({ animations: { ['animation.' + n + '.ground_idle']: { loop: true, bones: { body: { rotation: [0, 5, 0] } } } } });
pon('cobblemon/bedrock/models/azumarill_christmas.geo.json', geo(11)); pon('cobblemon/bedrock/animations/azumarill_christmas.animation.json', anim('azumarill_christmas'));
pon('cobblemon/bedrock/posers/azumarill_christmas.json', { poses: { standing: { poseTypes: ['STAND'], animations: ["q.bedrock('azumarill_christmas', 'ground_idle')"] } } }); pon('cobblemon/textures/x.png', png);
pon('navidad/bedrock/pokemon/models/raro/porygon_christmas.geo.json', geo(13)); pon('navidad/textures/y.png', png);
const v = (aspecto, mas) => ({ variations: [{ aspects: [aspecto], texture: 'cobblemon:textures/x.png', ...mas }] });
pon('cobblemon/bedrock/pokemon/resolvers/a.json', { species: 'cobblemon:azumarill', ...v('christmas', { model: 'cobblemon:azumarill_christmas.geo', poser: 'cobblemon:azumarill_christmas' }) });
pon('cobblemon/bedrock/pokemon/resolvers/b.json', { species: 'cobblemon:porygon', ...v('christmas', { model: 'navidad:porygon_christmas.geo', texture: 'navidad:textures/y.png' }) });
pon('cobblemon/bedrock/pokemon/resolvers/c.json', { species: 'cobblemon:typhlosion', ...v('christmas', { model: 'cobblemon:typhlosion_hisuian.geo', texture: 'cobblemon:textures/pokemon/0157_typhlosion/typhlosion_hisuian.png' }) });
pon('cobblemon/bedrock/pokemon/resolvers/d.json', { species: 'cobblemon:shuckle', ...v('christmas', { model: 'cobblemon:no_existe.geo' }) });
const pedidos = [], invoke = { ...nativo(), get_model: ({ geo: g }) => { pedidos.push(g); return inventado('#e07020', g === geoDe('typhlosion_hisuian') ? 31 : 16); }, pick_folder: () => P };

await prueba('/estudio.html', async p => {
  await p.hasta(`window.Estudio&&Estudio.ui&&Estudio.ui.lista`, 'el estudio');
  const abre = (especie, aspecto = 'christmas') => p.ev(`try{const s=await Estudio.Skin.abre({tipo:'pack',raiz:${JSON.stringify(P)},especie:'${especie}',aspecto:'${aspecto}'});const P=Estudio.Skin.postura(s,'standing'),t=s.textura&&await s.fuente.imagen(s.textura.frames[0]).catch(()=>null);return {cubo:s.geo['minecraft:geometry'][0].bones[0].cubes[0].size,clips:P&&P.clips,tex:!!t}}catch(e){return {mal:e.message}}`);
  const a = await abre('azumarill'); ok('modelo, animación y poser en las otras carpetas del juego', a.cubo?.[0] === 11 && a.clips?.[0] === 'animation.azumarill_christmas.ground_idle' && a.tex, a);
  const b = await abre('porygon'); ok('modelo y textura en otro espacio de nombres', b.cubo?.[0] === 13 && b.tex, b);
  const c = await abre('typhlosion'); ok('un modelo que es del propio Cobblemon', c.cubo?.[1] === 31 && c.clips?.length === 1, c); ok('y su textura, que el pack tampoco trae', c.tex, c);
  const d = await abre('shuckle'); ok('si de verdad no está, se dice cuál y dónde se ha buscado', /no_existe/.test(d.mal) && /pack/.test(d.mal), d);
  // quitar una carpeta de la lista
  const fila = t => `[...document.querySelectorAll('#origen .fila')].find(f=>/${t}/.test(f.textContent))`;
  await p.ev(`[...document.querySelectorAll('#origen button')].find(x=>/Abrir una carpeta/.test(x.textContent)).click()`); await p.hasta(`document.querySelectorAll('#fichas .ficha').length===4`, 'las skins de la carpeta'); ok('la carpeta abierta lleva su botón de quitar', await p.ev(`return !!${fila('navidad')}?.querySelector('[aria-label^="Quitar"]')`));
  await p.ev(`${fila('navidad')}.querySelector('[aria-label^="Quitar"]').click()`); await p.hasta(`document.querySelectorAll('#fichas .ficha').length>50`, 'vuelve a Cobblemon');
  ok('sale de la lista y se vuelve a Cobblemon', await p.ev(`return !${fila('navidad')}&&document.querySelector('#origen [aria-pressed=true]').textContent==='Cobblemon'&&!/navidad/.test(localStorage.cs_estudio_carpetas||'')`)); ok('y no borra nada del disco', fs.existsSync(path.join(P, 'assets/cobblemon/textures/x.png')));
  ok('Cobblemon no se puede quitar', await p.ev(`return !document.querySelector('#origen button[aria-pressed=true]').parentElement.querySelector('[aria-label^="Quitar Cobblemon"]')`));
}, { invoke });
fs.rmSync(T, { recursive: true, force: true }); fin();
