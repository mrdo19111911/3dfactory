"""Mo phong anh tu sau (truc giao) cua toc nhu toc.wgsl + alpha-to-coverage MSAA4, cho thi nghiem 2x2 (P) x (A).
(P): hinh hoc s1 (dat toc G-5b = 1812g) hay s3 (G-9 + muc nen = 1812h), du lieu _log/dot_1812i/goc_lo.
(A): anh 'g' = anh_tu_tep(goc) (1812g) hay 'h' = lam_sac(anh_tu_tep(goc)) (1812h, G-6).
Shader: do phu = mix(sac, a_mip, clamp(rho-1,0,1)); sac = (alpha muc 0 >= 0,5); a_mip = trung binh hop muc floor(log2 rho).
A2C: n = floor(4*do_phu + d[o 2x2]) mau (d = 1/8, 5/8, 7/8, 3/8), cung mot thu tu mau cho moi lop trong mot diem anh
(hai lop cung alpha phu cung mau); moi mau lay lop gan nhat phu no; khong lop nao = da (hoac nen).
Gia dinh / gioi han: 1 tia mot diem anh (4 mau dung chung hinh hoc), mau toc = RGB anh (khong den, khong mau_toc)."""
import os, sys
import numpy as np
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
sys.path.insert(0, os.path.join(D, '..', 'goc_lo'))
import du_lieu as dl, tia, glb_io, tu_tep as tt
from ve_ly_tuong import mip_chuoi, lay, rho_tg

GOC = os.path.normpath(os.path.join(D, '..', '..', 'makehuman_toc', 'glb_khop_v2'))
DA = np.array([0.80, 0.62, 0.52])
NEN = np.array([0.52, 0.54, 0.60])
DITHER = np.array([0.125, 0.625, 0.875, 0.375])
GD = {'P_cu': 's1', 'P_moi': 's3'}
_anh = {}


def anh(id_):
    """(anh g, anh h) float 0..1 RGBA (sau anh_tu_tep, nhu app)."""
    if id_ not in _anh:
        js, b = glb_io.doc(os.path.join(GOC, id_ + '.glb'))
        G = tt.anh_tu_tep(glb_io.doc_anh(js, b)[0])[0]
        _anh[id_] = (mip_chuoi(G.astype(np.float64) / 255.0), mip_chuoi(tt.lam_sac(G).astype(np.float64) / 255.0))
    return _anh[id_]


def ve(id_, P, A, khung, mm_px=0.60, z_qua=0.03):
    """khung = (x_ban, y_tren, y_duoi) m. Tra dict: rgb (ni,nj,3), phu (ni,nj) = so mau toc/4, co_da, phu_tho (do phu
    chua luong tu cua lop truoc nhat), ni, nj."""
    C = dl.chung()
    T, uv, _, m = dl.toc_chung(id_)
    V = dl.toc(id_, GD[P])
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
    c = anh(id_)[0 if A == 'A_cu' else 1]
    h, w = c[0].shape[:2]
    rho = rho_tg(V, T, uv, (w, h), mm_px)[tg]
    lv = np.clip(np.floor(np.log2(np.maximum(rho, 1.0))), 0, 9).astype(int)
    x0 = lay(c, np.zeros(len(q), int), q)
    xm = lay(c, lv, q)
    k = np.clip(rho - 1.0, 0, 1)
    phu = (x0[:, 3] >= 0.5) * (1 - k) + xm[:, 3] * k
    rgb = x0[:, :3] * (1 - k[:, None]) + xm[:, :3] * k[:, None]
    i_px, j_px = r // L.nj, r % L.nj
    o = (i_px % 2) * 2 + (j_px % 2)
    nmau = np.floor(4 * phu + DITHER[o]).astype(int)
    # thu tu mau trong diem anh: mau s duoc phu neu s < nmau (cung cho moi lop)
    thu = np.lexsort((t, r))
    r, nmau, rgb, phu = r[thu], nmau[thu], rgb[thu], phu[thu]
    idx = np.arange(len(r))
    mau = np.zeros((n, 3))
    so = np.zeros(n)
    for s in range(4):
        dau = np.full(n, len(r))
        ok = nmau > s
        np.minimum.at(dau, r[ok], idx[ok])
        co = dau < len(r)
        mau[co] += rgb[dau[co]]
        so += co
    co_da = np.isfinite(t_da)
    sau = np.where(co_da[:, None], DA, NEN)
    mau = (mau + (4 - so)[:, None] * sau) / 4
    dau = np.full(n, len(r))
    np.minimum.at(dau, r, idx)
    phu_tho = np.zeros(n)
    phu_tho[dau < len(r)] = phu[dau[dau < len(r)]]
    sh = (L.ni, L.nj)
    return {'rgb': mau.reshape(sh + (3,)), 'phu': (so / 4).reshape(sh), 'co_da': co_da.reshape(sh),
            'phu_tho': phu_tho.reshape(sh), 'ni': L.ni, 'nj': L.nj, 'mm_px': mm_px, 'X': L.X, 'Y': L.Y}
