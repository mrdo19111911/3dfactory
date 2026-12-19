"""Tư thế cho golden miền DA (DA-0.2) — hệ PYTHON (z lên, mặt −y, +x = trái nhân vật). Chỉ dùng dong_hoc/kieu
(đã chốt), KHÔNG import `_phu_tu_the` (đang sửa); công thức khuỷu/gối/háng/vai chép đúng `_phu_tu_the`.

    TU_THE_CHUAN                    17 tên tư thế chuẩn (bảng A của xuong/ke_hoach/02_da.md)
    dung_chuan(kh, nam_tay_moi=False) -> (cd, ghi)   ChuyenDong 17 khung + ghi[tên] = [{xuong, vrm, truc_py, goc_do, cach}]
                                    nam_tay_moi=True: ngón cái MỚI của cổng Rust (đợt 13, `tu_the_chuan/nam_tay_cai.rs`);
                                    vai_150_moi=True: vai 150° có nhịp vai–đòn đúng xuong_don.rs (đợt 13 lượt 3, `vai_150.rs`);
                                    mặc định False = tư thế CŨ đã sinh mọi golden (lbs_antonia, phu*_antonia_f32, nền v4/v5)
    dung_cuc_bo(kh, bang) -> (cd, ghi)  bang = {tên: [(xương, trục CỤC BỘ, góc độ)]} — cho ống giả
    (đo lại góc từ ma trận thế giới: _sinh_da_phu_do_lai.do_lai)

Mọi phép xoay: xoay cục bộ q = trục-góc(R0ᵀ·trục_thế_giới_lúc_nghỉ · góc) của CHÍNH xương (R0 = nghi[:3,:3]),
tức trục gắn vào hệ của cha — đúng nghĩa bản lề; mỗi xương chỉ được đặt một lần.
"""
from __future__ import annotations

import numpy as np

from bo_xuong.dong_hoc import q_tu_truc_goc
from bo_xuong.kieu import chuyen_dong_nghi

LEN, TRAI, TRUOC = np.array([0.0, 0.0, 1.0]), np.array([1.0, 0.0, 0.0]), np.array([0.0, -1.0, 0.0])
BEN = ("left", "right")
TU_THE_CHUAN = ("khuyu_45", "khuyu_70", "khuyu_90", "khuyu_120", "khuyu_140", "goi_120", "hang_90", "vai_90",
                "vai_150", "co_cui_40", "co_ngua_40", "co_xoay_40", "co_nghieng_40", "ngoi_xom", "van_than_45",
                "van_cang_tay_90", "nam_tay")
NGON = ("Index", "Middle", "Ring", "Little")
GOC_NGON = {"Proximal": 80.0, "Intermediate": 95.0, "Distal": 65.0}           # nắm tay: 4 ngón dài
GOC_CAI = {"Metacarpal": 20.0, "Proximal": 35.0, "Distal": 45.0}              # nắm tay: ngón cái (CŨ)
# nắm tay MỚI (đợt 13): (xoắn, gập, dạng) độ của CMC/MCP/IP ngón cái TRÁI theo trục bảng `xuong-dong/src/gioi_han.rs`; phải = gương
# (−xoắn, gập, dạng). = Rust `tu_the_chuan::nam_tay_cai::GOC_CAI_TRAI` (điểm "trung vị + p75" đã qua kiểm độc lập).
GOC_CAI_MOI = {"Metacarpal": (11.6926, -0.1880, -38.8203), "Proximal": (-0.1100, 30.9677, 0.0352),
               "Distal": (-8.1891, 47.2693, -6.8634)}


def _dv(v):
    v = np.asarray(v, np.float64)
    return v / np.linalg.norm(v)


def _goc(u, w) -> float:
    return float(np.degrees(np.arccos(np.clip(_dv(u) @ _dv(w), -1.0, 1.0))))


def _i(kh, vrm):
    return kh.vi_tri(kh.ten_vrm[vrm])


def _dau(kh, vrm):
    return kh.nghi[_i(kh, vrm), :3, 3]


def goc_khop_nghi(kh, b, tren, duoi, con) -> float:
    """Góc gập sẵn lúc nghỉ (độ) giữa đoạn đầu-`tren`→đầu-`duoi` và đầu-`duoi`→đầu-`con` (như _phu_tu_the)."""
    return _goc(_dau(kh, b + duoi) - _dau(kh, b + tren), _dau(kh, b + con) - _dau(kh, b + duoi))


def truc_tu_nhien(kh, b, tren, duoi, con):
    """Trục bản lề tự nhiên = (hướng trên × hướng dưới) lúc nghỉ; chi thẳng (≤ 2°) → trục X của xương dưới."""
    u, w = _dau(kh, b + duoi) - _dau(kh, b + tren), _dau(kh, b + con) - _dau(kh, b + duoi)
    if goc_khop_nghi(kh, b, tren, duoi, con) > 2.0:
        return _dv(np.cross(u, w)), "tự nhiên (trên×dưới, theo đầu khớp)"
    return kh.nghi[_i(kh, b + duoi), :3, 0].copy(), "trục X xương dưới (chi thẳng)"


def _xoay(kh, cd, f, ghi, vrm, truc, goc_do, cach):
    i = _i(kh, vrm)
    if np.any(cd.xoay[f, i] != np.array([0.0, 0.0, 0.0, 1.0])):
        raise RuntimeError(f"xương {kh.ten[i]} bị đặt hai lần")
    a = _dv(truc)
    cd.xoay[f, i] = q_tu_truc_goc(kh.nghi[i, :3, :3].T @ a * np.radians(goc_do))
    ghi.append(dict(xuong=kh.ten[i], vrm=vrm, truc_py=a.tolist(), goc_do=float(goc_do), cach=cach))


def _ban_le(kh, cd, f, ghi, chi, tong, them_cach=""):
    tren, duoi, con = ("UpperArm", "LowerArm", "Hand") if chi == "Arm" else ("UpperLeg", "LowerLeg", "Foot")
    for b in BEN:
        g0 = goc_khop_nghi(kh, b, tren, duoi, con)
        truc, loai = truc_tu_nhien(kh, b, tren, duoi, con)
        _xoay(kh, cd, f, ghi, b + duoi, truc, tong - g0,
              f"{them_cach}gập thêm {tong:g}−{g0:.3f}° (nghỉ) quanh trục {loai}; góc thật = {tong:g}°")


def _hang(kh, cd, f, ghi, goc):
    for b in BEN:
        d = _dv(_dau(kh, b + "LowerLeg") - _dau(kh, b + "UpperLeg"))
        _xoay(kh, cd, f, ghi, b + "UpperLeg", np.cross(d, TRUOC), goc,
              f"đùi ra trước {goc:g}° so với nghỉ, trục = hướng đùi × (0,−1,0) như _phu_tu_the.tu_the_dui")


def don_xuong_dong_do(nang_do, nang_nghi_do):
    """Nâng đòn (độ, so với nghỉ) theo luật `xuong-dong/src/xuong_don.rs::goc_don` (0,15 phần vượt 45°, dốc C¹ 30°,
    trần 35°) — như Rust `tu_the_chuan::vai_nhip::don_xuong_dong_do`."""
    def mem(x):
        x = max(x, 0.0)
        return x * x / 60.0 if x < 30.0 else x - 15.0
    return min(0.15 * (mem(nang_do - 45.0) - mem(nang_nghi_do - 45.0)), 35.0)


def goc_lan_do(nang_do, nang_nghi_do):
    """Xoay ra sau quanh trục dọc đòn (độ) — `xuong_don.rs::goc_lan` (0,17 phần vượt 120°, dốc C¹ 30°, trần 40°)."""
    def mem(x):
        x = max(x, 0.0)
        return x * x / 60.0 if x < 30.0 else x - 15.0
    return min(0.17 * (mem(nang_do - 120.0) - mem(nang_nghi_do - 120.0)), 40.0)


def _cuc_bo(kh, cd, f, ghi, vrm, q_tg, cach):
    """Ghi độ lệch cục bộ = (R0ᵀ·phần véc-tơ của xoay thế giới `q_tg`, w)."""
    i = _i(kh, vrm)
    if np.any(cd.xoay[f, i] != np.array([0.0, 0.0, 0.0, 1.0])):
        raise RuntimeError(f"xương {kh.ten[i]} bị đặt hai lần")
    cd.xoay[f, i] = np.concatenate([kh.nghi[i, :3, :3].T @ q_tg[:3], q_tg[3:]])
    s = np.linalg.norm(q_tg[:3])
    ghi.append(dict(xuong=kh.ten[i], vrm=vrm, truc_py=(q_tg[:3] / max(s, 1e-300)).tolist(),
                    goc_do=float(np.degrees(2 * np.arctan2(s, q_tg[3]))), cach=cach))


def _vai_nhip(kh, cd, f, ghi, goc):
    """Vai `goc` có nhịp vai–đòn ĐÚNG như `xuong-dong/src/xuong_don.rs::dat_canh_tay_thuan` (cổng Rust đợt 13 lượt 3,
    `tu_the_chuan/vai_150.rs`): cánh tay nhận xoay thế giới q_tg = trục-góc(d0 × LEN, goc − E0); đòn q_don =
    trục-góc(đòn × LEN, goc_don) · trục-góc(±đòn, goc_lan) (±: xoay dương đưa phía trên ra sau); cánh tay cục bộ =
    q_don⁻¹ · q_tg. Mỗi bên dùng hướng nghỉ của chính nó (gương)."""
    for b in BEN:
        d0 = _dv(_dau(kh, b + "LowerArm") - _dau(kh, b + "UpperArm"))
        e0 = _goc(d0, -LEN)
        q_tg = q_tu_truc_goc(_dv(np.cross(d0, LEN)) * np.radians(goc - e0))
        don = _dv(_dau(kh, b + "UpperArm") - _dau(kh, b + "Shoulder"))
        lan = don if don @ np.cross(LEN, -TRUOC) >= 0 else -don
        q_don = _qnhan(q_tu_truc_goc(_dv(np.cross(don, LEN)) * np.radians(don_xuong_dong_do(goc, e0))),
                       q_tu_truc_goc(lan * np.radians(goc_lan_do(goc, e0))))
        lien = q_don * np.array([-1.0, -1.0, -1.0, 1.0])
        _cuc_bo(kh, cd, f, ghi, b + "Shoulder", q_don, "nhịp vai–đòn: nâng + lăn ra sau theo xuong_don.rs")
        _cuc_bo(kh, cd, f, ghi, b + "UpperArm", _qnhan(lien, q_tg), f"cánh tay phần còn lại; tổng nâng {goc:g}°")


def _vai(kh, cd, f, ghi, goc):
    for b in BEN:
        d = _dv(_dau(kh, b + "LowerArm") - _dau(kh, b + "UpperArm"))
        g0 = _goc(d, -LEN)
        _xoay(kh, cd, f, ghi, b + "UpperArm", np.cross(d, LEN), goc - g0,
              f"dạng tay tới {goc:g}° so với buông (−z): xoay {goc:g}−{g0:.3f}° quanh hướng cánh tay × (0,0,1) "
              "như _phu_tu_the.tu_the_vai (KHÔNG chia cho xương đòn)")


def _co(kh, cd, f, ghi, truc, goc, ten):
    for x in ("neck", "head"):
        _xoay(kh, cd, f, ghi, x, truc, goc / 2, f"{ten}: {goc:g}° chia đều neck/head quanh trục thế giới cố định")


def _ngoi_xom(kh, cd, f, ghi):
    _hang(kh, cd, f, ghi, 120.0)
    _ban_le(kh, cd, f, ghi, "Leg", 140.0, "ngồi xổm gối: ")
    for b in BEN:
        u = _dau(kh, b + "Foot") - _dau(kh, b + "LowerLeg")
        w = _dau(kh, b + "Toes") - _dau(kh, b + "Foot")
        _xoay(kh, cd, f, ghi, b + "Foot", np.cross(u, w), -30.0,
              "cổ chân gập mu 30° = −30° quanh (cẳng chân × bàn chân) lúc nghỉ (theo đầu khớp)")


def _qnhan(a, b):
    """Tích Hamilton hai quaternion (x, y, z, w)."""
    (x1, y1, z1, w1), (x2, y2, z2, w2) = a, b
    return np.array([w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2, w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
                     w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2, w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2])


def truc_bang_cai(nghi, phai):
    """(R0, d, g, a) theo trục bảng giới hạn (như Rust `nam_tay_cai::truc_bang_cai`, hệ Python: TRUOC = (0,−1,0),
    LEN = (0,0,1)); `nghi` = ma trận nghỉ 4×4 của xương."""
    y = _dv(nghi[:3, 1])
    z0 = nghi[:3, 2]
    z = _dv(z0 - (z0 @ y) * y)
    r0 = np.stack([np.cross(y, z), y, z], 1)
    lb = _dv(np.cross(y, TRUOC)) * (-1.0 if phai else 1.0)
    g = np.cross(y, _dv(lb - 0.6 * TRUOC))
    if np.linalg.norm(g) < 0.3 and np.linalg.norm(np.cross(y, lb)) > np.linalg.norm(g):
        g = np.cross(y, lb)
    g = _dv(g)
    a = np.cross(y, g)
    return r0, y, g, (a if g @ LEN >= 0 else -a)


def q_truc_bang(tr, tgd):
    """Độ lệch cục bộ (x,y,z,w) có đúng (xoắn, gập, dạng) độ: w = swing(g·gập + a·dạng) · twist(d, xoắn) (thế giới
    lúc nghỉ), cục bộ = (R0ᵀ·phần véc-tơ, w.w); kèm (trục thế giới, góc độ) để ghi."""
    r0, y, g, a = tr
    w = _qnhan(q_tu_truc_goc(g * np.radians(tgd[1]) + a * np.radians(tgd[2])), q_tu_truc_goc(y * np.radians(tgd[0])))
    s = np.linalg.norm(w[:3])
    truc, goc = (w[:3] / s if s > 1e-15 else LEN), np.degrees(2 * np.arctan2(s, w[3]))
    return np.concatenate([r0.T @ w[:3], w[3:]]), truc, goc


def _nam_tay_cai_moi(kh, cd, f, ghi, b):
    phai = b == "right"
    for dot, tgd in GOC_CAI_MOI.items():
        i = _i(kh, b + "Thumb" + dot)
        if np.any(cd.xoay[f, i] != np.array([0.0, 0.0, 0.0, 1.0])):
            raise RuntimeError(f"xương {kh.ten[i]} bị đặt hai lần")
        g3 = (-tgd[0], tgd[1], tgd[2]) if phai else tgd
        q, truc, goc = q_truc_bang(truc_bang_cai(kh.nghi[i], phai), g3)
        cd.xoay[f, i] = q
        ghi.append(dict(xuong=kh.ten[i], vrm=b + "Thumb" + dot, truc_py=truc.tolist(), goc_do=float(goc),
                        cach=f"ngón cái MỚI: (xoắn, gập, dạng) = {g3} độ theo trục bảng gioi_han.rs"))


def _nam_tay(kh, cd, f, ghi, moi=False):
    for b in BEN:
        for ng in NGON:
            for dot, g in GOC_NGON.items():
                i = _i(kh, b + ng + dot)
                _xoay(kh, cd, f, ghi, b + ng + dot, kh.nghi[i, :3, 0], g, "quanh trục X cục bộ của đốt (+ = về lòng)")
        if moi:
            _nam_tay_cai_moi(kh, cd, f, ghi, b)
            continue
        y1, y2 = (kh.nghi[_i(kh, b + "Thumb" + d), :3, 1] for d in ("Metacarpal", "Proximal"))
        truc = _dv(np.cross(y1, y2))
        for dot, g in GOC_CAI.items():
            _xoay(kh, cd, f, ghi, b + "Thumb" + dot, truc, g,
                  "ngón cái: quanh trục tự nhiên Y(Metacarpal) × Y(Proximal) lúc nghỉ (gập sẵn 10,4°)")


def _dat(kh, cd, f, ghi, ten, nam_tay_moi=False, vai_150_moi=False):
    if ten.startswith("khuyu_"):
        _ban_le(kh, cd, f, ghi, "Arm", float(ten.split("_")[1]))
    elif ten == "goi_120":
        _ban_le(kh, cd, f, ghi, "Leg", 120.0)
    elif ten == "hang_90":
        _hang(kh, cd, f, ghi, 90.0)
    elif ten == "vai_150" and vai_150_moi:
        _vai_nhip(kh, cd, f, ghi, 150.0)
    elif ten.startswith("vai_"):
        _vai(kh, cd, f, ghi, float(ten.split("_")[1]))
    elif ten.startswith("co_"):
        truc, goc = {"cui": (TRAI, 40.0), "ngua": (TRAI, -40.0), "xoay": (LEN, 40.0), "nghieng": (TRUOC, 40.0)}[
            ten.split("_")[1]]
        _co(kh, cd, f, ghi, truc, goc, ten)
    elif ten == "ngoi_xom":
        _ngoi_xom(kh, cd, f, ghi)
    elif ten == "van_than_45":
        for x in ("spine", "chest", "upperChest"):
            _xoay(kh, cd, f, ghi, x, LEN, 15.0, "vặn thân 45° chia đều 3 xương quanh trục đứng (0,0,1), sang trái")
    elif ten == "van_cang_tay_90":
        for b, dau in (("left", 1.0), ("right", -1.0)):
            _xoay(kh, cd, f, ghi, b + "LowerArm", kh.nghi[_i(kh, b + "LowerArm"), :3, 1], 90.0 * dau,
                  "vặn quanh trục Y (dọc) của cẳng tay; trái +90°, phải −90° (đối xứng gương)")
    elif ten == "nam_tay":
        _nam_tay(kh, cd, f, ghi, nam_tay_moi)
    else:
        raise ValueError(ten)


def dung_chuan(kh, nam_tay_moi=False, vai_150_moi=False):
    cd = chuyen_dong_nghi(kh, len(TU_THE_CHUAN), 30.0, "tu_the_chuan_17")
    ghi = {}
    for f, ten in enumerate(TU_THE_CHUAN):
        ghi[ten] = []
        _dat(kh, cd, f, ghi[ten], ten, nam_tay_moi, vai_150_moi)
    return cd, ghi


def dung_cuc_bo(kh, bang: dict):
    cd = chuyen_dong_nghi(kh, len(bang), 30.0, "tu_the_ong")
    ghi = {}
    for f, (ten, ds) in enumerate(bang.items()):
        ghi[ten] = []
        for xuong, truc, goc in ds:
            i = kh.vi_tri(xuong)
            cd.xoay[f, i] = q_tu_truc_goc(_dv(truc) * np.radians(goc))
            ghi[ten].append(dict(xuong=xuong, truc_cuc_bo=list(map(float, truc)), goc_do=float(goc)))
    return cd, ghi
