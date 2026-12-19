"""Golden `nguon/khung` (hệ Python, f64): luật bo_xuong._tu_ncm_khung — thứ tự cha trước, đầu/đuôi/tâm, ma trận nghỉ.

    ca_khung(nguon, rng) -> (vao, ra, ghi_chu)
Ca:
  thu_tu.<ca>          thu_tu_cha_truoc: dung (đã đúng), cha_sau_con (tay), tron (Antonia xáo trộn), vong_2 / vong_3
                       (vòng lặp → ra.thu_tu.<ca>.loi = True, không có .ket_qua)
  antonia_h0/_h45      Antonia tham số mặc định, hạ tay 0° / 45° (LBS nguồn), khớp tính lại trên lưới đã hạ:
                       vao: cha, khop_dau, khop_duoi, c (khớp) → ra: dau, duoi, tam, nghi, dai, luat, x_gap
  suy_bien.<ca>        dung_nghi trên khung tự dựng: thang, song_song, khong_cha, truc_trung (vao: cha, dau, duoi)
`luat[b]` ∈ {1, 2, 3, 4}: luật trục gập đã áp (4 = Z mặc định −y); `x_gap[b]` = X trước khi tính Z (NaN nếu luật 4);
`dau_z[b]` = −1 nếu _chon_dau đã đảo dấu Z, +1 nếu giữ (NaN-free; luật 4 → 0).
"""
from __future__ import annotations

import numpy as np

from bo_xuong import _tu_ncm_khung as tk
from bo_xuong import ten_vrm
from bo_xuong.tu_ncm import _ha_tay, _sinh_luoi, khop_tu_luoi, tu_newcharmorph


def _luat(b, cha, dau, duoi, y, x_cha):
    """Viết lại _truc_gap để biết LUẬT nào áp được; trả (x hoặc None, số luật)."""
    p, S = cha[b], tk.SAT
    uv = [np.cross(y[p], y[b])] if p >= 0 and np.linalg.norm(dau[b] - duoi[p]) < S else []
    con = [k for k in range(len(cha)) if cha[k] == b and np.linalg.norm(dau[k] - duoi[b]) < S]
    if len(con) == 1:
        uv.append(np.cross(y[b], y[con[0]]))
    if uv:
        n = max(uv, key=np.linalg.norm)
        if np.linalg.norm(n) >= tk.SIN_GAP:
            return n / np.linalg.norm(n), 1
    if p >= 0:
        ae = [k for k in range(len(cha)) if cha[k] == p and k != b and np.dot(y[k], y[b]) >= tk.COS_SONG_SONG]
        if len(ae) >= 2:
            gan = min(ae, key=lambda k: np.linalg.norm(dau[k] - dau[b]))
            x = tk._bo_doc(dau[gan] - dau[b], y[b])
            if x is not None:
                return x, 2
        x = tk._bo_doc(x_cha, y[b])
        return (x, 3) if x is not None else (None, 4)
    return None, 4


def nghi_va_luat(cha, dau, duoi, ten_ca):
    """dung_nghi của Python + bảng luật/X/dấu Z từ bản viết lại; tự kiểm X trùng _truc_gap (≤ 0, tuyệt đối)."""
    nghi, dai = tk.dung_nghi(cha, dau, duoi)
    y = (duoi - dau) / dai[:, None]
    B = len(cha)
    luat, xg, dz = np.zeros(B, np.int32), np.full((B, 3), np.nan), np.zeros(B, np.int32)
    for b in range(B):
        x_cha = nghi[cha[b], :3, 0] if cha[b] >= 0 else None
        x, luat[b] = _luat(b, cha, dau, duoi, y, x_cha)
        x0 = tk._truc_gap(b, cha, dau, duoi, y, x_cha)
        if (x is None) != (x0 is None) or (x is not None and not np.array_equal(x, x0)):
            raise RuntimeError(f"{ten_ca}: luật viết lại lệch _truc_gap ở xương {b}")
        if x is not None:
            xg[b] = x
            z = np.cross(x, y[b])
            dz[b] = -1 if not np.array_equal(tk._chon_dau(z), z) else 1
    return nghi, dai, luat, xg, dz


def _thu_tu(rng, cha_an):
    perm = np.concatenate([[0], 1 + rng.permutation(len(cha_an) - 1)])      # xáo, gốc vẫn đứng đầu
    moi = np.empty_like(perm)
    moi[perm] = np.arange(len(perm))                                       # moi[cũ] = mới
    cha_tron = np.where(cha_an[perm] >= 0, moi[np.maximum(cha_an[perm], 0)], -1)
    ca = {"dung": cha_an, "cha_sau_con": np.array([3, -1, 1, 1, 0, 2, -1, 6]), "tron": cha_tron,
          "vong_2": np.array([-1, 2, 1]), "vong_3": np.array([1, 2, 0, -1])}
    vao, ra = {}, {}
    for t, c in ca.items():
        vao[f"thu_tu.{t}.cha"] = np.asarray(c, np.int32)
        try:
            ra[f"thu_tu.{t}.ket_qua"] = tk.thu_tu_cha_truoc(c).astype(np.int32)
            ra[f"thu_tu.{t}.loi"] = False
        except ValueError:
            ra[f"thu_tu.{t}.loi"] = True
    return vao, ra


def _suy_bien():
    """4 khung tự dựng (đầu, đuôi tính bằng m); trả {ca: (cha, dau, duoi)}."""
    O, a = np.zeros(3), np.array
    thang = (a([-1, 0, 1, 2]), a([O, [.1, 0, 0], [.2, 0, 0], [.35, 0, 0]]),
             a([[.1, 0, 0], [.2, 0, 0], [.3, 0, 0], [.45, 0, 0]]))       # nối tiếp thẳng hàng; 2→3 không nối
    dau = [O, [0, 0, .1]] + [[x, 0, .1] for x in (-.02, 0, .02)] + [[.02, 0, .15]]
    duoi = [[0, 0, .1], [0, 0, .12]] + [[x, -.005, .16] for x in (-.02, 0, .02)] + [[.02, -.005, .2]]
    song_song = (a([-1, 0, 1, 1, 1, 4]), a(dau), a(duoi))                 # 3 ngón ∥ cùng cha + một đốt nối
    khong_cha = (a([-1, -1, -1, -1]), a([O, [.3, 0, 0], [0, .3, 0], [0, 0, .3]]),
                 a([[0, 0, .2], [.3, -.2, 0], [.2, .3, 0], [0, 0, .5]]))   # nhiều gốc; xương 1 dọc −y (trục phụ trùng)
    truc_trung = (a([-1, 0, 1, 2, 3]), a([O, [0, 0, .2], [.2, 0, .2], [.5, 0, .5], [.6, .2, .5]]),
                  a([[0, 0, .2], [.2, 0, .2], [.4, 0, .2], [.5, .2, .5], [.6, .2, .6]]))
    # 0↑ rồi 1 → +x nối tiếp (X = +y, Z ⟂ hướng trước → chọn dấu theo LEN), 2 thẳng tiếp 1 (thừa hưởng X = +y),
    # 3 không nối, dọc +y: X cha ∥ Y → luật 4, Z mặc định −y lại ∥ Y → khung_xuong_tu_dau_duoi dùng trục dự phòng
    return {"thang": thang, "song_song": song_song, "khong_cha": khong_cha, "truc_trung": truc_trung}


def ca_khung(nguon, rng):
    r = nguon.xuong
    cha_an = np.asarray(r.cha, np.int64)
    vao, ra = _thu_tu(rng, cha_an)
    tom = [f"thu_tu: {[(k, bool(v)) for k, v in ra.items() if k.endswith('.loi')]}"]
    dinh0, _ = _sinh_luoi(nguon, {})
    for h in (0, 45):
        dinh = _ha_tay(r, dinh0, h, ten_vrm.anh_xa(r.ten)) if h else dinh0
        c = khop_tu_luoi(r, dinh)
        kd, ku = np.asarray(r.khop_dau, np.int64), np.asarray(r.khop_duoi, np.int64)
        dau, duoi, tam = tk.dau_duoi(cha_an, kd, ku, c)
        nghi, dai, luat, xg, dz = nghi_va_luat(cha_an, dau, duoi, f"antonia_h{h}")
        ref = tu_newcharmorph(nguon, None, ha_tay_do=h, so_xuong_moi_dinh=8).khung
        if not (np.array_equal(ref.nghi, nghi) and np.array_equal(ref.dai, dai)):
            raise RuntimeError(f"antonia_h{h}: nghi khác tu_newcharmorph")
        p = f"antonia_h{h}"
        vao.update({f"{p}.ten": np.array(r.ten, np.str_), f"{p}.cha": cha_an.astype(np.int32),
                    f"{p}.khop_dau": kd.astype(np.int32), f"{p}.khop_duoi": ku.astype(np.int32), f"{p}.c": c,
                    f"{p}.ha_tay_do": float(h)})
        ra.update({f"{p}.dau": dau, f"{p}.duoi": duoi, f"{p}.tam": tam, f"{p}.nghi": nghi, f"{p}.dai": dai,
                   f"{p}.luat": luat, f"{p}.x_gap": xg, f"{p}.dau_z": dz})
        tom.append(f"{p}: luật {np.bincount(luat, minlength=5)[1:].tolist()} (1..4), đảo dấu Z {int((dz < 0).sum())}")
    for t, (cha, dau, duoi) in _suy_bien().items():
        dau, duoi = np.asarray(dau, float), np.asarray(duoi, float)
        nghi, dai, luat, xg, dz = nghi_va_luat(cha, dau, duoi, t)
        p = f"suy_bien.{t}"
        vao.update({f"{p}.cha": np.asarray(cha, np.int32), f"{p}.dau": dau, f"{p}.duoi": duoi})
        ra.update({f"{p}.nghi": nghi, f"{p}.dai": dai, f"{p}.luat": luat, f"{p}.x_gap": xg, f"{p}.dau_z": dz})
        tom.append(f"{p}: luật {luat.tolist()}, dấu Z {dz.tolist()}")
    return vao, ra, tom
