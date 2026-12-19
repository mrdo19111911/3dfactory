import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import ben, du_lieu as dl
C = dl.chung(); dy = C['dy']
out = os.path.join(dl.THU_MUC, '..', 'goc_tai'); os.makedirs(out, exist_ok=True)
for ten, gd, sh in (('A', 0, dy), ('B', 3, 0.0)):
    V, T = dl.da(gd); V = V + np.array([0, sh, 0])
    T = ben.cat_dau(V, T)
    for dau in (1, -1):
        L, x = ben.x_ngoai(V, T, dau)
        np.save(os.path.join(out, 'xb_%s_%+d.npy' % (ten, dau)), x)
        print(ten, dau, np.nanmin(x), np.nanmax(x), np.isnan(x).mean())
        v = np.nan_to_num(x, nan=0.0)
        g = np.clip((v - 0.04) / 0.06, 0, 1)
        im = (g * 255).astype(np.uint8)
        Image.fromarray(im).resize((im.shape[1] * 3, im.shape[0] * 3)).save(os.path.join(out, 'xemben_%s_%+d.png' % (ten, dau)))
