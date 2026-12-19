"""G-7: nhom dinh toc 'gan cung' (cung MOT bo ba dinh than, trong so ngoai suy) khong dung bang cong thuc ngoai suy.
Ham thuan (numpy). Nhom cung: coc >= N_NHOM_MIN va trung vi tong |w| > L1_MIN (nguong nam trong khe so lieu 70 kieu,
xem thong_ke_nhom.tsv). Voi nhom cung: P - lech = W.[A0;A1;A2] -> hoi quy ra 3 dinh neo than TAC GIA;
vi tri moi Q' = Bc + D.(P - Ac)  (Ac, Bc = trong tam 3 neo tac gia / tren base.obj; D = diag(ti le truc), khong quay)."""
import numpy as np

import mhclo

N_NHOM_MIN = 700                  # khe: nhom ngoai suy lon nhat < 700 coc la 555, nho nhat >= 700 la 765
L1_MIN = 1.05                     # khe: nhom coc >= 700 gan dung noi suy co L1 = 1.000; nhom ngoai suy nho nhat 1.171
TI_MAC_DINH = (1.059, 1.058, 1.042)  # trung vi 59 kieu: ti le dau base.obj tho / dau tac gia (rong, cao, sau) - meo_mhclo.tsv
DU_MAX = 0.01                     # dm (= 1 mm): phan du hoi quy toi da; va nguong 'than tac gia == base.obj'


def ti_le_truc(base, ts):
    """D = (rx, ry, rz): tu dong *_scale cua tep; truc thieu -> TI_MAC_DINH."""
    ra = []
    for k, c in (("x", 0), ("y", 1), ("z", 2)):
        if k in ts:
            a, b, d = ts[k]
            ra.append(abs(base[a][c] - base[b][c]) / d)
        else:
            ra.append(TI_MAC_DINH[c])
    return np.array(ra)


def nhom_cung(refs):
    """{bo_ba: [chi so dong refs]} chi gom nhom cung."""
    nh = {}
    for n, r in enumerate(refs):
        if len(r) == 9:
            nh.setdefault((int(r[0]), int(r[1]), int(r[2])), []).append(n)
    return {k: v for k, v in nh.items() if len(v) >= N_NHOM_MIN
            and np.median([sum(abs(x) for x in refs[n][3:6]) for n in v]) > L1_MIN}


def xu_ly_nhom(base, ts, refs, pos, bo_ba, ds):
    """(vi tri moi (n,3) | None, thong tin str). None = giu duong cu."""
    W = np.array([refs[n][3:6] for n in ds])
    O = np.array([refs[n][6:9] for n in ds])
    P = np.array([pos[n] for n in ds])
    if np.linalg.matrix_rank(W) < 3:
        return None, "CANH BAO %s: W thieu hang, giu duong cu" % (bo_ba,)
    A = np.linalg.lstsq(W, P - O, rcond=None)[0]
    du = float(np.sqrt(((W @ A + O - P) ** 2).sum(1).mean()))
    if du > DU_MAX:
        return None, "CANH BAO %s: .obj khong khop .mhclo (du %.3f mm), giu duong cu" % (bo_ba, du * 100)
    B = np.array([base[i] for i in bo_ba])
    if np.abs(A - B).max() < DU_MAX:
        return None, "than tac gia == base.obj %s: giu nguyen" % (bo_ba,)
    D = ti_le_truc(base, ts)
    Q = B.mean(0) + (P - A.mean(0)) * D
    return Q, "CUNG %s: %d dinh, du %.4f mm, D=(%.3f,%.3f,%.3f)" % (bo_ba, len(ds), du * 100, *D)


def dung_vi_tri_cung(base, ts, refs, pos):
    """(vi tri list (x,y,z), [thong tin moi nhom cung]). Dinh ngoai nhom cung = dung_vi_tri nguyen ven."""
    vt = mhclo.dung_vi_tri(base, ts, refs)
    if len(pos) != len(refs):
        raise mhclo.LoiMhclo("lech so dinh: mhclo %d, obj %d" % (len(refs), len(pos)))
    tin = []
    for bo_ba, ds in nhom_cung(refs).items():
        Q, s = xu_ly_nhom(base, ts, refs, pos, bo_ba, ds)
        tin.append(s)
        if Q is not None:
            for n, q in zip(ds, Q.tolist()):
                vt[n] = tuple(q)
    return vt, tin


def vi_tri_cung(base, duong_mhclo, pos):
    _, ts, refs = mhclo.doc_mhclo(duong_mhclo)
    return dung_vi_tri_cung(base, ts, refs, pos)
