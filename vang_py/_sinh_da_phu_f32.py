"""Nhóm B bản ĐẦU VÀO ÉP f32: đáp án xương phụ `phu_<ca>_f32.npz` (cạnh `phu_<ca>.npz`, KHÔNG ghi đè file cũ).

Lý do (kiem/bien_ban/DA-2.4.toml, DA-2.7.toml): Rust (`NhanVat`, `BoKhung`, `ChuyenDong`) lưu đỉnh, khung nghỉ, độ dài,
bằng f32; đáp án cũ sinh từ đầu vào f64 nên da lệch tới ~2,6e-6 chỉ vì làm tròn đầu vào. Ở đây mọi
đầu vào đó được ép f64→f32→f64 TRƯỚC khi chạy bo_xuong.phu, nên Rust phải trùng ở ngưỡng gốc của 02_da.md.

    nv_f32(nv) -> NhanVatKhung      dinh, khung.nghi, khung.dai ép f32 (tam, da, hinh, meta giữ nguyên)
    sinh(antonia, mo_ta, tep_nguon) -> (ds_tep, bao)   ống, vai, háng, Antonia (17 tư thế, tách file theo tư thế)
"""
from __future__ import annotations

import numpy as np

import _sinh_da_phu_b as B
import _sinh_da_phu_lbs as L
import _sinh_da_phu_tu_the as TT

MO_TA_F32 = ("ĐẦU VÀO ÉP f32: dinh, khung.nghi, khung.dai được làm tròn f64→f32→f64 trước khi chạy "
             "bo_xuong.phu (đúng những gì NhanVat/BoKhung/ChuyenDong của Rust lưu f32); tư thế (xoay q) dựng từ khung đã ép, giữ f64 "
             "(dong_hoc vs FK numpy thuần lệch ~7e-8 vì khối xoay của nghỉ ép f32 không còn trực chuẩn tuyệt đối "
             "(nghịch đảo vs chuyển vị) → ngưỡng tự kiểm nới 1e-9 → NGUONG_TU_KIEM); mọi phép tính sau đó vẫn f64. "
             "Bản đầu vào f64 là phu_<ca>.npz (giữ nguyên). Lý do: kiem/bien_ban/DA-2.4.toml, DA-2.7.toml")


NGUONG_TU_KIEM = 1e-6


def ep(a) -> np.ndarray:
    return np.asarray(a, np.float64).astype(np.float32).astype(np.float64)


def nv_f32(nv):
    from bo_xuong.kieu import BoKhung, NhanVatKhung
    k = nv.khung
    k2 = BoKhung(list(k.ten), k.cha.copy(), ep(k.nghi), ep(k.dai), list(k.lop), dict(k.ten_vrm), dict(k.meta))
    return NhanVatKhung(ep(nv.dinh), nv.tam.copy(), k2, nv.da, dict(nv.hinh), dict(nv.meta))


def sinh(antonia, mo_ta, tep_nguon):
    """antonia: hàm dựng nhân vật mặc định; mo_ta(ca, **them) -> dict; tep_nguon: file nguồn Antonia."""
    from bo_xuong._phu_khop_gia import hang_gia, vai_gia
    from bo_xuong._phu_ong import ong_thu
    L.NGUONG = NGUONG_TU_KIEM
    md5_dau = B.md5_phu()
    ra_tep, bao_all = [], {}
    nv_a = nv_f32(antonia())
    cd_a, ghi_a = TT.dung_chuan(nv_a.khung)
    for ca, nv, bang in (("phu_ong_f32", nv_f32(ong_thu()), B.TU_THE_ONG),
                         ("phu_vai_f32", nv_f32(vai_gia()), B.TU_THE_VAI),
                         ("phu_hang_f32", nv_f32(hang_gia()), B.TU_THE_HANG), ("phu_antonia_f32", nv_a, None)):
        cd, ghi = (cd_a, ghi_a) if bang is None else TT.dung_cuc_bo(nv.khung, bang)
        ds_ten = list(TT.TU_THE_CHUAN if bang is None else bang)
        vao, ra, bao, so_phu = B.ca_phu(nv, cd, ds_ten)
        md5_cuoi = B.md5_phu()
        mt = mo_ta(ca, B.tep_phu() + ([tep_nguon] if bang is None else []), tam=True, dau_vao="f32",
                   md5_phu=md5_cuoi, nguon_phu_doi_giua_chung=md5_cuoi != md5_dau, tu_kiem={t: d for t, d in bao},
                   so_xuong_goc=nv.khung.so_xuong, so_xuong_phu=so_phu, tu_the=ghi if bang else "như lbs_antonia",
                   ban_f64=f"da/{ca[:-4]}.npz", ep_f32=MO_TA_F32, nguong_tu_kiem=NGUONG_TU_KIEM,
                   ghi_chu="ĐẦU VÀO ÉP f32. phu.them_sua_khop(phu.them_xoan(nv)) mặc định, k_toi_da=None; cd nướng = "
                           "phu.nuong; ra.da.* = bộ ba (đỉnh, xương, w float32) của Da sau khi thêm phụ; ra.phu_json = "
                           "khung.meta['phu'] nguyên văn (số vô hướng, không đổi trục)")
        ra_tep += L.ghi(ca, vao, ra, mt, ds_ten)
        bao_all[ca] = bao
        if md5_cuoi != md5_dau:
            print(f"CẢNH BÁO: file phu đổi giữa chừng khi sinh {ca}")
    return ra_tep, bao_all
