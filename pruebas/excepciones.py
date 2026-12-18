# De lo que no vale: ¿cambia la app actual contra sí misma al mover el Pokémon una milésima? Entonces es empate de caras, no error nuestro.
import json, subprocess, os, sys
EXE = os.path.abspath('target/rapido/foto.exe'); quedan = {}
for t in ('modelos', 'skins'):
    inf = {j['id']: j for j in json.load(open(f'salida/{t}.informe.json', encoding='utf8')) if not j['vale']}; suyo = {}
    for n in range(3):
        subprocess.run([EXE, 'compara', f'salida/ref2/{t}/{n}', f'salida/ref/{t}', 'salida/x.json'], stdout=subprocess.DEVNULL)
        for j in json.load(open('salida/x.json', encoding='utf8')): s = suyo.setdefault(j['id'], [0, 0, 0]); s[0] = max(s[0], j['mancha']); s[1] = max(s[1], j['media']); s[2] = max(s[2], j['parte'])
    empate = {i for i, j in inf.items() if suyo.get(i, [0])[0] > 12 and j['mancha'] <= 2.5 * suyo[i][0]}
    quedan[t] = [(j['mancha'], i, round(j['media'], 2), suyo.get(i, [0])[0]) for i, j in inf.items() if i not in empate]
    print(f"{t}: no valen {len(inf)}; la actual tampoco coincide consigo misma en {len(empate)}; por explicar {len(quedan[t])}")
    for x in sorted(quedan[t], reverse=True)[:40]: print('  ', x)
json.dump(quedan, open('salida/quedan.json', 'w', encoding='utf8'))
