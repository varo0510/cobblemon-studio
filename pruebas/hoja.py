# Antes | ahora | diferencia ×8, de los casos que se digan:  python pruebas/hoja.py <salida.png> <tanda/id>…
import sys
from PIL import Image, ImageDraw
import numpy as np
L = 384; ids = sys.argv[2:]; W = Image.new('RGB', (L * 3, L * len(ids)), (40, 40, 40)); g = ImageDraw.Draw(W)
for i, t in enumerate(ids):
    a, b = [Image.open(f'salida/{d}/{t}.png').convert('RGBA') for d in ('ref', 'yo')]
    gris = lambda x: Image.alpha_composite(Image.new('RGBA', x.size, (128, 128, 128, 255)), x).convert('RGB')
    a, b = gris(a), gris(b); d = np.abs(np.asarray(a).astype(int) - np.asarray(b)).max(2)
    for k, im in enumerate((a, b, Image.fromarray(np.clip(d * 8, 0, 255).astype('uint8')))): im = im.convert('RGB'); im.thumbnail((L, L)); W.paste(im, (k * L, i * L))
    g.text((4, i * L + 4), t, fill=(255, 255, 0))
W.save(sys.argv[1])
