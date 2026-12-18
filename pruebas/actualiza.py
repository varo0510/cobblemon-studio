# Una actualización entera, de la 1.0.0 a la 9.9.9, sin publicar nada ni tocar la instalación de verdad: otro nombre, una clave de
# usar y tirar, un servidor en este equipo y un escritorio de Windows aparte. Todo se quita al acabar.
#   python pruebas/actualiza.py <makensis.exe> <carpeta con @tauri-apps/cli>
import base64, glob, http.server, json, os, re, shutil, subprocess, sys, tempfile, threading, time, winreg
sys.path.insert(0, os.path.dirname(__file__))
from aparte import Escritorio, hasta
RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), '..')); NSIS, CLI = sys.argv[1], sys.argv[2]
N, PUERTO = 'Cobblemon Studio Prueba', 47811
T = os.path.join(RAIZ, 'salida', 'actualiza'); shutil.rmtree(T, ignore_errors=True); os.makedirs(T + '/web')
DONDE = os.path.join(T, 'instalada ñ'); DATOS = tempfile.mkdtemp(prefix='fotos act '); CLAVE = r'Software\Microsoft\Windows\CurrentVersion\Uninstall' + '\\' + N
def manda(*a, **k):
    r = subprocess.run(a, capture_output=True, text=True, encoding='utf8', errors='replace', **k)
    if r.returncode: sys.exit(f'{a[0]} falla ({r.returncode}): {r.stdout[-1500:]}{r.stderr[-1500:]}')
    return r.stdout
tauri = lambda *a: manda('node', CLI + '/node_modules/@tauri-apps/cli/tauri.js', 'signer', *a, env={**os.environ, 'CI': 'true'})
tauri('generate', '-w', T + '/clave', '-p', '', '-f')
toml = os.path.join(RAIZ, 'Cargo.toml'); bueno = open(toml, encoding='utf8').read(); lock = open(RAIZ + '/Cargo.lock', encoding='utf8').read()
env = {**os.environ, 'ESTUDIO_FICHA': f'http://127.0.0.1:{PUERTO}/latest.json', 'ESTUDIO_CLAVE': open(T + '/clave.pub').read().strip()}
try:
    for v in ('1.0.0', '9.9.9'):
        open(toml, 'w', encoding='utf8', newline='\n').write(re.sub(r'(\[workspace.package\]\nversion = )"[^"]+"', rf'\1"{v}"', bueno))
        manda('cargo', 'build', '--profile', 'rapido', '-p', 'app', cwd=RAIZ, env=env)
        shutil.copy(RAIZ + '/target/rapido/cobblemon-studio.exe', f'{T}/{v}.exe')
        manda(NSIS, '/INPUTCHARSET', 'UTF8', '/V2', f'/DVERSION={v}', f'/DNOMBRE={N}', f'/DEXE={T}\\{v}.exe', f'/DSALIDA={T}\\web\\{v}.exe', RAIZ + '/instalador/instalador.nsi')
finally:
    open(toml, 'w', encoding='utf8', newline='\n').write(bueno); open(RAIZ + '/Cargo.lock', 'w', encoding='utf8', newline='\n').write(lock)
tauri('sign', '-f', T + '/clave', '-p', '', T + '/web/9.9.9.exe')
firma = open(T + '/web/9.9.9.exe.sig').read().strip()
def publica(f): json.dump({'version': '9.9.9', 'platforms': {'windows-x86_64': {'signature': f, 'url': f'http://127.0.0.1:{PUERTO}/9.9.9.exe'}}}, open(T + '/web/latest.json', 'w'))
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s, *a): super().__init__(*a, directory=T + '/web')
    def log_message(s, *a): pass
s = http.server.ThreadingHTTPServer(('127.0.0.1', PUERTO), H); threading.Thread(target=s.serve_forever, daemon=True).start()
def version():
    try: return winreg.QueryValueEx(winreg.OpenKey(winreg.HKEY_CURRENT_USER, CLAVE), 'DisplayVersion')[0]
    except OSError: return None
e, exe = Escritorio(), DONDE + '\\cobblemon-studio.exe'; igual = lambda v: os.path.exists(exe) and open(exe, 'rb').read() == open(f'{T}/{v}.exe', 'rb').read()
def vale(que, si):
    print('  bien ' if si else '  MAL  ', que, flush=True); fallos.append(que) if not si else None
fallos, entorno = [], {'COBBLEMON_FOTOS_DATOS': DATOS}
def corre(orden): pi = e.abre(orden, entorno); e.cierra(pi, 1, 60000)
def sesion(espera):   # abre la app instalada, espera a algo y la cierra como quien pulsa la ×
    pi = e.abre(f'"{exe}"', entorno); h = hasta(lambda: e.ventana(pi.pid), 20); r = hasta(espera, 25); return pi, h, r
try:
    corre(f'"{T}\\web\\1.0.0.exe" /S /UPDATE /D={DONDE}')
    vale('se instala donde se le dice', igual('1.0.0') and version() == '1.0.0')
    bajada = lambda: glob.glob(DATOS + '/actualizacion/*9.9.9*.exe')
    print('una versión firmada con otra clave:'); publica(base64.b64encode(b'untrusted comment: x\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: t\ny/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg==').decode())
    pi, h, r = sesion(lambda: glob.glob(DATOS + '/iconos-*/*.png')); time.sleep(2); e.cierra(pi, h); time.sleep(2)
    vale('no se instala', not bajada() and igual('1.0.0'))
    print('la buena:'); publica(firma)
    pi, h, r = sesion(bajada); vale('se baja sola', bool(r)); vale('la app se cierra bien', e.cierra(pi, h))
    vale('al cerrar, se actualiza en la misma carpeta', bool(hasta(lambda: version() == '9.9.9' and igual('9.9.9'), 30)))
    print('volver a instalar con la app abierta y reabrir:')
    pi, h, r = sesion(lambda: True); ins = e.abre(f'"{T}\\web\\1.0.0.exe" /S /UPDATE /R', entorno); time.sleep(1.5)
    vale('espera a que se cierre', igual('9.9.9')); e.cierra(pi, h); vale('y entonces la cambia', bool(hasta(lambda: igual('1.0.0') and version() == '1.0.0', 30)))
    otra = lambda: [l for l in subprocess.run(['powershell', '-NoProfile', '-Command', f"Get-CimInstance Win32_Process -Filter \"Name='cobblemon-studio.exe'\" | Where-Object ExecutablePath -eq '{exe}' | ForEach-Object ProcessId"], capture_output=True, text=True).stdout.split()]
    v = hasta(otra, 30); vale('y la vuelve a abrir', bool(v))
    if v: h = hasta(lambda: e.ventana(int(v[0])), 20); import ctypes; ctypes.windll.user32.PostMessageW(h, 0x10, 0, 0); hasta(lambda: not otra(), 15)
    hasta(lambda: version() == '9.9.9', 30)   # (al cerrarse se ha vuelto a poner al día)
finally:
    if os.path.exists(DONDE + '\\uninstall.exe'):
        e.cierra(e.abre(f'"{DONDE}\\uninstall.exe" /S _?={DONDE}', entorno), 1, 60000)
        vale('se desinstala', not os.path.exists(exe) and version() is None and not os.path.exists(os.path.expandvars(f'%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\{N}.lnk')))
        vale('sin tocar las escenas', os.path.isdir(DATOS + '/escenas') or not fallos)
    s.shutdown(); shutil.rmtree(DATOS, ignore_errors=True)
print('TODO PASA' if not fallos else f'FALLAN {len(fallos)}'); sys.exit(bool(fallos))
