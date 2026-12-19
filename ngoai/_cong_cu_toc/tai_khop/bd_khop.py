"""Ban do nhin ngang: xanh = tai B, do = dau vet S(tai A), tim = chong; hai ben canh nhau (+x trai, -x phai). Chi la ban do mau."""
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import chung as c, toc_tai as tt, mo_hinh as mh
MH = json.load(open(os.path.join(c.OD, 'mo_hinh.json')))
da = tt.da_tai()
ten = sys.argv[1] if len(sys.argv) > 1 else 'v_co_yz_x_tinh_tien'
ims = []
for dau in (1, -1):
    r = da['B']['tai'][dau]; L = r['L']
    P, _ = c.mau(c.tai_tri('A', dau, 'pre'), 80000, 5)
    m = MH['%s_pre_%s' % ('+x' if dau == 1 else '-x', ten)]
    Q = P @ np.array(m['M']).T + np.array(m['t'])
    i = np.floor((L.y0 - Q[:, 1]) / L.b).astype(int); j = np.floor((Q[:, 2] - L.z0) / L.b).astype(int)
    ok = (i >= 0) & (i < L.ni) & (j >= 0) & (j < L.nj)
    s = np.zeros((L.ni, L.nj), bool); s[i[ok], j[ok]] = True
    n = s.copy(); n[1:] |= s[:-1]; n[:-1] |= s[1:]; n[:, 1:] |= s[:, :-1]; n[:, :-1] |= s[:, 1:]; s = n
    g = (np.clip((np.nan_to_num(r['x']) - 0.04) / 0.06, 0, 1) * 110).astype(np.uint8)
    im = np.stack([g, g, g], -1); b = r['mask']
    im[b & ~s] = [40, 90, 230]; im[s & ~b] = [230, 40, 40]; im[s & b] = [200, 40, 200]
    ims.append(im[60:200, 20:200])   # y 1.72..1.60 -> cat vung tai
w = np.concatenate([ims[0], np.zeros((ims[0].shape[0], 6, 3), np.uint8) + 128, ims[1]], 1)
Image.fromarray(w).resize((w.shape[1] * 4, w.shape[0] * 4), Image.NEAREST).save(os.path.join(c.OD, 'bd_khop_%s.png' % ten))
print(w.shape)
