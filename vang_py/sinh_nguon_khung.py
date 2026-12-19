"""Sinh golden miền NGUỒN (khung) — mục NGUON-6.2: xuong/vang/nguon/{ten_vrm, khung, da, dung, bx_nhan_vat,
bx_chuyen_dong, bx_ky_vong}.npz + KHOA_KHUNG.md.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_nguon_khung.py              # mọi ca + KHOA_KHUNG.md
    python xuong/vang_py/sinh_nguon_khung.py --ca da      # một ca (ten_vrm | khung | da | dung | bx)
Mỗi ca chạy trong một tiến trình RIÊNG (`--mot <ca>`) → `_mo_ta.tep_nguon` = đúng các module đã nạp (sha256).
Nguồn: CHỈ nguồn mặc định của bo_xuong.ghep.nap_nguon (newcharmorph/du_lieu/antonia_e.npz), nạp qua
newcharmorph.kho_tep; KHÔNG import bo_xuong.ghep / bo_xuong.phu / bo_xuong._phu_* (tự kiểm sys.modules).
"""
from __future__ import annotations

import argparse, os, subprocess, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
sys.path[:0] = [str(VP), str(Path(os.environ.get("SP4_GOC") or VP.parents[1]))]

import chung  # noqa: E402

CA = ("ten_vrm", "khung", "da", "dung", "bx", "tu_the_doi")
TEP = ("ten_vrm", "khung", "da", "dung", "bx_nhan_vat", "bx_chuyen_dong", "bx_ky_vong", "tu_the_doi")
LENH = "python xuong/vang_py/sinh_nguon_khung.py"
TRAN_MOI_TEP = 8e6
GHI_CHU = {
    "ten_vrm": "bo_xuong.ten_vrm.anh_xa / thieu_bat_buoc / thieu_tuy_chon + tu_ncm._sai_cay_vrm trên 6 danh sách thử",
    "khung": "bo_xuong._tu_ncm_khung: thu_tu_cha_truoc, dau_duoi, dung_nghi (+ bảng luật viết lại, tự kiểm = "
             "_truc_gap); Antonia tham số mặc định, hạ tay 0/45° (tự kiểm = tu_newcharmorph); hệ Python, f64",
    "da": "bo_xuong.tu_ncm.da_tu_csr, K ∈ {0,4,8}; ca antonia (CSR nguồn) + ca hoa (tự dựng, hoà trọng số)",
    "dung": "tu_newcharmorph(nguồn mặc định, ThamSo.gia_tri, ha_tay_do ∈ {0,45}, so_xuong_moi_dinh ∈ {0,8}) — "
            "bằng ghep.dung_nguoi bỏ phu/mat/động tác; đã đổi trục glTF",
    "bx": "bo_xuong.kieu.luu_nhan_vat/luu_chuyen_dong của gia.nhan_vat_gia() + chuyển động giả; kỳ vọng glTF",
    "tu_the_doi": "tu_ncm.tu_the_sang_chuyen_dong + newcharmorph.tu_the.dat_tu_the trên tu_newcharmorph(antonia_e, "
                  "makima, ha_tay_do=0, K=0); 5 tư thế; đỉnh lấy mẫu 4000; đã đổi trục glTF",
}


def sinh(ca: str) -> list[str]:
    import _sinh_nguon_khung_chung as ch
    thu_muc = chung.thu_muc_goc() / "nguon"
    thu_muc.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(ch.SEED[ca])
    them, ten_ra = [], ca
    if ca == "bx":
        import _sinh_nguon_khung_bx as m
        vao, ra, tom = m.ghi_bx(thu_muc)
        ten_ra = "bx_ky_vong"
    else:
        nguon = ch.nap_antonia()
        them = [ch.tep_nguon_mac_dinh(), ch.GOC / "bo_xuong" / "ghep.py"]
        if ca == "ten_vrm":
            import _sinh_nguon_khung_vrm as m
            vao, ra, tom = m.ca_ten_vrm(nguon)
        elif ca == "khung":
            import _sinh_nguon_khung_khung as m
            vao, ra, tom = m.ca_khung(nguon, rng)
        elif ca == "da":
            import _sinh_nguon_khung_da as m
            vao, ra, tom = m.ca_da(nguon, rng)
        elif ca == "tu_the_doi":
            import _sinh_nguon_khung_tu_the as m
            vao, ra, tom, tep = m.ca_tu_the(nguon, ch.tep_nguon_mac_dinh().parent, rng)
            them += tep
        else:
            import _sinh_nguon_khung_dung as m
            du_lieu = ch.tep_nguon_mac_dinh().parent
            vao, ra, tom = m.ca_dung(nguon, du_lieu)
            them += list(m.tep_tham_so(du_lieu).values())
    truc = "py" if ca in ("khung", "da", "ten_vrm") else "gltf"
    mt = ch.mo_ta(ca, LENH, them, ghi_chu=GHI_CHU[ca], nguon="antonia_e.npz (mặc định ghep.nap_nguon)")
    p = chung.ghi_vang("nguon", ten_ra, vao, ra, mt, truc=truc)
    return [f"{p.name}: {p.stat().st_size / 1e6:.3f} MB, {len(vao) + len(ra)} khoá, {len(mt['tep_nguon'])} file nguồn"]\
        + tom


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--ca", choices=CA, action="append")
    ap.add_argument("--mot", choices=CA, help=argparse.SUPPRESS)
    a = ap.parse_args()
    if a.mot:
        t = time.perf_counter()
        [print(d) for d in sinh(a.mot)]
        return print(f"  ({a.mot}: {time.perf_counter() - t:.1f} s)")
    t0 = time.perf_counter()
    for ca in a.ca or CA:
        r = subprocess.run([sys.executable, str(Path(__file__).resolve()), "--mot", ca])
        if r.returncode:
            sys.exit(f"LỖI: ca {ca} hỏng (mã {r.returncode})")
    thu_muc, loi = chung.thu_muc_goc() / "nguon", []
    for t in TEP:
        p = thu_muc / f"{t}.npz"
        if not p.exists():
            continue
        with np.load(p, allow_pickle=False) as z:
            [z[k] for k in z.files]
        if p.stat().st_size > (2e6 if t == "tu_the_doi" else TRAN_MOI_TEP):
            loi.append(f"{p.name} vượt trần (8 MB; tu_the_doi 2 MB)")
        print(f"{p.name}: {p.stat().st_size} byte {chung.bam_tep(p)}")
    if all((thu_muc / f"{t}.npz").exists() for t in TEP):
        import _sinh_nguon_khung_khoa as khoa
        print(f"KHOA_KHUNG.md: {khoa.viet(thu_muc)} dòng")
    print(f"Thời gian: {time.perf_counter() - t0:.1f} s")
    if loi:
        sys.exit("LỖI: " + "; ".join(loi))
    print("OK")


if __name__ == "__main__":
    main()
