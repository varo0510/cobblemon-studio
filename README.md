# Cobblemon Studio

Un estudio de fotos para los Pokémon de [Cobblemon](https://cobblemon.com) y tus skins: eliges Pokémon, pose, luz, fondo y cámara mirando
miniaturas, y guardas la foto, un GIF, un vídeo o la sesión completa. Windows de 64 bits, gratis.

Siempre usa los últimos modelos de Cobblemon: los baja de [cobblemon-modelos](https://github.com/varo0510/cobblemon-modelos), que se rehace solo cada vez
que cambian. Son de **The Cobblemon Team**, con licencia CC BY-NC 3.0 (sin uso comercial). Esta app no es oficial ni está avalada por Cobblemon.

## Para desarrollar
Rust, sin nada web. `lector` (modelos, animaciones, packs), `motor` (wgpu), `app` (la ventana, con egui) y `foto` (línea de órdenes).
- `cargo test --workspace` · `cargo build --profile rapido -p app`
- `pruebas/aparte.py` abre la app sin que se vea; `pruebas/actualiza.py` prueba instalar y actualizar de principio a fin.
- Publicar: subir la versión en `Cargo.toml` y una etiqueta `vX.Y.Z`.
