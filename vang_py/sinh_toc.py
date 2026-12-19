"""Golden TOC-2.7: BẢN THAM CHIẾU numpy VIẾT LẠI theo đặc tả VRMC_springBone-1.0 (không dựa mã Rust có sẵn).

Chạy (từ D:\\single-person-v4, env OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8):
    python xuong/vang_py/sinh_toc.py                  # ghi xuong/vang/toc/lo_xo.npz (đã có thì dừng)
    python xuong/vang_py/sinh_toc.py --ra <x.npz>     # ghi chỗ khác (để so băm lần 2)
In SHA-256 của npz. File zip ghi tất định (ngày giờ zip cố định 1980-01-01, `_mo_ta.ngay` cố định).

HỆ: glTF (y lên, +z trước), mét, giây, float64. Ma trận 4×4 hàng-cột numpy, vectơ CỘT (p' = M @ [p,1]).
Quaternion (x, y, z, w). dt = 1/60 cố định, 600 bước; bước n (1..600) dùng t = n·dt; chỉ số 0 = trạng thái đầu (t=0).

CẢNH (xem `dung_canh`): 2 xương gốc chuyển động theo công thức đóng (`ma_tran_goc`): 0 "Dau", 1 "Nguc".
  M(t) = T(p(t)) · Ry(a(t)) · Rx(b(t)) · Rz(c(t)), hằng số trong GOC_* bên dưới.
4 chuỗi × 8 khớp (khớp j = 8c + k); cha khớp k=0 là xương gốc 0, cha khớp k>0 là khớp j−1. Khớp k=0..6 được mô phỏng
(đốt j → j+1); khớp k=7 là ĐUÔI (không mô phỏng, tham số của nó không dùng). Nghỉ cục bộ: t0_j (dịch), q0_j (xoay).
4 collider (cầu / viên nang) gắn xương gốc; offset/tail trong hệ cục bộ xương gắn; mặt nạ chuỗi×collider.

THỨ TỰ MỘT BƯỚC (t = n·dt):
 1. Tính M_b(t) cho 2 xương gốc; collider ra thế giới: A = M_b·tam, B = M_b·duoi (cầu: chỉ A).
 2. Lần lượt chuỗi c = 0..3, trong chuỗi k = 0..6 (gốc → ngọn), khớp j, đốt tới khớp con j+1:
    W_cha = M_goc (k=0) hoặc W_{j-1} ĐÃ cập nhật trong bước này;  dau = W_cha·[t0_j,1];
    Rn = rot(W_cha)·R(q0_j) (hướng nghỉ xoay theo cha HIỆN TẠI);  truc = t0_{j+1}/|t0_{j+1}|;  L = |t0_{j+1}|.
    ke = cur + (cur − prev)·(1 − dragForce) + dt·stiffness·(Rn·truc) + dt·gravityPower·gravityDir
    ke = dau + chuan(ke − dau)·L
    với từng collider i (i tăng dần, chỉ i có mặt nạ[c,i]): P = điểm gần ke nhất trên tâm/đoạn AB (viên nang:
      kẹp u = ((ke−A)·(B−A))/|B−A|² vào [0,1]); d = |ke−P| − (r_i + hitRadius_j);
      nếu d < 0: ke = ke + (ke−P)/|ke−P|·(−d);  ke = dau + chuan(ke − dau)·L   (chiếu lại NGAY sau từng collider)
    prev = cur; cur = ke.
    toi = chuan(Rnᵀ·(ke − dau));  q_j = q0_j ⊗ tu_vecto_don_vi(truc, toi);  W_j = W_cha·T(t0_j)·R(q_j).
 3. Khớp đuôi k=7: q_j = q0_j, W_j = W_cha·T(t0_j)·R(q0_j).
Khởi tạo (t=0): q = q0, cur = prev = vị trí thế giới khớp con ở tư thế nghỉ dưới M(0).
chuan(v): v/|v|; nếu |v| < 1e-12 dùng hướng nghỉ Rn·truc (cho đẩy va chạm: |ke−P| < 1e-12 thì bỏ qua collider đó).
tu_vecto_don_vi(a, b) kiểu three.js: r = a·b + 1; nếu r < 1e-15: r = 0, trục ⊥ a ((−a_y, a_x, 0) nếu |a_x| > |a_z|,
  không thì (0, −a_z, a_y)); ngược lại (x,y,z) = a × b; q = chuẩn hoá (x, y, z, r).
"""
import argparse, hashlib, json, sys, zipfile  # noqa: E401
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chung  # noqa: E402

DT, SO_BUOC, SO_CHUOI, SO_KHOP = 1.0 / 60.0, 600, 4, 8
TAU = 2.0 * np.pi
# Xương gốc: p(t) = (px·sin(τ fx t + φx), py0 + py·sin(τ fy t + φy), pz·sin(τ fz t + φz)); góc a,b,c cùng dạng (biên, tần, pha).
GOC_TEN = ["Dau", "Nguc"]
GOC_P = [[(0.12, 0.8, 0.0), (1.55, 0.04, 1.7, 0.5), (0.08, 0.6, 1.0)],
         [(0.10, 0.8, 0.0), (1.30, 0.03, 1.7, 0.0), (0.06, 0.6, 1.0)]]
GOC_GOC = [[(0.70, 0.5, 0.0), (0.35, 1.1, 0.3), (0.25, 0.7, 2.0)],
           [(0.30, 0.5, 0.0), (0.10, 0.9, 0.0), (0.10, 0.7, 2.0)]]
# Chuỗi (trong hệ xương Dau): điểm đầu, hướng đầu, độ cong (cộng k·cong vào hướng đốt k).
CHUOI_DAU = [(0.05, 0.08, -0.07), (-0.05, 0.08, -0.07), (0.10, 0.02, 0.0), (-0.07, 0.07, 0.04)]
CHUOI_HUONG = [(0.1, -1.0, -0.4), (-0.1, -1.0, -0.4), (0.3, -1.0, 0.05), (-1.0, 0.2, 0.5)]
CHUOI_CONG = [(0.0, 0.0, 0.05), (0.0, 0.0, 0.05), (0.0, 0.0, -0.05), (0.0, -0.15, 0.0)]
# Collider: (loại, xương, tâm, đuôi, bán kính) — tâm/đuôi trong hệ cục bộ xương gắn.
VA_CHAM = [("cau", 0, (0.0, 0.02, 0.0), (0.0, 0.02, 0.0), 0.09),
           ("cau", 0, (0.0, -0.08, 0.03), (0.0, -0.08, 0.03), 0.08),
           ("vien_nang", 1, (0.0, 0.0, 0.0), (0.0, 0.15, 0.0), 0.05),
           ("vien_nang", 1, (-0.2, 0.02, -0.01), (0.2, 0.02, -0.01), 0.07)]
MAT_NA = [[1, 1, 1, 1], [1, 1, 1, 1], [1, 0, 1, 1], [1, 1, 1, 1]]   # [chuỗi, collider]
NGAY_CO_DINH = "2026-12-11"


def chuan(v):
    return v / np.linalg.norm(v)


def q_nhan(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return np.array([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz])


def q_thanh_R(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def q_truc_goc(truc, goc):
    t = chuan(np.asarray(truc, np.float64)) * np.sin(goc / 2)
    return np.array([t[0], t[1], t[2], np.cos(goc / 2)])


def tu_vecto_don_vi(a, b):
    r = float(a @ b) + 1.0
    if r < 1e-15:
        r = 0.0
        x, y, z = (-a[1], a[0], 0.0) if abs(a[0]) > abs(a[2]) else (0.0, -a[2], a[1])
    else:
        x, y, z = np.cross(a, b)
    q = np.array([x, y, z, r])
    return q / np.linalg.norm(q)


def trs(t, q):
    M = np.eye(4)
    M[:3, :3], M[:3, 3] = q_thanh_R(q), t
    return M


def ma_tran_goc(b, t):
    """Ma trận thế giới xương gốc b tại thời điểm t (công thức đóng)."""
    (ax_, fx, phx), (y0, ay, fy, phy), (az_, fz, phz) = GOC_P[b]
    p = (ax_ * np.sin(TAU * fx * t + phx), y0 + ay * np.sin(TAU * fy * t + phy), az_ * np.sin(TAU * fz * t + phz))
    a, bb, c = (A * np.sin(TAU * f * t + ph) for A, f, ph in GOC_GOC[b])
    R = q_thanh_R(q_nhan(q_nhan(q_truc_goc((0, 1, 0), a), q_truc_goc((1, 0, 0), bb)), q_truc_goc((0, 0, 1), c)))
    M = np.eye(4)
    M[:3, :3], M[:3, 3] = R, p
    return M


def dung_canh():
    """Dựng khớp nghỉ (t0, q0, vị trí trong hệ Dau) và tham số khớp. Trả dict mảng."""
    n = SO_CHUOI * SO_KHOP
    t0, q0, p_goc = np.zeros((n, 3)), np.zeros((n, 4)), np.zeros((n, 3))
    cung, keo, luc, r_cham = (np.zeros(n) for _ in range(4))
    huong_trong = np.zeros((n, 3))
    for c in range(SO_CHUOI):
        P = np.array(CHUOI_DAU[c], np.float64)
        Wr = np.eye(3)                                  # xoay nghỉ thế giới (hệ Dau) của cha
        P_cha = np.zeros(3)                             # gốc Dau
        for k in range(SO_KHOP):
            j = c * SO_KHOP + k
            q0[j] = q_truc_goc((1.0, 2.0, 3.0 + c), 0.1 * (k + 1) * (-1) ** c)
            t0[j] = Wr.T @ (P - P_cha)
            p_goc[j] = P
            Wr, P_cha = Wr @ q_thanh_R(q0[j]), P.copy()
            dai = 0.02 + 0.04 * ((3 * k + 2 * c) % 7) / 6.0
            P = P + chuan(np.array(CHUOI_HUONG[c]) + k * np.array(CHUOI_CONG[c])) * dai
            s = min(k, 6) / 6.0
            cung[j] = (1.2, 1.0, 0.8, 2.0)[c] * (1.0 - 0.6 * s)
            keo[j] = (0.6 if c == 3 else 0.5) - 0.3 * s
            luc[j] = (0.4, 0.6, 0.2, 0.8)[c] * (0.5 + 0.5 * s)
            huong_trong[j] = chuan(np.array((0.3, -1.0, 0.2))) if c == 3 else (0.0, -1.0, 0.0)
            r_cham[j] = 0.02 if c == 2 else 0.012 + 0.008 * s
    return dict(t0=t0, q0=q0, p_goc=p_goc, cung=cung, keo=keo, luc=luc, huong_trong=huong_trong, r_cham=r_cham)


def diem_gan(ke, A, B, loai):
    if loai == "cau":
        return A
    AB = B - A
    l2 = AB @ AB
    u = 0.0 if l2 == 0.0 else min(max(((ke - A) @ AB) / l2, 0.0), 1.0)
    return A + AB * u


def mo_phong(cv):
    n = SO_CHUOI * SO_KHOP
    t0, q0 = cv["t0"], cv["q0"]
    M_goc = np.array([[ma_tran_goc(b, i * DT) for b in range(2)] for i in range(SO_BUOC + 1)])
    q = q0.copy()
    W = np.zeros((n, 4, 4))
    cur = np.zeros((n, 3))

    def cap_nhat_W(M0):
        for j in range(n):
            W[j] = (M0 if j % SO_KHOP == 0 else W[j - 1]) @ trs(t0[j], q[j])

    cap_nhat_W(M_goc[0, 0])
    for j in range(n):
        if j % SO_KHOP != SO_KHOP - 1:
            cur[j] = W[j + 1][:3, 3]
    prev = cur.copy()
    ds_mp = np.array([j for j in range(n) if j % SO_KHOP != SO_KHOP - 1])
    ra_duoi = np.zeros((SO_BUOC + 1, len(ds_mp), 3))
    ra_q, ra_vt = np.zeros((SO_BUOC + 1, n, 4)), np.zeros((SO_BUOC + 1, n, 3))
    ra_so_cham = np.zeros(SO_BUOC + 1, np.int32)
    ra_duoi[0], ra_q[0], ra_vt[0] = cur[ds_mp], q, W[:, :3, 3]
    sai_dai = 0.0
    for i in range(1, SO_BUOC + 1):
        A = [M_goc[i, v[1]] @ np.r_[v[2], 1.0] for v in VA_CHAM]
        B = [M_goc[i, v[1]] @ np.r_[v[3], 1.0] for v in VA_CHAM]
        dem = 0
        for j in range(n):
            c, k = divmod(j, SO_KHOP)
            W_cha = M_goc[i, 0] if k == 0 else W[j - 1]
            if k == SO_KHOP - 1:
                q[j] = q0[j]
                W[j] = W_cha @ trs(t0[j], q0[j])
                continue
            dau = (W_cha @ np.r_[t0[j], 1.0])[:3]
            Rn = W_cha[:3, :3] @ q_thanh_R(q0[j])
            L = np.linalg.norm(t0[j + 1])
            truc = t0[j + 1] / L
            huong_nghi = Rn @ truc

            def chieu(p):
                v = p - dau
                d = np.linalg.norm(v)
                return dau + (huong_nghi if d < 1e-12 else v / d) * L

            ke = cur[j] + (cur[j] - prev[j]) * (1.0 - cv["keo"][j]) + DT * cv["cung"][j] * huong_nghi \
                + DT * cv["luc"][j] * cv["huong_trong"][j]
            ke = chieu(ke)
            for ic, (loai, _, _, _, r) in enumerate(VA_CHAM):
                if not MAT_NA[c][ic]:
                    continue
                P = diem_gan(ke, A[ic][:3], B[ic][:3], loai)
                v = ke - P
                dv = np.linalg.norm(v)
                d = dv - (r + cv["r_cham"][j])
                if d < 0.0 and dv >= 1e-12:
                    ke = chieu(ke + v / dv * (-d))
                    dem += 1
            prev[j], cur[j] = cur[j], ke
            toi = chuan(Rn.T @ (ke - dau))
            q[j] = q_nhan(q0[j], tu_vecto_don_vi(truc, toi))
            W[j] = W_cha @ trs(t0[j], q[j])
            sai_dai = max(sai_dai, abs(np.linalg.norm(ke - dau) - L) / L)
        ra_duoi[i], ra_q[i], ra_vt[i], ra_so_cham[i] = cur[ds_mp], q, W[:, :3, 3], dem
    return M_goc, ds_mp, ra_duoi, ra_q, ra_vt, ra_so_cham, sai_dai


def ghi_npz_tat_dinh(duong, vao, ra, mo_ta):
    """Như chung.ghi_vang nhưng zip tất định (date_time cố định) để băm lặp lại được."""
    du = {"_dinh_dang": np.array(chung.DINH_DANG), "_phien_ban": np.array(chung.PHIEN_BAN, np.int32),
          "_truc": np.array("gltf"), "_mo_ta": np.array(json.dumps(mo_ta, ensure_ascii=False))}
    for tt, nhom in (("vao", vao), ("ra", ra)):
        for ten, v in nhom.items():
            du[f"{tt}.{ten}"] = chung._chuan_hoa(f"{tt}.{ten}", v)
    duong.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(duong, "w", zipfile.ZIP_STORED, allowZip64=True) as zf:
        for ten, a in du.items():
            zi = zipfile.ZipInfo(ten + ".npy", date_time=(1980, 1, 1, 0, 0, 0))
            zi.compress_type = zipfile.ZIP_STORED
            with zf.open(zi, "w", force_zip64=True) as f:
                np.lib.format.write_array(f, a, allow_pickle=False)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ra", default=None)
    ds = ap.parse_args()
    duong = Path(ds.ra) if ds.ra else chung.thu_muc_goc() / "toc" / "lo_xo.npz"
    if duong.exists():
        sys.exit(f"LOI: {duong} đã có — không ghi đè")
    cv = dung_canh()
    M_goc, ds_mp, duoi, q, vt, so_cham, sai_dai = mo_phong(cv)
    if not (np.isfinite(duoi).all() and np.isfinite(q).all()):
        sys.exit("LOI: NaN/vô hạn")
    n = SO_CHUOI * SO_KHOP
    vao = {"dt": DT, "so_buoc": SO_BUOC, "xuong_goc.ten": GOC_TEN, "xuong_goc.the_gioi": M_goc,
           "chuoi.khop_dau": np.arange(SO_CHUOI) * SO_KHOP, "chuoi.so_khop": np.full(SO_CHUOI, SO_KHOP),
           "chuoi.xuong_goc": np.zeros(SO_CHUOI, np.int32), "chuoi.mat_na_va_cham": np.array(MAT_NA, bool),
           "khop.cha": np.array([-1 if j % SO_KHOP == 0 else j - 1 for j in range(n)]),
           "khop.nghi_t": cv["t0"], "khop.nghi_q": cv["q0"], "khop.nghi_trong_goc": cv["p_goc"],
           "khop.stiffness": cv["cung"], "khop.drag_force": cv["keo"], "khop.gravity_power": cv["luc"],
           "khop.gravity_dir": cv["huong_trong"], "khop.hit_radius": cv["r_cham"], "khop.mo_phong": ds_mp,
           "va_cham.loai": [v[0] for v in VA_CHAM], "va_cham.xuong": np.array([v[1] for v in VA_CHAM]),
           "va_cham.tam": np.array([v[2] for v in VA_CHAM], np.float64),
           "va_cham.duoi": np.array([v[3] for v in VA_CHAM], np.float64),
           "va_cham.ban_kinh": np.array([v[4] for v in VA_CHAM], np.float64)}
    ra = {"duoi": duoi, "q_cuc_bo": q, "vi_tri_khop": vt, "so_lan_day": so_cham}
    goc = Path(__file__).resolve().parents[2]
    mo_ta = dict(lenh="python xuong/vang_py/sinh_toc.py", ngay=NGAY_CO_DINH, tep_sinh="xuong/vang_py/sinh_toc.py",
                 bam_tep_sinh=chung.bam_tep(Path(__file__).resolve()), he_truc="gltf y lên, mét, giây",
                 quat="xyzw", ghi_chu="tham chiếu viết lại theo đặc tả VRMC_springBone-1.0; xem KHOA_lo_xo.md",
                 python=sys.version.split()[0], numpy=np.__version__)
    ghi_npz_tat_dinh(duong, vao, ra, mo_ta)
    with np.load(duong, allow_pickle=False) as z:
        assert np.array_equal(z["ra.duoi"], duoi)
    h = hashlib.sha256(duong.read_bytes()).hexdigest()
    print(f"tong_lan_day={int(so_cham.sum())} buoc_co_day={int((so_cham > 0).sum())} sai_dai_max={sai_dai:.3e}")
    print(f"{duong.relative_to(goc) if duong.is_relative_to(goc) else duong} sha256={h}")
    print("OK")


if __name__ == "__main__":
    main()
