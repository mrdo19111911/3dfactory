"""Sinh golden dữ liệu MẶT cho NGUỒN — mục NGUON-7.1: xuong/vang/nguon/mat_{l3,nhom,khop,vat_lieu,moc}.npz
+ xuong/vang/nguon/KHOA_MAT.md (bản đồ khoá cho Rust `doc_mat`).

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_nguon_mat.py
Nguồn (CHỈ ĐỌC, chỉ Antonia mặc định): newcharmorph/du_lieu/antonia_e.npz; thư mục CharMorph gốc của Antonia
(morphs/L3.npz, weights/rigify.npz, joints/rigify.npz, faces.npy, config.yaml — gói newcharmorph chưa đóng các thứ
này); mốc: thu_vien_net/ra/truot1/mau.npz. Không mở Blender, không import bo_xuong.
`_mo_ta.ngay` = NGÀY chạy (không giờ) → cùng ngày + cùng mã nguồn/dữ liệu + cùng numpy thì file trùng byte.
"""
from __future__ import annotations

import datetime, os, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
sys.path[:0] = [str(VP), str(GOC)]

import chung  # noqa: E402
import _sinh_nguon_mat_ca as ca_a  # noqa: E402
import _sinh_nguon_mat_vl as ca_b  # noqa: E402
from _sinh_nguon_mat_doc import TEP, doi_chieu_newcharmorph  # noqa: E402

LENH = "python xuong/vang_py/sinh_nguon_mat.py"
CA = {"mat_l3": ca_a.ca_l3, "mat_nhom": ca_a.ca_nhom, "mat_khop": ca_a.ca_khop,
      "mat_vat_lieu": ca_b.ca_vat_lieu, "mat_moc": ca_b.ca_moc}
MONG = {"mat_l3": 33, "mat_nhom": 93, "mat_moc": 48}       # số lượng đặc tả (mat_gui_nguon.md)
TRAN_MB = 8.0


def tep_ma() -> list[Path]:
    """Tệp CHUNG của mọi ca: (1) mọi file vang_py của script này; (2) MỌI module newcharmorph/vang_py đang nạp trong
    sys.modules (gọi SAU `doi_chieu_newcharmorph`, nên gồm cả module kéo theo như newcharmorph/__init__, kieu,
    nap/nap, _lech, bang_rigify, ten_morph); (3) `CM/morphs/L1/Default.npy` — chỉ đọc để KIỂM chặn (lưới nền
    trùng antonia_e), không góp số vào golden. Sắp theo đường dẫn, không trùng."""
    ds = {VP / "chung.py", VP / "_sinh_nguon_mat_doc.py", VP / "_sinh_nguon_mat_ca.py", VP / "_sinh_nguon_mat_vl.py",
          VP / "_sinh_nguon_mat_khoa.py", VP / "_sinh_nguon_mat_khoa_doc.py", Path(__file__), TEP["l1_default"]}
    goc_ok = [(GOC / "newcharmorph").resolve(), VP]
    for m in list(sys.modules.values()):
        f = getattr(m, "__file__", None)
        if f and f.endswith(".py") and any(Path(f).resolve().is_relative_to(g) for g in goc_ok):
            ds.add(Path(f))
    return sorted({p.resolve() for p in ds}, key=lambda p: str(p).lower())


def kiem(ten: str, ra: dict) -> list[str]:
    """Bất biến từng ca; trả danh sách lỗi."""
    loi = []
    if ten == "mat_vat_lieu":
        bd, kt, T = ra["nhom.bat_dau"], ra["nhom.ket_thuc"], len(ra["manh_tam"])
        if bd[0] != 0 or kt[-1] != T or (bd[1:] != kt[:-1]).any() or (kt < bd).any():
            loi.append("nhóm lưới không phủ kín [0, số tam) đúng một lần")
        if not np.array_equal(np.sort(ra["thu_tu"]), np.arange(T)) or (np.diff(ra["manh_tam"][ra["thu_tu"]]) < 0).any():
            loi.append("thu_tu không phải hoán vị sắp theo mảnh")
    else:
        so = len(ra["ten"])
        if ten in MONG and so != MONG[ten]:
            loi.append(f"{ten}: {so} mục, đặc tả {MONG[ten]}")
        if "con_tro" in ra and (ra["con_tro"][-1] != len(ra["chi_so"]) or len(ra["con_tro"]) != so + 1):
            loi.append(f"{ten}: CSR hỏng")
    return loi


def main():
    t0 = time.perf_counter()
    loi = doi_chieu_newcharmorph()
    if loi:
        sys.exit("LỖI đối chiếu: " + "; ".join(loi))
    print("Đối chiếu bộ đọc thô ↔ newcharmorph: khớp")
    thu_muc, ghi = chung.thu_muc_goc() / "nguon", {}
    for ten, ham in CA.items():
        t = time.perf_counter()
        vao, ra, ghi_chu, dung = ham()
        loi = kiem(ten, ra)
        if loi:
            sys.exit("LỖI: " + "; ".join(loi))
        mt = chung.mo_ta_chuan(LENH, tep_ma() + [TEP[k] for k in dung])
        mt.update(ngay=datetime.date.today().isoformat(), numpy=np.__version__, ghi_chu=ghi_chu)
        p = chung.ghi_vang("nguon", ten, vao, ra, mt, truc="gltf")
        mb = p.stat().st_size / 1e6
        so = len(ra["manh.ten"]) if ten == "mat_vat_lieu" else len(ra["ten"])
        print(f"{ten}: {so} mục, {mb:.3f} MB, {time.perf_counter() - t:.1f} s — {ghi_chu}")
        if mb > TRAN_MB:
            sys.exit(f"LỖI: {p.name} > {TRAN_MB} MB")
        ghi[ten] = (p, ghi_chu)
    import _sinh_nguon_mat_khoa as khoa
    print(f"KHOA_MAT.md: {khoa.viet(thu_muc, ghi)} dòng")
    print(f"Thời gian: {time.perf_counter() - t0:.1f} s")
    print("OK")


if __name__ == "__main__":
    main()
