"""Tim cau mat B (thanh phan lien thong) va phuc hoi m (co, doi) cua dau mau A. Chay mot lan, ghi mat.json."""
import json, os, sys
import numpy as np
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'goc_lo'))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import du_lieu as D
from tao_dau_mau import doc_than, y_cat_co
from moc_dau_mau import doc_nhom

c = D.chung()
VB, TB = D.da(1)
# thanh phan lien thong (union-find don gian bang lap nhan)
n = len(VB); lab = np.arange(n)
e = np.concatenate([TB[:, [0, 1]], TB[:, [1, 2]], TB[:, [0, 2]]])
for _ in range(200):
    a = np.minimum(lab[e[:, 0]], lab[e[:, 1]])
    old = lab.copy()
    np.minimum.at(lab, e[:, 0], a); np.minimum.at(lab, e[:, 1], a)
    lab = lab[lab]
    if (lab == old).all(): break
used = np.zeros(n, bool); used[TB.ravel()] = True
ra = {}
for L in np.unique(lab[used]):
    idx = np.flatnonzero((lab == L) & used)
    cen = VB[idx].mean(0)
    if abs(cen[1] - c['mat_y']) < 0.02 and abs(cen[2] - c['mat_z']) < 0.03 and len(idx) < 3000:
        ra.setdefault('ung_vien', []).append([int(len(idx)), cen.tolist(), (VB[idx].max(0) - VB[idx].min(0)).tolist()])
print(json.dumps(ra, indent=0))
# m: dau mau
pos, mats = doc_than(os.path.join(D.THU_MUC, '..', '..', '..', 'ngoai', 'makehuman_toc', 'tai_ve', 'base', 'base.obj'))
P = np.array(pos)
nh = doc_nhom(os.path.join(D.THU_MUC, '..', '..', '..', 'ngoai', 'makehuman_toc', 'tai_ve', 'base', 'base.obj'), pos)
eL = P[sorted(nh['helper-l-eye'])].mean(0); eR = P[sorted(nh['helper-r-eye'])].mean(0)
VA, _ = D.da(0)
s = float(D.meta('chung.meta.txt')['co'])
than = sorted({i for m in mats for i in m}); y0 = y_cat_co(pos, than)
H = P[[i for i in than if P[i][1] >= y0]]
t0 = VA.mean(0) - s * H.mean(0)
print('nH', len(H), 'nA', len(VA), 't0', t0)
# tinh chinh t bang lan can gan nhat (vai lan)
for _ in range(5):
    Q = s * H + t0
    d = ((Q[:, None, :] - VA[None, ::4, :]) ** 2).sum(2) if len(H) < 6000 else None
    j = d.argmin(1); t0 = t0 + (VA[::4][j] - Q).mean(0) * 0 + np.median(VA[::4][j] - Q, axis=0)
    print('resid med mm', np.sqrt(d.min(1)).__array__().mean() * 1000, t0)
mA = {'s': s, 't': t0.tolist(), 'mat_l_file': eL.tolist(), 'mat_r_file': eR.tolist(),
      'mat_l': (s * eL + t0).tolist(), 'mat_r': (s * eR + t0).tolist()}
print(mA, 'kiem y mat A sau m + dy =', (s * (eL + eR) / 2 + t0)[1] + c['dy'], 'mat_y B', c['mat_y'])
ra['A'] = mA
json.dump(ra, open(os.path.join(D.THU_MUC, '..', 'huong_dau', 'mat_tho.json'), 'w'), indent=1)
