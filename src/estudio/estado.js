// ============================================================================
// ESTADO — la escena es un objeto que se puede guardar; todo cambio pasa por el historial, y de ahí sale el deshacer.
// {v:1, actores:[{id, fuente, shiny, x, y, z, giro, escala, postura, anim, t, animado, base, baseT, pose}], elegido,
//  luz:{estilo, …}, fondo:{tipo, color, color2, url}, camara:{giro, elev, dist, centro, fov, auto}, forma, texto:{titulo, sub, x, y, tam, color, letra}, logo:{url, x, y, tam, op}}
// ============================================================================
'use strict';
(function () {
  const Estudio = window.Estudio = window.Estudio || {};
  const copia = x => JSON.parse(JSON.stringify(x));
  Estudio.copia = copia;
  Estudio.estadoVacio = () => ({ v: 1, actores: [], elegido: null, luz: { estilo: 'estudio' }, fondo: { tipo: 'auto' }, camara: null, forma: null, texto: { titulo: '', sub: '', x: 0.5, y: 0.87, tam: 1, color: '#ffffff', letra: 'din' }, logo: null });

  // `junta`: los cambios seguidos con la misma clave (arrastrar un deslizador, girar la cámara) son un solo paso
  Estudio.creaHistorial = function (inicial, tope = 300) {
    let actual = copia(inicial), clave = null; const atras = [], delante = [], oyen = [];
    const avisa = que => { for (const f of oyen) f(que); };
    const H = {
      cerrado: false,   // mientras se guarda: nada cambia la escena
      get estado() { return actual; }, get puedeDeshacer() { return atras.length > 0; }, get puedeRehacer() { return delante.length > 0; },
      get deshara() { return atras.length ? atras[atras.length - 1].etiqueta : ''; }, get rehara() { return delante.length ? delante[delante.length - 1].etiqueta : ''; },
      cambia(fn, etiqueta, { junta } = {}) {
        if (H.cerrado) return false; const nuevo = copia(actual); fn(nuevo); if (JSON.stringify(nuevo) === JSON.stringify(actual)) return false;
        if (!(junta && junta === clave && atras.length)) { atras.push({ estado: actual, etiqueta }); if (atras.length > tope) atras.shift(); }
        clave = junta || null; actual = nuevo; delante.length = 0; avisa('cambia'); return true;
      },
      // otra escena: empieza sin nada que deshacer
      carga(e) { atras.length = delante.length = 0; clave = null; actual = copia(e); avisa('carga'); },
      suelta() { clave = null; },   // acabó el arrastre: el siguiente ya es otro paso
      // lo que no es una decisión del usuario (la cámara que calcula el encuadre) se apunta sin crear un paso
      anota(fn) { fn(actual); },
      // un cambio que no se ha podido pintar: fuera, como si no se hubiera hecho
      descarta() { const p = atras.pop(); if (!p) return false; actual = p.estado; clave = null; avisa('descarta'); return true; },
      deshaz() { if (H.cerrado) return false; const p = atras.pop(); if (!p) return false; delante.push({ estado: actual, etiqueta: p.etiqueta }); actual = p.estado; clave = null; avisa('deshaz'); return true; },
      rehaz() { if (H.cerrado) return false; const p = delante.pop(); if (!p) return false; atras.push({ estado: actual, etiqueta: p.etiqueta }); actual = p.estado; clave = null; avisa('rehaz'); return true; },
      on(f) { oyen.push(f); return H; },
    };
    return H;
  };
})();
