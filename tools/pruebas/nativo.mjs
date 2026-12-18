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
