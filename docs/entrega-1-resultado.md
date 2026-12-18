# Entrega 1: resultado (2026-12-18)

Las mismas fotos que Cobblemon Studio v0.5.2, hechas a 512 px y medidas solo donde hay Pokémon o sombra.

| | Casos | Valen | Diferencia media |
|---|---|---|---|
| Escenas (9 luces, fondos, grupo, poses a mano, por trozos) | 21 | 21 | 0,008 de 255 |
| Los 1207 modelos, de pie y en combate | 2414 | 2387 | 0,008 |
| Las skins del user: de pie, shiny, combate y con partículas | 1606 | 1561 | 0,014 |

Se comparó con `--como-antes`: sin esa opción, las capas que no brillan (la gorra de Pikachu) reciben la sombra del Pokémon, que es lo correcto.
588 variaciones de las skins no se pudieron hacer con la v0.5.2: nombran un modelo que no está en su pack. Las que nombran uno de Cobblemon ya se abren (en las dos apps).

## Por qué no valen las demás
| Casos | Causa | Quién acierta |
|---|---|---|
| 10 | Kirlia, Linoone de Galar, Toxtricity grave, Basculegion hembra y Ash-Greninja llevaban la textura de otro | La nueva |
| 2 | Goodra en combate: patas negras, piezas aplastadas por la animación | La nueva |
| 2 | Kakyoin (Inteleon): lo mismo | La nueva |
| 2 | Golurk Frankenstein: la posición de las chispas no era un número y no se veían | La nueva |
| el resto | Líneas de un píxel en juntas de cubos en el mismo plano; en los dos casos mirados (Trapinch, Gimmighoul), una raya falsa en la app actual | Sin revisar una a una |
| 2 | Magnezone tele: en la nueva asoma una pieza roja en la pantalla | **Por mirar en el juego** |

La posición de los huesos y los cubos es idéntica en los casos comprobados, y la diferencia que queda sale también al pintar la escena exportada de la app
actual: es del dibujo, no de la lectura.

## Pendiente
- **Descargas.** El servidor de Cobblemon limita por conexión (429, una hora). La app lo respeta y lo dice, y no pide lo que no existe, pero quien recorra
  muchos modelos seguidos puede toparse con él. Para la entrega 2: bajar menos archivos por Pokémon o todos de una vez. La descarga con la versión
  fijada está **sin probar de verdad** por ese límite.
- **Sin tarjeta gráfica** el dibujado por procesador de Windows no pinta nada; no se sabe por qué. La app lo avisa al abrir.
