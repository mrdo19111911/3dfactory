"""Sinh golden miền MẶT — mục MAT-0.3: xuong/vang/mat/vang_mat.npz.

37 núm ARKit lái được "ngay" × giá trị {0,5; 1} × 5 dáng thử = 370 lưới, đáp án là bo_xuong.arkit (chỉ đọc):
    lưới = arkit.bien_dang(nen_dang, arkit.lai_ngay(núm, g, mat, nen_dang), mat)
Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_mat.py            # ghi file, tự kiểm khứ hồi, in dấu vân tay tất định
    python xuong/vang_py/sinh_mat.py --van_tay  # chỉ in dấu vân tay của file đang có
Nhân vật: CHỈ nguồn mặc định của bo_xuong.ghep.nap_nguon (newcharmorph/du_lieu/antonia_e.npz, nạp đúng
cách đó) + dữ liệu mặt CharMorph mà bo_xuong._arkit_nguon tự tìm. Không có ngẫu nhiên. Hệ trục: Python gốc (truc="py").
"""
from __future__ import annotations

import hashlib, json, os, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
sys.path.insert(0, str(GOC))

import chung  # noqa: E402
import _sinh_mat_bang as bang  # noqa: E402

MIEN, CA, LENH = "mat", "vang_mat", "python xuong/vang_py/sinh_mat.py"
GIA_TRI = (0.5, 1.0)
# 5 dáng thử (04_mat.md). Nguồn không có thanh "Lips full" đơn: dùng cặp L2 "Lips full top" + "Lips full bottom" = +1.
DANG = (("goc", {}), ("eyes_big_p1", {"Eyes big": 1.0}), ("eyes_big_m1", {"Eyes big": -1.0}),
        ("eyes_round_p1", {"Eyes round": 1.0}), ("lips_full_p1", {"Lips full top": 1.0, "Lips full bottom": 1.0}))
VP = Path(__file__).resolve().parent
TEP_PY = ["arkit", "_arkit_bang", "_arkit_cong_thuc", "_arkit_ap", "_arkit_nguon", "tu_ncm", "ghep", "dong_hoc"]


def tep_nguon_mac_dinh() -> Path:
    """Đúng đường dẫn mặc định của bo_xuong.ghep.nap_nguon (du_lieu=None); không import ghep vì nó kéo theo
    bo_xuong.phu đang được sửa (cùng cách sinh_loi.py)."""
    import newcharmorph
    return Path(newcharmorph.__file__).resolve().parent / "du_lieu" / "antonia_e.npz"


def _tinh():
    """Chạy bản Python đáp án → (vao, ra, thông tin). Số núm "ngay" ≠ 37 → dừng hẳn, không bịa."""
    from bo_xuong import arkit as A
    from bo_xuong._arkit_nguon import thu_muc_antonia
    from bo_xuong.tu_ncm import _sinh_luoi
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    nv = nap_nhan_vat_npz(str(tep_nguon_mac_dinh()))
    mat = A.nap_mat_goc(nv)
    if mat is None:
        sys.exit(f"DỪNG: không nạp được dữ liệu mặt gốc ở {thu_muc_antonia()}")
    kq = A.kha_nang(nv, mat)
    ten_lai = [t for t in A.TEN if kq[t] == "ngay"]
    if len(ten_lai) != 37:
        sys.exit(f"DỪNG: bản Python cho {len(ten_lai)} núm 'ngay', không phải 37")
    vao = bang.gom_vao(A, mat, ten_lai)
    nen, da_ap = [], []
    for _, thanh in DANG:
        x, ap = _sinh_luoi(nv, dict(thanh))
        nen.append(np.asarray(x, np.float64)), da_ap.append(ap)
    nen = np.stack(nen)
    if np.abs(nen[0] - np.asarray(nv.nen[int(nv.kieu_mac_dinh)], np.float64)).max() != 0.0:
        sys.exit("DỪNG: lưới nghỉ dáng gốc khác nv.nen mặc định")
    con_tro, cs_ds, dinh_ds = [0], [], []
    tam = np.zeros((len(DANG), len(ten_lai), 3))
    truc_goc, tinh_tien = np.zeros((len(GIA_TRI), len(ten_lai), 3)), np.zeros((len(GIA_TRI), len(ten_lai), 3))
    for d, x in enumerate(nen):
        for n, ten in enumerate(ten_lai):
            for g, gt in enumerate(GIA_TRI):
                lenh = A.lai_ngay(ten, gt, mat, x)
                if lenh["loai"] == "xuong":
                    tam[d, n] = lenh["tam"]
                    truc_goc[g, n], tinh_tien[g, n] = lenh["truc_goc"], lenh["tinh_tien"]
                y = A.bien_dang(x, lenh, mat)
                cs = np.flatnonzero((y != x).any(1))
                cs_ds.append(cs.astype(np.int32)), dinh_ds.append(y[cs])
                con_tro.append(con_tro[-1] + len(cs))
    vao.update({"ten_arkit": list(A.TEN), "ten_lai": ten_lai, "gia_tri": np.array(GIA_TRI, np.float64),
                "dang.ten": [t for t, _ in DANG], "nen": nen})
    tc, phang = bang._csr([list(a.items()) for a in da_ap])
    vao.update({"dang.thanh_con_tro": tc, "dang.thanh_ten": [t for t, _ in phang],
                "dang.thanh_gia_tri": np.array([v for _, v in phang], np.float64)})
    ra = {"con_tro": np.array(con_tro, np.int64), "chi_so": np.concatenate(cs_ds),
          "dinh": np.concatenate(dinh_ds), "tam": tam, "truc_goc": truc_goc, "tinh_tien": tinh_tien}
    tep = [tep_nguon_mac_dinh()] + [Path(mat.thu_muc) / p
                                    for p in ("morphs/L3.npz", "weights/rigify.npz", "joints/rigify.npz")]
    return vao, ra, tep, {"thu_muc_mat": str(mat.thu_muc).replace("\\", "/"), "so_dinh": int(nv.n_dinh)}


def _mo_ta(tep_du_lieu, them):
    tep = [GOC / "bo_xuong" / f"{t}.py" for t in TEP_PY] + [VP / t for t in ("sinh_mat.py", "_sinh_mat_bang.py",
                                                                              "chung.py")] + list(tep_du_lieu)
    mt = chung.mo_ta_chuan(LENH, tep)
    mt.update(numpy=np.__version__, **them, ghi_chu=[
        "Đáp án = bo_xuong.arkit.bien_dang(nen[d], arkit.lai_ngay(ten_lai[n], gia_tri[g], mat, nen[d]), mat), float64.",
        "Thứ tự lưới k = (d*37 + n)*2 + g; d theo dang.ten, n theo ten_lai, g theo gia_tri.",
        "ra.* lưu THƯA giá trị TUYỆT ĐỐI: lưới k = nen[d] rồi ghi đè dinh[con_tro[k]:con_tro[k+1]] vào các đỉnh "
        "chi_so[...] (đỉnh không liệt kê bằng hệt nen[d], so sánh != chính xác) — khôi phục trùng bit.",
        "Dáng: nen[d] = bo_xuong.tu_ncm._sinh_luoi(nv, thanh) = MayNumpy.luoi_nghi() (float64, chưa hạ tay); "
        "dáng gốc trùng bit nv.nen mặc định. Nguồn không có thanh 'Lips full' đơn: lips_full_p1 = "
        "'Lips full top' = +1 VÀ 'Lips full bottom' = +1 (cả hai thanh L2, nguon='charmorph').",
        "Hình: y = x + Σ (gia_tri*he_so) * delta_L3 (delta float32 nâng lên float64). Xương: w = min(1, Σ he_so * "
        "trong_so_nhom); tam = Σ he_so_tam * khop (khop = Σ w·đỉnh / Σ w của vao.khop trên nen[d]); "
        "R = trục-góc(radians(do) * gia_tri); y = x + w * (((x - tam) @ R.T + tam + tinh_tien*gia_tri) - x).",
        "ra.tam (dáng × núm), ra.truc_goc rad, ra.tinh_tien m (giá trị × núm): lệnh trung gian của lai_ngay; 0 với núm hình.",
        "Hệ trục Python gốc (mét, z lên, mặt nhìn −y, x+ = trái nhân vật). Sang glTF: chung.doi_truc_diem cho "
        "điểm/delta/tâm/trục-góc (x, y, z) → (x, z, −y).",
        "Tất định: không có ngẫu nhiên; file .npz KHÔNG trùng bit giữa hai lần chạy (zip ghi giờ, _mo_ta.ngay) — "
        "so bằng `--van_tay`: sha256 từng mảng (dtype, shape, byte), _mo_ta bỏ 'ngay'."])
    return mt


def van_tay(p: Path) -> str:
    """Dấu vân tay tất định của file: sha256 nối từ (khoá, dtype, shape, byte) mọi mảng; _mo_ta bỏ 'ngay'."""
    h = hashlib.sha256()
    with np.load(p, allow_pickle=False) as z:
        for k in sorted(z.files):
            a = z[k]
            if k == "_mo_ta":
                mt = json.loads(str(a))
                mt.pop("ngay", None)
                a = np.array(json.dumps(mt, ensure_ascii=False, sort_keys=True))
            h.update(f"{k}|{a.dtype.str}|{a.shape}|".encode()), h.update(np.ascontiguousarray(a).tobytes())
    return h.hexdigest()


def _kiem(p: Path, ra_goc: dict) -> int:
    """Đọc lại bằng doc_vang, khôi phục đủ 370 lưới và so trùng bit với kết quả vừa tính. Trả số lưới."""
    vao, ra, _, truc = chung.doc_vang(MIEN, CA)
    so = len(vao["dang.ten"]) * len(vao["ten_lai"]) * len(vao["gia_tri"])
    assert truc == "py" and so == 370 and len(ra["con_tro"]) == so + 1 and len(vao["ten_arkit"]) == 52
    for k, a in ra_goc.items():
        assert ra[k].dtype == a.dtype and np.array_equal(ra[k], a), k
    for k in range(so):
        y = vao["nen"][k // (so // 5)].copy()
        a, b = ra["con_tro"][k], ra["con_tro"][k + 1]
        y[ra["chi_so"][a:b]] = ra["dinh"][a:b]
        assert np.isfinite(y).all() and (k % 2 == 0 or b > a)
    return so


def main():
    p = chung.thu_muc_goc() / MIEN / f"{CA}.npz"
    if "--van_tay" in sys.argv:
        return print(f"van_tay={van_tay(p)}")
    t0 = time.perf_counter()
    vao, ra, tep, them = _tinh()
    p = chung.ghi_vang(MIEN, CA, vao, ra, _mo_ta(tep, them), truc="py")
    so = _kiem(p, ra)
    with np.load(p, allow_pickle=False) as z:
        for k in z.files:
            if not k.startswith("_"):
                print(f"  {k}: {z[k].shape} {z[k].dtype}")
    print(f"{p}: {p.stat().st_size / 1e6:.3f} MB, {so} lưới, {len(ra['chi_so'])} đỉnh thưa")
    print(f"sha256_tep={hashlib.sha256(p.read_bytes()).hexdigest()}")
    print(f"van_tay={van_tay(p)}")
    print(f"Thời gian: {time.perf_counter() - t0:.1f} s")
    if p.stat().st_size > 30e6:
        sys.exit("LỖI: file > 30 MB")
    print("OK")


if __name__ == "__main__":
    main()
