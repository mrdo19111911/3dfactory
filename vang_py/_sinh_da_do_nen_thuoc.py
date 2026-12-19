"""DA-3.15 — thước MỘT ô của cổng da, bản Python (đáp án nền N). CÙNG định nghĩa với Rust
`xuong/crates/xuong-do-da/src/cong/do_o.rs` + `cong/ban_kinh_vung.rs` (không đọc Rust; hai bên viết theo cùng luật):
  - Vùng chọn ở TƯ THẾ NGHỈ quanh tâm khớp c0 = đầu xương: đỉnh cùng bên với c0 (|c0.x| > 1e-3), khớp xa (tên VRM có
    Lower/Hand/Foot/Toes/Thumb/Index/Middle/Ring/Little) thêm "≥ 0,5 trọng số trên cây con của xương cha".
  - Nhóm tam giác đếm (lật, xuyên, nếp, giãn, bẹp, cạnh): cả 3 đỉnh cách c0 < R. Lồi/lõm: đỉnh cách c0 < R_mỏm
    (không đỉnh nào → R). R, R_mỏm theo LOẠI KHỚP × tỉ lệ cỡ người s = cao / CAO_THAM_CHIEU (luật chung; Antonia s = 1
    đúng từng bit nên ra đúng số cũ). Khớp không có trong bảng: R = max(dài xương, dài xương cha) (tự tỉ lệ).
  - Thước v4 (DA-2.10 vòng 2) — CHỈ khớp NGÓN (tên VRM có Thumb/Index/Middle/Ring/Little): R_mỏm = C_MOM_NGON × dài
    đốt của vùng (thay 0,07·s), và bỏ khỏi tập lồi/lõm đỉnh có ≥ 0,5 trọng số trên CON CHÁU của đốt (đốt sau, xương
    sửa của khớp sau — theo cây xương, không tên). Khớp khác giữ nguyên thước v3.
  - Xuyên (thước v3, DA-3.15 vòng 3): cặp tự xuyên ở tư thế, bỏ mọi tam giác thuộc cặp cắt/gần chạm lúc nghỉ.
  - Chỉ số: V/V0 = `bo_xuong.do_da.the_tich_doan` (đoạn tu..den), r/r0 = `do_da.ban_kinh_nho_nhat` (đoạn 0..1, 16
    lát); lật XOAY TRỘN, giãn/bẹp/cạnh, nếp, lồi/lõm = `_sinh_da_do_chi_so` (SOI_DA).
  - Toàn cục: lệch T/P (cặp gương lúc nghỉ ≤ 1e-5 m, đỉnh x > 1e-4, chỉ tư thế đối xứng), |V/V0 − 1| thân (bỏ
    thành phần liên thông < 2 % SỐ ĐỈNH).
Khoảng cách chọn vùng tính f32 như Rust (đỉnh/khung golden f32 nên trùng biên).
"""
from __future__ import annotations

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from scipy.spatial import cKDTree

import _sinh_da_do_chi_so as cs
from bo_xuong import do_da

F = np.float32
# Chiều cao (trục y glTF, lưới nghỉ, f32) của Antonia mặc định — nhân vật mà bảng bán kính dưới đây được định nghĩa.
CAO_THAM_CHIEU = F(1.74681342)
# (chuỗi con trong tên VRM, R vùng đếm m, R mỏm m) ở cỡ tham chiếu. Thứ tự = thứ tự xét (như Rust).
BANG_BAN_KINH = [("LowerArm", 0.12, 0.07), ("LowerLeg", 0.16, 0.10), ("UpperLeg", 0.22, 0.16),
                 ("UpperArm", 0.18, 0.12), ("Shoulder", 0.18, 0.12)]
CO_DAU = (0.17, 0.07)                       # neck / head (hộp SOI_DA 0,17; mỏm mặc định 7 cm)
BAN_KINH_MOM_KHAC = 0.07
KHOP_NGON = ("Thumb", "Index", "Middle", "Ring", "Little")
# R_mỏm khớp ngón = 0,5 × dài đốt: khớp kế sau nằm cách tâm đúng 1 dài đốt, nên hai vùng mỏm liền nhau chỉ chạm ở
# trung điểm đốt, không bao mu khớp kế bên (chọn theo hình học một lần, không dò theo số đo).
C_MOM_NGON = 0.5
KHOP_XA = ("Lower", "Hand", "Foot", "Toes", "Thumb", "Index", "Middle", "Ring", "Little")
DUNG_SAI_GUONG = 1e-5
# Nới phép thử cắt (tỉ lệ toạ độ trọng tâm, không thứ nguyên) khi tìm cặp cắt/gần chạm lúc nghỉ.
NONG_CHAM = 1e-3
TI_LE_BO_THAN = float(F(0.02))   # như Rust (f32 0,02 đổi f64)


def cao(dinh) -> np.float32:
    y = np.asarray(dinh).astype(F)[:, 1]
    return F(y.max() - y.min())


def ti_le_co(dinh) -> np.float32:
    return F(cao(dinh) / CAO_THAM_CHIEU)


def ten_vrm_cua(kh) -> dict:
    """{chỉ số xương: tên VRM}."""
    return {kh.vi_tri(b): v for v, b in kh.ten_vrm.items()}


def ban_kinh(kh, i, s):
    """(R vùng đếm, R mỏm) f32 của xương i ở tỉ lệ cỡ s."""
    ten = ten_vrm_cua(kh).get(i, "")
    for con, r, rm in BANG_BAN_KINH:
        if con in ten:
            return F(F(r) * s), F(F(rm) * s)
    if ten in ("neck", "head"):
        return F(F(CO_DAU[0]) * s), F(F(CO_DAU[1]) * s)
    c = kh.cha[i]
    dai = max(F(kh.dai[i]), F(kh.dai[c]) if c >= 0 else F(0))
    rm = F(F(C_MOM_NGON) * F(kh.dai[i])) if la_ngon(ten) else F(F(BAN_KINH_MOM_KHAC) * s)
    return F(dai), rm


def la_ngon(ten) -> bool:
    return any(s in ten for s in KHOP_NGON)


def _cay_con(kh, i):
    m = np.zeros(kh.so_xuong, bool)
    m[i] = True
    for j in range(i + 1, kh.so_xuong):
        if kh.cha[j] >= 0 and m[kh.cha[j]]:
            m[j] = True
    return m


def _w_tren(nv, nhanh):
    """Tổng trọng số (f64) của mỗi đỉnh trên các xương thuộc mặt nạ `nhanh`."""
    return (nv.da.trong_so.astype(np.float64) * nhanh[nv.da.chi_so]).sum(1)


def _dinh_hop_le(nv, i, c0):
    p = nv.dinh.astype(F)
    ben = np.sign(c0[0]) if abs(c0[0]) > F(1e-3) else F(0)
    ok = np.ones(len(p), bool) if ben == 0 else p[:, 0] * ben > 0
    kh = nv.khung
    ten = ten_vrm_cua(kh).get(i, "")
    if any(s in ten for s in KHOP_XA) and kh.cha[i] >= 0:
        ok &= _w_tren(nv, _cay_con(kh, int(kh.cha[i]))) >= 0.5
    return ok


def _dinh_xa_hon(nv, i):
    """Khớp ngón: đỉnh có ≥ 0,5 trọng số trên con cháu (trừ chính) của đốt i; khớp khác: không đỉnh nào."""
    if not la_ngon(ten_vrm_cua(nv.khung).get(i, "")):
        return np.zeros(len(nv.dinh), bool)
    con = _cay_con(nv.khung, i)
    con[i] = False
    return _w_tren(nv, con) >= 0.5


def chon_vung(nv, i, s):
    """dict(c0, R, Rm, tam (T,3), dv) — chọn ở nghỉ cho vùng xương i."""
    c0 = nv.khung.nghi[i, :3, 3].astype(F)
    R, Rm = ban_kinh(nv.khung, i, s)
    ok = _dinh_hop_le(nv, i, c0)
    d = nv.dinh.astype(F) - c0
    kc = np.sqrt(d[:, 0] * d[:, 0] + d[:, 1] * d[:, 1] + d[:, 2] * d[:, 2])
    trong = ok & (kc < R)
    tam = nv.tam[trong[nv.tam].all(1)]
    mom = ok & ~_dinh_xa_hon(nv, i)
    dv = np.where(mom & (kc < Rm))[0]
    if len(dv) == 0:
        Rm, dv = R, np.where(mom & (kc < R))[0]
    return dict(c0=c0, R=R, Rm=Rm, tam=tam, dv=dv)


def do_o(nv, vung, tu, den, M, W, x):
    """Mọi chỉ số của một ô. vung = chon_vung(...); M/W = ma trận da/thế giới tư thế; x = đỉnh đã gắn."""
    i, tam, x0 = vung["i"], vung["tam"], nv.dinh
    v0 = do_da.the_tich_doan(nv, x0, i, tu, den)
    r0 = do_da.ban_kinh_nho_nhat(nv, x0, i, 16, 0.0, 1.0)
    o = dict(v=do_da.the_tich_doan(nv, x, i, tu, den) / max(v0, 1e-30),
             r=do_da.ban_kinh_nho_nhat(nv, x, i, 16, 0.0, 1.0) / max(r0, 1e-30), so_tam=len(tam))
    if len(tam):
        so, _ = cs.lat_va_gian(nv, M, x, tam)
        o.update(lat=so["lat"], gian2=so["gian_tren_2"], bep05=so["bep_duoi_0.5"], canh_max=so["canh_max"],
                 canh_min=so["canh_min"], nep=cs.nep_gat(x0, x, tam)[0], xuyen=xuyen_them(x0, x, tam))
    else:
        o.update(lat=0, gian2=0, bep05=0, canh_max=0.0, canh_min=0.0, nep=0, xuyen=0)
    m = cs.loi_lom(x0, x, vung["dv"], vung["c0"].astype(np.float64), W[i, :3, 3], float(vung["Rm"]))
    o.update(loi=m["loi_xa_nhat_mm"], lom=m["lom_nhat_mm"], R=float(vung["R"]), Rm=float(vung["Rm"]))
    return o


def cap_cham_nghi(x0, tam, nong=NONG_CHAM):
    """Tam giác (chỉ số trong `tam`) thuộc một cặp không chung đỉnh CẮT HOẶC GẦN CHẠM lúc nghỉ: phép thử
    Möller–Trumbore nới (u, v > −nong; u+v < 1+nong; t ∈ (−nong, 1+nong); |a| > 1e-18), pha rộng hộp bao gồm biên."""
    P = x0[tam]
    i, j = cs._cap_hop_chong(P.min(1), P.max(1))
    chung = (tam[i][:, :, None] == tam[j][:, None, :]).any((1, 2))
    i, j = i[~chung], j[~chung]
    cat = np.zeros(len(i), bool)
    for a, b in ((i, j), (j, i)):
        for k in range(3):
            cat |= cs._doan_cat_tam(P[a, k], P[a, (k + 1) % 3], P[b], -nong)
    m = np.zeros(len(tam), bool)
    m[i[cat]] = m[j[cat]] = True
    return m


def xuyen_them(x0, x, tam):
    """Xuyên thêm (thước v3): số cặp tự xuyên ở tư thế mà CẢ HAI tam giác không thuộc cặp cắt/gần chạm lúc nghỉ
    (`cap_cham_nghi`) — bỏ hẳn mắt/răng/lưới chồng sẵn, không còn nhạy làm tròn 1e-7 m. Cùng luật Rust
    `xuyen::xuyen_them_bo_cham_nghi`."""
    bo = cap_cham_nghi(x0, tam)
    c = cs.cap_tu_xuyen(x, tam)
    return int((~bo[c[:, 0]] & ~bo[c[:, 1]]).sum()) if len(c) else 0


def bang_guong(dinh):
    """(chỉ số đỉnh i được xét, đỉnh gương j) — cặp gần ảnh (−x, y, z) nhất, cách ≤ 1e-5 m, chỉ đỉnh x > 1e-4."""
    kc, j = cKDTree(dinh).query(dinh * [-1, 1, 1])
    i = np.where((kc <= DUNG_SAI_GUONG) & (dinh[:, 0] > 1e-4))[0]
    return i, j[i]


def lech_tp_mm(x, cap):
    i, j = cap
    return float(np.linalg.norm(x[j] * [-1, 1, 1] - x[i], axis=1).max() * 1000) if len(i) else 0.0


def tam_than(nv):
    """Tam giác của các thành phần liên thông có ≥ 2 % số đỉnh."""
    n, t = len(nv.dinh), nv.tam.astype(np.int64)
    e = np.concatenate([t[:, [0, 1]], t[:, [1, 2]]])
    _, nhan = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), (n, n)), directed=False)
    dem = np.bincount(nhan)
    return nv.tam[(dem[nhan] >= TI_LE_BO_THAN * n)[nv.tam[:, 0]]]
