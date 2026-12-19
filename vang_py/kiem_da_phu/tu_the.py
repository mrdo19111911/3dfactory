"""Tư thế thử do người kiểm tự dựng (không dùng _phu_tu_the của tác giả). Hệ toạ độ nguồn: z lên, −y là phía trước.

    tao(kh, ten, ChuyenDongNghi) -> ChuyenDong 1 khung (cả hai bên, đối xứng)
    goc_that(kh, W, ben, chi)    -> góc thật (độ) giữa đoạn trên và đoạn dưới đo lại từ ma trận thế giới W (B,4,4)
Bảng TU_THE: tên → (kiểu, góc, xương VRM ở tâm khớp, xương VRM cho "họ", bán kính vùng R (m)).
  "ban_le_tong": khuỷu/gối tới GÓC THẬT giữa hai đoạn (0 = thẳng), trục = pháp tuyến mặt phẳng ba khớp lúc nghỉ
  "goi_them":    gối gập THÊM so với nghỉ (như tác giả khai "gối 120°")
  "dui":         đùi đưa ra trước góc so với nghỉ;  "vai": cánh tay dạng tới góc so với phương buông thẳng (−z)
"""
import numpy as np

TRUOC, SAU, LEN = np.array([0, -1.0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0])
CHI = {"Arm": ("UpperArm", "LowerArm", "Hand"), "Leg": ("UpperLeg", "LowerLeg", "Foot")}

TU_THE = {
    "khuyu_45": ("ban_le_tong", "Arm", 45, "LowerArm", "UpperArm", 0.12),
    "khuyu_90": ("ban_le_tong", "Arm", 90, "LowerArm", "UpperArm", 0.12),
    "khuyu_120": ("ban_le_tong", "Arm", 120, "LowerArm", "UpperArm", 0.12),
    "khuyu_140": ("ban_le_tong", "Arm", 140, "LowerArm", "UpperArm", 0.12),
    "goi_60": ("ban_le_tong", "Leg", 60, "LowerLeg", "UpperLeg", 0.16),
    "goi_120": ("goi_them", "Leg", 120, "LowerLeg", "UpperLeg", 0.16),
    "goi_140": ("ban_le_tong", "Leg", 140, "LowerLeg", "UpperLeg", 0.16),
    "hang_45": ("dui", None, 45, "UpperLeg", None, 0.22),
    "hang_90": ("dui", None, 90, "UpperLeg", None, 0.22),
    "vai_90": ("vai", None, 90, "UpperArm", None, 0.18),
    "vai_150": ("vai", None, 150, "UpperArm", None, 0.18),
}
# Biến thể MỚI (đợt 13 lượt 2, cổng Rust `vai_150` có nhịp vai–đòn theo xuong-dong/src/xuong_don.rs); KHÔNG nằm trong TU_THE nên
# các script cũ duyệt TU_THE giữ nguyên tư thế cũ. "vai_nhip": đòn + cánh tay như xuong_don.rs (lượt 3: trục đòn + lăn ra sau).
TU_THE_MOI = {"vai_150_nhip": ("vai_nhip", None, 150, "UpperArm", None, 0.18)}


def don_xuong_dong(nang_do, nang_nghi_do):
    """Luật nâng đòn của xuong_don.rs (người kiểm chép lại): 0,15·(mềm(E−45°) − mềm(E0−45°)), mềm C¹ 30°, trần 35°."""
    mem = lambda x: (max(x, 0.0) ** 2 / 60.0) if max(x, 0.0) < 30.0 else max(x, 0.0) - 15.0  # noqa: E731
    return min(0.15 * (mem(nang_do - 45.0) - mem(nang_nghi_do - 45.0)), 35.0)


def _dau(kh, vrm):
    return kh.nghi[kh.vi_tri(kh.ten_vrm[vrm]), :3, 3]


def _dat(kh, cd, vrm, truc, goc_do):
    """Xoay xương quanh trục THẾ GIỚI (cha ở nghỉ): độ lệch cục bộ = R0ᵀ·trục, góc."""
    i = kh.vi_tri(kh.ten_vrm[vrm])
    a = kh.nghi[i, :3, :3].T @ (truc / np.linalg.norm(truc))
    g = np.radians(goc_do)
    cd.xoay[0, i] = np.append(a * np.sin(g / 2), np.cos(g / 2))


def goc_nghi(kh, ben, chi):
    t, d, c = (ben + x for x in CHI[chi])
    u, w = _dau(kh, d) - _dau(kh, t), _dau(kh, c) - _dau(kh, d)
    return float(np.degrees(np.arccos(np.clip(u @ w / np.linalg.norm(u) / np.linalg.norm(w), -1, 1))))


def goc_that(kh, W, ben, chi):
    t, d, c = (kh.vi_tri(kh.ten_vrm[ben + x]) for x in CHI[chi])
    u, w = W[d, :3, 3] - W[t, :3, 3], W[c, :3, 3] - W[d, :3, 3]
    return float(np.degrees(np.arccos(np.clip(u @ w / np.linalg.norm(u) / np.linalg.norm(w), -1, 1))))


def _truc_gap(kh, ben, chi):
    t, d, c = (ben + x for x in CHI[chi])
    u, w = _dau(kh, d) - _dau(kh, t), _dau(kh, c) - _dau(kh, d)
    if goc_nghi(kh, ben, chi) > 2.0:
        return np.cross(u, w)
    return np.cross(u, TRUOC if chi == "Arm" else SAU)      # chi thẳng: gập về phía tự nhiên


def _qtg(truc, goc_do):
    a = truc / np.linalg.norm(truc)
    g = np.radians(goc_do)
    return np.append(a * np.sin(g / 2), np.cos(g / 2))


def _qn(p, q):
    (a, b, c, d), (e, f, g, h) = p, q
    return np.array([d * e + a * h + b * g - c * f, d * f - a * g + b * h + c * e, d * g + a * f - b * e + c * h,
                     d * h - a * e - b * f - c * g])


def _vai_nhip(kh, cd, ben, goc):
    """Người kiểm chép `xuong_don.rs::dat_canh_tay_thuan`: q_tg = (d0 × LEN, goc − E0) cho cánh tay; đòn = nâng quanh
    (đòn × LEN) + lăn ra sau quanh ±đòn (0,17 phần vượt 120°); cánh tay cục bộ = q_đòn⁻¹ · q_tg."""
    d, g0 = _g0(kh, ben)
    q_tg = _qtg(np.cross(d, LEN), goc - g0)
    don = _dau(kh, ben + "UpperArm") - _dau(kh, ben + "Shoulder")
    don /= np.linalg.norm(don)
    lan = don if don @ np.cross(LEN, -TRUOC) >= 0 else -don
    mem = lambda x: (max(x, 0.0) ** 2 / 60.0) if max(x, 0.0) < 30.0 else max(x, 0.0) - 15.0  # noqa: E731
    lan_do = min(0.17 * (mem(goc - 120.0) - mem(g0 - 120.0)), 40.0)
    q_don = _qn(_qtg(np.cross(don, LEN), don_xuong_dong(goc, g0)), _qtg(lan, lan_do))
    for vrm, q in ((ben + "Shoulder", q_don), (ben + "UpperArm", _qn(q_don * np.array([-1, -1, -1, 1.0]), q_tg))):
        i = kh.vi_tri(kh.ten_vrm[vrm])
        cd.xoay[0, i] = np.append(kh.nghi[i, :3, :3].T @ q[:3], q[3])


def _g0(kh, ben):
    d = _dau(kh, ben + "LowerArm") - _dau(kh, ben + "UpperArm")
    return d, float(np.degrees(np.arccos(np.clip(-d[2] / np.linalg.norm(d), -1, 1))))


def tao(kh, ten, chuyen_dong_nghi):
    kieu, chi, goc, *_ = TU_THE[ten] if ten in TU_THE else TU_THE_MOI[ten]
    cd = chuyen_dong_nghi(kh, 1, 30.0, ten)
    for ben in ("left", "right"):
        if kieu in ("ban_le_tong", "goi_them"):
            them = goc - goc_nghi(kh, ben, chi) if kieu == "ban_le_tong" else goc
            _dat(kh, cd, ben + CHI[chi][1], _truc_gap(kh, ben, chi), them)
        elif kieu == "dui":
            d = _dau(kh, ben + "LowerLeg") - _dau(kh, ben + "UpperLeg")
            _dat(kh, cd, ben + "UpperLeg", np.cross(d, TRUOC), goc)
        elif kieu == "vai_nhip":
            _vai_nhip(kh, cd, ben, goc)
        else:
            d, g0 = _g0(kh, ben)
            _dat(kh, cd, ben + "UpperArm", np.cross(d, LEN), goc - g0)
    return cd


def goc_kiem(kh, W, ten):
    """Góc đo lại để đối chiếu khai báo: bản lề → góc thật; đùi → góc đùi so với nghỉ; vai → góc so với −z."""
    kieu, chi, *_ = TU_THE[ten] if ten in TU_THE else TU_THE_MOI[ten]
    if kieu.startswith("ban_le") or kieu == "goi_them":
        return goc_that(kh, W, "left", chi)
    a, b = ("UpperLeg", "LowerLeg") if kieu == "dui" else ("UpperArm", "LowerArm")
    i, j = kh.vi_tri(kh.ten_vrm["left" + a]), kh.vi_tri(kh.ten_vrm["left" + b])
    d1 = W[j, :3, 3] - W[i, :3, 3]
    d1 /= np.linalg.norm(d1)
    if kieu == "dui":
        d0 = _dau(kh, "left" + b) - _dau(kh, "left" + a)
        return float(np.degrees(np.arccos(np.clip(d1 @ d0 / np.linalg.norm(d0), -1, 1))))
    return float(np.degrees(np.arccos(np.clip(-d1[2], -1, 1))))
