"""Ve 'ly tuong' bang do tia truc giao tu sau (khong den, mau phang = RGB anh len GPU) de phan xu goc net / mang mau.
Dung: python -I ve_ly_tuong.py <id> <gd s1|s3> <y_duoi> <y_tren> <ra_thu_muc> [mm_px=0.65] [buoc_mm=0.5]
Du lieu luoi: _log/dot_1812i/goc_lo (s1 = 1812g, s3 = 1812h). Anh: GLB glb_khop_v2 (anh_tu_tep nhu app).
Bon che do (moi che do mot anh):
  L0g : muc mip 0, texel gan nhat, cat alpha goc >= 0,5            (1812g ly tuong, khong thu nho)
  L0h : nhu tren voi alpha G-6                                     (1812h ly tuong)
  SHg : nhu toc.wgsl: rho>1 -> do phu = alpha mip (trung binh hop) cua anh 1812g
  SHh : nhu tren voi anh G-6 (lam sac TRUOC mip, nhu app)
In tsv thong ke cac giao 'dong gop' (do phu > 0) cua tia KHONG trung da (nen = ngoai bong dau)."""
import os, sys
import numpy as np
from PIL import Image
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
sys.path.insert(0, os.path.join(D, '..', 'goc_lo'))
import du_lieu as dl, tia, glb_io, tu_tep as tt

GOC = 'D:/single-person-v4/xuong/ngoai/makehuman_toc/glb_khop_v2/'


def mip_chuoi(x, n=10):
    """Chuoi mip trung binh hop 2x2 (x: HxWxC float)."""
    c = [x]
    while len(c) < n and min(c[-1].shape[:2]) > 1:
        a = c[-1]
        h, w = a.shape[0] // 2 * 2, a.shape[1] // 2 * 2
        c.append(a[:h, :w].reshape(h // 2, 2, w // 2, 2, -1).mean((1, 3)))
    return c


def lay(c, lv, q):
    """Lay mau gan nhat o muc lv (mang nguyen) tai uv q."""
    out = np.empty((len(q), c[0].shape[2]))
    for L in np.unique(lv):
        m = lv == L
        a = c[min(L, len(c) - 1)]
        h, w = a.shape[:2]
        px = np.floor(q[m, 0] * w).astype(np.int64) % w
        py = np.floor(q[m, 1] * h).astype(np.int64) % h
        out[m] = a[py, px]
    return out


def rho_tg(V, T, uv, wh, mm_px):
    P = V[T][:, :, :2] / (mm_px * 1e-3)
    Q = uv[T] * np.array(wh, float)
    S = np.stack([P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]], 2)
    U = np.stack([Q[:, 1] - Q[:, 0], Q[:, 2] - Q[:, 0]], 2)
    det = S[:, 0, 0] * S[:, 1, 1] - S[:, 0, 1] * S[:, 1, 0]
    ok = np.abs(det) > 1e-12
    d = np.where(ok, det, 1.0)
    inv = np.zeros_like(S)
    inv[:, 0, 0], inv[:, 1, 1] = S[:, 1, 1] / d, S[:, 0, 0] / d
    inv[:, 0, 1], inv[:, 1, 0] = -S[:, 0, 1] / d, -S[:, 1, 0] / d
    J = U @ inv
    r = np.maximum(np.linalg.norm(J[:, :, 0], axis=1), np.linalg.norm(J[:, :, 1], axis=1))
    return np.where(ok, r, 1e6)


def main(id_, gd, y0, y1, ra, mm_px=0.65, buoc=0.5):
    C = dl.chung()
    T, uv, _, m = dl.toc_chung(id_)
    V = dl.toc(id_, gd)
    Vd, Td = dl.da(1)
    js, b = glb_io.doc(GOC + id_ + '.glb')
    A = glb_io.doc_anh(js, b)[0]
    G = tt.anh_tu_tep(A)[0]
    H = tt.lam_sac(G)
    L = tia.TrucGiao(C['O'], x_ban=0.12, y_tren=y1, y_duoi=y0, buoc=buoc * 1e-3)
    ht = tia.giao(L, V, T)
    hd = tia.giao(L, Vd, Td)
    n = len(L.o)
    t_da = np.full(n, np.inf)
    if len(hd):
        np.minimum.at(t_da, hd[:, 0].astype(np.int64), hd[:, 1])
    r, t, tg = ht[:, 0].astype(np.int64), ht[:, 1], ht[:, 2].astype(np.int64)
    u, v = ht[:, 3:4], ht[:, 4:5]
    q = (1 - u - v) * uv[T[tg, 0]] + u * uv[T[tg, 1]] + v * uv[T[tg, 2]]
    P = V[T]
    nrm = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-15)
    nz = np.abs(nrm[tg, 2])
    rho = rho_tg(V, T, uv, (A.shape[1], A.shape[0]), mm_px)[tg]
    lv = np.clip(np.floor(np.log2(np.maximum(rho, 1.0))), 0, 9).astype(int)
    kq = {}
    a_goc = lay([A[..., 3:4] / 255.0], np.zeros(len(q), int), q)[:, 0]
    for ten, I in (('g', G), ('h', H)):
        c = mip_chuoi(I.astype(np.float64) / 255.0)
        x0 = lay(c, np.zeros(len(q), int), q)
        xm = lay(c, lv, q)
        k = np.clip(rho - 1.0, 0, 1)
        kq['L0' + ten] = (x0[:, :3], (x0[:, 3] >= 0.5).astype(float))
        kq['SH' + ten] = (xm[:, :3], (x0[:, 3] >= 0.5) * (1 - k) + xm[:, 3] * k)
    # ve: tron truoc-sau theo t
    thu = np.lexsort((t, r))
    r, t = r[thu], t[thu]
    da = np.array([0.80, 0.62, 0.52])
    nen = np.array([0.62, 0.65, 0.70])
    truoc_da = t < t_da[r]
    dong = []
    for ten, (rgb, cov) in kq.items():
        rgb, cov = rgb[thu], cov[thu] * truoc_da
        mau = np.zeros((n, 3))
        con = np.ones(n)
        # vector hoa: tich luy (1-cov) theo nhom tia (giao da xep theo tia roi theo t)
        lg = np.log(np.clip(1 - cov, 1e-6, 1))
        cs = np.cumsum(lg)
        dau = np.r_[0, np.nonzero(np.diff(r))[0] + 1]
        nhom_cs0 = np.repeat(cs[dau] - lg[dau], np.diff(np.r_[dau, len(r)]))
        truoc = np.exp(cs - lg - nhom_cs0)  # do trong suot con lai truoc giao nay
        w = truoc * cov
        np.add.at(mau, r, w[:, None] * rgb)
        np.multiply.at(con, r, 1 - cov)
        co_da = np.isfinite(t_da)
        mau += con[:, None] * np.where(co_da[:, None], da, nen)
        im = (np.clip(mau, 0, 1) ** (1 / 1.0) * 255).astype(np.uint8).reshape(L.ni, L.nj, 3)
        Image.fromarray(im).resize((L.nj * 2, L.ni * 2), Image.NEAREST).save(os.path.join(ra, 'lt_%s_%s_%s.png' % (id_, gd, ten)))
        # thong ke giao dong gop o tia ngoai bong dau (khong trung da)
        ngoai = ~co_da[r]
        dg = ngoai & (w > 0.02)
        phu_ngoai = 1 - con[~co_da]
        nz_s, rho_s, ag = nz[thu][dg], rho[thu][dg], a_goc[thu][dg]
        wd = w[dg]
        dong.append('%s\t%s\t%s\tphu_tb_ngoai=%.4f\tso_tia_phu>0.3=%d\tnz<0.25=%.1f%%\tnz<0.5=%.1f%%\trho_tv=%.2f\trho>2=%.1f%%\ta_goc[.35,.5)=%.1f%%\ta_goc<.35=%.1f%%\ta_goc>=.5=%.1f%%'
                    % (id_, gd, ten, phu_ngoai.mean(), (phu_ngoai > 0.3).sum(),
                       100 * (wd * (nz_s < 0.25)).sum() / wd.sum(), 100 * (wd * (nz_s < 0.5)).sum() / wd.sum(),
                       np.median(rho_s), 100 * (wd * (rho_s > 2)).sum() / wd.sum(),
                       100 * (wd * ((ag >= 0.35) & (ag < 0.5))).sum() / wd.sum(), 100 * (wd * (ag < 0.35)).sum() / wd.sum(),
                       100 * (wd * (ag >= 0.5)).sum() / wd.sum()))
    np.savez_compressed(os.path.join(ra, 'lt_%s_%s.npz' % (id_, gd)), nz=nz, rho=rho, r=ht[:, 0], t=ht[:, 1], tg=tg, q=q, t_da=t_da,
                        ni=L.ni, nj=L.nj, a_goc=a_goc)
    return dong


if __name__ == '__main__':
    a = sys.argv
    for d in main(a[1], a[2], float(a[3]), float(a[4]), a[5], *(float(x) for x in a[6:8])):
        print(d, flush=True)
