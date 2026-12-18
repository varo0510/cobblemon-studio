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
})();
