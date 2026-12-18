# Apunta en src/assets-index.json las capas que BRILLAN de cada modelo (ojos, llamas): {"capas": [[fotogramas…]…], "capasShiny": […]}.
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
n = 0
for m in idx['models']:
    m.pop('capas', None); m.pop('capasShiny', None)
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
print(n, 'modelos con capas que brillan de', len(idx['models']))
