# Cuánto gasta la app de verdad, en un escritorio aparte:  python pruebas/gasto.py <exe> [segundos]
#  Procesador en % de un núcleo, tarjeta en % y memoria; animando, parada y en segundo plano. Sin nada más en marcha.
import ctypes as C, ctypes.wintypes as W, glob, json, os, shutil, subprocess, sys, tempfile, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from aparte import Escritorio, hasta, k, u
exe, seg = os.path.abspath(sys.argv[1]), float((sys.argv + ['6'])[2])
k.GetProcessTimes.argtypes = [W.HANDLE] + [C.POINTER(W.FILETIME)] * 4
def cpu(h):
    t = [W.FILETIME() for _ in range(4)]; k.GetProcessTimes(h, *map(C.byref, t)); return sum((x.dwHighDateTime << 32 | x.dwLowDateTime) for x in t[2:]) / 1e7
def contadores(pid, n):
    s = ("$ErrorActionPreference='SilentlyContinue'; $i=(New-Object Diagnostics.PerformanceCounterCategory('GPU Engine')).GetInstanceNames()|?{$_ -like 'pid_%d_*'}; $c=$i|%%{New-Object Diagnostics.PerformanceCounter('GPU Engine','Utilization Percentage',$_,$true)}; $c|%%{[void]$_.NextValue()}; Start-Sleep -Milliseconds %d; $g=($c|%%{$_.NextValue()}|Measure-Object -Sum).Sum;"
         "$m=(New-Object Diagnostics.PerformanceCounterCategory('GPU Process Memory')).GetInstanceNames()|?{$_ -like 'pid_%d_*'}|%%{(New-Object Diagnostics.PerformanceCounter('GPU Process Memory','Dedicated Usage',$_,$true)).NextValue()}|Measure-Object -Sum; $p=Get-Process -Id %d; \"$([math]::Round($g,1));$([math]::Round($m.Sum/1MB));$([math]::Round($p.PrivateMemorySize64/1MB));$([math]::Round($p.WorkingSet64/1MB))\"") % (pid, int(n * 1000), pid, pid)
    return subprocess.run(['powershell', '-NoProfile', '-Command', s], capture_output=True, text=True).stdout.strip().replace(',', '.').split(';')
d = tempfile.mkdtemp(prefix='gasto '); e = Escritorio('fotos_gasto'); t0 = time.time()
pi = e.abre(f'"{exe}"', {'COBBLEMON_FOTOS_DATOS': d, 'ESTUDIO_CUENTA': d + '\\pasadas.txt'}); h = hasta(lambda: e.ventana(pi.pid), 20); abre = time.time() - t0
hasta(lambda: len(glob.glob(glob.escape(d) + '/iconos-*/*.png')) >= 15, 15); time.sleep(3)
def pasadas():   # (si la app lo apunta)
    try: return int(open(d + '/pasadas.txt').read())
    except Exception: return None
def mide(que):
    a, t, n = cpu(pi.p), time.time(), pasadas(); g = contadores(pi.pid, seg); dt = time.time() - t; m = pasadas()
    print(f'{que:22} procesador {100 * (cpu(pi.p) - a) / dt:6.1f} %  tarjeta {g[0]:>5} %  memoria de la tarjeta {g[1]:>5} MB  memoria {g[2]:>5} MB (en uso {g[3]})' + (f'  {(m - n) / dt:.0f} dibujos/s' if n is not None and m is not None else ''), flush=True)
def foco(si): u.PostMessageW(h, 0x86, int(si), 0); u.PostMessageW(h, 7 if si else 8, 0, 0); time.sleep(1)
tecla = lambda v: [u.PostMessageW(h, m, v, 1) for m in (0x100, 0x101)]
try:
    foco(True); print(f'ventana en {abre:.2f} s'); mide('animando')
    foco(False); mide('animando, sin foco')
    foco(True); tecla(0x20); time.sleep(2); mide('parada')
    u.ShowWindowAsync(h, 6); time.sleep(1.5); mide('minimizada')
finally:
    k.TerminateProcess(pi.p, 1); time.sleep(.5); shutil.rmtree(d, ignore_errors=True)
