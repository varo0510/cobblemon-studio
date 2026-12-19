# Abre la app de verdad en un escritorio de Windows aparte: ni se ve ni quita el foco a quien use el equipo.
#   python pruebas/aparte.py <exe> [veces]      dice si se quedó parada; los datos van a una carpeta temporal
import ctypes as C, ctypes.wintypes as W, glob, os, random, shutil, subprocess, sys, tempfile, time
u, k = C.WinDLL('user32', use_last_error=True), C.WinDLL('kernel32', use_last_error=True)
u.CreateDesktopW.restype = W.HANDLE; u.CreateDesktopW.argtypes = [W.LPCWSTR, W.LPCWSTR, C.c_void_p, W.DWORD, W.DWORD, C.c_void_p]
u.EnumDesktopWindows.argtypes = [W.HANDLE, C.c_void_p, W.LPARAM]; u.PostMessageW.argtypes = [W.HWND, W.UINT, W.WPARAM, W.LPARAM]
u.CloseDesktop.argtypes = [W.HANDLE]; k.WaitForSingleObject.argtypes = [W.HANDLE, W.DWORD]; k.TerminateProcess.argtypes = [W.HANDLE, W.UINT]
class SI(C.Structure):
    _fields_ = [('cb', W.DWORD), ('r', W.LPWSTR), ('desk', W.LPWSTR), ('title', W.LPWSTR)] + [(f'd{i}', W.DWORD) for i in range(8)] + [('show', W.WORD), ('r2', W.WORD), ('r3', C.c_void_p), ('i', W.HANDLE), ('o', W.HANDLE), ('e', W.HANDLE)]
class PI(C.Structure): _fields_ = [('p', W.HANDLE), ('t', W.HANDLE), ('pid', W.DWORD), ('tid', W.DWORD)]
class Escritorio:
    def __init__(s, nombre='fotos_pruebas'):
        s.n = nombre; s.h = u.CreateDesktopW(nombre, None, None, 0, 0x10000000, None)
        if not s.h: raise C.WinError(C.get_last_error())
    def abre(s, orden, entorno=None):
        si, pi = SI(), PI(); si.cb = C.sizeof(SI); si.desk = s.n
        env = C.create_unicode_buffer('\0'.join(f'{a}={b}' for a, b in {**os.environ, **(entorno or {})}.items()) + '\0\0')
        if not k.CreateProcessW(None, C.create_unicode_buffer(orden), None, None, False, 0x400, env, None, C.byref(si), C.byref(pi)): raise C.WinError(C.get_last_error())
        return pi
    def ventana(s, pid, ancho=300):
        out = []
        def cada(h, _):
            p, r = W.DWORD(), W.RECT(); u.GetWindowThreadProcessId(h, C.byref(p)); u.GetWindowRect(h, C.byref(r))
            if p.value == pid and u.IsWindowVisible(h) and r.right - r.left > ancho: out.append(h)
            return True
        f = C.WINFUNCTYPE(C.c_bool, W.HWND, W.LPARAM)(cada); u.EnumDesktopWindows(s.h, f, 0)
        return out[0] if out else None
    def cierra(s, pi, h=None, espera=8000):
        if h: u.PostMessageW(h, 0x10, 0, 0)
        if k.WaitForSingleObject(pi.p, espera if h else 0): k.TerminateProcess(pi.p, 1); k.WaitForSingleObject(pi.p, 5000); return False
        return True
def hasta(f, s):
    t = time.time()
    while time.time() - t < s:
        if (r := f()): return r
        time.sleep(0.03)
    return None
if __name__ == '__main__':
    exe, veces = os.path.abspath(sys.argv[1]), int((sys.argv + ['1'])[2]); e = Escritorio(); paradas = 0; ts = []
    for v in range(veces):
        d = tempfile.mkdtemp(prefix='fotos ñ '); t = time.time()
        pi = e.abre(f'"{exe}"', {'COBBLEMON_FOTOS_DATOS': d, 'REG': os.environ.get('REG', d + '\\reg.log')})
        h = hasta(lambda: e.ventana(pi.pid), 20); ok = hasta(lambda: len(glob.glob(glob.escape(d) + '/iconos-*/*.png')) >= 15, 12)
        ts.append(time.time() - t)
        for _ in range(60 if ok else 0):   # cambiarla de tamaño mientras se hacen iconos y miniaturas
            u.SetWindowPos(h, None, 0, 0, random.randint(970, 1500), random.randint(640, 950), 0x16); time.sleep(0.02)
        if not ok: paradas += 1; time.sleep(4); n = glob.glob(glob.escape(d) + '/iconos-*/*.png'); print(v + 1, 'PARADA', os.listdir(d), len(n), 'iconos', [os.path.basename(x)[-30:-4] for x in n], flush=True)
        if not e.cierra(pi, h): print(v + 1, 'no se cerró sola')
        reg = os.path.join(d, 'registro.txt')
        if os.path.exists(reg): paradas += bool(ok); print(open(reg, encoding='utf8').read())
        shutil.rmtree(d, ignore_errors=True)
    print(f'{veces} aperturas, {paradas} paradas; listas en {min(ts):.1f}-{max(ts):.1f} s')
