"""Danh sách ca của miền XUAT và cách dựng (nhân vật hệ Python + chuyển động + K ghi) cho từng ca.

    CA: dict tên → tham số          dung_ca(ten) -> (nv_py, [ChuyenDong py], K_ghi, tep_nguon_them, ghi_chu)
Ca ngẫu nhiên: bo_xuong._glb_thu (seed `hat` cố định). Ca `gia`: bo_xuong.gia. Ca người thật: CHỈ nguồn mặc định của
bo_xuong.ghep.nap_nguon (newcharmorph/du_lieu/antonia_e.npz): `nguoi_k8` nạp lại đúng cách đó mà KHÔNG import
ghep/phu (không xương phụ); `nguoi_phu` dùng chính ghep.nap_nguon + bo_xuong.phu (có xương phụ, như ghep.dung_nguoi).
"""
from __future__ import annotations

from pathlib import Path

# so_k = số xương/đỉnh của da nguồn; K = so_xuong_moi_dinh truyền cho ghi_glb (0 = đủ dùng); cd = [(số khung, hat, lật dấu)]
CA = {
    "ng_g1_k4_s4": dict(so_xuong=12, so_goc=1, so_k=4, so_dinh=150, hat=11, K=4, cd=[(6, 11, False)]),
    "ng_g3_k8_s4": dict(so_xuong=16, so_goc=3, so_k=8, so_dinh=200, hat=12, K=4, cd=[(8, 12, False)]),
    "ng_g1_k8_s8_lat": dict(so_xuong=20, so_goc=1, so_k=8, so_dinh=180, hat=13, K=8, cd=[(10, 13, True)]),
    "ng_g3_k12_s0": dict(so_xuong=24, so_goc=3, so_k=12, so_dinh=160, hat=14, K=0, cd=[(7, 14, False)]),
    "ng_g1_k12_s8_2cd": dict(so_xuong=16, so_goc=1, so_k=12, so_dinh=150, hat=15, K=8,
                             cd=[(6, 15, False), (9, 25, True)]),
    "ng_g3_k4_s8_lat": dict(so_xuong=10, so_goc=3, so_k=4, so_dinh=120, hat=16, K=8, cd=[(12, 16, True)]),
    "ng_g1_b300_k4": dict(so_xuong=300, so_goc=1, so_k=4, so_dinh=400, hat=17, K=4, cd=[(5, 17, False)]),
    "ng_g3_b260_k8_s0_2cd": dict(so_xuong=260, so_goc=3, so_k=8, so_dinh=300, hat=18, K=0,
                                 cd=[(4, 18, False), (6, 28, True)]),
    "gia": dict(K=4, so_khung=16),
    "nguoi_k8": dict(K=8, ha_tay_do=50.0, fps=15.0),
    "nguoi_phu": dict(K=8, ha_tay_do=50.0, fps=15.0),
}


def tep_nguon_mac_dinh() -> Path:
    """Đúng đường dẫn mặc định của bo_xuong.ghep.nap_nguon (du_lieu=None)."""
    import newcharmorph
    return Path(newcharmorph.__file__).resolve().parent / "du_lieu" / "antonia_e.npz"


def _ca_ngau_nhien(p):
    from bo_xuong._glb_thu import chuyen_dong_ngau_nhien, nhan_vat_ngau_nhien
    nv = nhan_vat_ngau_nhien(p["so_xuong"], p["so_goc"], p["so_k"], p["so_dinh"], p["hat"])
    cds = [chuyen_dong_ngau_nhien(nv, f, h, lat) for f, h, lat in p["cd"]]
    ghi = (f"_glb_thu.nhan_vat_ngau_nhien(so_xuong={p['so_xuong']}, so_goc={p['so_goc']}, so_k={p['so_k']}, "
           f"so_dinh={p['so_dinh']}, hat={p['hat']}); chuyen_dong_ngau_nhien(nv, so_khung, hat, lat_dau) với "
           f"{p['cd']}; ghi_glb(so_xuong_moi_dinh={p['K']})")
    return nv, cds, [], ghi


def _ca_gia(p):
    from bo_xuong.gia import chuyen_dong_gia, nhan_vat_gia
    nv = nhan_vat_gia()
    return nv, [chuyen_dong_gia(nv, p["so_khung"])], [], (
        f"gia.nhan_vat_gia() + chuyen_dong_gia(nv, {p['so_khung']}); ghi_glb(so_xuong_moi_dinh={p['K']})")


def _ca_nguoi(p):
    """Như ghep.dung_nguoi(phu=False, mat=False, dong_tac di_bo) nhưng fps 15 để ≤ 24 khung; K nguồn = k_nguon(8) = 8."""
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    from bo_xuong import tu_ncm
    from bo_xuong._dong_di import di_bo
    tep = tep_nguon_mac_dinh()
    if not tep.is_file():
        raise FileNotFoundError(f"không thấy nguồn mặc định {tep}")
    nv = tu_ncm.tu_newcharmorph(nap_nhan_vat_npz(str(tep)), None, ha_tay_do=p["ha_tay_do"], so_xuong_moi_dinh=8)
    cd = di_bo(nv.khung, fps=p["fps"])
    if cd.so_khung > 24:
        raise RuntimeError(f"chuyển động người thật {cd.so_khung} khung > 24")
    return nv, [cd], [tep], (f"nguồn mặc định antonia_e.npz; tu_newcharmorph(nguon, None, ha_tay_do={p['ha_tay_do']}, "
                             f"so_xuong_moi_dinh=8); dong_tac.di_bo(khung, fps={p['fps']}) → {cd.so_khung} khung; "
                             f"không xương phụ, không nút gạt mặt; ghi_glb(so_xuong_moi_dinh={p['K']}, ten='nhan_vat')")


def _ca_nguoi_phu(p):
    """Như ghep.dung_nguoi(phu=True, mat=False, so_xuong_moi_dinh=8) nhưng di_bo fps 15 (≤ 24 khung): nguồn mặc định
    ghep.nap_nguon(None) → tu_newcharmorph(K nguồn = ghep.k_nguon(8)) → phu.them_sua_khop(phu.them_xoan(nv)) → phu.nuong."""
    from bo_xuong import ghep, phu as ph, tu_ncm
    from bo_xuong._dong_di import di_bo
    tep = tep_nguon_mac_dinh()
    nv0 = tu_ncm.tu_newcharmorph(ghep.nap_nguon(None), None, ha_tay_do=p["ha_tay_do"],
                                 so_xuong_moi_dinh=ghep.k_nguon(p["K"]))
    cd0 = di_bo(nv0.khung, fps=p["fps"])
    nv = ph.them_sua_khop(ph.them_xoan(nv0))
    cd = ph.nuong(nv0, nv, cd0)
    if cd.so_khung > 24:
        raise RuntimeError(f"chuyển động người thật {cd.so_khung} khung > 24")
    p["so_xuong_thuc"], p["so_xuong_chinh"] = nv.khung.so_xuong, nv0.khung.so_xuong
    return nv, [cd], [tep], (f"ghep.nap_nguon(None) (antonia_e.npz); tu_newcharmorph(ha_tay_do={p['ha_tay_do']}, "
                             f"so_xuong_moi_dinh=ghep.k_nguon({p['K']})); di_bo(fps={p['fps']}) → {cd.so_khung} khung; "
                             f"phu.them_sua_khop(phu.them_xoan(nv)) + phu.nuong → {nv.khung.so_xuong} xương "
                             f"({nv0.khung.so_xuong} chính + {nv.khung.so_xuong - nv0.khung.so_xuong} phụ); "
                             f"không nút gạt mặt; ghi_glb(so_xuong_moi_dinh={p['K']}, ten='nhan_vat')")


def dung_ca(ten):
    """→ (nv_py, cds_py, K_ghi, tep_nguon_them, ghi_chu, tep_bo_xuong_dung)."""
    p = CA[ten]
    if ten == "gia":
        nv, cds, tep, ghi = _ca_gia(p)
        dung = ["gia", "kieu", "dong_hoc"]
    elif ten == "nguoi_k8":
        nv, cds, tep, ghi = _ca_nguoi(p)
        dung = ["tu_ncm", "_tu_ncm_khung", "ten_vrm", "_dong_di", "_dong_chan", "_dong_tay", "_dong_xoay",
                "_dong_khop", "ghep", "kieu", "dong_hoc"]
    elif ten == "nguoi_phu":
        nv, cds, tep, ghi = _ca_nguoi_phu(p)
        goc_bx = Path(__file__).resolve().parents[2] / "bo_xuong"
        dung = ["tu_ncm", "_tu_ncm_khung", "ten_vrm", "_dong_di", "_dong_chan", "_dong_tay", "_dong_xoay",
                "_dong_khop", "ghep", "phu"] + sorted(f.stem for f in goc_bx.glob("_phu_*.py")) + ["kieu", "dong_hoc"]
    else:
        nv, cds, tep, ghi = _ca_ngau_nhien(p)
        dung = ["_glb_thu", "kieu", "dong_hoc"]
    return nv, cds, p["K"], tep, ghi, dung
