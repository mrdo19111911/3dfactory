"""Golden xương phụ CẤU HÌNH #14 (DA-2.9 → DA-5.2) cho nền cổng v5: `xuong/vang/da/phu14_antonia_f32.npz`.

Cấu hình (= Rust `xuong_phu::cau_hinh::CauHinhPhu::DE_XUAT_14`): K_TRAN 0,10 · RONG 2,0 · SO_VONG 3 · nới vùng trộn
dai = vanh = 1,0. Dựng như `phu_antonia_f32` (đầu vào ép f32, `_sinh_da_phu_f32.nv_f32`, 17 tư thế `dung_chuan`):
    xoắn → bản lề → khớp cầu (bo_xuong.phu, `can_bang` bị THAY TẠM bằng bản k_tran = 0,10 trong lúc gọi; file
    bo_xuong không sửa) → nới (`_sinh_da_do_nen_noi.noi_tat_ca`) → `phu.nuong` → đổi trục glTF + tự kiểm (`_sinh_da_phu_lbs.tinh`).

    dung(cau_hinh) -> (vao, ra, bao, so_xuong)   cau_hinh ∈ CAU_HINH; khoá như phu_antonia_f32 (khung_phu.*, da_phu.*,
                                                  the_gioi.<tt>, ma_tran_da.<tt>, vao.dinh, vao.tam, vao.tu_the.ten)
    kiem_v1() -> float          tự kiểm: cấu hình "v1" dựng lại phu_antonia_f32 (lệch ma trận da lớn nhất, phải 0)
    sinh(ghi_de=False) -> Path  ghi phu14_antonia_f32.npz (đã có → giữ nguyên, trừ ghi_de)
"""
from __future__ import annotations

import contextlib
import functools
from pathlib import Path

import numpy as np

import chung
import _sinh_da_do_nen_noi as noi
import _sinh_da_phu_f32 as F
import _sinh_da_phu_lbs as L
import _sinh_da_phu_tu_the as TT

VP = Path(__file__).resolve().parent
CA = "phu14_antonia_f32"
# tên → (k_tran, nới dai, nới vanh). RONG = 2,0 và SO_VONG = 3 là hằng của bo_xuong (không đổi ở cả hai cấu hình).
CAU_HINH = {"v1": (0.15, 0.0, 0.0), "14": (0.10, 1.0, 1.0)}


@contextlib.contextmanager
def _k_tran(k):
    """Thay tạm `can_bang` mà `phu.them_sua_khop` và `_phu_khop.them_khop_cau` gọi bằng bản trần `k` (như Rust
    `CauHinhPhu.k_tran` truyền cho bản lề và khớp cầu)."""
    from bo_xuong import _phu_can, _phu_khop, phu
    cu = (phu.can_bang, _phu_khop.can_bang)
    moi = functools.partial(_phu_can.can_bang, k_tran=k)
    phu.can_bang = _phu_khop.can_bang = moi
    try:
        yield
    finally:
        phu.can_bang, _phu_khop.can_bang = cu


def dung(cau_hinh="14"):
    from sinh_da_phu import antonia
    from bo_xuong import phu
    k, d, v = CAU_HINH[cau_hinh]
    L.NGUONG = F.NGUONG_TU_KIEM
    nv = F.nv_f32(antonia())
    cd, _ = TT.dung_chuan(nv.khung)
    with _k_tran(k):
        p = phu.them_sua_khop(phu.them_xoan(nv))
    p = noi.noi_tat_ca(p, d, v, k)
    if np.abs(p.dinh - nv.dinh).max() != 0:
        raise RuntimeError("dựng xương phụ đổi lưới nghỉ")
    nv_g, _, W, Mda, _, bao = L.tinh(p, phu.nuong(nv, p, cd))
    vao = {"dinh": nv_g.dinh, "tam": nv_g.tam, "tu_the.ten": list(TT.TU_THE_CHUAN)}
    nvp = L.vao_nhan_vat(nv_g)
    ra = {"khung_phu." + x[6:]: y for x, y in nvp.items() if x.startswith("khung.")}
    ra.update({"da_phu." + x[3:]: y for x, y in nvp.items() if x.startswith("da.")})
    for f, t in enumerate(TT.TU_THE_CHUAN):
        ra[f"the_gioi.{t}"], ra[f"ma_tran_da.{t}"] = W[f], Mda[f]
    return vao, ra, bao, p.khung.so_xuong


def kiem_v1() -> float:
    """Dựng lại cấu hình v1 bằng đúng đường này, so `phu_antonia_f32` (khung, da, ma trận da 17 tư thế)."""
    _, ra, _, _ = dung("v1")
    z = np.load(chung.thu_muc_goc() / "da" / "phu_antonia_f32.npz", allow_pickle=False)
    lech = 0.0
    for x, y in ra.items():
        g = z["ra." + x]
        if g.dtype.kind in "U":
            if list(g) != list(y):
                raise RuntimeError(f"v1 khác phu_antonia_f32 ở {x}")
            continue
        lech = max(lech, float(np.abs(np.asarray(y, np.float64) - g.astype(np.float64)).max()))
    return lech


def sinh(ghi_de=False) -> Path:
    p = chung.thu_muc_goc() / "da" / f"{CA}.npz"
    if p.exists() and not ghi_de:
        return p
    lech_v1 = kiem_v1()
    print(f"tự kiểm: cấu hình v1 dựng lại phu_antonia_f32 lệch {lech_v1:.3g}", flush=True)
    if lech_v1 > 1e-12:
        raise RuntimeError(f"đường dựng v1 lệch phu_antonia_f32 {lech_v1:.3g} > 1e-12")
    vao, ra, bao, so = dung("14")
    tep = [VP / f for f in ("_sinh_da_do_nen_phu14.py", "_sinh_da_do_nen_noi.py", "_sinh_da_phu_f32.py",
                            "_sinh_da_phu_lbs.py", "_sinh_da_phu_tu_the.py", "sinh_da_phu.py", "chung.py")]
    import _sinh_da_phu_b as B
    mt = chung.mo_ta_chuan("python xuong/vang_py/sinh_da_do_nen.py --phu bat14 --k 6", tep + B.tep_phu())
    mt.update(cau_hinh=dict(k_tran=0.10, rong=2.0, so_vong=3, noi_dai=1.0, noi_vanh=1.0, ten="CauHinhPhu::DE_XUAT_14"),
              so_xuong_phu=int(so), tu_kiem={t: d for t, d in bao}, lech_v1=lech_v1, md5_phu=B.md5_phu(),
              ghi_chu="ĐẦU VÀO ÉP f32 như phu_antonia_f32; nới vùng trộn = bản Python của Rust vung_tron.rs")
    return chung.ghi_vang("da", CA, vao, ra, mt)
