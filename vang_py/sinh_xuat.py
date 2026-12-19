"""Sinh golden miền XUAT — mục KIEM-2.2: xuong/vang/xuat/<ca>.glb (GLB do Python ghi) + <ca>.npz + KHOA.md.

Chạy từ D:\\single-person-v4 (Bash):
    OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4 SP4_GOC='D:\\single-person-v4' \\
        python xuong/vang_py/sinh_xuat.py                  # mọi ca + KHOA.md
    ... python xuong/vang_py/sinh_xuat.py --ca gia         # một ca (lặp --ca để chọn nhiều)
Đáp án: bo_xuong.xuat_glb.ghi_glb (không vrm, hinh=True, ten="nhan_vat") + bo_xuong.dong_hoc (chỉ đọc).
`vao.*` theo quy ước Rust/chung (nghi = C4·M, ChuyenDong.xoay giữ nguyên, tinh_tien chỉ đổi ở gốc).
`ra.*` ở quy ước bộ xuất RUST (không đổi trục khi ghi). Công thức GLB Python → Rust: xem _sinh_xuat_glb.py và KHOA.md:
    W_r = W_glb·C4 ; gốc L_r = L_glb·C4 ; xương con L_r = C4ᵀ·L_glb·C4 ; IBM_r = C4ᵀ·IBM_glb ; đỉnh/pháp tuyến/da giữ.
Tự kiểm mỗi ca: (1) ra.* (tính trực tiếp) == GLB Python đã chuyển theo công thức; (2) dựng lại lưới CHỈ từ npz đã
ghi (TRS → thế giới → ·IBM → da bảng K) == ra.luoi* ≤ 1e-5 m; (3) sai_so_vong_kin_mm của chính GLB Python (in ra).
"""
from __future__ import annotations

import argparse, json, os, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
sys.path.insert(0, str(GOC))

import chung  # noqa: E402
import _sinh_xuat_doi as doi  # noqa: E402
import _sinh_xuat_glb as glb  # noqa: E402
import _sinh_xuat_kiem as kiem  # noqa: E402
from _sinh_loi_fk import doi_truc_cd, doi_truc_nv  # noqa: E402
from _sinh_xuat_ca import CA, dung_ca  # noqa: E402
from bo_xuong._glb_thu import sai_so_vong_kin_mm  # noqa: E402
from bo_xuong._glb_xuong import cat_trong_so  # noqa: E402
from bo_xuong.kieu import Da, NhanVatKhung  # noqa: E402
from bo_xuong.xuat_glb import ghi_glb  # noqa: E402

MIEN, NGUONG_TU_KIEM, TRAN_MB, TRAN_GIAY = "xuat", 1e-5, 200.0, 300.0
LENH = "python xuong/vang_py/sinh_xuat.py"
VP = Path(__file__).resolve().parent
TEP_XUAT = ["xuat_glb", "_glb_dem", "_glb_xuong", "_glb_luoi", "_glb_hoat_anh", "_glb_vrm", "doc_glb", "_glb_thu",
            "dong_hoc", "kieu"]
TEP_SINH = ["sinh_xuat.py", "_sinh_xuat_ca.py", "_sinh_xuat_doi.py", "_sinh_xuat_glb.py", "_sinh_xuat_kiem.py",
            "_sinh_xuat_khoa.py", "_sinh_loi_fk.py", "_sinh_loi_fk_thuan.py", "chung.py"]


def _thong_ke(tk) -> dict:
    ra = {f"thong_ke.{k}": tk[k] for k in ("so_nut", "so_xuong", "so_dinh", "so_tam", "so_hinh", "so_hoat_anh",
                                         "so_khung", "trong_so_cat_lon_nhat", "kieu_khop")}
    ra["thong_ke.co_tep_tham_khao"] = np.int64(tk["co_tep"])
    for i, h in enumerate(tk["hoat_anh"]):
        for k in ("so_khung", "kenh_xoay", "kenh_tinh_tien", "kenh_hinh"):
            ra[f"thong_ke.ha{i}.{k}"] = np.int32(h[k])
        ra[f"thong_ke.ha{i}.so_hinh_bo_qua"] = np.int32(len(h["hinh_bo_qua"]))
    return ra


def _ra_da(nv_py, K, khop, w, tk, cds_py) -> dict:
    """Bảng K đọc từ GLB phải trùng bo_xuong._glb_xuong.cat_trong_so; da bị cắt → thêm lưới gắn da bằng bảng cắt."""
    K_thuc = khop.shape[1]
    k2, w2, cat = cat_trong_so(nv_py.da, K_thuc)
    if not (np.array_equal(k2, khop) and np.array_equal(w2, w) and cat == tk["trong_so_cat_lon_nhat"]):
        raise RuntimeError("bảng khớp/trọng số trong GLB khác cat_trong_so")
    ra = {"da.K": np.int32(K_thuc), "da.cat": np.float64(cat), "da.kieu_khop": tk["kieu_khop"]}
    if cat > 0:
        nv_cat = NhanVatKhung(nv_py.dinh, nv_py.tam, nv_py.khung, Da(khop, w), nv_py.hinh)
        ra.update(doi.ra_luoi(nv_cat, cds_py, "luoi_cat"))
    return ra


def sinh(ca):
    """→ (đường dẫn npz, các dòng báo cáo)."""
    nv_py, cds_py, K, tep_them, ghi_chu, dung = dung_ca(ca)
    thu_muc = chung.thu_muc_goc() / MIEN
    thu_muc.mkdir(parents=True, exist_ok=True)
    tep_glb = thu_muc / f"{ca}.glb"
    tk = ghi_glb(tep_glb, nv_py, cds_py, so_xuong_moi_dinh=K, hinh=True, vrm=False, ten=doi.TEN_LUOI)
    nv_r = doi_truc_nv(nv_py)
    cds_r = [doi_truc_cd(nv_py.khung, cd) for cd in cds_py]
    vao = doi.lam_vao(nv_r, cds_r, K)
    ra = doi.ra_nut(nv_r.khung)
    ra.update({"ibm": doi.ra_ibm(nv_r.khung), "phap_tuyen": doi.phap_tuyen_r(nv_r.dinh, nv_r.tam),
               "luoi.nghi": nv_r.dinh.astype(np.float32)})
    for i, cd in enumerate(cds_r):
        ra.update(doi.ra_hoat_anh(nv_r.khung, cd, list(nv_py.hinh), i))
    ra.update(doi.ra_luoi(nv_py, cds_py))
    du, ra_glb = glb.tu_glb(tep_glb)
    ra.update(ra_glb)
    ra.update(_ra_da(nv_py, K, ra["da.khop"], ra["da.trong_so"], tk, cds_py))
    ra.update(_thong_ke(tk))
    bao = []
    glb.kiem_doi(du, ra, nv_py.khung.cha, bao)
    kiem.kiem_thong_ke(ra, du)
    vk = sai_so_vong_kin_mm(tep_glb, nv_py, cds_py)
    tep = [GOC / "bo_xuong" / f"{t}.py" for t in dict.fromkeys(TEP_XUAT + dung)] + [VP / t for t in TEP_SINH]
    mt = chung.mo_ta_chuan(f"{LENH} --ca {ca}", tep + list(tep_them) + [tep_glb])
    mt.update(ghi_chu=ghi_chu, numpy=np.__version__, sai_so_vong_kin_mm_py=vk,
              thong_ke_ghi_glb=tk, ghi_chu_bam="tep_nguon cuối = GLB Python của ca này (ghi cùng lần chạy)")
    p = chung.ghi_vang(MIEN, ca, vao, ra, mt, truc="gltf")
    vao2, ra2, _, _ = chung.doc_vang(MIEN, ca)
    lech, goc_luoi = kiem.tu_kiem(vao2, ra2)
    if not lech <= NGUONG_TU_KIEM:
        raise RuntimeError(f"{ca}: dựng lại từ npz lệch {lech:.3g} m > {NGUONG_TU_KIEM}")
    bao.insert(0, f"{ca}: lệch dựng lại từ ra (so ra.{goc_luoi}) = {lech:.3g} m; sai_so_vong_kin_mm GLB Python = "
                  f"{vk:.4g} mm; cắt = {tk['trong_so_cat_lon_nhat']:.4g}; K = {int(ra['da.K'])}")
    return p, bao


def kiem_mo(p):
    with np.load(p, allow_pickle=False) as z:
        return len([z[k].shape for k in z.files])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ca", choices=list(CA), action="append")
    ap.add_argument("--chi_tiet", action="store_true", help="in mọi số lệch của bước kiểm đổi quy ước")
    a = ap.parse_args()
    t0 = time.perf_counter()
    for ca in a.ca or list(CA):
        t = time.perf_counter()
        p, bao = sinh(ca)
        print(f"{bao[0]}  [{p.stat().st_size / 1e6:.3f} MB npz, {kiem_mo(p)} khoá, {time.perf_counter() - t:.1f} s]")
        if a.chi_tiet:
            [print(d) for d in bao[1:]]
    thu_muc = chung.thu_muc_goc() / MIEN
    tong = sum(f.stat().st_size for f in thu_muc.iterdir() if f.is_file())
    if all((thu_muc / f"{ca}.npz").exists() for ca in CA):
        import _sinh_xuat_khoa as khoa
        print(f"KHOA.md: {khoa.viet(thu_muc, CA)} dòng")
    giay = time.perf_counter() - t0
    print(f"Tổng thư mục {thu_muc}: {tong / 1e6:.3f} MB (trần {TRAN_MB:.0f} MB)")
    print(f"Thời gian: {giay:.1f} s (trần {TRAN_GIAY:.0f} s)")
    if tong > TRAN_MB * 1e6 or giay > TRAN_GIAY:
        sys.exit("LỖI: vượt trần cỡ hoặc thời gian")
    print("OK")


if __name__ == "__main__":
    main()
