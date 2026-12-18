# Apunta en src/assets-index.json la postura que usa el juego para cada modelo ("poses"): qué animaciones suenan de pie y
# en combate, y qué partes se esconden o se giran en cada una (las alas abiertas de Pidgey cuando está posado).
# Solo nombres: del juego no se copia ni una animación ni un modelo.
# Uso: python tools/posturas-indice.py <clon de cobblemon-assets> <jar de Cobblemon>
import collections, json, os, re, sys, zipfile
R = sys.argv[1].rstrip('/\\') + '/'; z = zipfile.ZipFile(sys.argv[2])
P = os.path.join(os.path.dirname(__file__), '../src/assets-index.json')
txt = open(P, encoding='utf8').read(); idx = json.loads(txt)
def lee(n):
    try: return json.loads(z.read(n).decode('utf-8-sig'))
    except Exception: return None
ns = sorted(n for n in z.namelist() if n.endswith('.json'))
posers = {os.path.basename(n)[:-5]: d for n in ns if '/pokemon/posers/' in n and (d := lee(n))}
de = {}; especie = {}   # modelo -> poser; especie -> su poser
for n in ns:
    if '/pokemon/resolvers/' not in n or not (d := lee(n)): continue
    base = {}
    for v in d.get('variations') or []:
        if not v.get('aspects') and v.get('poser'): base = v; especie.setdefault(d.get('species', '').split(':')[-1], v['poser'].split(':')[-1])
        m = (v.get('model') or '').split(':')[-1].replace('.geo', ''); q = (v.get('poser') or base.get('poser') or '').split(':')[-1]
        if m and q: de.setdefault(m, q)
def clips(v): return [m.groups() for a in v.get('animations') or [] if isinstance(a, str) and (m := re.match(r"\s*q\.bedrock\(\s*'([^']+)'\s*,\s*'([^']+)'", a))]
def anims(m):
    f = R + (m.get('anim') or m['geo'].replace('.geo.json', '.animation.json'))
    try: return list(json.load(open(f, encoding='utf-8-sig'))['animations'])
    except Exception: return []
def tiene(hay, g, c):   # el clip del juego, o el que se llame igual con otro prefijo (el repo tiene model.ground_idle, absol.idle_ground…)
    n = f'animation.{g}.{c}'
    if n in hay: return n
    igual = [h for h in hay if h.count('.') >= 2 and h.split('.', 2)[2] == c]
    return igual[0] if len(igual) == 1 else None
cuenta = collections.Counter()
# partes que el repo deja sueltas en reposo y el juego recoge: salen solo cuando una animación las mueve
SOBRAN = {'bulbasaur_male': ['vines'], 'bulbasaur_female': ['vines']}
for m in idx['models']:
    m.pop('poses', None); e = re.search(r'/\d+_([^/]+)/', m['geo']); e = e[1] if e else ''
    q = de.get(m['name']) or (m['name'] if m['name'] in posers else None) or especie.get(e) or (e if e in posers else None); d = posers.get(q)
    if not d: cuenta['sin poser'] += 1; continue
    try: huesos = {b['name'] for b in json.load(open(R + m['geo'], encoding='utf-8-sig'))['minecraft:geometry'][0]['bones']}
    except Exception: cuenta['sin modelo'] += 1; continue
    hay = anims(m); out = {}
    poses = d.get('poses') or {}; cambia = any(t.get('isVisible') is False for p in poses.values() for t in p.get('transformedParts') or [])
    def apuro(kv):   # de las varias posturas de pie (montado, en la arena, en el agua…), la de andar por casa
        k, v = kv; si = re.findall(r'(?<![!\w.])q\.\w+', str(v.get('condition') or '')); cs = [c for _, c in clips(v)]
        return (bool(re.search(r'ride|mount|jump|run', k)), sum(x != 'q.has_entity' for x in si), not any(re.search(r'ground_idle|battle_idle', c) for c in cs))
    def de_pie(lucha): return min(((k, v) for k, v in poses.items() if 'STAND' in (v.get('poseTypes') or []) and bool(v.get('isBattle')) == lucha), key=apuro, default=(None,))[0]
    elegidas = {de_pie(False): 'standing', de_pie(True): 'battle'}
    for k, v in poses.items():
        partes = {t['part']: t for t in v.get('transformedParts') or [] if t.get('part') in huesos}
        ocultos = sorted(n for n, t in partes.items() if t.get('isVisible') is False); giros = {n: t['rotation'] for n, t in partes.items() if t.get('rotation') and any(t['rotation'])}
        cs = [x for c in clips(v) if (x := tiene(hay, *c))]; nom = elegidas.get(k)
        if not (cs or ocultos or giros) or (not nom and not (cs and cambia)): continue   # (las demás posturas, solo si hay partes que cambian)
        out[nom or k] = {k2: x for k2, x in (('clips', [c.replace('animation.', '', 1) for c in cs]), ('ocultos', ocultos), ('giros', giros)) if x}
    if m['name'] in SOBRAN: out.setdefault('standing', {})['sobran'] = SOBRAN[m['name']]
    if out: m['poses'] = out
    s = out.get('standing', {}); cuenta['de pie como en el juego' if s.get('clips') else 'sin clip de pie en el repo'] += 1
    if any(p.get('ocultos') for p in out.values()): cuenta['esconden partes'] += 1
    if any(p.get('giros') for p in out.values()): cuenta['giran partes'] += 1
compacto = '\n' not in txt.strip()
open(P, 'w', encoding='utf8', newline='').write(json.dumps(idx, ensure_ascii=False, **({'separators': (',', ':')} if compacto else {'indent': 2})) + ('\n' if txt.endswith('\n') else ''))
print(dict(cuenta))
