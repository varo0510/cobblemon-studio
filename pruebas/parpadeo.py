# Mide lo que parpadea en un GIF frente a sus cuadros originales:  cargo run --example parpadeo -- <carpeta> ; python pruebas/parpadeo.py <carpeta>
#  salto: cuánto cambia el GIF entre dos cuadros donde el original apenas cambia (lo que el ojo ve como parpadeo), de 255
#  ida y vuelta: píxeles que van a otro tono y vuelven: el parpadeo de verdad
#  %: píxeles así con un salto que se nota (>6) · error: distancia media al original · origen: lo que ya temblaba el dibujo
import glob, os, sys
import numpy as np
from PIL import Image
def lee(p):
    g = Image.open(p); out = []; hueco = g.info.get('transparency') is not None and False
    for i in range(g.n_frames):
        g.seek(i); f = g.convert('RGBA'); out += [np.asarray(f, np.int16)] * max(1, round(g.info['duration'] / 40))
    return out
for d in sorted(x for x in glob.glob(sys.argv[1] + '/*') if os.path.isdir(x)):
    o = [np.asarray(Image.open(p).convert('RGBA'), np.int16) for p in sorted(glob.glob(d + '/*.png'))]; g = lee(d + '.gif')
    h, w = g[0].shape[:2]
    if (w, h) != o[0].shape[1::-1]: o = [np.asarray(Image.fromarray(x.astype(np.uint8)).resize((w, h), Image.BILINEAR), np.int16) for x in o]
    n = min(len(o), len(g)); s = []; pc = []; er = []; dib = []; fo = []; iv = []
    for i in range(1, n):
        do = np.abs(o[i][..., :3] - o[i-1][..., :3]).max(-1); dg = np.abs(g[i][..., :3] - g[i-1][..., :3]).max(-1)
        fondo = o[i][..., 3] < 255; q = (do <= 2) & ~fondo & (o[i-1][..., 3] == 255)
        s.append(dg[q].mean() if q.any() else 0); pc.append(100 * (dg[q] > 6).mean() if q.any() else 0); er.append(np.abs(g[i][..., :3] - o[i][..., :3])[~fondo].mean())
        if i + 1 < n and not (o[i][..., 3] < 255).all():   # va a otro tono y vuelve, sin que el original se mueva
            q3 = q & (np.abs(o[i+1][..., :3] - o[i][..., :3]).max(-1) <= 2); ida = np.abs(g[i][..., :3] - g[i-1][..., :3]).max(-1); vue = np.abs(g[i+1][..., :3] - g[i-1][..., :3]).max(-1)
            iv.append(100 * ((ida > 4) & (vue <= ida / 3))[q3].mean() if q3.any() else 0)
        dib.append(do[~fondo].mean()); f = fondo & (o[i-1][..., 3] < 255) & (do <= 1); fo.append(100 * (dg[f] > 1).mean() if f.any() else 0)
    print(f'{os.path.basename(d):26} {w}x{h} cuadros {n}/{len(o)}  salto {np.mean(s):.2f}  % {np.mean(pc):.2f} (peor {max(pc):.1f})  ida y vuelta {np.mean(iv):.3f} %  error {np.mean(er):.2f}  fondo que cambia {np.mean(fo):.2f} % (peor {max(fo):.1f})  vuelta al principio {np.abs(o[n-1][..., :3]-o[0][..., :3]).mean():.2f} frente a {np.abs(o[1][..., :3]-o[0][..., :3]).mean():.2f}')
