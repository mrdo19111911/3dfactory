# Đo app trên cửa sổ THẬT ngoài màn hình (không lộ, không giành tiêu điểm).
# Dùng: python do.py <tên> <exe> [kb.txt|-] [giây_tối_đa] [KEY=VAL ...]
# Ghi log_<tên>.txt (mỗi dòng stderr kèm [giây từ lúc mở]) + mau_<tên>.tsv (mỗi giây: t, CPU% một lõi, RAM MB).
# Hết giờ mà app chưa tự thoát → tắt đúng PID do script này mở.
import ctypes, ctypes.wintypes as W, os, subprocess, sys, threading, time
GOC = r'D:\single-person-v4\xuong'
V = os.path.dirname(os.path.abspath(__file__))
ten, exe = sys.argv[1], sys.argv[2]
kb = sys.argv[3] if len(sys.argv) > 3 else '-'
han = float(sys.argv[4]) if len(sys.argv) > 4 else 60
e = dict(os.environ, XUONG_XEM_NGOAI_MAN_HINH='1', XUONG_DO_KHUNG='1', XUONG_HOP_TEP=f'{V}\\ra\\{ten}.glb')
for k in ('WGPU_BACKEND', 'XUONG_XEM_AN_CUA_SO', 'XUONG_KICH_BAN', 'XUONG_XEM_THOAT_SAU'):
    e.pop(k, None)
if kb != '-':
    e['XUONG_KICH_BAN'] = f'{V}\\{kb}'
    e['XUONG_XEM_THOAT_SAU'] = str(int(han))
for kv in sys.argv[5:]:
    k, v = kv.split('=', 1); e[k] = v
os.makedirs(f'{V}\\ra', exist_ok=True)
t0 = time.time()
p = subprocess.Popen([exe]+(['--mo',os.environ['PROJ']] if os.environ.get('PROJ') else []), env=e, cwd=GOC, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
log = open(f'{V}\\log_{ten}.txt', 'w', encoding='utf8')
def doc():
    for d in p.stdout:
        log.write(f'[{time.time()-t0:7.2f}] {d.decode("utf8", "replace").rstrip()}\n'); log.flush()
threading.Thread(target=doc, daemon=True).start()
gpu = ['', '', '']
smi = subprocess.Popen(['nvidia-smi', '--query-gpu=utilization.gpu,clocks.gr,pstate', '--format=csv,noheader,nounits', '-l', '1'], stdout=subprocess.PIPE, text=True)
def doc_gpu():
    for d in smi.stdout:
        gpu[:] = [x.strip() for x in d.split(',')]
threading.Thread(target=doc_gpu, daemon=True).start()

class PMC(ctypes.Structure):
    _fields_ = [('cb', W.DWORD), ('PageFaultCount', W.DWORD)] + [(n, ctypes.c_size_t) for n in
               ('Peak', 'WorkingSetSize', 'a', 'b', 'c', 'd', 'Pagefile', 'PeakPagefile')]
k32 = ctypes.windll.kernel32
h = int(p._handle)
def mau():
    c, x, kn, us = W.FILETIME(), W.FILETIME(), W.FILETIME(), W.FILETIME()
    k32.GetProcessTimes(h, ctypes.byref(c), ctypes.byref(x), ctypes.byref(kn), ctypes.byref(us))
    f = lambda t: (t.dwHighDateTime << 32 | t.dwLowDateTime) / 1e7
    m = PMC(); m.cb = ctypes.sizeof(PMC)
    k32.K32GetProcessMemoryInfo(h, ctypes.byref(m), m.cb)
    return f(kn) + f(us), m.WorkingSetSize / 2**20, m.Pagefile / 2**20, m.Peak / 2**20
def ca_may():
    i, kn, us = W.FILETIME(), W.FILETIME(), W.FILETIME()
    k32.GetSystemTimes(ctypes.byref(i), ctypes.byref(kn), ctypes.byref(us))
    f = lambda t: (t.dwHighDateTime << 32 | t.dwLowDateTime) / 1e7
    return f(kn) + f(us) - f(i)
tsv = open(f'{V}\\mau_{ten}.tsv', 'w')
tsv.write('t\tcpu_pct_1loi\tws_mb\tprivate_mb\tdinh_ws_mb\tcpu_chuong_trinh_khac_so_loi\tgpu_pct\tgpu_mhz\tgpu_p\n')
cu = (time.time(), 0.0, ca_may())
while p.poll() is None and time.time() - t0 < han + 5:
    time.sleep(1)
    if p.poll() is not None:
        break
    cpu, ws, pv, dinh = mau(); now = time.time(); cm = ca_may()
    tsv.write(f'{now-t0:.1f}\t{100*(cpu-cu[1])/(now-cu[0]):.1f}\t{ws:.0f}\t{pv:.0f}\t{dinh:.0f}\t{(cm-cu[2]-cpu+cu[1])/(now-cu[0]):.1f}\t{gpu[0]}\t{gpu[1]}\t{gpu[2]}\n'); tsv.flush()
    cu = (now, cpu, cm)
if p.poll() is None:
    p.kill(); rc = 'GIET'
else:
    rc = p.returncode
smi.kill()
time.sleep(0.5)
print(ten, 'pid', p.pid, 'rc', rc, f'{time.time()-t0:.1f}s')
