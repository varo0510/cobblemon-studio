# Cobblemon Studio

Estudio de fotos de [Cobblemon](https://cobblemon.com/) para escritorio: eliges un Pokémon (o tu skin), su pose, la luz y el fondo mirando miniaturas, y guardas la foto, el GIF o el vídeo. Y en el **Taller**, herramientas no-code para crear datapacks y resource packs.

- 📷 **Estudio de fotos:** los 1.207 modelos de Cobblemon, las skins de tus packs o un modelo suelto; varios a la vez, expresiones, luces, fondos, texto y logo. Lo que ves es lo que guardas.
- 🧩 **Asistentes guiados** para cada tipo de contenido (modo Fácil) y editor por bloques (modo Experto).
- 🧊 **Visor 3D integrado** (modelos Bedrock `.geo.json` + texturas + animación idle).
- 📦 **Inspector del pack** estilo IDE: explora, previsualiza y edita los archivos de tu pack.
- 🆕 **Crear Pokémon** y **Reskin** con importación de tus propios modelos.
- ⬇️ Exporta datapack + resource pack listos para Cobblemon 1.7.x.
- 🔄 **Auto-actualización**: avisa al abrir si hay versión nueva y la instala cuando aceptas (o con el botón 🔄).

Construida con [Tauri](https://tauri.app/) (binario nativo ligero, ~6 MB de instalador).

## Descargar

Descarga el instalador más reciente desde [**Releases**](../../releases/latest).

### ⚠️ Aviso de Windows (SmartScreen) al instalar

Al abrir el instalador, Windows mostrará **"Windows protegió su PC" / "Editor desconocido"**. Es **normal y esperado**: la app es nueva y todavía no está firmada con un certificado de pago; no significa que sea peligrosa (el código es público en este repositorio).

Para instalar igualmente:

1. En la ventana azul *"Windows protegió su PC"* → pulsa **Más información**.
2. Aparecerá el botón **Ejecutar de todas formas** → púlsalo.
3. (En el navegador, si bloquea la descarga: menú **···** del archivo → **Conservar** → **Conservar de todas formas**.)

El aviso se irá reduciendo a medida que más gente la descargue. Más adelante el instalador podría firmarse para que no aparezca.

## Fotos y GIF de presentación

En el estudio, **Guardar → Sesión completa** hace la presentación entera de una skin: portada, combate, ataque, espalda,
cabeza, shiny, vuelta, ataques y grito, en fotos y GIF que caben en los 4 MB de Ko-fi (solo las tomas que la skin tiene).

También desde la consola, con más control (recetas, grupos, transiciones). Usa su propio motor, `src/foto-pro.js`, dentro de `src/photo.html` (abre Chrome o Edge sin ventana; no hace falta abrir la app):

```bash
npm run foto -- <pack> [aspecto]                    # todas las tomas, en <carpeta de la skin>/fotos
npm run foto -- <pack> motosierra --solo 01_portada,07_vuelta
npm run foto -- <pack> vudu+mega                    # la Mega (o cualquier variación con más aspectos): mega_01_portada…
npm run foto -- <pack> --receta tools/receta-ejemplo.json --salida fotos
```

`<pack>` es el resourcepack (la carpeta con `assets/`) o la carpeta que lo tiene dentro como `pack/`. Opciones:
`--fondo #hex` (si no, el complementario del acento de la skin), `--luz estudio|dramatica`, `--especie`, `--ver`
(con la ventana del navegador a la vista). La receta (`tools/receta-ejemplo.json`) fija las tomas a mano: `pose`
(standing, battle, walking, sleep o el nombre de una postura del poser), `accion`/`acciones` (physical, special,
status, cry… o un clip), `secuencia` (`pose`, `espera`, `transicion`, `accion`), `giro`, `elev`, `frac`, `hueso`
(primer plano), `vuelta`, `vaiven`, `sigue` (la cámara sigue al modelo: saltos), `shiny`, `segundos`, `lado`.
El motor es `src/foto-pro.js`.

El fondo y la luz, en la receta:
- **Fondo:** `fondo`, y para un DEGRADADO VERTICAL, como un cielo, `"plano": false, "degradado": "vertical"` con
  `fondo` arriba y `borde` abajo. Sin `degradado` y con `plano: false`, sale el circular con viñeta.
- **Luz:** `luzAjustes` cambia la de `luz`:
  - `aces` y `expo` (el revelado de cine y la exposición);
  - `sol`, `relleno` y `contra` (las intensidades de las tres luces), y `colSol` y `colContra`;
  - `cielo`, `colCielo`, `suelo` y `colSuelo` (la luz del entorno, mejor tintada con el color del fondo);
  - `sombra`;
  - `rig` (dónde va cada luz respecto a la cámara). Con `back: [1.0, 0.55, 0.75]`, el contraluz va de lado y
    dibuja el borde de la silueta con su color.
- Ejemplo de degradado y luz con su contraluz: el lote «All Hallows' Eve» de Kyobble2.

**Foto de GRUPO**, varias skins en la misma escena, con una cámara, el mismo suelo y las sombras de unas sobre otras:
una receta con `packs` (un pack por skin: se sirven juntos) y `grupo`. Cada miembro lleva:
- su skin: `especie` y `aspecto`;
- su pose: `pose`, `accion` y `t` (si la acción es un gesto del poser, un *quirk*, se suma a la postura, como en el
  juego);
- su sitio en la escena: `x` y `z` en px del mundo, y `giro` en grados (0 = de cara a la cámara de frente);
- su tamaño: `alto`, lo que mide en esa pose, o `escala`.

Las `tomas` son fotos (`giro`, `elev`, `frac`, `fov`, `lado`, `muestras`). Ejemplo: `tools/receta-grupo-ejemplo.json`.

```bash
npm run foto -- --receta tools/receta-grupo-ejemplo.json --salida fotos
```

## Desarrollo

```bash
npm install
npm run tauri dev      # desarrollo
npm run tauri build    # instalador (NSIS)
```

El estudio es `src/estudio.html` y sus módulos en `src/estudio/` (motor de imagen, estado con historial, interfaz y guardado).

```bash
npm run prueba                 # todas las pruebas, en Chrome o Edge sin ventana
npm run prueba -- motor camara # solo esas
python tools/capas-indice.py <clon de cobblemon-assets>   # rehace los brillos y animaciones del índice de modelos
```

## Licencia

Proyecto independiente, no afiliado al equipo de Cobblemon. Cobblemon es marca de sus respectivos autores.
