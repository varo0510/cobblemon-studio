# Huesos y partículas de la app actual contra los nuestros:  python pruebas/numeros.py <tanda/id>…
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
CLON = os.environ.get('COBBLEMON_ASSETS', '../cobblemon-assets'); EXE = os.path.abspath('target/rapido/foto.exe')
red = lambda v: [None if x is None else round(x, 2) for x in v]
def uno(x):
    i, t = x; tanda, id = t.split('/'); lista = f'salida/ref/{tanda}.json'; n = f'salida/n{i}.json'
    subprocess.run(['node', '--experimental-websocket', '--no-warnings', 'pruebas/numeros.mjs', 'D:/dev/cobblemon-studio', CLON, lista, id, n], stdout=subprocess.DEVNULL)
    r = subprocess.run([EXE, '--clon', CLON, 'datos', lista, id], capture_output=True, text=True, encoding='utf8')
    if r.returncode: return f'{id}: {r.stderr}'
    a = json.load(open(n, encoding='utf8')); b = json.loads(r.stdout)
    d = sorted(((max(abs(x - y) for x, y in zip(v, b['huesos'].get(k, [9e9] * 16))), k) for k, v in a['huesos'].items()), reverse=True)
    s = f"{id}\n  huesos {len(a['huesos'])} / {len(b['huesos'])}, distintos {sum(x[0] > 1e-3 for x in d)}: {[(round(x, 3), k) for x, k in d[:4]]}\n  clips iguales: {a['clips'] == b['clips']} {a['clips'][:3]} {b['clips'][:3]}\n  partículas {len(a['particulas'])} / {len(b['particulas'])}"
    for i, (x, y) in enumerate(zip(a['cubos'], b['cubos'])):
        n = max(max(abs((u or 0) - (v or 0)) for u, v in zip(p, q)) for p, q in zip(x['n'], y['n'])); p = max(abs(u - v) for u, v in zip(x['p'], y['p']))
        if n > 1e-3 or p > 1e-3 or x['ve'] != y['ve'] or x['plano'] != y['plano']: s += f"\n    cubo {i}: sitio {p:.3g}, caras {n:.3g}, se ve {x['ve']}/{y['ve']}, sin sombra {x['plano']}/{y['plano']}, det {x['det']:.3g} {[red(v) for v in x['n']][:2]} {[red(v) for v in y['n']][:2]}"
    return s + ''.join(f'\n    {red(x)} {red(y)}' for x, y in list(zip(a['particulas'], b['particulas']))[:3])
with ThreadPoolExecutor(5) as p: print('\n'.join(p.map(uno, enumerate(sys.argv[1:]))))
