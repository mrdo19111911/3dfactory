"""TẠM (việc đo mốc tham chiếu ngưỡng da, CHỈ ĐỌC): xuất da GỐC của rig nguồn Antonia (CharMorph/Rigify) ra npz
cho test Rust `crates/xuong-do-da/tests/moc_tham_chieu.rs`.

Nguồn duy nhất: nguồn mặc định của `bo_xuong.ghep.nap_nguon` (`newcharmorph/du_lieu/antonia_e.npz`) + chính các
file rig mà nó được dựng từ (`.../characters/Antonia/{weights,joints}/rigify.npz`, cùng thư mục `antonia_e.da.json`).

Khác với da 54 xương của `lbs_antonia` (newcharmorph gộp nhóm DEF): giữ RIÊNG ba loại xương biến dạng gốc của rig mà
bản gộp đã chia đều 0,5/0,5:
  - DEF-knee.{L,R}  : con của thigh, Copy Rotation shin ảnh hưởng 0,5 (đọc từ metarig.blend) → "nửa góc" thigh↔shin,
                      quay quanh đầu xương knee.
  - DEF-thigh-lateral/medial.{L,R}: con của spine (= `goc` sau gộp), Stretch To MCH-thigh-*.{L,R} (con của thigh)
                      → xương co giãn từ chậu tới một điểm trên đùi, giữ thể tích (XZ = 1/√s).
và hệ số trộn DQS theo đỉnh của CharMorph (`lib/rigging.py`: modifier thứ hai preserve volume, nhóm
`preserve_volume_inv`): phần DQS = 1 − w(preserve_volume_inv).
KHÔNG dựng: B-bone (đoạn cong) của các DEF chi, corrective smooth (tuỳ chọn lúc finalize) — ghi trong báo cáo.

Chạy: PYTHONPATH=D:/single-person-v4 python xuong/vang_py/_moc_tham_chieu.py <thư mục scratch moc>
Ghi: <scratch>/da/moc_rig_goc.npz (định dạng xuong.vang v1, hệ glTF).
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chung  # noqa: E402

GOC = Path(__file__).resolve().parents[2]
NGUON = GOC / "newcharmorph" / "du_lieu" / "antonia_e.npz"
RIG = GOC / "nhan_vat_A" / "charmorph" / "tai" / "CharMorph" / "data" / "characters" / "Antonia"
TRO = [("knee", "L"), ("knee", "R"), ("thigh-lateral", "L"), ("thigh-lateral", "R"),
       ("thigh-medial", "L"), ("thigh-medial", "R")]


def main(scratch: str) -> None:
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    from newcharmorph.nap import xuong as nx
    from bo_xuong.tu_ncm import tu_newcharmorph, khop_tu_luoi, _sinh_luoi
    from bo_xuong._tu_ncm_khung import thu_tu_cha_truoc

    nv = nap_nhan_vat_npz(str(NGUON))
    r = nv.xuong
    nk = tu_newcharmorph(nv, None, ha_tay_do=50.0, so_xuong_moi_dinh=0)
    vao_g, _, _, _ = chung.doc_vang("da", "lbs_antonia")
    dinh = chung.doi_truc_diem(nk.dinh)
    print("lệch đỉnh so lbs_antonia", float(np.abs(dinh - vao_g["dinh"]).max()))
    tt = thu_tu_cha_truoc(r.cha)
    moi = np.empty(len(tt), np.int64)
    moi[tt] = np.arange(len(tt))
    assert [r.ten[i] for i in tt] == list(vao_g["khung.ten"]), "thứ tự xương khác golden"

    ten_nhom, con_tro, chi_so, ts = nx.doc_goi_nhom(str(RIG / "weights" / "rigify.npz"))
    n = len(nk.dinh)
    sx = {t: i for i, t in enumerate(r.ten)}
    # kiểm: gộp lại đúng như nguồn (d_* của antonia_e)
    c0, x0, w0 = nx._trong_so_da(ten_nhom, con_tro, chi_so, ts, n, sx)
    assert np.array_equal(c0, r.d_con_tro) and np.array_equal(x0, r.d_xuong), "gộp lại khác nguồn"
    print("gộp lại = nguồn, |Δw| max", float(np.abs(w0 - r.d_trong_so).max()))

    sx_ext = dict(sx)
    for k, (g, c) in enumerate(TRO):
        sx_ext[f"_tro_{g}.{c}"] = len(sx) + k
    goc_fn = nx._nhom_sang_xuong

    def moi_fn(t, s):
        m = re.fullmatch(r"DEF-(knee|thigh-lateral|thigh-medial)\.(L|R)", t)
        if m and f"_tro_{m[1]}.{m[2]}" in s:
            return [(s[f"_tro_{m[1]}.{m[2]}"], 1.0)]
        return goc_fn(t, s)

    nx._nhom_sang_xuong = moi_fn
    try:
        c1, x1, w1 = nx._trong_so_da(ten_nhom, con_tro, chi_so, ts, n, sx_ext)
    finally:
        nx._nhom_sang_xuong = goc_fn
    doi = np.concatenate([moi, np.arange(len(sx), len(sx_ext))])
    x1 = doi[x1]
    print("số hàng có xương trợ", int(np.isin(np.repeat(np.arange(n), np.diff(c1)), np.repeat(np.arange(n), np.diff(c1))[x1 >= len(sx)]).sum()))

    # hệ số DQS theo đỉnh = 1 − w(preserve_volume_inv)
    g = ten_nhom.index("preserve_volume_inv")
    pv = np.zeros(n)
    pv[chi_so[con_tro[g]:con_tro[g + 1]]] = ts[con_tro[g]:con_tro[g + 1]]
    dqs = 1.0 - pv

    # khớp của xương trợ, ở lưới mặc định (chân không đổi khi hạ tay)
    luoi0, _ = _sinh_luoi(nv, {})
    kh = khop_tu_luoi(r, luoi0)
    kt = {t: i for i, t in enumerate(r.khop_ten)}
    P = lambda t: kh[kt[t]]  # noqa: E731
    ci = {t: i for i, t in enumerate(vao_g["khung.ten"])}
    kieu, a, b, dau, dich = [], [], [], [], []
    for gname, c in TRO:
        if gname == "knee":
            kieu.append(0); a.append(ci[f"thigh.{c}"]); b.append(ci[f"shin.{c}"])
            dau.append(P(f"joint_knee.{c}_head")); dich.append(P(f"joint_knee.{c}_tail"))
        else:
            kieu.append(1); a.append(ci["goc"]); b.append(ci[f"thigh.{c}"])
            dau.append(P(f"joint_DEF-{gname}.{c}_head")); dich.append(P(f"joint_MCH-{gname}.{c}_head"))
            print(gname, c, "đuôi DEF ↔ đầu MCH (m)", float(np.linalg.norm(P(f"joint_DEF-{gname}.{c}_tail") - dich[-1])))
    # in phân bố hệ số DQS theo xương trội
    hang = np.repeat(np.arange(n), np.diff(c1))
    troi = np.zeros(n, np.int64)
    best = np.zeros(n)
    for h, x, w in zip(hang, x1, w1):
        if w > best[h]:
            best[h], troi[h] = w, x
    ten_ext = list(vao_g["khung.ten"]) + [f"tro_{g}.{c}" for g, c in TRO]
    for i in np.unique(troi):
        m = troi == i
        print(f"  DQS {ten_ext[i]:>22}: {m.sum():6d} đỉnh, trung bình {dqs[m].mean():.3f}, min {dqs[m].min():.3f}")
    out = Path(scratch)
    vao = {"dinh": dinh, "da.con_tro": c1.astype(np.int64), "da.xuong": x1.astype(np.int32),
           "da.trong_so": w1.astype(np.float32), "dqs": dqs.astype(np.float32),
           "tro.ten": [f"tro_{g}.{c}" for g, c in TRO], "tro.kieu": np.array(kieu, np.int32),
           "tro.a": np.array(a, np.int32), "tro.b": np.array(b, np.int32),
           "tro.dau": chung.doi_truc_diem(np.array(dau)), "tro.dich": chung.doi_truc_diem(np.array(dich))}
    p = chung.ghi_vang("da", "moc_rig_goc", vao, {}, chung.mo_ta_chuan("_moc_tham_chieu.py", [NGUON, RIG / "weights" / "rigify.npz"]), goc=out)
    print("ĐÃ GHI", p)


if __name__ == "__main__":
    main(sys.argv[1])
