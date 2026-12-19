"""Sinh golden BỘ ĐO DA — mục DA-0.3: xuong/vang/da/do_<tu_the>.npz + do_tong.json, và so từng ô với SOI_DA mục 1–2.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4
SP4_GOC=D:\\single-person-v4):
    python xuong/vang_py/sinh_da_do.py                       # mọi tư thế; dòng cuối OK | LECH
    python xuong/vang_py/sinh_da_do.py --tu_the gap_90 dui_90 # chỉ một số tư thế (không ghi do_tong.json)
    python xuong/vang_py/sinh_da_do.py --chep_goc <S>         # chép số thô SOI_DA vào do_soi_da_goc.json
    python xuong/vang_py/sinh_da_do.py --chi_sinh             # chỉ sinh (npz + do_tong.json không có phần so);
                                       # dòng cuối SINH_XONG, thoát 0; so bảng SOI_DA cũ để riêng cho so_da_goc.py
So bảng gốc (mặc định): tư thế thiếu/thừa so bảng gốc được báo THIEU_TU_THE/THUA_TU_THE và tính là LECH (so_da_goc.py).
Nhân vật: CHỈ nguồn mặc định của bo_xuong.ghep.nap_nguon, dựng như soi_lib.dung() (tay hạ 50°, 8 xương/đỉnh, xoắn +
sửa khớp, cắt 4). Tư thế mục 1 (khuỷu) đặt tên `khuyu_<ten>`, mục 2 giữ tên SOI_DA. Ghi đè golden cũ thì so md5 các
mảng ra.* với bản cũ (kiểm tất định). Không chụp ảnh, không ghi GLB.
"""
from __future__ import annotations

import argparse, json, os, sys, time  # noqa: E401
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
sys.path[:0] = [str(VP), str(GOC)]

import chung  # noqa: E402
import _sinh_da_do_do as do  # noqa: E402
import _sinh_da_do_dung as dg  # noqa: E402
import _sinh_da_do_goi as goi  # noqa: E402
import _sinh_da_do_so as so  # noqa: E402
import so_da_goc as sdg  # noqa: E402

THU_MUC = chung.thu_muc_goc() / "da"
TEP_GOC = THU_MUC / "do_soi_da_goc.json"
LENH = "python xuong/vang_py/sinh_da_do.py"


def tep_nguon():
    """File Python nguồn (đáp án + script sinh + bản chép script soi) và dữ liệu nhân vật mặc định."""
    bx = GOC / "bo_xuong"
    ten = ["phu", "do_da", "dong_hoc", "kieu", "tu_ncm", "_tu_ncm_khung", "ghep", "dong_tac", "_glb_xuong",
           "_dong_di", "_dong_khop", "_dong_chan", "_dong_thu", "_dong_xoay", "_dong_tay", "ten_vrm"]
    ds = [bx / f"{t}.py" for t in ten] + sorted(bx.glob("_phu_*.py"))
    ds += sorted(VP.glob("_sinh_da_do_*.py")) + [VP / "sinh_da_do.py", VP / "chung.py"]
    ds += [bx / "_thu" / "soi_py" / "soi" / f"{t}.py" for t in ("soi_lib", "soi_do", "soi", "khuyu")]
    import newcharmorph
    return ds + [Path(newcharmorph.__file__).resolve().parent / "du_lieu" / "antonia_e.npz"]


def md5_ra(tep):
    """{khoá ra.*: md5} của file golden có sẵn (None nếu chưa có)."""
    if not tep.exists():
        return None
    with np.load(tep, allow_pickle=False) as z:
        return {k: goi.md5_mang(z[k]) for k in z.files if k.startswith("ra.")}


def ghi(ten, vao, ra, mo_ta):
    """Ghi do_<ten>.npz; trả (đường dẫn, MB, số khoá, "trung"|"khac"|"moi", md5 ra.* mới)."""
    tep = THU_MUC / f"do_{ten}.npz"
    cu = md5_ra(tep)
    p = chung.ghi_vang("da", f"do_{ten}", vao, ra, dict(mo_ta, tu_the=ten), truc="gltf")
    moi = md5_ra(p)
    tat_dinh = "moi" if cu is None else ("trung" if cu == moi else "khac")
    with np.load(p, allow_pickle=False) as z:
        so_khoa = len(z.files)
    return p, p.stat().st_size / 1e6, so_khoa, tat_dinh, moi


def chay(ds_ten):
    t0 = time.perf_counter()
    ctx = do.NguCanh()
    t_dung = time.perf_counter() - t0
    mt = chung.mo_ta_chuan(LENH, tep_nguon())
    mt.update(khoa=goi.MO_TA_KHOA, cat_k4_w_lon_nhat=ctx.cat_k4, so_xuong_tat=ctx.nv.khung.so_xuong,
              so_xuong_bat=ctx.nv_phu.khung.so_xuong, kc_doi_xung_lon_nhat_m=ctx.kc_doi_xung, numpy=np.__version__)
    ds_khuyu, meta_di_bo = dg.tu_the_khuyu(ctx.nv.khung)
    viec = [("khuyu_" + t, cd, "khuyu", t) for t, cd in ds_khuyu]
    viec += [(t, dg.tu_the_khop(ctx.nv.khung, t), "khop", t) for t in dg.TU_THE_KHOP]
    if ds_ten:
        viec = [v for v in viec if v[0] in ds_ten or v[3] in ds_ten]
    tong = {"tu_the": {}, "tep": {}, "md5_ra": {}, "di_bo": meta_di_bo}
    for ten, cd, kieu, ten_goc in viec:
        t = time.perf_counter()
        sd, nhom, goc, vao, ra = do.do_tu_the(ctx, ten_goc, cd, kieu)
        bang = so.bang_khuyu(sd, goc) if kieu == "khuyu" else so.bang_khop(sd, nhom)
        p, mb, so_khoa, td, md5 = ghi(ten, vao, ra, dict(mt, kieu=kieu))
        tong["tu_the"][ten] = bang
        tong["tep"][ten] = {"tep": p.name, "MB": round(mb, 3), "so_khoa": so_khoa, "tat_dinh": td}
        tong["md5_ra"][ten] = md5
        print(f"{ten}: {mb:.2f} MB, {so_khoa} khoá, tất định={td}, {time.perf_counter() - t:.1f} s", flush=True)
    return ctx, tong, t_dung, t0


def so_voi_goc(tong, chi=None):
    """So mục 1 với goc["khuyu"], mục 2 với goc["khop_lan2"] (so_da_goc.so_sanh_bang); in bảng + tư thế thiếu/thừa;
    trả (danh sách ô, tổng theo nhóm, danh sách tư thế thiếu/thừa)."""
    goc = json.loads(sdg.BANG_MOI.read_text(encoding="utf-8"))
    return sdg.so_sanh_bang(tong["tu_the"], goc, set(chi) if chi else None)


def _sach(o):
    """JSON thuần: số numpy → số Python, NaN → null."""
    if isinstance(o, dict):
        return {k: _sach(v) for k, v in o.items()}
    if isinstance(o, (list, tuple)):
        return [_sach(v) for v in o]
    if isinstance(o, np.generic):
        o = o.item()
    return None if isinstance(o, float) and o != o else o


def ghi_tong(tong):
    p = THU_MUC / "do_tong.json"
    p.write_text(json.dumps(_sach(tong), ensure_ascii=False, indent=1, allow_nan=False), encoding="utf-8")
    json.loads(p.read_text(encoding="utf-8"))


def in_tat_dinh(tong, t_dung, t0):
    td = [v["tat_dinh"] for v in tong["tep"].values()]
    print(f"tất định (so với golden cũ): {td.count('trung')} trùng, {td.count('khac')} khác, {td.count('moi')} mới")
    print(f"thời gian: dựng {t_dung:.1f} s, tổng {time.perf_counter() - t0:.1f} s")


def chi_sinh(tong, t_dung, t0, ghi=True):
    """--chi_sinh: ghi do_tong.json (không có so_sanh/tong_nhom), in SINH_XONG, thoát 0. Lỗi sinh → ngoại lệ (≠ 0)."""
    tong["thoi_gian_s"] = {"dung": round(t_dung, 1), "tong": round(time.perf_counter() - t0, 1)}
    if ghi:
        ghi_tong(tong)
    in_tat_dinh(tong, t_dung, t0)
    print("SINH_XONG")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tu_the", nargs="*")
    ap.add_argument("--chep_goc")
    ap.add_argument("--chi_sinh", action="store_true", help="chỉ sinh, không so bảng SOI_DA cũ; thoát 0 khi sinh xong")
    a = ap.parse_args()
    if a.chep_goc:
        THU_MUC.mkdir(parents=True, exist_ok=True)
        return print("đã chép:", so.chep_goc(a.chep_goc, TEP_GOC))
    ctx, tong, t_dung, t0 = chay(a.tu_the)
    if a.chi_sinh:
        return chi_sinh(tong, t_dung, t0, ghi=not a.tu_the)
    ds, nhom, tt = so_voi_goc(tong, a.tu_the)
    tong["so_sanh"] = [dict(o=o, nhom=n, soi_da=g, tinh_lai=t, dat=d) for o, n, g, t, d in ds]
    tong["tong_nhom"] = {k: dict(dat=v[0], tong=v[1], thieu=v[2], lech_V_lon_nhat_o_dat=v[3]) for k, v in nhom.items()}
    tong["thoi_gian_s"] = {"dung": round(t_dung, 1), "tong": round(time.perf_counter() - t0, 1)}
    tong["tu_the_thieu_thua"] = [f"{c} {t}" for c, t in tt]
    if not a.tu_the:
        ghi_tong(tong)
    for k, (d, n, th, lv) in sorted(nhom.items()):
        print(f"nhóm {k}: {d}/{n} ô đạt, {th} ô không tính lại được, lệch V lớn nhất (ô đạt) {lv:.2e}")
    in_tat_dinh(tong, t_dung, t0)
    kp = [d for _, n, *_, d in ds if n == "khong_phu"]
    print(f"nhóm khong_phu (phải ổn định): {'ĐẠT' if kp and all(kp) else 'LỆCH'}")
    print(f"tư thế thiếu/thừa so bảng gốc: {len(tt)}")
    lech = any(d is False for *_, d in ds) or any(v[2] for v in nhom.values()) or bool(tt)
    print("LECH" if lech else "OK")
    return 1 if lech else 0


if __name__ == "__main__":
    sys.exit(main())
