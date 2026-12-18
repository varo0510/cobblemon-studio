# Estudio de fotos, entrega 2: manos en la escena

**Goal:** girar partes del cuerpo tocándolas, colocar la luz arrastrándola y que las escenas se guarden solas.
**Spec:** `docs/superpowers/specs/2026-12-18-estudio-de-fotos-design.md`. Mismas restricciones que la entrega 1.

### Task 1: partes del cuerpo (`src/estudio/manos.js`, `motor.js`, `raton.js`, `tools/pruebas/manos.mjs`)
- Con **Pose** abierto, pasar por encima resalta la parte (solo en la vista, nunca en la foto) y arrastrarla la gira siguiendo
  al ratón, vista desde donde está la cámara. En los demás apartados, arrastrar un Pokémon lo mueve, como hasta ahora.
- Ojos, párpados, boca… llevan a la cabeza. Un rótulo dice qué parte es, con «Parte mayor» y «Como estaba».
- Un arrastre es un paso de deshacer, y «Ajustar» enseña esa misma parte.

### Task 2: luces (`manos.js`)
- Con **Luz** abierto, el sol y el contraluz son dos tiradores sobre la foto. En el centro, la luz viene de la cámara; hacia el
  borde, de lado; más allá, por detrás. También con las flechas del teclado. No salen en la foto.

### Task 3: escenas (`src/estudio/escenas.js`, `tools/pruebas/escenas.mjs`)
- Cada escena se guarda sola (IndexedDB `cs-estudio`), con sus imágenes y modelos sueltos dentro. Al abrir la app, sigue la última.
- Pulsar el nombre de arriba abre «Mis escenas»: abrir, nueva, duplicar, renombrar y borrar (con «Deshacer»).
- Si el pack de una escena ya no está, se dice y la escena no se pierde.
- Como se guarda sola, cerrar o actualizar solo avisa si queda algo sin escribir.
