"""Nhan dien vanh tai tren da dau (CUNG mot luat cho dau mau A va nhan vat B).

Luat: ban do |x| mat ngoai cung nhin tu ben (luoi 1 mm theo y, z); hop tai quanh tam O (cung so voi O, khong rieng tung dau);
mat so = noi suy song dieu hoa (thin-plate) tu khung quanh hop; tai = diem nho cao hon mat so > 3 mm."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import ben, du_lieu as dl

C = dl.chung(); O = C['O']
HOP = dict(y0=O[1] - 0.085, y1=O[1] + 0.045, z0=O[2] - 0.075, z1=O[2] + 0.010)
NGUONG = 0.003


def _trong_hop(y, z, le=0.0):
    return (y >= HOP['y0'] - le) & (y <= HOP['y1'] + le) & (z >= HOP['z0'] - le) & (z <= HOP['z1'] + le)


def _lap(u):
    return u[:-2, 1:-1] + u[2:, 1:-1] + u[1:-1, :-2] + u[1:-1, 2:] - 4 * u[1:-1, 1:-1]


def _lap_t(r, shape):
    o = np.zeros(shape)
    o[:-2, 1:-1] += r; o[2:, 1:-1] += r; o[1:-1, :-2] += r; o[1:-1, 2:] += r; o[1:-1, 1:-1] -= 4 * r
    return o


def mat_so(L, x, lan=3000):
    """Anh mat so (m) trong hop: noi suy song dieu hoa (thin-plate, cuc tieu tong (Laplace u)^2) tu khung 2 px quanh hop,
    giai bang CG; khung bi khuyet (sau co) lay nut hop le gan nhat tren khung. Ngoai hop = x."""
    hop = _trong_hop(L.Y, L.Z)
    ii, jj = np.nonzero(hop)
    i0, i1, j0, j1 = ii.min() - 2, ii.max() + 2, jj.min() - 2, jj.max() + 2
    u = x[i0:i1 + 1, j0:j1 + 1].copy()
    m = hop[i0:i1 + 1, j0:j1 + 1]
    fr = np.argwhere(~m)
    ok = np.isfinite(u[fr[:, 0], fr[:, 1]])
    for q in fr[~ok]:
        d = ((fr[ok] - q) ** 2).sum(1)
        u[q[0], q[1]] = u[tuple(fr[ok][d.argmin()])]
    u[m] = 0.0
    u[m] = np.mean(u[~m])
    A = lambda v: _lap_t(_lap(v), v.shape) * m
    b = -A(u)  # u khung + gia tri khoi dau; giai v voi v|m = u|m - u0|m
    v = np.zeros_like(u)
    r = b - A(v); p = r.copy(); rr = (r * r).sum()
    for _ in range(lan):
        Ap = A(p); al = rr / (p * Ap).sum(); v += al * p; r -= al * Ap
        rn = (r * r).sum()
        if rn < 1e-24:
            break
        p = r + rn / rr * p; rr = rn
    u = u + v
    ref = x.copy()
    ref[i0:i1 + 1, j0:j1 + 1] = np.where(m, u, ref[i0:i1 + 1, j0:j1 + 1])
    return ref


def _lon_nhat(m):
    """Giu thanh phan lien thong (8 lang gieng) lon nhat cua mask."""
    pts = set(zip(*np.nonzero(m)))
    best = []
    while pts:
        st = [pts.pop()]; comp = list(st)
        while st:
            i, j = st.pop()
            for di in (-1, 0, 1):
                for dj in (-1, 0, 1):
                    q = (i + di, j + dj)
                    if q in pts:
                        pts.remove(q); st.append(q); comp.append(q)
        if len(comp) > len(best):
            best = comp
    out = np.zeros_like(m)
    for q in best:
        out[q] = True
    return out


def phan_tich(V, T, dau):
    """Tra dict: L, x (anh), ref (ham), h (anh do cao tren mat so), mask (anh bool tai), tg (chi so tam giac tai trong T)."""
    Th = ben.cat_dau(V, T)
    L, x = ben.x_ngoai(V, Th, dau)
    refi = mat_so(L, x)
    h = x - refi
    mask = _lon_nhat(_trong_hop(L.Y, L.Z) & np.isfinite(x) & (h > NGUONG))
    ref = lambda y, z: refi[np.clip(((L.y0 - y) / L.b).astype(int), 0, L.ni - 1), np.clip(((z - L.z0) / L.b).astype(int), 0, L.nj - 1)]
    P = V[T]
    cen = P.mean(1)
    hc = dau * cen[:, 0] - ref(cen[:, 1], cen[:, 2])
    tg = np.nonzero((dau * cen[:, 0] > 0) & _trong_hop(cen[:, 1], cen[:, 2]) & (hc > NGUONG))[0]
    return dict(L=L, x=x, ref=ref, h=h, mask=mask, tg=tg)


def hinh_hoc(r):
    """So do tren mask (mm; y, z tuyet doi va so voi mat)."""
    L, m, h, x = r['L'], r['mask'], r['h'], r['x']
    y, z = L.Y[m], L.Z[m]
    d = dict(n_tam_giac=int(len(r['tg'])), dien_tich_mm2=int(m.sum()), y_tren=y.max() * 1e3, y_duoi=y.min() * 1e3,
             z_truoc=z.max() * 1e3, z_sau=z.min() * 1e3, cao=(y.max() - y.min()) * 1e3, sau=(z.max() - z.min()) * 1e3,
             tam_y=y.mean() * 1e3, tam_z=z.mean() * 1e3, venh_max=h[m].max() * 1e3, venh_tb=h[m].mean() * 1e3,
             x_ngoai_max=x[m].max() * 1e3)
    d['y_tren_so_mat'] = d['y_tren'] - C['mat_y'] * 1e3
    d['y_duoi_so_mat'] = d['y_duoi'] - C['mat_y'] * 1e3
    d['z_truoc_so_mat'] = d['z_truoc'] - C['mat_z'] * 1e3
    d['z_sau_so_mat'] = d['z_sau'] - C['mat_z'] * 1e3
    return d


def tai_hai_dau():
    """{('A'|'B', dau): ket qua}; A trong khung B (da cong dy). A truoc dy: tru dy o y."""
    dy = C['dy']
    out = {}
    for ten, gd, sh in (('A', 0, dy), ('B', 3, 0.0)):
        V, T = dl.da(gd)
        V = V + np.array([0, sh, 0])
        for dau in (1, -1):
            out[(ten, dau)] = phan_tich(V, T, dau)
    return out


if __name__ == '__main__':
    import json
    from PIL import Image
    out_d = os.path.join(dl.THU_MUC, '..', 'goc_tai')
    kq = tai_hai_dau()
    js = {}
    for (ten, dau), r in kq.items():
        g = hinh_hoc(r)
        js['%s%+d' % (ten, dau)] = g
        print(ten, dau, {k: round(v, 1) for k, v in g.items()})
        # ban do mau: xam = |x|, do = mask tai, xanh = vanh fit
        v = np.nan_to_num(r['x'], nan=0.0); gg = (np.clip((v - 0.04) / 0.06, 0, 1) * 200).astype(np.uint8)
        im = np.stack([gg, gg, gg], -1); im[r['mask']] = [230, 40, 40]
        hp = _trong_hop(r['L'].Y, r['L'].Z); br = hp & ~_trong_hop(r['L'].Y, r['L'].Z, -0.0015)
        im[br] = [40, 200, 40]
        Image.fromarray(im).resize((im.shape[1] * 2, im.shape[0] * 2), Image.NEAREST).save(os.path.join(out_d, 'bd_tai_%s_%+d.png' % (ten, dau)))
    json.dump(js, open(os.path.join(out_d, 'tai_hinh.json'), 'w'), indent=1)
