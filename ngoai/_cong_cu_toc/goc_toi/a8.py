"""A8: do tuong phan mang toi trong anh app: mask = pixel doi giua truoc/sau; vong = lan can ngoai mask."""
import numpy as np
from PIL import Image, ImageFilter
D = 'D:/single-person-v4/xuong/_log/dot_1812i/anh_g10/'
lin = lambda x: np.where(x <= 0.04045, x/12.92, ((x+0.055)/1.055)**2.4)
for i in ('culturalibre_hair_18', 'elvs_witchy_lil_bob', 'grinsegold_wig_bow_tie'):
    for v in ('S', 'T'):
        a = np.asarray(Image.open(D+'truoc/%s_%s.png' % (i, v)).convert('RGB')).astype(float)/255
        b = np.asarray(Image.open(D+'sau/%s_%s.png' % (i, v)).convert('RGB')).astype(float)/255
        d = np.abs(a-b).max(2) > 0.03
        La = (lin(a)*[0.2126, 0.7152, 0.0722]).sum(2); Lb = (lin(b)*[0.2126, 0.7152, 0.0722]).sum(2)
        m = Image.fromarray((d*255).astype(np.uint8))
        big = np.asarray(m.filter(ImageFilter.MaxFilter(31))) > 0
        ring = big & ~d
        hair = Lb > 0  # tat ca
        # chi lay vong la toc: loai nen (nen xanh xam ~ L 0.33)
        nen = np.abs(b - b[2, 2]).max(2) < 0.02
        ring &= ~nen
        if d.sum() < 50: print(i, v, 'mask nho', d.sum()); continue
        print('%-26s %s mask %6d px  patch p50 %.4f  vong p50 %.4f (p10 %.4f p90 %.4f)  ti so %.2f' % (i, v, d.sum(), np.median(Lb[d]), np.median(Lb[ring]), *np.percentile(Lb[ring], [10, 90]), np.median(Lb[d])/np.median(Lb[ring])))
