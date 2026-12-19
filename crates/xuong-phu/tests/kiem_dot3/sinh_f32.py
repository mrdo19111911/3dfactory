"""Agent kiểm độc lập DA-2.2..2.7: chạy bản Python bo_xuong với đầu vào ÉP f32 (đỉnh, nghi, dai) — đúng cái mà
`NhanVat` của Rust lưu — để tách "sai số do f32" khỏi "lỗi thuật toán". Ghi f32chain.npz (cạnh file này).
Chạy (từ D:\\single-person-v4): PYTHONIOENCODING=utf-8 python xuong/crates/xuong-phu/tests/kiem_dot3/sinh_f32.py
"""
import os, sys, time
from pathlib import Path
import numpy as np
os.environ['SP4_GOC'] = r'D:\single-person-v4'
os.environ['OPENBLAS_NUM_THREADS'] = '1'
sys.path.insert(0, r'D:/single-person-v4'); sys.path.insert(0, r'D:/single-person-v4/xuong/vang_py')
import sinh_da_phu as S
from bo_xuong import phu
from bo_xuong._phu_da import da_bo_ba
from bo_xuong.kieu import NhanVatKhung, BoKhung

OUT = Path(__file__).resolve().parent
nv = S.antonia()
k = nv.khung
f32 = lambda a: np.asarray(a, np.float64).astype(np.float32).astype(np.float64)
k2 = BoKhung(list(k.ten), k.cha.copy(), f32(k.nghi), f32(k.dai), list(k.lop), dict(k.ten_vrm), dict(k.meta))
nv2 = NhanVatKhung(f32(nv.dinh), nv.tam.copy(), k2, nv.da, dict(nv.hinh), dict(nv.meta))


def dense(p):
    h, c, g = da_bo_ba(p.da)
    return {(int(a), int(b)): float(w) for a, b, w in zip(h, c, g)}


def diff(a, b):
    ks = set(a) | set(b)
    return max(abs(a.get(x, 0) - b.get(x, 0)) for x in ks), len(set(a) ^ set(b))


t = time.time()
x64, x32 = phu.them_xoan(nv), phu.them_xoan(nv2)
print('xoan  f64-in vs f32-in (Python thuần):', diff(dense(x64), dense(x32)))
c64, c32 = phu.them_sua_khop(x64), phu.them_sua_khop(x32)
print('chuoi f64-in vs f32-in (Python thuần):', diff(dense(c64), dense(c32)))
bk = lambda p: {l['duoi']: np.array(l['bang_k']) for l in p.khung.meta['phu']['sua']}
b64, b32 = bk(c64), bk(c32)
out = {}
for tag, p in (('x32', x32), ('c32', c32)):
    h, c, g = da_bo_ba(p.da)
    out.update({tag + '_h': h.astype(np.int32), tag + '_c': c.astype(np.int32), tag + '_g': g.astype(np.float64)})
for d in b32:
    out['bk32_' + d], out['bk64_' + d] = b32[d], b64[d]
    dd = np.abs(b64[d] - b32[d])
    print('bang_k', d, 'max', dd.max(), 'hang phi=180:', dd[-1].max(), 'hang phi<180:', dd[:-1].max())
np.savez(OUT / 'f32chain.npz', **out)
print('xong', time.time() - t)
