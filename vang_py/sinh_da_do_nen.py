"""Sinh golden NỀN cổng N (DA-3.15): đo 17 tư thế chuẩn × mọi vùng khớp × 11 chỉ số + toàn cục trên Antonia mặc định
bằng thước `_sinh_da_do_nen_thuoc.py` (CÙNG thước với cổng Rust `xuong-do-da::cong`), TỪNG BÊN riêng.

Chạy từ D:\\single-person-v4 (env: OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4):
    python xuong/vang_py/sinh_da_do_nen.py --k 6             # NỀN CHÍNH THỨC: bật phụ, cắt luật k=6 → nen_antonia_phu_k6_v4
    python xuong/vang_py/sinh_da_do_nen.py --phu tat         # LBS thuần k=0 → nen_antonia_lbs_k0_v4
    python xuong/vang_py/sinh_da_do_nen.py --phu bat14 --k 6 # phụ cấu hình #14 (DA-5.2) → nen_antonia_phu14_k6_v5
    python xuong/vang_py/sinh_da_do_nen.py --k 4 --cach troi # cắt k "giữ k nặng nhất" (_glb_xuong), tham khảo
`--cach luat` = bản Python của luật Rust `xuong_da::cat_k` (`_sinh_da_do_nen_luat.py`; trùng Rust tới làm tròn f32,
kiểm ở `xuong-do-da/tests/nen_cat.rs`); da sau cắt ghi vào `ra.da_cat.*`. Thước v3: xuyên bỏ tam giác cắt/gần chạm
lúc nghỉ (`_sinh_da_do_nen_thuoc.xuyen_them`). Thước v4 (DA-2.10 vòng 2): khớp ngón đo lồi/lõm trong 0,5 × dài đốt,
bỏ đỉnh thuộc đốt xa hơn (golden thước v3 `nen_antonia_phu_k6`, `nen_antonia_lbs_k0_v3` giữ nguyên). Đầu vào = golden do `bo_xuong` sinh (chỉ đọc): `phu_antonia_f32.npz`
(nghỉ, da phụ 174 xương, ma trận da / thế giới 17 tư thế) hoặc `lbs_antonia.npz`; đỉnh tư thế =
`bo_xuong.dong_hoc.lbs` (k=0: tự kiểm ≤ 1e-9 với golden `*_<tư thế>.npz`), rồi làm tròn f32 (như Rust lưu đỉnh).
Ghi file MỚI (đã có → LOI, trừ `--ghi-de`) + mục trong `nen_tong_k6_v4.json` (không đụng `nen_tong*.json` cũ). Dòng cuối `OK`.
"""
from __future__ import annotations

import argparse, json, os, sys  # noqa: E401
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
GOC = Path(os.environ.get("SP4_GOC") or VP.parents[1])
sys.path[:0] = [str(VP), str(GOC)]

import chung  # noqa: E402
import _sinh_da_do_nen_luat as luat  # noqa: E402
import _sinh_da_do_nen_phu14 as phu14  # noqa: E402
import _sinh_da_do_nen_thuoc as th  # noqa: E402
from bo_xuong._glb_xuong import cat_trong_so  # noqa: E402
from bo_xuong.dong_hoc import lbs  # noqa: E402
from bo_xuong.kieu import BoKhung, Da, NhanVatKhung  # noqa: E402

THU_MUC = chung.thu_muc_goc() / "da"
THUOC = "v4"   # thước v4 = v3 + mỏm khớp ngón theo dài đốt (`_sinh_da_do_nen_thuoc.C_MOM_NGON`)
LENH = "python xuong/vang_py/sinh_da_do_nen.py"
B = ("left", "right")
_NGON = [f"{n}{d}" for n in ("Index", "Middle", "Ring", "Little") for d in ("Proximal", "Intermediate", "Distal")]
_NGON += ["ThumbMetacarpal", "ThumbProximal", "ThumbDistal"]
# Tư thế → ([(VRM, tu, den)], đối xứng) — như Rust `tu_the_chuan::Dung::dat`.
VUNG = {f"khuyu_{g}": ([(b + "LowerArm", -.4, .4) for b in B], True) for g in (45, 70, 90, 120, 140)}
VUNG.update({
    "goi_120": ([(b + "LowerLeg", -.4, .4) for b in B], True),
    "hang_90": ([(b + "UpperLeg", -.4, .4) for b in B], True),
    "vai_90": ([(b + "UpperArm", -.4, .4) for b in B], True),
    "vai_150": ([(b + "UpperArm", -.4, .4) for b in B], True),
    "co_cui_40": ([("neck", -.4, .4), ("head", -.4, .4)], True),
    "co_ngua_40": ([("neck", -.4, .4), ("head", -.4, .4)], True),
    "co_xoay_40": ([("neck", -.4, .4), ("head", -.4, .4)], False),
    "co_nghieng_40": ([("neck", -.4, .4), ("head", -.4, .4)], False),
    "ngoi_xom": ([(b + t, -.4, .4) for t in ("UpperLeg", "LowerLeg", "Foot") for b in B], True),
    "van_than_45": ([(t, -.4, .4) for t in ("spine", "chest", "upperChest")], False),
    "van_cang_tay_90": ([(b + "LowerArm", 0.0, 1.0) for b in B], True),
    "nam_tay": ([(b + t, -.4, .4) for b in B for t in _NGON], True),
})
CHI_SO = ("v", "r", "lat", "xuyen", "nep", "gian2", "bep05", "canh_max", "canh_min", "loi", "lom", "R", "Rm", "so_tam")


def nap(phu):
    """(NhanVatKhung glTF, {tư thế: (M, W)}, tiền tố golden đỉnh tư thế, file golden).
    bat14: golden `phu14_antonia_f32` (cấu hình #14, `_sinh_da_do_nen_phu14.py`; chưa có thì sinh trước)."""
    ten = {"bat": "phu_antonia_f32", "bat14": "phu14_antonia_f32", "tat": "lbs_antonia"}[phu]
    if phu == "bat14":
        phu14.sinh()
    z = np.load(THU_MUC / f"{ten}.npz", allow_pickle=False)
    k = "vao.khung." if phu == "tat" else "ra.khung_phu."
    d = "vao.da." if phu == "tat" else "ra.da_phu."
    kh = BoKhung([str(t) for t in z[k + "ten"]], z[k + "cha"], z[k + "nghi"], z[k + "dai"], [str(t) for t in z[k + "lop"]],
                 {str(v): str(z[k + "ten"][x]) for v, x in zip(z[k + "vrm_ten"], z[k + "vrm_xuong"])})
    ct, xs, ws = z[d + "con_tro"], z[d + "xuong"], z[d + "trong_so"]
    K = int(np.diff(ct).max())
    ci, w = np.zeros((len(ct) - 1, K), np.int32), np.zeros((len(ct) - 1, K), np.float32)
    for v in range(len(ct) - 1):
        n = ct[v + 1] - ct[v]
        ci[v, :n], w[v, :n] = xs[ct[v]:ct[v + 1]], ws[ct[v]:ct[v + 1]]
    nv = NhanVatKhung(z["vao.dinh"], z["vao.tam"], kh, Da(ci, w))
    tt = {str(t): (z[f"ra.ma_tran_da.{t}"], z[f"ra.the_gioi.{t}"]) for t in z["vao.tu_the.ten"]}
    csr = (ct, xs, ws, (z[k + "cha"], z[k + "nghi"], z[k + "dai"], [str(t) for t in z[k + "lop"]]))
    return nv, tt, ten + "_", THU_MUC / f"{ten}.npz", csr


def _day(ct, xs, ws):
    """CSR → Da dày (đệm w = 0)."""
    K = max(int(np.diff(ct).max()), 1)
    ci, w = np.zeros((len(ct) - 1, K), np.int32), np.zeros((len(ct) - 1, K), np.float32)
    for v in range(len(ct) - 1):
        n = ct[v + 1] - ct[v]
        ci[v, :n], w[v, :n] = xs[ct[v]:ct[v + 1]], ws[ct[v]:ct[v + 1]]
    return Da(ci, w)


def cat(nv, csr, k, cach):
    """(nv đã cắt, w bỏ lớn nhất (nghĩa gốc), CSR đã cắt hoặc None)."""
    if k == 0:
        return nv, 0.0, None
    if cach == "troi":
        khop, w, bo = cat_trong_so(nv.da, k)
        return NhanVatKhung(nv.dinh, nv.tam, nv.khung, Da(khop, w)), float(bo), None
    ct, xs, ws, tk = luat.cat_k(*csr, k)
    print(f"cắt luật k={k}: {tk}", flush=True)
    bo = luat.w_bo_max(csr[0], csr[1], csr[2], ct, xs)
    return NhanVatKhung(nv.dinh, nv.tam, nv.khung, _day(ct, xs, ws)), bo, (ct, xs, ws)


def chay(phu, k, cach):
    nv0, tt, tien_to, tep, csr = nap(phu)
    nv, w_bo, da_cat = cat(nv0, csr, k, cach)
    s = th.ti_le_co(nv.dinh)
    cap, tthan = th.bang_guong(nv.dinh), th.tam_than(nv)
    vt0 = th.do_da._the_tich_kin(nv.dinh, tthan)
    o, chung_ = {c: [] for c in CHI_SO + ("tu_the", "vung")}, dict(lech_tp_mm=0.0, the_tich_than=0.0, tu_kiem_m=0.0,
                                                               lech_cat_mm=0.0)
    for t, (ds, dx) in VUNG.items():
        M, W = tt[t]
        x = lbs(nv, M)
        if k == 0:
            vang = np.load(THU_MUC / f"{tien_to}{t}.npz")[f"ra.dinh.{t}"]
            chung_["tu_kiem_m"] = max(chung_["tu_kiem_m"], float(np.abs(x - vang).max()))
        else:   # lệch LBS da cắt vs da đủ (mm), như Rust `cong::cat::lech_cat_mm`
            chung_["lech_cat_mm"] = max(chung_["lech_cat_mm"], float(np.linalg.norm(x - lbs(nv0, M), axis=1).max() * 1000))
        x = x.astype(np.float32).astype(np.float64)   # đo trên đỉnh f32 như máy Rust lưu (xem ghi chú đầu file)
        for vrm, tu, den in ds:
            i = nv.khung.vi_tri(nv.khung.ten_vrm[vrm])
            vg = dict(th.chon_vung(nv, i, s), i=i)
            so = th.do_o(nv, vg, tu, den, M, W, x)
            for c in CHI_SO:
                o[c].append(so[c])
            o["tu_the"].append(t), o["vung"].append(vrm)
        if dx:
            chung_["lech_tp_mm"] = max(chung_["lech_tp_mm"], th.lech_tp_mm(x, cap))
        chung_["the_tich_than"] = max(chung_["the_tich_than"], abs(th.do_da._the_tich_kin(x, tthan) / vt0 - 1))
        print(f"{t}: {len(ds)} ô", flush=True)
    chung_.update(ti_le_co=float(s), cao_m=float(th.cao(nv.dinh)), k=k, cach=cach, w_bo_max=w_bo, phu=phu)
    return o, chung_, tep, da_cat


def ten_ca(phu, k, cach):
    """Tên golden: `nen_antonia_<phu|lbs>_k<k>[_troi]_v4` (thước v4; golden thước cũ giữ nguyên, không ghi đè);
    cấu hình #14: `nen_antonia_phu14_k<k>[_troi]_v5` (cùng thước v4, nền v5)."""
    ca = f"nen_antonia_{dict(bat='phu', bat14='phu14', tat='lbs')[phu]}_k{k}"
    return ca + ("_troi" if cach == "troi" and k else "") + "_" + ban(phu)


def ban(phu):
    """Hậu tố bản nền: v4 (cấu hình v1 / LBS thuần), v5 (cấu hình #14)."""
    return "v5" if phu == "bat14" else THUOC


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--phu", choices=("bat", "bat14", "tat"), default="bat")
    ap.add_argument("--k", type=int, default=0)
    ap.add_argument("--cach", choices=("troi", "luat"), default="luat")
    ap.add_argument("--ghi-de", action="store_true")
    a = ap.parse_args()
    ca = ten_ca(a.phu, a.k, a.cach)
    if (THU_MUC / f"{ca}.npz").exists() and not a.ghi_de:
        print(f"{ca}.npz đã có — không ghi đè (thêm --ghi-de nếu thật cần)\nLOI")
        return 1
    o, c, tep, da_cat = chay(a.phu, a.k, a.cach)
    if a.k == 0 and c["tu_kiem_m"] > 1e-9:
        print(f"tự kiểm LBS lệch golden {c['tu_kiem_m']:.2e} m > 1e-9\nLOI")
        return 1
    nguon = [VP / "sinh_da_do_nen.py", VP / "_sinh_da_do_nen_thuoc.py", VP / "_sinh_da_do_chi_so.py", VP / "chung.py",
             VP / "_sinh_da_do_nen_luat.py", VP / "_sinh_da_do_nen_cat.py", VP / "_sinh_da_do_nen_qp.py",
             VP / "_sinh_da_do_nen_phu14.py", VP / "_sinh_da_do_nen_noi.py",
             GOC / "bo_xuong" / "do_da.py", GOC / "bo_xuong" / "dong_hoc.py", GOC / "bo_xuong" / "_glb_xuong.py", tep]
    mt = chung.mo_ta_chuan(LENH + f" --phu {a.phu} --k {a.k} --cach {a.cach}", nguon)
    mt.update(chung=c, thuoc="v4 (v3 + mỏm khớp ngón = 0,5 × dài đốt, bỏ đỉnh thuộc đốt xa hơn)",
              ghi_chu="ô = (tư thế, vùng VRM); số đếm int, số thực f64; lồi/lõm mm; R/Rm m; da_cat = da sau cắt k (CSR)")
    vao = {"o.tu_the": o["tu_the"], "o.vung": o["vung"]}
    ra = {f"o.{k}": np.asarray(o[k]) for k in CHI_SO}
    ra.update({f"chung.{k}": c[k] for k in ("lech_tp_mm", "the_tich_than", "w_bo_max", "ti_le_co", "lech_cat_mm")})
    if da_cat is not None:
        ra.update({"da_cat.con_tro": da_cat[0], "da_cat.xuong": da_cat[1], "da_cat.trong_so": da_cat[2]})
    p = chung.ghi_vang("da", ca, vao, ra, mt, truc="gltf")
    tong_p = THU_MUC / f"nen_tong_k6_{ban(a.phu)}.json"     # nen_tong.json, nen_tong_k6.json giữ nguyên
    tong = json.loads(tong_p.read_text(encoding="utf-8")) if tong_p.exists() else {}
    tong[ca] = dict(chung=c, o=[{k: (v.item() if hasattr(v, "item") else v) for k, v in zip(o, vs)}
                                for vs in zip(*o.values())])
    tong_p.write_text(json.dumps(tong, ensure_ascii=False, indent=1, allow_nan=True), encoding="utf-8")
    print(f"{p.name}: {len(o['v'])} ô; lệch T/P {c['lech_tp_mm']:.4f} mm; |V thân−1| {c['the_tich_than']:.5f}; "
          f"s = {c['ti_le_co']}; tự kiểm {c['tu_kiem_m']:.1e} m; w bỏ {c['w_bo_max']:.5f}; lệch cắt {c['lech_cat_mm']:.4f} mm\nOK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
