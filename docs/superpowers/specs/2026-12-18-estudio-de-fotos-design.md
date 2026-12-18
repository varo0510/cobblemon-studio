# Estudio de fotos: diseño

## Para qué
La gente usa Cobblemon Studio para hacer fotos de Pokémon. Hoy cuesta llegar (pack obligatorio, una entrada entre veinte),
la primera imagen es mala (de espaldas, pequeña, con rayas y blancos quemados), hay dos calidades (la buena, en Pro, no se
puede tocar) y los controles abruman. La app pasa a ser **un estudio de fotos**.

## Qué se quiere (aprobado por el user el 2026-12-18)
- **Abrir y listo.** Sin pack obligatorio. Se busca un Pokémon o se arrastra un modelo; sale de frente, encuadrado e iluminado.
- **Una sola calidad, la buena.** Lo que se ve es lo que se guarda: brillos, partículas, sombras suaves, bordes limpios.
  Pro desaparece como pestaña; sus tomas automáticas pasan a «Sesión completa».
- **Elegir mirando.** Poses, luces y fondos son miniaturas con TU Pokémon. Los deslizadores, detrás de «Ajustar».
- **Tocar el modelo.** Clic en la cabeza o un ala y girarla ahí mismo; la luz se arrastra sobre la escena.
- **Sin miedo.** Deshacer en todo; las escenas se guardan solas.
- **Guardar.** Un botón con tamaños listos (Discord, Ko-fi, fondo de pantalla) en foto, GIF o vídeo.
- **Lo demás, a «Taller»:** creación, editores, mundo, recetas… siguen igual detrás de un botón. Nadie pierde nada.

Pantalla: el Pokémon casi a pantalla completa; arriba deshacer/rehacer, nombre, Taller y GUARDAR; abajo una barra con
Pokémon · Pose · Luz · Fondo · Cámara · Texto, y encima de ella las miniaturas del apartado abierto con «Ajustar».

## Entregas
1. **Renderizado y estudio nuevo** (plan `2026-12-18-estudio-de-fotos-1.md`).
2. **Manos en la escena:** girar huesos con clic, arrastrar la luz, escenas guardadas. Plan propio al acabar la 1.

## Qué NO es
- No es un editor de modelos ni de animaciones: eso está en Taller.
- No se rediseña Taller por dentro.
- **Sería un fracaso** si hiciera falta leer la guía para la primera foto, si la foto guardada no fuese la que se ve, o si
  quien ya usa el modo foto perdiese algo que hoy puede hacer.

## Límites
- Windows 10/11, WebView2, sin conexión salvo para bajar modelos. Sin dependencias nuevas: three.js r128 ya incluido.
- Gustos del user ya fijados: sin oclusión en los bordes, sin viñeta, fondo liso, sol arriba a un lado, sin nitidez añadida.
- `npm run foto` sigue dando lo mismo que hoy.
- Todo lo que hace el modo foto se conserva: varios Pokémon, mover/girar/escalar, shiny, animación y fotograma, animación base,
  pose por huesos, luces a mano, fondos propios, imagen 360, logo y texto, galería de ángulos, GIF, vídeo, vuelta completa.

## Caminos considerados
- **A. Estudio nuevo con motor propio y el resto en Taller (elegido).** El motor se escribe limpio, con su escena y sin
  variables globales, reutilizando el lector de skins, las partículas y el GIF de Pro. Más trabajo al principio, una sola calidad.
- **B. Repintar `photo.html`.** Más rápido, pero siguen las dos calidades y 1.100 líneas con todo enlazado a todo.
- **C. Dos apps.** Lo más limpio para quien llega; dos instaladores, dos actualizaciones y código duplicado.
- **Subir de versión three.js:** ahora no. Cambia colores y luces, y lo que hace falta ya se puede con la r128.

## Decisiones técnicas (mías)
- **Vista viva y foto salen del mismo pintado.** En movimiento, un pase con bordes suavizados. En cuanto la escena se queda
  quieta, se suman muestras (hasta 32) moviendo una fracción de píxel la cámara y un poco el sol: bordes y sombras convergen a
  la foto final. Guardar es lo mismo, a la resolución pedida.
- El estado de la escena es un objeto serializable; toda acción pasa por él. De ahí salen deshacer y, en la entrega 2, guardar.
- Los Pokémon de Cobblemon usan también su textura `*_emissive.png`, que hoy se ignora.
- Los paquetes ajenos son datos: su texto nunca se ejecuta ni se mete en HTML sin escapar.
