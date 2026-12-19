"""DA-0.3 — đổi nhân vật sang hệ glTF (chính xác từng bit: chỉ hoán vị + đổi dấu) và đóng gói đầu vào golden."""
from __future__ import annotations

import numpy as np

import chung
from bo_xuong.kieu import BoKhung, NhanVatKhung


def ma_tran_gltf(M):
    """Ma trận da / biến đổi tuyệt đối (…,4,4) Python → glTF: C4·M·C4ᵀ (chính xác, C4 là hoán vị có dấu)."""
    return chung.C4 @ np.asarray(M, np.float64) @ chung.C4.T


def sang_gltf(nv) -> NhanVatKhung:
    """Bản sao nv trong hệ glTF: đỉnh (x, z, −y), ma trận nghỉ C4·nghi. Da/tam/tên/cha/lớp giữ nguyên."""
    kh = nv.khung
    k2 = BoKhung(list(kh.ten), kh.cha.copy(), chung.doi_truc_ma_tran(kh.nghi), kh.dai.copy(), list(kh.lop),
                 dict(kh.ten_vrm), {})
    return NhanVatKhung(chung.doi_truc_diem(nv.dinh), nv.tam, k2, nv.da)


def da_csr(da):
    """Da (N,K) → CSR: con_tro (N+1) int32, xuong int32, trong_so float32; bỏ ô trọng số 0, giữ thứ tự cột k
    (LBS cộng dồn theo đúng thứ tự này cho kết quả trùng bit với bo_xuong.dong_hoc.lbs)."""
    m = da.trong_so > 0
    con_tro = np.concatenate([[0], np.cumsum(m.sum(1))]).astype(np.int32)
    return {"con_tro": con_tro, "xuong": da.chi_so[m].astype(np.int32), "trong_so": da.trong_so[m].astype(np.float32)}


def vao_khung(nv_g, tien_to: str) -> dict:
    """Khoá vao.<tien_to>.khung.* và vao.<tien_to>.da.* cho một biến thể (tat / bat)."""
    kh = nv_g.khung
    ra = {f"{tien_to}.khung.ten": list(kh.ten), f"{tien_to}.khung.cha": kh.cha.astype(np.int32),
          f"{tien_to}.khung.nghi": kh.nghi, f"{tien_to}.khung.dai": kh.dai, f"{tien_to}.khung.lop": list(kh.lop),
          f"{tien_to}.khung.vrm_ten": sorted(kh.ten_vrm),
          f"{tien_to}.khung.vrm_xuong": np.array([kh.vi_tri(kh.ten_vrm[t]) for t in sorted(kh.ten_vrm)], np.int32)}
    ra.update({f"{tien_to}.da.{k}": v for k, v in da_csr(nv_g.da).items()})
    return ra


def md5_mang(a) -> str:
    """md5 của dtype + shape + byte C-order (để kiểm tất định)."""
    import hashlib
    a = np.ascontiguousarray(a)
    return hashlib.md5(f"{a.dtype.str}{a.shape}".encode() + a.tobytes()).hexdigest()


MO_TA_KHOA = (
    "Hệ trục glTF (m, y lên, mặt +z); đổi từ Python bằng hoán vị có dấu nên chính xác từng bit. Mọi chỉ số tính "
    "TRỰC TIẾP trên mảng glTF đã lưu. Biến thể: tat = 54 xương chính, da 8 xương/đỉnh; bat = có xương phụ "
    "(them_xoan + them_sua_khop + ph.nuong), da cắt 4 xương/đỉnh (cat_trong_so). "
    "vao.tam (T,3); vao.dinh_nghi (N,3) f64; vao.<bien>.dinh_moi = lbs(dinh_nghi, da, ma_tran_da) (f64, tính trên "
    "glTF); vao.<bien>.ma_tran_da = C4·M·C4ᵀ, vao.<bien>.the_gioi = C4·W; da CSR (con_tro/xuong/trong_so, bỏ ô 0). "
    "vao.nhom.<g>.tam = chỉ số tam giác của vùng cắt (chọn ở hệ Python bằng hộp quanh khớp trên đỉnh bat); "
    "vao.vung.<v>.<bien>.{xuong,tu,den,tam} = do_da.tam_doan; vao.ban_kinh.<r>.<bien>.{xuong,dinh,lat} = lát của "
    "do_da.ban_kinh_cac_lat (16 lát, bỏ lát < 3 đỉnh). ra.<bien>.nhom.<g>.*: lat/bep/gian (+ mat_na_* theo tam "
    "giác của vao.nhom.<g>.tam), canh_min/max, xuyen_moi (cặp chỉ số tam giác TOÀN CỤC, i<j), xuyen_them = "
    "len(xuyen_moi) − len(ra.nhom.<g>.xuyen_nghi), nep_canh (cặp đỉnh) / nep_moi, loi_mm/lom_mm, lech_tp_mm.")
