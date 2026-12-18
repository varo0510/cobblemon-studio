# App de fotos en Rust: diseño

## Para qué
El estudio de fotos de Cobblemon Studio pasa a ser una **app independiente, escrita desde cero en Rust, sin nada web**.
Cobblemon Studio se elimina (lo hace el user, cuando la nueva esté lista); su Taller no se lleva a ningún sitio.
La nueva tiene que hacer lo que hace hoy el estudio, igual de bien o mejor. Nombre y carpeta provisionales: `cobblemon-fotos`.

## Lo que pidió el user
- Independiente, en Rust de cero, «como se ha hecho esta parte». Estudiarlo bien antes de empezar.
- Ya aprobado y que se conserva: Pokémon casi a pantalla completa, barra Pokémon · Pose · Luz · Fondo · Cámara · Texto con
  miniaturas de TU Pokémon y «Ajustar», interfaz teñida del color del Pokémon («me gusta mucho»), iconos parejos y de pie.
- Gustos de las fotos: fondo liso, sol arriba a un lado, sin viñeta, sin oclusión en los bordes, sin nitidez añadida.

## Qué tiene que hacer
Referencia exacta: `src/estudio/` de Cobblemon Studio en la etiqueta **v0.5.2**. Lo que no diga este documento, como allí.

| Parte | Qué |
|---|---|
| Elegir | Buscar por nombre o número entre los 1207 modelos, con icono. Abrir una carpeta de skins o un pack. Abrir o arrastrar un modelo suelto. Varios Pokémon a la vez, duplicar, shiny |
| Pose | Posturas del juego, animaciones, caras, momento exacto, en movimiento, mezclar otra por debajo, girar partes tocándolas |
| Luz | Los 9 estilos y ajustes a mano, arrastrar la luz sobre la escena |
| Fondo | A juego, lisos, degradados, foco, sin fondo, tu imagen, foto de 360°. «Mis fondos»: tus imágenes quedan a mano para otras escenas |
| Partículas | Las de las skins, como en el juego, también en la foto y el GIF |
| Cámara | Vistas, girar, acercar, desplazar, lente, forma de la foto, encuadre automático |
| Texto | Título, debajo, letra, color, logo; se arrastran sobre la foto |
| Guardar | Foto (tamaños listos), GIF con límite de peso, vídeo, hoja de ángulos, sesión completa |
| Siempre | Deshacer en todo, escenas que se guardan solas, «lo que ves es lo que se guarda» |

**No objetivos:** editar modelos o animaciones, nada del Taller, Mac o Linux, otros idiomas, `npm run foto` (sigue en el repo viejo).
**Sería un fracaso si** las fotos salen peor que hoy, si falta algo de la tabla, o si la primera foto necesita instrucciones.

## Caminos
1. **egui + wgpu (elegido).** egui para botones y paneles; motor propio sobre la tarjeta gráfica. Todo Rust, un ejecutable, control de
   cada píxel. A cambio, el aspecto hay que diseñarlo entero.
2. **Slint + wgpu.** Mejor para diseñar la interfaz, pero es más delicado meter la escena 3D y hay que encajar su licencia.
3. **Bevy.** Luces y sombras hechas, pero pesa más, cambia mucho entre versiones y habría que pelear su aspecto para igualar el actual.

## Lo que ha dicho el estudio previo (2026-12-18, en el equipo del user: Windows 10, RTX 3070)
- Rust 1.96 (gnu) compila `eframe` 0.38.1 con `wgpu` 30.0.2 (la que pide eframe: **no usar la 31 suelta**). Ejecutable vacío: 13,8 MB.
- La tarjeta admite lo que usa el método actual: color flotante de 32 bits, 4 muestras por píxel, texturas de 8192. Vulkan y DX12.
- Memoria residente: ventana nativa vacía 159-184 MB; estudio actual con un Pokémon 539 MB en 7 procesos. Primer cuadro nativo: 0,5 s.
  La velocidad de dibujo actual ya es buena (122-133 cuadros por segundo): **no se promete que se note más rápida al mover**.
- Los modelos son Creative Commons sin uso comercial: la app los descarga (no los incluye), cita a Cobblemon y tiene que ser gratuita.

## Cómo se hace
Cuatro piezas, para poder probar lo importante sin ventana:
- **`lector`** (sin gráficos): geo, animaciones, MoLang, resolvers y posers, índice, caché y descargas. Todo archivo ajeno es un dato:
  se analiza, nunca se ejecuta, y uno roto da un aviso, no un cierre.
- **`motor`**: recibe una escena y da píxeles. La vista y la foto salen del mismo pintado.
- **`app`**: ventana, interfaz, escenas, guardar.
- **`foto`** (línea de órdenes, para las pruebas): escena en JSON → PNG.

**Reglas del motor que hay que clavar** (costó encontrarlas; están en `motor.js`, `geo-three-reference.js`, `skin.js`, `particulas.js`):
- Uv de caja con signo y decimales; el espejo cambia este y oeste y da la vuelta a cada cara; planos sin cantos; uv 0,02 px hacia dentro y `centroid`.
- Huesos en orden ZYX, X reflejada; animaciones sumadas a la pose de reposo; expresiones MoLang en grados.
- Se ve desde el 10 % de opacidad; capas opacas, translúcidas (dos caras salvo `translucent_cull`) y que brillan, por nombre de capa.
- Luz por cara: cielo + sol + relleno + contraluz, en lineal, exposición calculada por dirección y «hombro» desde 0,7.
- Quieto: hasta 32 pasadas con la cámara y el sol movidos (Halton), sumadas en flotante de 32 bits. Fotos grandes en trozos de 2048.
- **Solo la luz se calcula en lineal.** El resultado se codifica en sRGB en el propio shader y se escribe en un destino de 8 bits *sin* conversión
  automática; la mezcla de lo translúcido, el suavizado de bordes y la media de las 32 pasadas se hacen sobre esos valores ya codificados. Con un
  destino `…Srgb` de wgpu la tarjeta mezclaría en lineal y no casarían ni los bordes ni los cristales.
- La suma de pasadas alterna dos texturas en un shader; no exige mezcla en flotante. Sin destinos flotantes, 8 bits, como hoy.
- Resplandor a tres radios (2, 5, 11) sobre 480 px; el fondo se calcula al componer; salida con alfa sin multiplicar.
- Posturas, partes escondidas y partes giradas según el juego; encuadre por la silueta en los iconos.

**Datos.** Se parte del índice actual (`assets-index.json`, 1207 modelos). Sus dos generadores solo completan entradas que ya existen, y el que
hizo la lista no está en el repo: en la entrega 1 se escribe uno que recorra el repositorio de Cobblemon y la haga entera, y tiene que dar los mismos
1207. El índice va en la app y apunta el *commit* de Cobblemon con el que se hizo; los modelos se bajan de ESE commit, no de la última versión, para
que un cambio suyo no rompa nada. Ponerse al día es regenerar, pasar la comparación y publicar versión. Se guardan en `%LOCALAPPDATA%`. Escenas: una carpeta por escena, con su JSON y dentro las imágenes y modelos
sueltos que use; se escribe en un archivo nuevo y se cambia de golpe, para que un corte no la rompa. El JSON lleva versión y es el mismo estado de hoy.

**Hilos.** La interfaz nunca espera: descargas, lectura y fotos van aparte, y al elegir otro Pokémon gana la última petición.

**Interfaz.** Se dibuja con componentes propios sobre egui (botones, fichas, deslizadores, tiras de miniaturas), con los tamaños y colores de
`estudio.css`; todo manejable con teclado. La letra del texto de la foto se pinta con las fuentes de Windows; es un punto a probar pronto.

## Cómo sabremos que está bien
- **La misma foto, dos veces.** Con la app actual (v0.5.2) se hacen fotos de referencia a 512 px, sin fondo y leyendo el mismo clon de los modelos;
  la nueva hace las mismas y se comparan solas. Se mide **solo donde hay Pokémon** (la unión de las dos siluetas): vale si la diferencia media es
  ≤ 2 de 255, menos del 1 % de esos píxeles cambia más de 24 y no hay ninguna mancha distinta de más de 12 píxeles juntos (un ojo que falta).
- **Qué se compara:** los 1207 modelos; 40 skins del user elegidas para cubrir todo lo que usan (capas, series animadas, partículas, megas, shinies,
  posers propios), en lista fija y escrita; y 12 escenas con varios Pokémon, cada luz y cada fondo. En pie y en combate.
- **Partículas:** usan azar. En las pruebas, las dos apps llevan el mismo azar con semilla.
- **Las que no pasen** las reviso yo una a una y apunto el porqué. Si la nueva acierta más (se contrasta con el código del juego), se da por buena; el
  user ve una hoja con todas las excepciones antes de cerrar la entrega.
- Pruebas propias del `lector` y del historial; pruebas de la interfaz con clics de verdad; y mirar siempre las imágenes, no solo los números.
- Al menos 120 cuadros por segundo a 1440×900 en el equipo del user, como hoy. Aquí no hay una gráfica integrada con la que medir, así que no se
  promete cifra: al mover, si un cuadro pasa de 16 ms, la vista baja sola de resolución y se recupera al parar. La foto no baja nunca.
- Abrir y ver un Pokémon ya descargado en menos de 2 s.

## Entregas (cada una, con su plan)
0. **Prueba de usar y tirar.** Charizard, Solosis, Vivillon y la Venusaur Bruja en Rust junto a la foto actual. Si no llega a la medida de arriba
   y no se ve cómo, se para y se replantea el camino.
1. **Lector y motor**, sin ventana, hasta que pasen los 1207.
2. **La app:** elegir, pose, luz, fondo y cámara, con deshacer, escenas guardadas y **guardar la foto** (tamaños, escala, PNG y JPG, sin fondo, avance
   y cancelar). Primera versión que el user puede usar.
3. **Lo demás:** texto y logo, partes tocables, arrastrar la luz, GIF, vídeo, ángulos y sesión completa.
4. **Publicar:** instalador, actualizaciones con firma propia y página de descarga. Solo con su sí.

## Decisiones mías (se pueden cambiar)
- **Vídeo en MP4** con el codificador que ya trae Windows, en vez de WebM: se abre en todas partes. Si un equipo no lo tiene, se dice y se ofrece GIF.
- Instalador y actualizaciones con Velopack; se comprueba en la entrega 4 y, si no convence, NSIS con firma propia, como ahora.
- Se desarrolla con las herramientas ya instaladas aquí y las versiones públicas se compilan en GitHub.
- **No se pasan las escenas de la app vieja:** el estudio se publicó hoy y casi nadie tendrá.
- Sin gráfica compatible con Vulkan o DX12 se avisa; no hay un segundo motor para equipos muy viejos.
- Cobblemon Studio sigue intacta hasta que la nueva esté publicada: es la referencia. Sugerencia: una última versión que avise y archivar el repositorio.

## Riesgos
| Riesgo | Qué hacemos |
|---|---|
| Que el color o las sombras no casen con three.js | Es lo primero que mide la entrega 0 |
| Que egui se vea «de programador» | Componentes propios desde el principio y capturas al user antes de seguir |
| Las letras (Bahnschrift es variable) | Probarlas al empezar la entrega 3; si falla, incluir una fuente libre parecida |
| Gráficas viejas sin Vulkan ni DX12 | Aviso claro al abrir; se prueba también con el dibujado por procesador de Windows |

## Resultado de la entrega 0 (2026-12-18): pasa
La escena exacta de la app actual (cubos ya colocados, luces, cámaras de las 32 pasadas) pintada por un motor nuevo en Rust, a 512 px con fondo liso,
luz Estudio. Medido donde hay Pokémon o sombra; límites: media ≤ 2, < 1 % de píxeles con más de 24, mancha ≤ 12.

| | Media (de 255) | Píxeles con más de 24 | Mancha mayor | Foto: actual / Rust |
|---|---|---|---|---|
| Charizard | 0,101 | 0,012 % | 2 | 36 / 21 ms |
| Solosis | 0,018 | 0 % | 0 | 9 / 11 ms |
| Vivillon | 0,076 | 0,031 % | 2 | 9 / 10 ms |
| Venusaur Bruja | 0,108 | 0,023 % | 6 | 139 / 57 ms |

- Vulkan y DX12 dan lo mismo (tiempos de arriba, Vulkan). El código de prueba se tira; estaba en `D:/dev/_tmp_cs_audit/rs`.
- **Aprendido:** el adelanto de las capas es de 2 pasos de profundidad de **24 bits** (2/16777215), no de 16: con 16 los brillos asomaban por delante.
- **No cubre:** leer los archivos y animar en Rust (la escena venía ya colocada), otras luces y fondos, partículas en cantidad ni más tarjetas.
- **Abierto:** con el dibujado por procesador de Windows (sin gráfica) los colores salen mal y Vivillon no aparece. Hay que encontrar la causa en la
  entrega 1: puede ser de ese dibujador o un fallo nuestro que las tarjetas perdonan.
- La app actual proyecta la sombra de un plano entero, sin los huecos de su textura. La nueva lo copia primero, para poder comparar; mejorarlo es aparte.

## Pendiente del user
1. **El nombre**, antes de la entrega 2: fija la carpeta donde se guardan las escenas, el instalador y las actualizaciones.
2. **«Mis fondos».** A diferencia de las escenas, existe desde junio y puede haber imágenes de meses. Están dentro del navegador interno de la app vieja:
   para no perderlas hace falta una última versión de Cobblemon Studio con un botón que las guarde en una carpeta. Propuesta: hacerla.
