# Apunta en src/assets-index.json lo que no se puede adivinar por el nombre del modelo:
#  · "tex"/"texs"+"fps"/"texShiny": su textura (o la serie, si es animada) y la shiny
#  · "capas": lo que el juego pinta encima (alas, cristales, ojos, llamas): [{t: [fotogramas], s: [los shiny], fps, e: brilla, tr: translúcida, c: solo por delante}]
#  · "anim": su animación, si no se llama como él (floatzel_male y floatzel_female comparten floatzel.animation.json)
# Sale de los resolvers de Cobblemon; si no hablan de ese modelo, de los nombres de los archivos (x_emissive.png, x_flame1.png…).
# Uso: python tools/capas-indice.py <clon de cobblemon-assets> <jar de Cobblemon>     (y después, posturas-indice.py)
import collections, json, os, re, sys, zipfile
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

# ---- lo que dice el juego: por cada modelo, la variación que lo nombra y todas las que se le suman
z = zipfile.ZipFile(sys.argv[2]); porEspecie = collections.defaultdict(list); variantes = {}
for f in sorted(x for x in z.namelist() if '/pokemon/resolvers/' in x and x.endswith('.json')):
    try: r = json.loads(z.read(f).decode('utf-8-sig'))
    except Exception: continue
    porEspecie[r['species'].split(':')[-1]].append((r.get('order', 0), f, r.get('variations') or []))
corto = lambda x: x.split(':')[-1]
for esp, rs in porEspecie.items():
    porEspecie[esp] = vs = [v for _, _, l in sorted(rs, key=lambda q: q[:2]) for v in l]
    for v in vs:
        asp = set(v.get('aspects') or []) - {'shiny'}; m = corto(v.get('model') or '').replace('.geo', '')
        if m and (m not in variantes or len(asp) < len(variantes[m][1])): variantes[m] = (esp, asp)
def junta(esp, asp):   # como el juego: lo último que nombra cada cosa manda, y las capas van por nombre
    tex, capas = None, {}
    for v in porEspecie[esp]:
        if not set(v.get('aspects') or []) <= asp: continue
        tex = v.get('texture') or tex
        for i, l in enumerate(v.get('layers') or []): capas[l.get('name') or f'capa{i}'] = l
    return tex, {k: l for k, l in capas.items() if l.get('texture') and l.get('enabled') is not False}
def velada(t):   # ¿tiene zonas a medias que el juego pintaría enteras?
    from PIL import Image
    return bool(t) and sum(Image.open(R + t).convert('RGBA').getchannel('A').histogram()[26:128]) > 50
def serie(t): return ([corto(f) for f in t['frames']], t.get('fps', 1)) if isinstance(t, dict) else ([corto(t)], 0)
n = na = nt = nj = 0; faltan = collections.Counter(); cambian = []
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
    for k in ('texs', 'fps', 'texShiny', 'corte'): m.pop(k, None)
    sitios = [d for d in (dg, arriba) if d] + sorted({dg + '/' + x for x in lista(dg) if '.' not in x and os.path.isdir(R + dg + '/' + x)})
    def del_repo(t):   # las rutas del juego, en el repo: el mismo nombre de archivo, cerca del modelo
        if not t: return None, 0
        fs, fps = serie(t); out = [next((f'{d}/{os.path.basename(f)}' for d in sitios if os.path.basename(f) in lista(d)), None) for f in fs]
        for f, o in zip(fs, out):
            if not o: faltan[os.path.basename(f)] += 1
        return (out, fps) if all(out) else (None, 0)
    capas = []; usados = set()
    if ng in variantes:
        esp, asp = variantes[ng]; (t, cs), (ts, css) = junta(esp, asp), junta(esp, asp | {'shiny'}); nj += 1
        fs, fps = del_repo(t)
        if fs:
            if fs[0] != m.get('tex'): cambian.append(f"{m['name']}: {os.path.basename(m.get('tex') or '-')} -> {os.path.basename(fs[0])}")
            m['tex'] = fs[0]
            if len(fs) > 1: m['texs'] = fs; m['fps'] = fps
        fs, _ = del_repo(ts) if ts != t else (None, 0)
        if fs: m['texShiny'] = fs
        for k, l in cs.items():
            fs, fps = del_repo(l['texture'])
            if not fs and str(l.get('translucent')).lower() == 'true' and not l.get('emissive') and velada(m.get('tex')):   # (la burbuja de Araquanid: el repo la trae a medias en la propia textura)
                m['corte'] = 0.5; capas.append({'t': [m['tex']], **({'s': m['texShiny']} if m.get('texShiny') else {}), 'tr': 1, **({'c': 1} if l.get('translucent_cull') else {})})
            if not fs: continue
            c = {'t': fs}; sh = css.get(k); ss = del_repo(sh['texture'])[0] if sh and sh['texture'] != l['texture'] else None
            if ss: c['s'] = ss
            if len(fs) > 1: c['fps'] = fps
            for a, b in (('e', 'emissive'), ('tr', 'translucent'), ('c', 'translucent_cull')):
                if str(l.get(b)).lower() == 'true': c[a] = 1
            capas.append(c)
        usados = {os.path.basename(f) for v in porEspecie[esp] for t in [v.get('texture')] + [l.get('texture') for l in v.get('layers') or []] if t for f in serie(t)[0]}
    if m.get('tex'):   # y las que brillan por su nombre, si el juego no las conoce
        d, b = os.path.split(m['tex']); b = b[:-4]; bases = [b] + ([re.sub(r'_?1$', '', b)] if re.search(r'1$', b) else [])
        for nom in ('emissive', 'emissives', 'flame'):
            c = busca(d, bases, ['_' + nom])
            if not c or any(os.path.basename(x) in usados for x in c) or any(x['t'] == c for x in capas): continue
            c = {'t': c, 'e': 1, 'tr': 1, **({'fps': 8} if len(c) > 1 else {})}; ss = busca(d, bases, [f'_shiny_{nom}', f'_{nom}_shiny'])
            if ss: c['s'] = ss
            capas.append(c)
    if capas: m['capas'] = capas; n += 1
compacto = '\n' not in txt.strip()
open(P, 'w', encoding='utf8', newline='').write(json.dumps(idx, ensure_ascii=False, **({'separators': (',', ':')} if compacto else {'indent': 2})) + ('\n' if txt.endswith('\n') else ''))
print(len(idx['models']), 'modelos:', nj, 'que el juego conoce,', n, 'con capas,', na, 'con la animación de otro nombre,', nt, 'con la textura de su especie')
print('texturas que el juego cambia:', cambian); print('del juego que no están en el repo:', len(faltan), list(faltan)[:60])
