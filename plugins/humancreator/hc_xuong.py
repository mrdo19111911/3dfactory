"""Lấy khớp xương của newcharmorph cho một lưới đã sinh và viết thành mã BoneDry.

    khop(xuong, dinh)                  -> float64 (J,3): vị trí khớp tính từ chính lưới (đi theo mọi thanh trượt)
    ha_tay(xuong, dinh, do)            -> lưới với hai tay hạ `do` độ (từ dáng chữ T về chữ A), dùng da của gói
    sang_bonedry(p)                    -> đổi (N,3) từ hệ của gói (z lên, mặt −y, x = trái) sang hệ BoneDry
                                          (z lên, mặt +x, y = trái)
    ds_xuong(xuong, khop_bd)           -> [(tên BoneDry, cha, đầu, đuôi, nhãn)…] theo BANG
    ma_bonedry(ds, dong_tac, ...)      -> chuỗi mã .bd hoàn chỉnh: nạp lưới, dựng xương, gắn da, hoạt ảnh

BoneDry tìm xương của dáng đi theo NHÃN (pelvis, spine, chest, head, leg_L/R, foot_L/R, arm_L/R), nên bảng dưới
chỉ cần đặt đúng nhãn; tên xương theo quy ước của BoneDry để các lệnh khác (look_at, swing_attack…) cũng dùng được.
"""
from __future__ import annotations

import numpy as np

# (tên BoneDry, cha BoneDry, xương nguồn lấy ĐẦU, xương nguồn lấy ĐUÔI, nhãn)
# CHỈ gồm các xương mà dáng đi/chạy của BoneDry thật sự điều khiển. Xương nào nhãn lạ (cổ, bả vai, bàn tay…) bị
# BoneDry để ĐỨNG YÊN trong không gian trong khi phần còn lại chuyển động → da bị kéo dãn như cao su. Vì vậy:
# cổ gộp vào đầu, bả vai gộp vào ngực, bàn tay gộp vào cẳng tay (xương cẳng tay kéo dài tới hết bàn tay).
BANG = [
    ("pelvis", None, "spine.001", "spine.001", "pelvis"),
    ("spine", "pelvis", "spine.002", "spine.002", "spine"),
    ("chest", "spine", "spine.003", "spine.003", "chest"),
    ("head", "chest", "neck", "head", "head"),
] + [x for b in ("L", "R") for x in (
    (f"upper_arm_{b}", "chest", f"upper_arm.{b}", f"upper_arm.{b}", f"arm_{b}"),
    (f"forearm_{b}", f"upper_arm_{b}", f"forearm.{b}", f"hand.{b}", f"arm_{b}"),
    (f"thigh_{b}", "pelvis", f"thigh.{b}", f"thigh.{b}", f"leg_{b}"),
    (f"shin_{b}", f"thigh_{b}", f"shin.{b}", f"shin.{b}", f"leg_{b}"),
    (f"foot_{b}", f"shin_{b}", f"foot.{b}", f"foot.{b}", f"foot_{b}"),
)]
# nhãn mà walk_cycle/run_cycle của BoneDry đặt tư thế (đọc từ bonedry-motion/src/locomotion.rs)
NHAN_DUOC_DIEU_KHIEN = {"pelvis", "spine", "chest", "head", "leg_L", "leg_R", "foot_L", "foot_R", "arm_L", "arm_R"}


def khop(xuong, dinh: np.ndarray) -> np.ndarray:
    """Khớp j = Σ trọng số · đỉnh + độ lệch (cùng công thức với newcharmorph.loi.khop)."""
    x = np.asarray(dinh, np.float64)
    tich = x[xuong.k_chi_so] * xuong.k_trong_so[:, None]
    tong = np.add.reduceat(tich, xuong.k_con_tro[:-1], axis=0)
    tong[np.diff(xuong.k_con_tro) == 0] = 0.0          # reduceat trả phần tử kế tiếp cho đoạn rỗng
    return tong + xuong.k_lech


def ha_tay(xuong, dinh: np.ndarray, do: float) -> np.ndarray:
    """Hạ hai cánh tay `do` độ quanh trục trước–sau (trục y của gói). do = 0 → trả bản sao."""
    if not do:
        return np.array(dinh, np.float64)
    from newcharmorph.tu_the import dat_tu_the
    g = np.radians(do)
    return dat_tu_the(xuong, dinh, {"upper_arm.L": (0.0, g, 0.0), "upper_arm.R": (0.0, -g, 0.0)})


def sang_bonedry(p: np.ndarray) -> np.ndarray:
    """Xoay +90° quanh z: mặt (−y) → +x, trái (+x) → +y."""
    p = np.asarray(p, np.float64)
    return np.stack([-p[..., 1], p[..., 0], p[..., 2]], axis=-1)


def sang_goi_cho_glb(p_bd: np.ndarray) -> np.ndarray:
    """Toạ độ BoneDry viết lại trong hệ mà `nguoi3d.xuat.ghi_glb` nhận (nó đổi (x,y,z) → (x,z,−y)), sao cho
    BoneDry đọc GLB ((x,y,z) → (x,−z,y)) ra đúng `p_bd`. Hai phép đổi nghịch nhau nên giữ nguyên."""
    return np.asarray(p_bd, np.float64)


def ds_xuong(xuong, khop_bd: np.ndarray) -> list[tuple]:
    """Đầu/đuôi từng xương của BANG trong hệ BoneDry. Thiếu xương nguồn → ValueError nêu tên."""
    tra = {t: i for i, t in enumerate(xuong.ten)}
    ra = []
    for ten, cha, n_dau, n_duoi, nhan in BANG:
        for n in (n_dau, n_duoi):
            if n not in tra:
                raise ValueError(f"bộ xương của nhân vật không có xương {n!r}")
        k_dau, k_duoi = xuong.khop_dau[tra[n_dau]], xuong.khop_duoi[tra[n_duoi]]
        if k_dau < 0 or k_duoi < 0:
            raise ValueError(f"xương {n_dau!r}/{n_duoi!r} thiếu khớp đầu hoặc đuôi")
        ra.append((ten, cha, khop_bd[k_dau], khop_bd[k_duoi], nhan))
    return ra


def _v(p) -> str:
    return "(" + ", ".join(f"{float(x):.5f}" for x in p) + ")"


def ma_bonedry(ds: list[tuple], dong_tac: str, *, ten: str = "nguoi", do_phan_giai: int = 64, kieu_da: str = "lbs",
               thoi_luong: float = 1.0, fps: int = 30) -> str:
    """Mã BoneDry: lưới đọc từ `--in` (load("-")), xương theo `ds`, gắn da, rồi một đoạn hoạt ảnh lặp."""
    dong = ["// sinh tự động bởi humancreator: xương lấy từ khớp của newcharmorph, đúng với thân vừa sinh",
            'asm = load("-")', f'rig = skeleton("{ten}")']
    for t, cha, dau, duoi, nhan in ds:
        c = f'parent="{cha}", ' if cha else ""
        dong.append(f'  | bone("{t}", {c}head={_v(dau)}, tail={_v(duoi)}, tag="{nhan}")')
    dong.append(f'  | bind_skin(mesh="asm", res={int(do_phan_giai)}, mode="{kieu_da}")')
    dong.append("  | refine_skin(gate=true)")
    dong.append(f'clip = rig | animate(name="dong_tac", duration={thoi_luong:g}, fps={int(fps)}, loop=true)')
    dong.append(f"  | {dong_tac}")
    return "\n".join(dong) + "\n"
