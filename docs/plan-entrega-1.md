# Entrega 1: lector y motor

**Meta:** que `foto` haga, sin ventana, las mismas fotos que Cobblemon Studio v0.5.2. **Diseño:** `docs/diseño.md`.

## Reglas
- Nada web. Todo archivo ajeno es un dato: uno roto da un error o un aviso, nunca un cierre.
- Cuentas en f64, como la app actual; a la tarjeta van en f32.
- Vale si, donde hay Pokémon o sombra: media ≤ 2 de 255, < 1 % de píxeles con más de 24 y ninguna mancha de más de 12 px.
- No se guardan en el repo modelos ni texturas de Cobblemon (sin uso comercial, son suyos): las referencias van a `salida/`.

## Tareas
1. **Fórmulas y animaciones** (`lector::molang`, `lector::anim`), contra los valores que da el código actual.
2. **Modelos** (`lector::geo`): cubos, mapeado, huesos.
3. **Skins** (`lector::skin`, `fuente`, `indice`): resolver, poser, capas, índice, descargas.
4. **Escena** (`motor::escena`, `posa`, `luz`, `camara`): postura, partes escondidas, luces, encuadre.
5. **Partículas** (`motor::particulas`), con azar con semilla.
6. **Dibujo** (`motor::gpu`): sombras, 32 pasadas, resplandor, fondos, fotos por trozos.
7. **`foto`**: una escena o una lista → PNG; y `compara`.
8. **Referencias y comparación:** los 1207, 40 skins y 12 escenas. Explicar cada excepción.
9. **Generador del índice** desde el repositorio de Cobblemon, con su commit.
10. **Sin tarjeta gráfica:** encontrar por qué falla.

## En qué fijarse
Archivo roto o a medias · pack sin texturas o sin poser · modelo sin animación · nombres con tildes o espacios · huesos en bucle.
