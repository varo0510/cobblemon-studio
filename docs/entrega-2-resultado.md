# Entregas 2 y 3: la ventana y lo demás

Hecho: buscar y poner Pokémon (uno o varios), pose y cara, luz, fondo, cámara y forma, ajustes finos de cada cosa, guardar (PNG/JPG, tamaños
listos o ×1…×8), escenas que se guardan solas, deshacer, abrir carpetas, packs y modelos sueltos, soltar archivos encima.

- Abrir para desarrollar: `COBBLEMON_ASSETS=<clon>` y `COBBLEMON_FOTOS_DATOS=<otra carpeta>`, `cargo build --profile rapido -p app`.
- `crates/app/tests/clics.rs` la usa con ratón y teclado de verdad, sin ventana, y deja capturas en `salida/ventana`. Necesita tarjeta y el clon.
- Se llama «Cobblemon Studio», como la vieja. Los datos van en `%LOCALAPPDATA%\cobblemon-fotos`, para no pisar los suyos.

## Entrega 3
- Texto y logo (`motor/src/rotulo.rs`): el mismo dibujo en pantalla y en la foto, en proporción a su alto. Se arrastran.
- Con «Pose» abierto, arrastrar una parte la gira (`manos.rs`, `posa::Agarre`); con «Luz», se arrastran el sol y el contraluz.
- `graba.rs`: foto, GIF (`gif.rs`, propio: una paleta por cuadro y solo lo que cambia), vídeo MP4 (`video.rs`, con el codificador de Windows), seis
  ángulos y sesión completa.

## Los modelos: un paquete, siempre al día
GitLab corta **una hora** por IP tras unas 70-80 peticiones (medido el 2026-12-18) y no deja bajar la carpeta entera. Por eso hay un repositorio,
`varo0510/cobblemon-modelos` (en local, `D:\dev\cobblemon-modelos`), que cada día mira si Cobblemon ha cambiado los modelos o el mod, rehace el índice
y publica un zip de 18 MB con lo que se usa. La app mira su ficha al abrirse; si es otra, lo baja, comprueba la suma, lo pone en uso y borra el viejo y sus
iconos (`crates/lector/src/paquete.rs`). Sin internet sigue con el que tenga. Los generadores del índice viven allí; `datos/indice.json` es solo la
lista de partida y la de las pruebas.

## Entrega 4, preparada y sin publicar
- `instalador/instalador.nsi`, `crates/app/src/al_dia.rs`, `.github/workflows/release.yml`. Entra como actualización de la app vieja: mismo repositorio
  (`varo0510/cobblemon-studio`), nombre, carpeta y firma. **La clave solo está en los secretos de ese repositorio: borrarlo corta las actualizaciones.**
- `pruebas/actualiza.py` la prueba entera. Sin probar: el flujo en GitHub (compila con MSVC; aquí solo hay GNU) y el salto desde una 0.x de verdad.

## Abierto: a veces, al abrirla, la ventana real se queda parada
Visto el 2026-12-19 en 4 de unas 20 aperturas, y en ninguna de las más de 100 siguientes, con o sin registro. Los modelos ya están bajados, 0 % de
procesador, y revive al minimizar y restaurar. No es por estar tapada, ni por un ejecutable nuevo, ni por la visibilidad que apunta eframe. Causa sin
encontrar; `pulso.rs` la vigila, la despierta y lo apunta en `registro.txt`, en la carpeta de datos. Sin ventana (las pruebas) no pasa. Para cazarla: `salida/cuenta.py` (no está en git) pone contadores y prueba qué la despierta.

## Sin comprobar
- La fluidez de la ventana real, y verla con los ojos: abre, baja los modelos en unos 4 s y cierra bien, pero no hay captura.
- Los cuadros de «abrir» y «guardar como» de Windows, y soltar archivos desde el explorador.
- Un equipo sin tarjeta gráfica.
