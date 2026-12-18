// Las órdenes nativas que leen del disco, hechas en node (solo para las pruebas). `modelos`: {geo: respuesta de get_model}.
import fs from 'node:fs'; import path from 'node:path'; import { SRC } from './arnes.mjs';
export function nativo(modelos = {}) {
  const lista = (d, b = d) => fs.existsSync(d) ? fs.readdirSync(d, { withFileTypes: true }).flatMap(e => e.isDirectory() ? lista(path.join(d, e.name), b) : [path.relative(b, path.join(d, e.name)).replace(/\\/g, '/')]) : [];
  return {
    list_models: () => JSON.parse(fs.readFileSync(path.join(SRC, 'assets-index.json'), 'utf8')),
    get_model: ({ geo }) => { if (!modelos[geo]) throw new Error('sin conexión'); return modelos[geo]; },
    list_pack_files: ({ path: p, sub }) => lista(path.join(p, sub)),
    read_pack_file: ({ path: p, rel }) => { try { return { text: fs.readFileSync(path.join(p, rel), 'utf8') }; } catch (e) { return { error: 'no encontrado' }; } },
    read_pack_image: ({ path: p, rel }) => { try { return { base64: fs.readFileSync(path.join(p, rel)).toString('base64') }; } catch (e) { return { error: 'no encontrado' }; } },
  };
}
// get_model leyendo un clon local de cobblemon-assets (para capturas y barridos)
export function deRepo(REPO) {
  const modelos = nativo().list_models().models, url = r => { const p = path.join(REPO, r || '-'); return r && fs.existsSync(p) ? 'data:image/png;base64,' + fs.readFileSync(p).toString('base64') : null; };
  return ({ geo }) => { const m = modelos.find(x => x.geo === geo), an = path.join(REPO, m.anim || geo.replace('.geo.json', '.animation.json')), serie = c => c && c.length ? c.map(url) : null;
    return { geo: JSON.parse(fs.readFileSync(path.join(REPO, geo), 'utf8')), texture: url(m.tex), textures: serie(m.texs), fps: m.fps || 0, corte: m.corte || null, shiny: url((m.tex || '').replace('.png', '_shiny.png')), shinies: serie(m.texShiny), capas: (m.capas || []).map(c => ({ frames: serie(c.t), shiny: serie(c.s), fps: c.fps || 0, brilla: !!c.e, translucida: !!c.tr, soloDelante: !!c.c })), animation: fs.existsSync(an) ? JSON.parse(fs.readFileSync(an, 'utf8')) : null, poses: m.poses || null, name: m.name }; };
}
// un Pokémon inventado con sus animaciones, y dónde está cada uno en el índice
export const geoDe = n => nativo().list_models().models.find(m => m.name === n).geo;
export const inventado = (color, alto = 16) => ({ geo: { 'minecraft:geometry': [{ description: { texture_width: 16, texture_height: 16 }, bones: [{ name: 'body', pivot: [0, 0, 0], cubes: [{ origin: [-5, 0, -6], size: [10, alto, 12], uv: [0, 0] }] }, { name: 'head', parent: 'body', pivot: [0, alto, -2], cubes: [{ origin: [-3, alto, -6], size: [6, 6, 6], uv: [0, 0] }] }] }] },
  texture: `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="${color}"/><rect width="5" height="9" fill="#333"/></svg>`)}`, shiny: null, capas: [], name: 'x',
  animation: { animations: Object.fromEntries([['ground_idle', true, 5], ['battle_idle', true, 20], ['sleep', true, 60], ['cry', false, 35], ['physical', false, -40], ['wing_flap', true, -15]].map(([n, loop, g]) => ['animation.x.' + n, { ...(loop ? { loop } : {}), animation_length: 1, bones: { head: { rotation: { '0.0': [0, 0, 0], '0.5': [g, g / 2, 0], '1.0': [0, 0, 0] } }, body: { rotation: [0, g / 3, 0] } } }])) } });
