# Estudio de fotos, entrega 1: plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** la app abre en un estudio de fotos con una sola calidad de imagen, y lo demás queda en Taller.

**Architecture:** página nueva `src/estudio.html` con módulos en `src/estudio/`: un motor de render sin globales, un estado
serializable con historial, y la interfaz encima. `photo.html` queda solo para la consola (`npm run foto`) y sale de los menús.

**Tech Stack:** JavaScript sin compilar (scripts clásicos que cuelgan de `window.Estudio`), three.js r128, Tauri 2 (Rust), Chrome sin ventana para pruebas.

**Spec:** `docs/superpowers/specs/2026-12-18-estudio-de-fotos-design.md`

## Global Constraints
- Sin dependencias nuevas; three.js se queda en r128. Sin CSP (rompe los manejadores en línea con los nonces de Tauri).
- Textos y comentarios en español. Nada de emojis en la interfaz nueva: iconos SVG.
- Sin oclusión, viñeta ni nitidez por defecto. Fondo liso por defecto.
- El texto de packs se escapa siempre y nunca se ejecuta (`compilaMolang` para las fórmulas).
- `npm run foto` debe dar las mismas imágenes que en la v0.4.7.
- Ventana mínima 1000×640; teclado completo y foco visible; `prefers-reduced-motion` respetado.
- Trabajo en la rama `estudio`. No se sube ni se publica nada sin el sí del user.

## Review Focus
1. Modelo raro (sin animaciones, sin textura, hueso `head` vacío o geometría enorme): sale encuadrado y con un aviso claro, sin pantalla negra → Tareas 2 y 4.
2. Sin conexión y modelo sin descargar: mensaje con «Reintentar», y la escena anterior intacta → Tarea 4.
3. Cambiar rápido de Pokémon o de miniatura: gana el último clic → Tareas 4 y 5.
4. Guardar mientras la animación corre o con la tarjeta gráfica sin texturas `float`: sale el instante visto, sin negro ni cortes → Tareas 3 y 7.
5. Cerrar, actualizar o ir a Taller con una escena sin guardar: avisa, o la conserva si solo se cambia de vista → Tarea 1.

## Archivos
| Archivo | Responsabilidad |
|---|---|
| `src/estudio.html`, `src/estudio/estudio.css` | estructura y aspecto |
| `src/estudio/skin.js` | leer skins (resolver, poser, texturas); sale de `foto-pro.js` |
| `src/estudio/particulas.js` | simulador de partículas; sale de `foto-pro.js` |
| `src/estudio/gif.js` | codificador GIF; sale de `foto-pro.js` |
| `src/estudio/motor.js` | escena, luces, cámara, pintado, muestras, captura |
| `src/estudio/estado.js` | estado, historial |
| `src/estudio/ajustes.js` | listas de luces, fondos, cámaras y tamaños |
| `src/estudio/interfaz.js` | barra, miniaturas, paneles, atajos |
| `src/estudio/guardar.js` | foto, GIF, vídeo, galería, sesión completa |
| `tools/pruebas/` | pruebas en navegador, `npm run prueba` |

---

### Tarea 1: la app abre en el estudio y el resto es Taller
**Files:** Create `src/estudio.html`, `src/estudio/estudio.css`, `tools/pruebas/arnes.mjs`, `tools/pruebas/casa.mjs`. Modify `src/index.html`, `package.json`.

**Interfaces — Produces:**
- `arnes.mjs`: `prueba(pagina, async ({ev, foto, clic}) => {...}, {invoke, ancho, alto, escala})`; `invoke` es el Tauri simulado; cierra solo su Chrome.
- `index.html`: `irEstudio()`, `irTaller()`; `document.body.classList` lleva `modo-estudio`. `estudio.html` avisa al padre con `parent.irTaller()`.

- [ ] Prueba `casa.mjs`: sin `cs_current`, `body.modo-estudio` y `#launcher` oculto; `irTaller()` sin pack enseña `#launcher`; con pack, la navegación de hoy; `irEstudio()` conserva el mismo iframe (marca `window.__x=1` y sigue). Con `csFrameDirty()` true, `csComputeUnsaved()` es true y `updInstall()` pregunta.
- [ ] Ejecutar `npm run prueba -- casa` → FALLA (`irTaller is not defined`).
- [ ] Implementar. En `modo-estudio` se ocultan cabecera, pestañas y menú lateral, y `#updBanner` va arriba y centrado. «Modo foto» del menú lateral llama a `irEstudio()`.
- [ ] Ejecutar → PASA. Commit.

### Tarea 2: lector de skins y partículas sin globales
**Files:** Create `src/estudio/skin.js`, `src/estudio/particulas.js`, `src/estudio/gif.js`, `tools/pruebas/consola.mjs`. Modify `src/foto-pro.js`, `src/photo.html`, `src-tauri/src/lib.rs`.

**Interfaces — Produces:**
- `Estudio.Skin.lee(fuente, {especie, aspecto, shiny})`, `.aspectos(fuente)`, `.postura(skin, nombre)`, `.accion(skin, postura, nombre)`, `.deModelo({geo, textura, shiny, emisiva, animacion, nombre})` → objeto `skin`.
- `Estudio.Particulas.crea({THREE, escena})` → `{carga, emite, avanza, dibuja, soloBrillo, reset, libera}`.
- `Estudio.Gif(lado, fps)` → `{añade(rgba), saca(limiteBytes)}`.
- `get_model` devuelve además `emissive` y `emissiveShiny` (data URL o `null`): `<textura>_emissive.png` y `<textura>_emissive_shiny.png`.

- [ ] Antes de tocar nada, guardar con la v0.4.7 dos tomas de `npm run foto` (`01_portada`, `07_vuelta`) de `espeon_acogedor` y otra repetición, para saber cuánto cambia entre dos pasadas iguales.
- [ ] Prueba `consola.mjs`: las mismas tomas con el código nuevo no difieren más que esas dos pasadas entre sí.
- [ ] Prueba Rust `get_model_trae_la_emisiva`: con la caché rellena de un modelo con `_emissive.png`, `emissive` empieza por `data:image/png`; sin él es `null`.
- [ ] Prueba `deModelo` con: sin animación, sin textura, textura rota. No lanza; `skin.avisos` trae `sin-animacion`, `sin-textura`.
- [ ] Mover el código; `foto-pro.js` pasa a usar los tres módulos. Ejecutar todo → PASA. Commit.

### Tarea 3: el motor
**Files:** Create `src/estudio/motor.js`, `tools/pruebas/motor.mjs`.

**Interfaces — Consumes:** Tarea 2. **Produces:** `Estudio.creaMotor(canvas)` →
- `pon(estado): Promise<void>`: deja la escena como dice el estado; carga solo lo que cambia.
- `encuadra({giro=-32, elev=6, frac=0.8})`, `caja(): THREE.Box3`, `toca(x, y): {actor, hueso}|null`.
- `captura({ancho, alto, muestras=32, transparente=false, t}): Promise<ImageData>`, `miniatura(estado, lado=160): Promise<string>`.
- `animado(si)`, `quieto: boolean`, `muestras: number`, `on(evento, f)`, `libera()`.

Pintado: materiales como en Pro (solo cara delantera, recorte de alfa 0,5, emisiva encima a plena luz), salida sRGB, halo solo de lo que brilla. La suma de muestras va en un destino `float`; si la tarjeta no lo admite, 16 pases en 8 bits con peso `1/n`. Desplazamiento Halton (2,3) y el sol sobre un disco de radio 0,06 de su distancia. La foto grande se pinta por trozos con `setViewOffset` cuando pasa de 4096 px de lado.

- [ ] Pruebas con un modelo sintético y con `espeon_acogedor`:
  - sale de frente (la cara `north` de un cubo con sus seis colores ocupa más píxeles que la `south`, que no se ve) y la silueta ocupa entre el 70 y el 85 % del alto;
  - textura blanca con luz «Estudio»: menos del 1 % de píxeles ≥ 250;
  - un plano fino iluminado: desviación de brillo ≤ 2/255 (sin rayas);
  - quieto y con 32 muestras, la vista y `captura` al mismo tamaño difieren ≤ 2/255 de media;
  - `captura` a 8192×8192: las cuatro esquinas del encuadre coinciden con la de 1024 reducida (≤ 3/255);
  - sin `EXT_color_buffer_float` (simulado): la foto no sale negra;
  - cargar y quitar 10 modelos deja `renderer.info.memory` como al principio.
- [ ] Ejecutar → FALLA. Implementar. Ejecutar → PASA. Commit.

### Tarea 4: estado, historial y elegir Pokémon
**Files:** Create `src/estudio/estado.js`, `src/estudio/ajustes.js`, `src/estudio/interfaz.js`, `tools/pruebas/estado.mjs`. Modify `src/estudio.html`, `src/estudio/estudio.css`.

**Interfaces — Produces:**
- Estado: `{v:1, actores:[{id, fuente, shiny, x, y, z, giro, escala, anim, t, animado, base, baseT, pose}], elegido, luz:{estilo, …ajustes}, fondo:{tipo, …}, camara:{giro, elev, dist, centro, fov, forma}, texto:{titulo, sub, pos}, logo}`.
- `Estudio.creaHistorial(inicial)` → `{estado, cambia(fn, etiqueta, {junta}), deshaz(), rehaz(), puedeDeshacer, puedeRehacer, on}`. `junta:'clave'` une los pasos seguidos de un mismo deslizador.
- `Estudio.ui.abre(apartado)`, `Estudio.ui.ponPokemon(fuente)`.

- [ ] Pruebas: 100 cambios y 100 deshacer devuelven un estado idéntico; arrastrar un deslizador es un solo paso; elegir A (lento) y luego B deja B; si falla la descarga, sigue la escena anterior y sale «Reintentar»; soltar `.geo.json` + `.png` sobre la ventana carga el modelo; la búsqueda «charizard» da el resultado en el primer puesto.
- [ ] Implementar. Primera vez: un Pokémon de muestra ya en escena y el buscador abierto. En «Pokémon» se elige de Cobblemon, de una carpeta o pack (sin abrirlo como proyecto) o arrastrando; varios a la vez; shiny; quitar y duplicar.
- [ ] Ejecutar → PASA. Commit. **Parada: enseñar al user capturas de la pantalla y ajustar el aspecto antes de seguir.**

### Tarea 5: Pose, Luz y Fondo con miniaturas
**Files:** Modify `src/estudio/ajustes.js`, `src/estudio/interfaz.js`, `src/estudio/estudio.css`. Create `tools/pruebas/apartados.mjs`.

**Interfaces — Consumes:** `motor.miniatura`, `historial.cambia`. **Produces:** `Estudio.LUCES`, `Estudio.FONDOS` (`{id, nombre, ajustes}`), `Estudio.poses(skin)` → `[{id, nombre, anim, t}]`.

- [ ] Pruebas: cada miniatura muestra el Pokémon elegido (no vacía y distinta al cambiar de Pokémon); elegir una cambia la escena y se deshace en un paso; cambiar de Pokémon a media tanda cancela las que faltan; las poses llevan nombre en español («De pie», «Combate», «Grito», «Ataque», «Dormido»), y las demás, el suyo legible.
- [ ] Implementar. Luces: las ocho de hoy rehechas para el motor, sin quemar blancos (la prueba de la Tarea 3, para todas). Fondos: liso acorde a la skin por defecto (`fondoAuto`), lisos, degradado, foco, imagen propia, 360, sin fondo, y «Mis fondos» (la base `bg` de hoy). En «Ajustar» de Pose: animación, fotograma, reproducir, animación base y su fotograma, y la pose por huesos que hay hoy.
- [ ] Ejecutar → PASA. Commit.

### Tarea 6: Cámara, Texto y mover Pokémon
**Files:** Modify `src/estudio/interfaz.js`, `src/estudio/ajustes.js`, `src/estudio/motor.js`. Create `tools/pruebas/camara.mjs`.

- [ ] Pruebas: arrastrar sobre el vacío gira la cámara y sobre un Pokémon lo mueve por el suelo; rueda acerca; doble clic encuadra; `Supr` quita, `Ctrl+Z`/`Ctrl+Y` deshacen; cada forma (libre, 1:1, 4:5, 16:9, 9:16) enseña su recorte; el texto y el logo arrastrados salen en la misma posición relativa en la foto (±1 %).
- [ ] Implementar. Seis vistas con miniatura, cerca/lejos, profundidad, plana. Girar, tamaño y altura del Pokémon en «Ajustar».
- [ ] Ejecutar → PASA. Commit.

### Tarea 7: Guardar
**Files:** Create `src/estudio/guardar.js`, `tools/pruebas/guardar.mjs`. Modify `src/estudio/interfaz.js`.

**Interfaces — Consumes:** `motor.captura`, `Estudio.Gif`, órdenes nativas `save_export`, `save_files`, `pick_folder`. **Produces:** `Estudio.TAMAÑOS`:

| id | Nombre | Píxeles |
|---|---|---|
| `vista` | Como lo ves | la vista ×2 |
| `discord` | Discord | 1600×900 |
| `kofi` | Ko-fi | 1200×1200 |
| `movil` | Móvil | 1080×1920 |
| `fondo` | Fondo de pantalla | 3840×2160 |

- [ ] Pruebas: cada tamaño da sus píxeles exactos y no deforma; «sin fondo» guarda alfa real; el GIF de Ko-fi pesa menos de 4 MB; guardar con la animación en marcha captura el instante del clic; si `save_export` falla o se cancela, lo dice y no pone «Guardado»; la sesión completa guarda N archivos y, si falla el tercero, dice cuáles están; «Cancelar» para en menos de un segundo y devuelve la vista.
- [ ] Implementar foto, GIF (vuelta, vaivén o animación), vídeo WebM, galería de ángulos y «Sesión completa» (`FP.tomasPorDefecto` con el motor nuevo). Un aviso con «Abrir carpeta» al terminar.
- [ ] Ejecutar → PASA. Commit.

### Tarea 8: acabado y app real
**Files:** Modify `src/index.html` (guía), `README.md`, `src/estudio/*`. Create `tools/pruebas/app.mjs`.

- [ ] Repasar la lista «Todo lo que hace el modo foto se conserva» del diseño, una a una, en el estudio.
- [ ] Prueba a 1000×640, 1440×920 y 2560×1440 y con escalas del 100 y el 150 %: nada tapado ni cortado, y todo alcanzable con teclado.
- [ ] Medir con `espeon_acogedor` animado a 1440×920: 55 fotogramas por segundo o más en este PC con la ventana a la vista; si no, apuntar el dato y la causa.
- [ ] Prueba `app.mjs`: compilar, abrir la app con datos aislados, primera foto desde cero (buscar Pokémon, elegir luz, guardar) y comprobar el PNG en disco; Taller abre un pack y vuelve.
- [ ] Reescribir la guía del modo foto y el README. Commit. Enseñar el resultado al user y preguntar si se publica.
