# La zona que más cambia, ampliada: antes | ahora.   python pruebas/lupa.py <salida.png> <tanda/id>…
import sys
from PIL import Image, ImageDraw
import numpy as np
ids = sys.argv[2:]; N, Z = 40, 10; W = Image.new('RGB', (N * Z * 2 + 10, (N * Z + 10) * len(ids))); g = ImageDraw.Draw(W)
for i, t in enumerate(ids):
    a, b = [np.asarray(Image.open(f'salida/{d}/{t}.png').convert('RGBA')).astype(int) for d in ('ref', 'yo')]; d = np.abs(a - b).max(2) * (np.minimum(a, b)[..., 3] > 200)
    s = np.add.reduceat(np.add.reduceat((d > 24).astype(int), range(0, 512, 16), 0), range(0, 512, 16), 1); y, x = np.unravel_index(s.argmax(), s.shape); x0, y0 = min(max(x * 16 - 12, 0), 512 - N), min(max(y * 16 - 12, 0), 512 - N)
    for k, v in enumerate((a, b)): W.paste(Image.fromarray(v[y0:y0 + N, x0:x0 + N, :3].astype('uint8')).resize((N * Z, N * Z), 0), (k * (N * Z + 10), i * (N * Z + 10)))
    p = np.argwhere(d[y0:y0 + N, x0:x0 + N] > 24); print(t, (x0, y0), len(p), [((int(q[1]), int(q[0])), tuple(a[y0 + q[0], x0 + q[1], :3].tolist()), tuple(b[y0 + q[0], x0 + q[1], :3].tolist())) for q in p[:: max(1, len(p) // 5)][:5]]); g.text((4, i * (N * Z + 10) + 4), t, fill=(255, 255, 0))
W.save(sys.argv[1])
