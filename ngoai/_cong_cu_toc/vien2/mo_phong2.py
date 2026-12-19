"""Mo phong ve toc HAI LUOT (H2) tren hinh hoc s3, cung bo do tia truc giao tu sau voi goc_ve/mo_phong.py.
Cach ve (khoa `cach`):
  g   : 1812g tren s3 = A2C MSAA4, anh goc (goi goc_ve.mo_phong.ve P_moi, A_cu)
  h   : 1812h = A2C MSAA4, anh G-6 (P_moi, A_moi)
  a   : luot 1 dac: a_s >= T (T=0,5) phu ca 4 mau, ghi do sau; luot 2: a_s < T, tron alpha f = a_s (bac T -> 1)
  b   : nhu a nhung f = a_s / T (lien tuc: f(T) = 1)
  b35 : nhu b voi T = 0,35
  d   : nhu b khi phong to; khi thu nho giu luat shader: alpha = mix(min(a_s/T, 1), a_s, k), k = clamp(rho-1);
        luot 1 = phan alpha >= 1 (dac), luot 2 = phan con lai tron alpha (lien tuc)
  c   : luot 1 = h (A2C tren anh G-6, ghi do sau tung mau); luot 2 = tron alpha f = a_s anh GOC vao cac mau con trong
a_s = alpha lay mau nhu shader (muc 0 khi rho <= 1, tron sang muc floor(log2 rho) theo k = clamp(rho-1)); mau = RGB anh.
Luot 2 thu do sau TUNG MAU (Less, khong ghi): lop phia sau lop dac gan nhat bi loai. Thu tu tron: 'sap' = sau -> truoc
(dung), 've' = thu tu tam giac tang dan (thu tu bo dem chi so, KHONG sap), 'nguoc' = giam dan.
Do phu moi mau = 1 neu co lop dac, khong thi 1 - tich(1 - f); 'phu' = trung binh 4 mau (doc lap thu tu)."""
import os, sys
import numpy as np
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(D, '..', 'goc_ve'))
sys.path.insert(0, os.path.join(D, '..', 'goc_lo'))
import mo_phong as mp
import du_lieu as dl, tia
from ve_ly_tuong import lay, rho_tg

BIEN = {'a': (0.5, False), 'b': (0.5, True), 'b35': (0.35, True)}
CACH = ['g', 'h', 'a', 'b', 'b35', 'd', 'c']


def giao_tia(id_, khung, mm_px, z_qua):
    """Cac giao toc truoc da (s3): r, t, tg, q (uv), rho; t_da; L."""
    C = dl.chung()
    T, uv, _, _ = dl.toc_chung(id_)
    V = dl.toc(id_, 's3')
    Vd, Td = dl.da(1)
    x_ban, y_tren, y_duoi = khung
    L = tia.TrucGiao(C['O'], x_ban=x_ban, y_tren=y_tren, y_duoi=y_duoi, buoc=mm_px * 1e-3, z_qua=z_qua)
    n = len(L.o)
    hd = tia.giao(L, Vd, Td)
    t_da = np.full(n, np.inf)
    if len(hd):
        np.minimum.at(t_da, hd[:, 0].astype(np.int64), hd[:, 1])
    ht = tia.giao(L, V, T)
    r, t, tg = ht[:, 0].astype(np.int64), ht[:, 1], ht[:, 2].astype(np.int64)
    giu = t < t_da[r]
    r, t, tg, ht = r[giu], t[giu], tg[giu], ht[giu]
    u, v = ht[:, 3:4], ht[:, 4:5]
    q = (1 - u - v) * uv[T[tg, 0]] + u * uv[T[tg, 1]] + v * uv[T[tg, 2]]
    w = mp.anh(id_)[0][0].shape
    rho = rho_tg(V, T, uv, (w[1], w[0]), mm_px)[tg]
    return r, t, tg, q, rho, t_da, L


def lay_mau(c, q, rho):
    """RGBA nhu shader: tron muc 0 va muc floor(log2 rho) theo k = clamp(rho - 1, 0, 1)."""
    lv = np.clip(np.floor(np.log2(np.maximum(rho, 1.0))), 0, 9).astype(int)
    x0 = lay(c, np.zeros(len(q), int), q)
    xm = lay(c, lv, q)
    k = np.clip(rho - 1.0, 0, 1)[:, None]
    return x0 * (1 - k) + xm * k, x0[:, 3]


def tron(base, r, khoa, f, rgb):
    """Tron 'over' cac giao vao base (n,3) theo thu tu khoa tang dan trong tung diem anh (ve truoc = khoa nho)."""
    if len(r) == 0:
        return base
    thu = np.lexsort((khoa, r))
    r, f, rgb = r[thu], f[thu], rgb[thu]
    dau = np.r_[0, np.nonzero(np.diff(r))[0] + 1]
    hang = np.arange(len(r)) - np.repeat(dau, np.diff(np.r_[dau, len(r)]))
    out = base.copy()
    for k in range(hang.max() + 1):
        m = hang == k
        rr = r[m]
        out[rr] = f[m, None] * rgb[m] + (1 - f[m, None]) * out[rr]
    return out


def ve2(id_, cach, khung, mm_px=0.60, z_qua=0.03, cac_thu_tu=('sap',)):
    """Tra dict nhu mo_phong.ve (rgb, phu, co_da, ni, nj, mm_px, X, Y) + 'rgb_<thu_tu>' cho tung thu tu xin them."""
    if cach in ('g', 'h'):
        return mp.ve(id_, 'P_moi', 'A_cu' if cach == 'g' else 'A_moi', khung, mm_px, z_qua)
    r, t, tg, q, rho, t_da, L = giao_tia(id_, khung, mm_px, z_qua)
    n = len(L.o)
    goc, sac = mp.anh(id_)
    x, _ = lay_mau(goc, q, rho)
    rgb, a = x[:, :3], x[:, 3]
    co_da = np.isfinite(t_da)
    nen = np.where(co_da[:, None], mp.DA, mp.NEN)
    i_px, j_px = r // L.nj, r % L.nj
    if cach == 'c':
        xs, x0s = lay_mau(sac, q, rho)
        k = np.clip(rho - 1.0, 0, 1)
        phu_h = (x0s >= 0.5) * (1 - k) + xs[:, 3] * k
        nmau = np.floor(4 * phu_h + mp.DITHER[(i_px % 2) * 2 + (j_px % 2)]).astype(int)
        phu_mau = [nmau > s for s in range(4)]
        f2 = a
    elif cach == 'd':
        k = np.clip(rho - 1.0, 0, 1)
        al = np.minimum(a / 0.5, 1.0) * (1 - k) + a * k
        dac = al >= 0.999
        phu_mau = [dac] * 4
        f2 = np.where(dac, 0.0, al)
    else:
        T, keo = BIEN[cach]
        dac = a >= T
        phu_mau = [dac] * 4
        f2 = np.where(dac, 0.0, np.minimum(a / T, 1.0) if keo else a)
    khoa = {'sap': -t, 've': tg.astype(float), 'nguoc': -tg.astype(float)}
    kq = {k: np.zeros((n, 3)) for k in cac_thu_tu}
    phu = np.zeros(n)
    for s in range(4):
        cv = phu_mau[s]
        sau1 = np.full(n, np.inf)
        np.minimum.at(sau1, r[cv], t[cv])
        base = nen.copy()
        co1 = np.isfinite(sau1)
        # mau lop dac gan nhat cua mau s
        idx = np.nonzero(cv)[0]
        gan = idx[t[idx] == sau1[r[idx]]]
        base[r[gan]] = rgb[gan]
        e = (t < sau1[r]) & (f2 > 0)
        lg = np.zeros(n)
        np.add.at(lg, r[e], np.log(np.clip(1 - f2[e], 1e-9, 1)))
        phu += np.where(co1, 1.0, 1 - np.exp(lg))
        for k in cac_thu_tu:
            kq[k] += tron(base, r[e], khoa[k][e], f2[e], rgb[e])
    sh = (L.ni, L.nj)
    ra = {'phu': (phu / 4).reshape(sh), 'co_da': co_da.reshape(sh), 'ni': L.ni, 'nj': L.nj, 'mm_px': mm_px, 'X': L.X, 'Y': L.Y}
    for k in cac_thu_tu:
        ra['rgb_' + k] = (kq[k] / 4).reshape(sh + (3,))
    ra['rgb'] = ra['rgb_' + cac_thu_tu[0]]
    return ra
