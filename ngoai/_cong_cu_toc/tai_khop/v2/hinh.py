"""Hinh nhin ngang: |E(p) - p| (mm) tren luoi diem sat da B (mat ngoai +3 mm) quanh tai +x. Goi: python -I hinh.py ten r0 D lam out.png"""
import os, sys, json
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); sys.path.insert(0, os.path.join(HERE, '..'))
ten, r0, D, lam, out = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4]), sys.argv[5]
os.environ['E_COMBOS'] = json.dumps([[ten, r0, D, lam]])
import numpy as np
from PIL import Image, ImageDraw
import chay_e as ce, e_dang as ed, chung as c

dau = 1; r = ce.da['B']['tai'][dau]; L, x = r['L'], r['x']
ok = np.isfinite(x)
P = np.stack([x + 0.003, L.Y, L.Z], -1)[ok]
cs = ce.CS[dau]
d, ix = c.gan_nhat(P, cs['DEN'], 400)
dp, w, Dp = ed.dich(P, np.arange(len(P)), d, ix, cs, (ten, r0, D, lam))
mag = np.zeros(x.shape); mag[ok] = np.linalg.norm(dp, axis=1) * 1e3
vmax = 20.0
S = 4
# vung hien thi: y 1.50..1.74, z -0.16..0.08  -> chi so hang/cot
i0, i1 = int((L.y0 - 1.74) / L.b), int((L.y0 - 1.50) / L.b); j0, j1 = int((-0.14 - L.z0) / L.b), int((0.08 - L.z0) / L.b)
def cmap(v):
    t = np.clip(v / vmax, 0, 1)[..., None]
    stops = np.array([[255, 255, 255], [255, 235, 140], [250, 150, 40], [200, 40, 60], [70, 10, 90]], float); xs = np.linspace(0, 1, 5)
    return np.stack([np.interp(t[..., 0], xs, stops[:, k]) for k in range(3)], -1)
img = cmap(mag)[i0:i1, j0:j1]; img[~ok[i0:i1, j0:j1]] = [225, 225, 225]
im = Image.fromarray(img.astype(np.uint8)).resize(((j1 - j0) * S, (i1 - i0) * S), Image.NEAREST)
dr = ImageDraw.Draw(im)
def vien(m, col):
    m = m[i0:i1, j0:j1]; e = m & ~(np.roll(m, 1, 0) & np.roll(m, -1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 1))
    for a, b in zip(*np.nonzero(e)): dr.rectangle([b * S, a * S, b * S + S - 1, a * S + S - 1], fill=col)
vien(r['mask'], (0, 90, 220))       # tai B (xanh)
# dau vet tai A (pre): chieu mau diem len luoi
DA = cs['DEN']; ii = np.floor((L.y0 - DA[:, 1]) / L.b).astype(int); jj = np.floor((DA[:, 2] - L.z0) / L.b).astype(int)
mA = np.zeros(x.shape, bool); okk = (ii >= 0) & (ii < L.ni) & (jj >= 0) & (jj < L.nj); mA[ii[okk], jj[okk]] = True
for _ in range(2):
    n = mA.copy(); n[1:] |= mA[:-1]; n[:-1] |= mA[1:]; n[:, 1:] |= mA[:, :-1]; n[:, :-1] |= mA[:, 1:]; mA = n
vien(mA, (0, 0, 0))
# thang mau
W, H = im.size; bar = 34
canvas = Image.new('RGB', (W + 110, H + 40), (255, 255, 255)); canvas.paste(im, (0, 40))
cd = ImageDraw.Draw(canvas)
for k in range(H):
    cd.rectangle([W + 20, 40 + k, W + 20 + bar - 1, 40 + k], fill=tuple(cmap(np.array([vmax * (1 - k / H)]))[0].astype(int)))
for v in range(0, 21, 5):
    yy = 40 + int((1 - v / vmax) * (H - 1)); cd.text((W + 20 + bar + 4, yy - 5), '%d mm' % v, fill=(0, 0, 0))
cd.text((4, 4), 'Do lon |E(p)-p| (mm), tai +x nhin ngang; diem = mat da B +3 mm; to hop %s r0=%g D=%g lam=%g' % (ten, r0, D, lam), fill=(0, 0, 0))
cd.text((4, 20), 'vien xanh = tai B ; vien den = dau vet tai A (pre) ; xam = ngoai da ; mat nguoi ben PHAI (z+), dinh dau ben TREN (y+)', fill=(0, 0, 0))
canvas.save(out); print('max', mag.max(), 'dien tich >0.05mm (mm2)', int((mag > 0.05).sum()), 'dien tich > 1 mm', int((mag > 1).sum()))
