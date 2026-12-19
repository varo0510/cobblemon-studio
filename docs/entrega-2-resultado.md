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

## Entrega 4: publicada la 1.0.0 (2026-12-19)
- `instalador/instalador.nsi`, `crates/app/src/al_dia.rs`, `.github/workflows/release.yml`. Entra como actualización de la app vieja: mismo repositorio
  (`varo0510/cobblemon-studio`), nombre, carpeta y firma. **La clave solo está en los secretos de ese repositorio: borrarlo corta las actualizaciones.**
- `pruebas/actualiza.py` la prueba entera. Sin probar: el salto desde una 0.x de verdad.

## Resuelto: al abrirla, a veces se quedaba parada
El hilo de iconos y fotos compartía canal (`Device`) con la ventana. Cuando esta cambia de tamaño, wgpu exige que por él no pase nada más; si pasaba, fallaba
y la app quedaba rota. Ahora ese hilo tiene el suyo (`Motor::aparte`). `pruebas/aparte.py` lo prueba: abre la app sin que se vea y la estira mientras
hace iconos; antes caía 1 de cada 4, ahora 0 de 48. Los fallos internos se apuntan en `registro.txt`, en la carpeta de datos.

## Auditoría de la 1.0.0 (2026-12-19), arreglada en la 1.0.1
- **Packs** (`skin.rs`): se juntan todos los archivos de la especie por `order`, la base cuenta (la del pack o la de Cobblemon, capas incluidas: el
  índice lleva ahora el nombre de cada capa), cada uno usa solo sus animaciones, y se lee lo escrito a la antigua o con manga ancha. Láminas sin grosor.
- **Escenas**: lo que falta (una carpeta, un fondo) no se borra nunca; si no se puede guardar, se reintenta y se pregunta antes de cambiar; papelera.
- **Lo guardado es lo que se ve**, también animado y con partículas. Cerrar a medias espera. Una sola copia abierta (`unica.rs`).
- Pruebas con skins de verdad: `crates/lector/tests/juntas.rs` y `crates/motor/tests/aire.rs`, con `SKINS=<carpeta>` y `--ignored`.
- **Sin hacer:** `condition` de las variaciones, `tint` y `scrolling` de las capas, `position`/`scale` de `transformedParts`; láminas exactamente en el
  mismo plano (manda el orden de pintado); probar un reinicio real de la tarjeta.

## Sin comprobar
- La fluidez de la ventana real, y verla con los ojos: abre, baja los modelos en unos 4 s y cierra bien, pero no hay captura.
- Los cuadros de «abrir» y «guardar como» de Windows, y soltar archivos desde el explorador.
- Un equipo sin tarjeta gráfica.
