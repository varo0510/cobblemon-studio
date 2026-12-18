# Apunta en src/assets-index.json lo que no se puede adivinar por el nombre del modelo:
#  · "capas"/"capasShiny": lo que BRILLA (ojos, llamas), [[fotogramas…]…]
#  · "anim": su animación, si no se llama como él (floatzel_male y floatzel_female comparten floatzel.animation.json)
#  · "tex": la de la especie, en las variantes que no traen la suya
# Uso: python tools/capas-indice.py <clon de cobblemon-assets>
import json, os, re, sys
R = sys.argv[1].rstrip('/\\') + '/'
P = os.path.join(os.path.dirname(__file__), '../src/assets-index.json')
txt = open(P, encoding='utf8').read(); idx = json.loads(txt)
dirs = {}
def lista(d):
    if d not in dirs: dirs[d] = set(os.listdir(R + d)) if os.path.isdir(R + d) else set()
    return dirs[d]
def busca(d, bases, pegas):   # la primera forma del nombre que exista: un archivo, o una serie numerada (animada)
    fs = lista(d)
    for b in bases:
        for p in pegas:
            if b + p + '.png' in fs: return [d + '/' + b + p + '.png']
            for sep in ('_', ''):
                s = []
                while f'{b}{p}{sep}{len(s) + 1}.png' in fs: s.append(f'{d}/{b}{p}{sep}{len(s) + 1}.png')
                if len(s) > 1: return s
    return None
n = na = nt = 0
for m in idx['models']:
    m.pop('capas', None); m.pop('capasShiny', None); m.pop('anim', None)
    dg, ng = os.path.split(m['geo']); ng = ng[:-len('.geo.json')]; arriba = os.path.dirname(dg) if re.search(r'/\d{4}_[^/]+/', dg + '/x') and not re.search(r'/\d{4}_[^/]+$', dg) else None
    if ng + '.animation.json' not in lista(dg):
        for d in filter(None, (dg, arriba)):   # la que más se le parezca por el principio; si en su carpeta solo hay una, esa
            hay = [f[:-len('.animation.json')] for f in lista(d) if f.endswith('.animation.json')]; pre = [f for f in hay if ng.startswith(f)]
            cual = max(pre, key=len) if pre else (hay[0] if len(hay) == 1 else None)
            if cual: m['anim'] = f'{d}/{cual}.animation.json'; na += 1; break
    if not m.get('tex'):
        for d in filter(None, (dg, arriba)):
            c = sorted((f for f in lista(d) if f.endswith('.png') and not re.search(r'shiny|emissive|flame|alpha', f) and ng.split('_')[0] == re.split(r'[_.]', f)[0]), key=len)
            if c: m['tex'] = f'{d}/{c[0]}'; nt += 1; break
    if not m.get('tex'): continue
    d, b = os.path.split(m['tex']); b = b[:-4]; bases = [b] + ([re.sub(r'_?1$', '', b)] if re.search(r'1$', b) else [])
    capas, shiny = [], []
    for nom in ('emissive', 'emissives', 'flame'):
        c = busca(d, bases, ['_' + nom])
        if not c: continue
        capas.append(c); shiny.append(busca(d, bases, [f'_shiny_{nom}', f'_{nom}_shiny']))
    if capas: m['capas'] = capas; n += 1
    if any(shiny): m['capasShiny'] = shiny
compacto = '\n' not in txt.strip()
open(P, 'w', encoding='utf8', newline='').write(json.dumps(idx, ensure_ascii=False, **({'separators': (',', ':')} if compacto else {'indent': 2})) + ('\n' if txt.endswith('\n') else ''))
print(len(idx['models']), 'modelos:', n, 'con capas que brillan,', na, 'con la animación de otro nombre,', nt, 'con la textura de su especie')
