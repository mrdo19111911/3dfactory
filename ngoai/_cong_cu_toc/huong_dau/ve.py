"""Viec 5: ban do lech da dau (diem da A qua f toi da B, mm co dau; do = chim duoi da B, xanh = noi) nhin tu tren + tu sau.
Goi: python -I ve.py V0 V3  => _log/dot_1812i/huong_dau/ban_do_<ten>.png (moi ten: 2 khung) + ban_do_so_sanh.png"""
import os
import sys
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from chung import RA, D  # noqa: E402

z = np.load(os.path.join(RA, 'da_lech.npz'))
O = D.chung()['O']
SA = z['SA']
W, S, M = 360, 1500.0, 4.0     # px moi khung, px / m, mm ung voi mau dam nhat


def mau(d):
    t = np.clip(d / M, -1, 1)
    r = np.where(t < 0, 255, 255 * (1 - t)).astype(int)
    b = np.where(t > 0, 255, 255 * (1 + t)).astype(int)
    g = (255 * (1 - np.abs(t))).astype(int)
    return np.stack([r, g, b], 1)


def khung(d, nhin):
    im = Image.new('RGB', (W, W), (40, 40, 40))
    px = im.load()
    v = SA - O
    if nhin == 'tren':      # nhin tu +y xuong; mat (+z) o tren anh; trai nguoi (+x) o ben phai anh
        u, w, sau = v[:, 0], -v[:, 2], v[:, 1]
    else:                   # nhin tu sau (-z); trai nguoi (+x) o ben trai anh
        u, w, sau = -v[:, 0], -v[:, 1] - 0.03, -v[:, 2]
    o = np.argsort(sau)
    c = mau(d)
    X = (W / 2 + u * S).astype(int); Y = (W / 2 + w * S).astype(int)
    for i in o:
        x, y = X[i], Y[i]
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                if 0 <= x + dx < W and 0 <= y + dy < W:
                    px[x + dx, y + dy] = tuple(c[i])
    ImageDraw.Draw(im).text((6, 6), nhin, fill=(255, 255, 255))
    return im


def thanh():
    im = Image.new('RGB', (2 * W, 40), (40, 40, 40))
    dr = ImageDraw.Draw(im)
    for x in range(2 * W - 80):
        d = (x / (2 * W - 81) * 2 - 1) * M
        dr.line([(40 + x, 4), (40 + x, 18)], fill=tuple(mau(np.array([d]))[0]))
    dr.text((4, 22), '-%.0f mm (da A chim duoi da B)          0          +%.0f mm (noi tren da B)' % (M, M), fill=(255, 255, 255))
    return im


hang = []
for ten in sys.argv[1:]:
    d = z[ten]
    a = Image.new('RGB', (2 * W, W + 20), (40, 40, 40))
    a.paste(khung(d, 'tren'), (0, 20)); a.paste(khung(d, 'sau'), (W, 20))
    ImageDraw.Draw(a).text((6, 4), '%s  |d| trung vi %.2f  p90 %.2f  max %.2f mm' % (ten, np.median(np.abs(d)), np.percentile(np.abs(d), 90), np.abs(d).max()), fill=(255, 255, 0))
    a.save(os.path.join(RA, 'ban_do_%s.png' % ten))
    hang.append(a)
tong = Image.new('RGB', (2 * W, sum(h.size[1] for h in hang) + 40), (40, 40, 40))
y = 0
for h in hang:
    tong.paste(h, (0, y)); y += h.size[1]
tong.paste(thanh(), (0, y))
tong.save(os.path.join(RA, 'ban_do_so_sanh.png'))
print('XONG')
