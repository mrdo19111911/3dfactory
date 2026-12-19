"""Lam lai kenh trong suot cua anh toc thanh nhieu soi manh co khe (tat dinh theo hat giong).
Moi dao UV: soi chay doc truc dao, buoc soi ~`buoc_mm`, be rong soi ngau nhien, ngon soi so le (cat alpha mem theo
nguong rieng tung soi). Ham thuan: vao anh RGBA + UV, ra anh RGBA moi."""
import numpy as np
from PIL import Image, ImageDraw


def ve_dao(UVpx, I, lab, W, H):
    """Anh so nguyen: chi so dao + 1 tai moi diem anh (0 = ngoai dao). Dao chong nhau: dao sau ghi de."""
    im = Image.new("I", (W, H), 0)
    d = ImageDraw.Draw(im)
    for t, l in zip(I.tolist(), lab.tolist()):
        d.polygon([(UVpx[k, 0], UVpx[k, 1]) for k in t], fill=int(l) + 1)
    return np.asarray(im, dtype=np.int64)


def mat_na_soi(dao, truc, mmpx, a, hat, buoc_mm=1.5, rong=(0.45, 0.75), nguong=0.6):
    """-> he so alpha moi (H,W) 0..1. a = alpha goc 0..1."""
    H, W = dao.shape
    rng = np.random.default_rng(hat)
    bang_r = rng.uniform(*rong, size=65536)
    bang_t = rng.uniform(0.0, nguong, size=65536)
    pha = rng.uniform(0, 2 * np.pi, size=truc.shape[0] + 1)
    trong = dao > 0
    d = dao[trong] - 1
    y, x = np.nonzero(trong)
    xf, yf = x + 0.5, y + 0.5
    ax, ay = truc[d, 0], truc[d, 1]
    S = np.maximum(buoc_mm / np.maximum(mmpx[d], 1e-6), 2.5)  # buoc soi (diem anh), it nhat 2,5 diem anh
    doc = xf * ax + yf * ay
    ngang = -xf * ay + yf * ax
    ngang = ngang + 0.35 * S * np.sin(doc / (40.0 * S) + pha[d])  # soi uon nhe
    q = ngang / S
    k = np.floor(q).astype(np.int64)
    fr = q - k
    h = (k * 7919 + d * 104729) % 65536
    w = bang_r[h]
    # canh mem ~0,7 diem anh de alpha-to-coverage khu rang cua
    canh = 0.7 / S
    m = np.clip((w - fr) / canh + 0.5, 0, 1) * np.clip(fr / canh + 0.5, 0, 1)
    thr = bang_t[h]
    a0 = a[trong]
    a1 = np.clip((a0 - thr) / np.maximum(1 - thr, 1e-6), 0, 1)
    out = a.copy()
    out[trong] = a1 * m
    return out


def anh_soi(anh, UVpx, I, lab, truc, mmpx, hat, **kw):
    """Anh RGBA (PIL) -> anh RGBA moi: RGB giu nguyen, alpha = soi manh co khe."""
    arr = np.asarray(anh, dtype=np.float32)
    H, W = arr.shape[:2]
    dao = ve_dao(UVpx, I, lab, W, H)
    a = mat_na_soi(dao, truc, mmpx, arr[..., 3] / 255.0, hat, **kw)
    out = arr.copy()
    out[..., 3] = np.round(a * 255.0)
    return Image.fromarray(out.astype(np.uint8), "RGBA")


def ghep_doc(tren, duoi, toi=0.72):
    """Anh ghep 2 tang (W x 2H): tren = anh goc lam toi `toi` (lop lot trong), duoi = anh soi (lop ngoai)."""
    a = np.asarray(tren, dtype=np.float32).copy()
    a[..., :3] *= toi
    b = np.asarray(duoi, dtype=np.float32)
    return Image.fromarray(np.round(np.concatenate([a, b], axis=0)).astype(np.uint8), "RGBA")
