"""Ham do cho do_sai_so_video.py: camera uoc luong + sai so chieu lai, gia toc, truot chan, do dai xuong.

12 khop so sanh (thu tu chung): hong T/P, goi T/P, co chan T/P, vai T/P, khuyu T/P, co tay T/P.
"""
import numpy as np

TEN_12 = ["hong_T", "hong_P", "goi_T", "goi_P", "cchan_T", "cchan_P",
          "vai_T", "vai_P", "khuyu_T", "khuyu_P", "ctay_T", "ctay_P"]
BVH_12 = ["leftUpperLeg", "rightUpperLeg", "leftLowerLeg", "rightLowerLeg", "leftFoot", "rightFoot",
          "leftUpperArm", "rightUpperArm", "leftLowerArm", "rightLowerArm", "leftHand", "rightHand"]
COCO_12 = [11, 12, 13, 14, 15, 16, 5, 6, 7, 8, 9, 10]
H36M_12 = [4, 1, 5, 2, 6, 3, 11, 14, 12, 15, 13, 16]
# xuong H36M (ten, a, b) de do do dai; cap trai/phai dung cho doi xung
XUONG = [("dui_T", 4, 5), ("dui_P", 1, 2), ("ongchan_T", 5, 6), ("ongchan_P", 2, 3),
         ("canhtay_T", 11, 12), ("canhtay_P", 14, 15), ("cangtay_T", 12, 13), ("cangtay_P", 15, 16),
         ("hong_T", 0, 4), ("hong_P", 0, 1), ("vai_T", 8, 11), ("vai_P", 8, 14),
         ("eo", 0, 7), ("nguc", 7, 8), ("co_dau", 8, 10)]
NGUONG = 0.3


def _khop_s_t(X, x, w, R2):
    """Moi khung: s, t toi uu (bình phuong nho nhat co trong so) cho x ~ s * X R2^T + t."""
    ws = w.sum(1, keepdims=True).clip(1e-9)
    mX = (w[..., None] * X).sum(1) / ws
    mx = (w[..., None] * x).sum(1) / ws
    P = (X - mX[:, None]) @ R2.T
    xc = x - mx[:, None]
    s = (w * (xc * P).sum(-1)).sum(1) / (w * (P * P).sum(-1)).sum(1).clip(1e-12)
    return s, mx - s[:, None] * (mX @ R2.T), xc, X - mX[:, None]


def _r2_affine(X, x, w):
    """Khoi tao R2: khop affine 2x3 (da tru trong tam tung khung) -> ma tran hang truc chuan gan nhat (SVD)."""
    _, _, xc, Xc = _khop_s_t(X, x, w, np.array([[1.0, 0, 0], [0, -1.0, 0]]))
    m = w.reshape(-1) > 0
    A = np.linalg.lstsq(Xc.reshape(-1, 3)[m], xc.reshape(-1, 2)[m], rcond=None)[0].T
    u, _, vt = np.linalg.svd(A, full_matrices=False)
    return u @ vt


def _xoay_nho(d):
    """Rodrigues: vec truc-goc d (rad) -> ma tran xoay 3x3."""
    g = np.linalg.norm(d)
    if g < 1e-12:
        return np.eye(3)
    k = d / g
    K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
    return np.eye(3) + np.sin(g) * K + (1 - np.cos(g)) * K @ K


def _phan_du(X, x, w, R2):
    s, t, _, _ = _khop_s_t(X, x, w, R2)
    return (np.sqrt(w)[..., None] * (s[:, None, None] * (X @ R2.T) + t[:, None] - x)).reshape(-1)


def camera_co_dinh(X, x, w, vong=40):
    """Chieu vuong goc co ti le: MOT huong camera R2 (2x3) chung cho ca clip, s/t rieng tung khung
    (cho phep camera lia/zoom, khong cho xoay). Toi uu Levenberg-Marquardt tren 3 goc xoay (s, t giai
    dang dong o moi buoc), khoi tao tu khop affine. -> anh chieu [T, J, 2]."""
    R2 = _r2_affine(X, x, w) if (w > 0).sum() >= 4 else np.array([[1.0, 0, 0], [0, -1.0, 0]])
    R = np.vstack([R2, np.cross(R2[0], R2[1])])
    r, lam = _phan_du(X, x, w, R[:2]), 1e-3
    for _ in range(vong):
        J = np.stack([(_phan_du(X, x, w, (R @ _xoay_nho(e))[:2]) - r) / 1e-6 for e in np.eye(3) * 1e-6], 1)
        d = np.linalg.solve(J.T @ J + lam * np.eye(3), -J.T @ r)
        Rm = R @ _xoay_nho(d)
        rm = _phan_du(X, x, w, Rm[:2])
        if rm @ rm < r @ r:
            R, r, lam = Rm, rm, lam / 3
        else:
            lam *= 10
    s, t, _, _ = _khop_s_t(X, x, w, R[:2])
    return s[:, None, None] * (X @ R[:2].T) + t[:, None]


def camera_tung_khung(X, x, w):
    """Nhu camera_co_dinh nhung huong camera rieng tung khung (lac quan hon: hap thu sai huong goc)."""
    return np.concatenate([camera_co_dinh(X[f:f + 1], x[f:f + 1], w[f:f + 1], 20) for f in range(len(X))])


def sai_so_chieu(X, x, w, cao_px, tung_khung=False):
    """-> (px [N], % chieu cao nguoi [N]) tren cac diem tin cay."""
    p = (camera_tung_khung if tung_khung else camera_co_dinh)(X, x, w)
    e = np.linalg.norm(p - x, axis=-1)
    m = w > 0
    return e[m], (100 * e / cao_px[:, None])[m]


def cao_nguoi_px(c):
    """Chieu cao nguoi trong anh moi khung ~ (dinh mat/tai -> co chan) / 0.93; c = COCO [T,17,3]."""
    dau = np.nanmin(c[:, :5, 1], axis=1)
    chan = np.nanmax(c[:, 15:17, 1], axis=1)
    return ((chan - dau) / 0.93).clip(1.0)


def gia_toc_p95(p, fps):
    """p [T, J, 3] (m) -> p95 do lon gia toc (m/s^2)."""
    a = (p[2:] - 2 * p[1:-1] + p[:-2]) * fps * fps
    return float(np.percentile(np.linalg.norm(a, axis=-1), 95))


def truot_chan(trai, phai):
    """Toc do ngang (mm/khung) cua ban chan dang THAP hon o ca hai khung lien tiep (Y len)."""
    thap = np.where(trai[:, 1] <= phai[:, 1], 0, 1)
    v = []
    for f in range(len(trai) - 1):
        if thap[f] == thap[f + 1]:
            q = (trai, phai)[thap[f]]
            v.append(1000 * np.linalg.norm(q[f + 1, [0, 2]] - q[f, [0, 2]]))
    v = np.asarray(v)
    return float(np.median(v)), float(np.percentile(v, 95))


def do_dai_xuong(p):
    """p H36M [T,17,3] -> {ten: (trung vi m, he so bien thien %)}."""
    r = {}
    for ten, a, b in XUONG:
        d = np.linalg.norm(p[:, a] - p[:, b], axis=-1)
        r[ten] = (float(np.median(d)), float(100 * d.std() / d.mean()))
    return r


def doi_xung(dd):
    """{ten: (m, cv)} -> {cap: |T - P| / TB %}."""
    r = {}
    for ten in dd:
        if ten.endswith("_T"):
            g = ten[:-2]
            a, b = dd[ten][0], dd[g + "_P"][0]
            r[g] = 100 * abs(a - b) / ((a + b) / 2)
    return r


def ti_le_thieu(khung2d):
    """-> (% khung khong co nguoi, % khung tin cay thap: co diem chinh < 0.3 hoac TB < 0.5)."""
    n = len(khung2d)
    rong = sum(1 for k in khung2d if k.get("diem") is None)
    thap = 0
    for k in khung2d:
        if k.get("diem") is not None:
            c = np.asarray(k["diem"])[COCO_12, 2]
            thap += int(c.min() < NGUONG or c.mean() < 0.5)
    return 100 * rong / n, 100 * thap / n


def mpjpe(du, da):
    """du/da [T, J, 3] (m). -> (MPJPE can goc (TB 2 hong) + 1 phep xoay chung, nhu tren + 1 ti le chung,
    PA-MPJPE tung khung) mm."""
    g = lambda p: p - p[:, :2].mean(1, keepdims=True)
    a, b = g(du), g(da)
    u, s, vt = np.linalg.svd(np.einsum("tja,tjb->ab", a, b))
    d = np.sign(np.linalg.det(u @ vt))
    R = u @ np.diag([1, 1, d]) @ vt
    e1 = np.linalg.norm(a @ R - b, axis=-1).mean()
    k = (s * [1, 1, d]).sum() / (a * a).sum()
    e0 = np.linalg.norm(k * a @ R - b, axis=-1).mean()
    e2 = []
    for f in range(len(a)):
        x, y = a[f] - a[f].mean(0), b[f] - b[f].mean(0)
        u, s, vt = np.linalg.svd(x.T @ y)
        d = np.sign(np.linalg.det(u @ vt))
        D = np.diag([1, 1, d])
        R = u @ D @ vt
        k = (s * np.diag(D)).sum() / (x * x).sum()
        e2.append(np.linalg.norm(k * x @ R - y, axis=-1).mean())
    return 1000 * float(e1), 1000 * float(e0), 1000 * float(np.mean(e2))
