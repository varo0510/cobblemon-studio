// ============================================================================
// AJUSTES — las listas entre las que se elige en el estudio.
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio = window.Estudio || {};
  // Luces: `dir` = [derecha, arriba, hacia el fondo] respecto a la cámara. Las intensidades son PROPORCIONES: el motor las
  // ajusta para que una cara blanca de cara a la luz no se queme (motor.js, `luz`). `propia`: el modelo se da sombra a sí mismo.
  const luz = (id, nombre, sol, relleno, contra, cielo, sombra, propia) => ({ id, nombre, sombra, propia, cielo: { i: cielo[0], arriba: cielo[1], abajo: cielo[2] },
    sol: { i: sol[0], color: sol[1], dir: sol[2] }, relleno: { i: relleno[0], color: relleno[1], dir: relleno[2] }, contra: { i: contra[0], color: contra[1], dir: contra[2] } });
  Estudio.LUCES = [
    luz('estudio', 'Estudio', [1.1, '#fff4e6', [-0.9, 1.15, -0.8]], [0.22, '#eef2ff', [1, 0.2, -0.5]], [0.4, '#ffffff', [0.5, 0.7, 1]], [0.5, '#fffaf4', '#a39a8c'], 0.5, true),
    luz('suave', 'Suave', [0.6, '#fff3e6', [-0.6, 1.5, -0.9]], [0.4, '#ffffff', [1, 0.5, -0.8]], [0.2, '#ffffff', [0, 0.9, 1]], [0.9, '#ffffff', '#c9c2b8'], 0.3, true),
    luz('retrato', 'Retrato', [1.1, '#fff0de', [-0.75, 0.75, -1]], [0.4, '#e6eeff', [1, 0.25, -0.6]], [0.7, '#fff6ea', [0.8, 0.7, 0.9]], [0.35, '#f6f2ff', '#8d8078'], 0.42, true),
    luz('cine', 'Cine', [1.4, '#ffe2bd', [-1.1, 0.85, -0.7]], [0.22, '#7f9be0', [1, 0.15, -0.6]], [1, '#9fc0ff', [1, 0.5, 0.6]], [0.3, '#a9bcff', '#3a3446'], 0.6, true),
    luz('dramatico', 'Dramática', [1.8, '#ffffff', [-1.35, 0.75, -0.35]], [0.08, '#8fa4d8', [1, 0.1, -0.6]], [0.9, '#a9c4ff', [0.9, 0.7, 0.7]], [0.17, '#8b9bd0', '#1d1d2a'], 0.7, true),
    luz('atardecer', 'Atardecer', [1.3, '#ffbe86', [-1.3, 0.5, -0.75]], [0.32, '#8f96e0', [1, 0.4, -0.5]], [0.7, '#ffc98a', [0.6, 0.4, 1]], [0.5, '#cdb4ea', '#8a5f55'], 0.5, true),
    luz('noche', 'Noche', [1, '#b4cbff', [0.8, 1.1, -0.85]], [0.22, '#7f8fe0', [-1, 0.2, -0.6]], [0.9, '#86d4ff', [-0.9, 0.6, 0.8]], [0.4, '#7f93e0', '#2c2c4c'], 0.6, true),
    luz('plano', 'Plana', [0.25, '#ffffff', [-0.5, 1.2, -1]], [0.15, '#ffffff', [1, 0.5, -1]], [0, '#ffffff', [0, 1, 1]], [1.2, '#ffffff', '#d8d8d8'], 0.25, false),
    luz('envolvente', 'Envolvente', [0, '#ffffff', [0, 1, 0]], [0, '#ffffff', [1, 0, 0]], [0, '#ffffff', [0, 0, 1]], [1, '#ffffff', '#f2f2f2'], 0, false),
  ];

  // Fondos. Sin `color`, el que va a juego con el Pokémon.
  Estudio.FONDOS = [
    { id: 'auto', nombre: 'A juego', fondo: { tipo: 'auto' } }, { id: 'foco', nombre: 'Foco', fondo: { tipo: 'foco' } },
    { id: 'papel', nombre: 'Papel', fondo: { tipo: 'liso', color: '#ece7dc' } }, { id: 'gris', nombre: 'Gris estudio', fondo: { tipo: 'liso', color: '#8a8e98' } }, { id: 'carbon', nombre: 'Carbón', fondo: { tipo: 'liso', color: '#17181c' } },
    { id: 'cielo', nombre: 'Cielo', fondo: { tipo: 'degradado', color: '#6fb1e6', color2: '#e6f2fa' } }, { id: 'ocaso', nombre: 'Ocaso', fondo: { tipo: 'degradado', color: '#4a3a78', color2: '#ff9d6b' } },
    { id: 'noche', nombre: 'Noche', fondo: { tipo: 'degradado', color: '#0c1230', color2: '#3b4a86' } }, { id: 'pradera', nombre: 'Pradera', fondo: { tipo: 'degradado', color: '#a9dcf0', color2: '#79b35a' } },
    { id: 'chicle', nombre: 'Chicle', fondo: { tipo: 'foco', color: '#ffc3d8', color2: '#d96fa0' } }, { id: 'menta', nombre: 'Menta', fondo: { tipo: 'foco', color: '#c8f0dd', color2: '#57a98b' } }, { id: 'sinfondo', nombre: 'Sin fondo', fondo: { tipo: 'transparente' } },
  ];
  Estudio.VISTAS = [
    { id: 'tres', nombre: 'Tres cuartos', giro: -32, elev: 6 }, { id: 'frente', nombre: 'De frente', giro: 0, elev: 4 }, { id: 'otro', nombre: 'Otro perfil', giro: 32, elev: 6 }, { id: 'lado', nombre: 'De lado', giro: -90, elev: 4 },
    { id: 'espalda', nombre: 'De espaldas', giro: 150, elev: 8 }, { id: 'arriba', nombre: 'Desde arriba', giro: -32, elev: 48 }, { id: 'abajo', nombre: 'Desde abajo', giro: -24, elev: -14 }, { id: 'cara', nombre: 'Cara', giro: -15, elev: 4, cabeza: true, frac: 0.62 },
  ];
  Estudio.FORMAS = [['Libre', null], ['1:1', 1], ['4:5', 0.8], ['16:9', 16 / 9], ['9:16', 9 / 16]];
  Estudio.LETRAS = [['din', 'Cartel', '700', 'Bahnschrift,"DIN Alternate","Segoe UI",sans-serif'], ['gruesa', 'Gruesa', '900', '"Segoe UI Black","Arial Black",sans-serif'], ['clasica', 'Clásica', '700', 'Georgia,serif'], ['mano', 'A mano', '400', '"Ink Free","Segoe Print",cursive'], ['pixel', 'Máquina', '700', 'Consolas,monospace']];

  // Poses y expresiones de un Pokémon, con las animaciones que trae. En las que no son un bucle, el instante más expresivo: el medio.
  const POSES = [['physical', 'Ataque'], ['special', 'Ataque especial'], ['status', 'Estado'], ['cry', 'Grito'], ['battle_cry', 'Grito de combate'], ['pose', 'Posando'], ['render', 'Retrato'], ['ground_walk', 'Andando'], ['ground_run', 'Corriendo'], ['sleep', 'Dormido'], ['water_idle', 'En el agua'], ['water_swim', 'Nadando'], ['surfacewater_idle', 'A flote'],
    ['air_idle', 'En el aire'], ['air_fly', 'Volando'], ['air_glide', 'Planeando'], ['dance', 'Bailando'], ['recoil', 'Golpeado'], ['faint', 'Debilitado'], ['look_quirk', 'Mirando'], ['hold_item', 'Con un objeto']];
  const CARAS = [['happy', 'Contento'], ['angry', 'Enfadado'], ['sad', 'Triste'], ['hurt', 'Dolorido'], ['shocked', 'Asustado'], ['surprised', 'Sorprendido'], ['unamused', 'Hastiado'], ['determined', 'Decidido'], ['disinterested', 'Pasota'], ['cheeks_active', 'Mofletes']];
  const TECNICAS = /test|size|^scale|^new$|^ride_|^shoulder_|_base$|^blink|speed$|^ditto|^expressions$|^shock$|^(ground_idle|idle|battle_idle)$/i;
  const legible = s => { const t = String(s).replace(/[_.-]+/g, ' ').trim(); return t.charAt(0).toUpperCase() + t.slice(1); };
  Estudio.legible = legible;
  Estudio.poses = function (skin, todas) {
    const an = skin.anim.animations, S = Estudio.Skin, st = S.postura(skin, 'standing'), bt = S.postura(skin, 'battle'), out = [{ id: 'pie', nombre: 'De pie', postura: 'standing', anim: null, t: 0.6, bucle: true }], vistos = new Set(['De pie']);
    const mete = (clip, nombre) => { if (!clip || vistos.has(nombre)) return; const A = an[clip], L = +A.animation_length || 1, bucle = A.loop === true || A.loop === 'true'; vistos.add(nombre); out.push({ id: clip, nombre, postura: 'standing', anim: clip, t: bucle ? Math.min(0.6, L * 0.4) : +(L * 0.5).toFixed(2), bucle }); };
    if (bt && bt.nombre !== (st && st.nombre)) { out.push({ id: 'combate', nombre: 'Combate', postura: 'battle', anim: null, t: 0.6, bucle: true }); vistos.add('Combate'); }
    const corto = n => n.split('.').slice(2).join('.') || n.split('.').pop(), de = {}; for (const n of Object.keys(an)) if (!de[corto(n)]) de[corto(n)] = n;
    for (const [k, nombre] of POSES) { const a = de[k] ? null : S.accion(skin, st || bt, k); mete(de[k] || (a && a.clip), nombre); }
    const ya = new Set([...POSES, ...CARAS].map(x => x[0])), enPostura = new Set([...(st ? st.clips : []), ...(bt ? bt.clips : [])]); let n = 0;
    for (const k of Object.keys(de)) { if (ya.has(k) || TECNICAS.test(k) || enPostura.has(de[k]) || (!todas && n >= 14)) continue; n++; mete(de[k], legible(k)); }
    return out;
  };
  Estudio.caras = skin => { const an = Object.keys(skin.anim.animations); return CARAS.map(([k, nombre]) => { const clip = an.find(n => n.split('.').slice(2).join('.') === k); return clip && { id: 'cara:' + clip, nombre, cara: clip }; }).filter(Boolean); };
})();
