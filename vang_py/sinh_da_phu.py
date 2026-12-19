"""Sinh golden miền DA — mục DA-0.2: gắn da LBS (nhóm A, đã chốt) + xương phụ (nhóm B, TẠM) → xuong/vang/da/.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_da_phu.py               # nhóm A + B (B tự bỏ nếu phu import lỗi / pytest -k phu trượt)
    python xuong/vang_py/sinh_da_phu.py --nhom A      # chỉ A;  --bo_pytest: không chạy pytest trước nhóm B
    python xuong/vang_py/sinh_da_phu.py --f32         # CHỈ nhóm B đầu vào ép f32 → phu_<ca>_f32.npz (không đụng file cũ)
Nhóm A: lbs_antonia(.npz + _<tu_the>.npz) — nhân vật mặc định (newcharmorph/du_lieu/antonia_e.npz, đúng nguồn mặc định
  của bo_xuong.ghep.nap_nguon, nạp lại không import ghep), tu_newcharmorph(ha_tay_do=50 như ghep.dung_nguoi,
  so_xuong_moi_dinh=0 = da gốc không cắt), 17 tư thế chuẩn; lbs_ong — ống giả bo_xuong.gia.nhan_vat_gia(), 8 tư thế.
Nhóm B: phu_ong (_phu_ong.ong_thu), phu_vai / phu_hang (_phu_khop_gia), phu_antonia (17 tư thế) — `"tam": true`.
Nhóm B f32 (_sinh_da_phu_f32.py): như nhóm B nhưng đỉnh/khung nghỉ/độ dài ép f32 như Rust lưu.
Mọi file: hệ glTF, tự kiểm ≤ 1e-9 (xem _sinh_da_phu_lbs.py). Dòng cuối `OK`.
"""
from __future__ import annotations

import argparse, os, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
sys.path.insert(0, str(GOC))

import chung  # noqa: E402
import _sinh_da_phu_lbs as L  # noqa: E402
import _sinh_da_phu_tu_the as TT  # noqa: E402
from _sinh_da_phu_do_lai import do_lai  # noqa: E402

LENH = "python xuong/vang_py/sinh_da_phu.py"
VP = Path(__file__).resolve().parent
TEP_SINH = ["sinh_da_phu.py", "_sinh_da_phu_lbs.py", "_sinh_da_phu_tu_the.py", "_sinh_da_phu_do_lai.py",
            "_sinh_da_phu_b.py", "chung.py", "_sinh_loi_fk.py", "_sinh_loi_fk_thuan.py"]
PY_A = ["kieu", "_kieu_tep", "dong_hoc", "tu_ncm", "_tu_ncm_khung", "ten_vrm", "ghep", "gia"]
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
TU_THE_GIA = {"khuyu_45": [("cang_tay", Z, 45)], "khuyu_90": [("cang_tay", Z, 90)],
              "khuyu_120": [("cang_tay", Z, 120)], "khuyu_140": [("cang_tay", Z, 140)],
              "van_cang_tay_90": [("cang_tay", Y, 90)], "co_tay_y_60": [("ban_tay", Y, 60)],
              "canh_tay_45_khuyu_90": [("canh_tay", X, 45), ("cang_tay", Z, 90)], "co_tay_z_45": [("ban_tay", Z, 45)]}


def tep_nguon_mac_dinh() -> Path:
    import newcharmorph
    return Path(newcharmorph.__file__).resolve().parent / "du_lieu" / "antonia_e.npz"


def antonia():
    from bo_xuong.tu_ncm import tu_newcharmorph
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    return tu_newcharmorph(nap_nhan_vat_npz(str(tep_nguon_mac_dinh())), None, ha_tay_do=50.0, so_xuong_moi_dinh=0)


def mo_ta(ca, py, them_tep=(), **them):
    tep = [GOC / "bo_xuong" / f"{t}.py" for t in py] + [VP / t for t in TEP_SINH] + list(them_tep)
    mt = chung.mo_ta_chuan(f"{LENH}  # ca {ca}", tep)
    mt.update(numpy=np.__version__, **them)
    return mt


def _bao(bao) -> dict:
    return {t: d for t, d in bao}


def _mo_ta_tu_the(kh, cd, ghi):
    from bo_xuong.dong_hoc import the_gioi
    W = the_gioi(kh, cd)
    tt = {}
    for f, t in enumerate(TT.TU_THE_CHUAN):
        ds = [dict(g, truc_gltf=chung.doi_truc_huong(g["truc_py"]).tolist()) for g in ghi[t]]
        tt[t] = {"xoay": ds, "do_lai_do": do_lai(kh, W[f], t),
                 "tu_dung": not (t.startswith(("khuyu_", "vai_")) or t in ("goi_120", "hang_90"))}
    return tt


def ca_lbs_antonia():
    nv = antonia()
    cd, ghi = TT.dung_chuan(nv.khung)
    nv_g, cd_g, W, Mda, dinh, bao = L.tinh(nv, cd)
    vao = L.vao_nhan_vat(nv_g)
    vt, ra = L.ra_tu_the(TT.TU_THE_CHUAN, cd_g, W, Mda, dinh)
    vao.update(vt)
    k = nv.khung
    yt = {b: np.cross(k.nghi[TT._i(k, b + "UpperArm"), :3, 1], k.nghi[TT._i(k, b + "LowerArm"), :3, 1]) for b in TT.BEN}
    lech = {b: TT._goc(yt[b], TT.truc_tu_nhien(k, b, "UpperArm", "LowerArm", "Hand")[0]) for b in TT.BEN}
    mt = mo_ta("lbs_antonia", PY_A, [tep_nguon_mac_dinh()], tu_kiem=_bao(bao), tu_the=_mo_ta_tu_the(k, cd, ghi),
               nhan_vat="nguồn mặc định ghep.nap_nguon; tu_newcharmorph(None, ha_tay_do=50, so_xuong_moi_dinh=0)",
               lech_truc_khuyu_dau_khop_vs_Y_xuong_do=lech, quy_uoc=(
                   "vao.xoay.<tt> = ChuyenDong.xoay (x,y,z,w) hệ XƯƠNG, độ lệch so nghỉ, không đổi trục; "
                   "ra.the_gioi/ma_tran_da = C4·M; ra.dinh = dong_hoc.lbs float64 trên bản đã đổi trục"))
    return L.ghi("lbs_antonia", vao, ra, mt, TT.TU_THE_CHUAN), bao


def ca_lbs_ong():
    from bo_xuong.gia import nhan_vat_gia
    nv = nhan_vat_gia()
    cd, ghi = TT.dung_cuc_bo(nv.khung, TU_THE_GIA)
    nv_g, cd_g, W, Mda, dinh, bao = L.tinh(nv, cd)
    vao = L.vao_nhan_vat(nv_g)
    vt, ra = L.ra_tu_the(list(TU_THE_GIA), cd_g, W, Mda, dinh)
    vao.update(vt)
    mt = mo_ta("lbs_ong", PY_A, tu_kiem=_bao(bao), tu_the=ghi, nhan_vat="bo_xuong.gia.nhan_vat_gia() mặc định "
               "(bỏ nút gạt 'phinh': mọi giá trị = 0)", ghi_chu="trục cục bộ của xương, góc độ (ống chưa thêm xương phụ)")
    return L.ghi("lbs_ong", vao, ra, mt, list(TU_THE_GIA)), bao


def nhom_b(bo_pytest):
    import _sinh_da_phu_b as B
    if not bo_pytest:
        ok, loi = B.kiem_python()
        print(("pytest -k phu: " + loi) if ok else f"BỎ NHÓM B — bản Python phu đang hỏng:\n{loi}")
        if not ok:
            return [], {"bo": loi}
    md5_dau = B.md5_phu()
    from bo_xuong._phu_khop_gia import hang_gia, vai_gia
    from bo_xuong._phu_ong import ong_thu
    ra_tep, bao_all = [], {}
    nv_a = antonia()
    cd_a, ghi_a = TT.dung_chuan(nv_a.khung)
    for ca, nv, bang in (("phu_ong", ong_thu(), B.TU_THE_ONG), ("phu_vai", vai_gia(), B.TU_THE_VAI),
                         ("phu_hang", hang_gia(), B.TU_THE_HANG), ("phu_antonia", nv_a, None)):
        cd, ghi = (cd_a, ghi_a) if bang is None else TT.dung_cuc_bo(nv.khung, bang)
        ds_ten = list(TT.TU_THE_CHUAN if bang is None else bang)
        vao, ra, bao, so_phu = B.ca_phu(nv, cd, ds_ten)
        md5_cuoi = B.md5_phu()
        mt = mo_ta(ca, PY_A, B.tep_phu() + ([tep_nguon_mac_dinh()] if bang is None else []), tam=True,
                   md5_phu=md5_cuoi, nguon_phu_doi_giua_chung=md5_cuoi != md5_dau, tu_kiem=_bao(bao),
                   so_xuong_goc=nv.khung.so_xuong, so_xuong_phu=so_phu, tu_the=ghi if bang else "như lbs_antonia",
                   ghi_chu="phu.them_sua_khop(phu.them_xoan(nv)) mặc định, k_toi_da=None; cd nướng = phu.nuong; "
                           "ra.da.* = bộ ba (đỉnh, xương, w float32) của Da sau khi thêm phụ; ra.phu_json = "
                           "khung.meta['phu'] nguyên văn (số vô hướng, không đổi trục)")
        ra_tep += L.ghi(ca, vao, ra, mt, ds_ten)
        bao_all[ca] = bao
        if md5_cuoi != md5_dau:
            print(f"CẢNH BÁO: file phu đổi giữa chừng khi sinh {ca}")
    return ra_tep, bao_all


def nhom_f32(bo_pytest):
    import _sinh_da_phu_b as B
    import _sinh_da_phu_f32 as F
    if not bo_pytest:
        ok, loi = B.kiem_python()
        print(("pytest -k phu: " + loi) if ok else f"BỎ NHÓM B f32 — bản Python phu đang hỏng:\n{loi}")
        if not ok:
            return ""
    t = time.perf_counter()
    mt = lambda ca, tep, **k: {**mo_ta(ca, PY_A, [VP / "_sinh_da_phu_f32.py", *tep], **k),  # noqa: E731
                               "lenh": f"{LENH} --f32  # ca {ca}"}
    ds, bao = F.sinh(antonia, mt, tep_nguon_mac_dinh())
    for ca, b in bao.items():
        print(f"{ca}: tự kiểm max lệch {max(d for _, d in b):.3g}")
    print(f"nhóm B f32: {time.perf_counter() - t:.1f} s")
    in_tep(ds)
    return ""


def in_tep(ds):
    for p in ds:
        vao, ra, mt, truc = chung.doc_vang("da", p.stem)
        print(f"  {p.name}: {p.stat().st_size / 1e6:.3f} MB, {len(vao)} vao + {len(ra)} ra, truc={truc}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--nhom", choices=("A", "B", "AB"), default="AB")
    ap.add_argument("--bo_pytest", action="store_true")
    ap.add_argument("--f32", action="store_true", help="chỉ sinh phu_<ca>_f32.npz (đầu vào ép f32)")
    a = ap.parse_args()
    t0 = time.perf_counter()
    if a.f32:
        a.nhom = nhom_f32(a.bo_pytest)
    if "A" in a.nhom:
        for ham in (ca_lbs_antonia, ca_lbs_ong):
            t = time.perf_counter()
            ds, bao = ham()
            print(f"{ham.__name__}: {time.perf_counter() - t:.1f} s; tự kiểm max lệch {max(d for _, d in bao):.3g}")
            [print(f"    {ten}: {d:.3g}") for ten, d in bao]
            in_tep(ds)
    if "B" in a.nhom:
        t = time.perf_counter()
        ds, bao = nhom_b(a.bo_pytest)
        for ca, b in bao.items():
            if ca != "bo":
                print(f"{ca}: tự kiểm max lệch {max(d for _, d in b):.3g}")
        print(f"nhóm B: {time.perf_counter() - t:.1f} s")
        in_tep(ds)
    print(f"Thời gian: {time.perf_counter() - t0:.1f} s")
    print("OK")


if __name__ == "__main__":
    main()
