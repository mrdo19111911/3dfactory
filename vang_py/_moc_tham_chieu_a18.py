"""TẠM (đo mốc tham chiếu ngưỡng da, CHỈ ĐỌC): nhân vật A18T (người lớn, rig Rigify) → npz dạng `lbs_antonia` để
test Rust `moc_tham_chieu.rs` chạy cổng P trên da GỐC của A18 (gộp nhóm DEF về 54 xương bằng ĐÚNG luật của
newcharmorph — `nap/bang_rigify.py`, `nap/xuong.py`).

Đầu vào: `<scratch>/a18_tho.npz` xuất bằng Blender từ `models/A18T/A18T.blend` (chỉ đọc; lưới thân `Nguoi_tran.003`
khoá Basis, nhóm đỉnh, đầu/đuôi xương DEF-*/ORG-* hệ thế giới). A18 nhìn về +y → xoay 180° quanh z về quy ước nguồn
(trước = −y, bên L ở x > 0). Khớp = đầu/đuôi xương DEF (tay/chân hai đoạn: đuôi = đuôi đoạn .001). Khung + trục phụ
dựng bằng `bo_xuong._tu_ncm_khung` (như Antonia). Tư thế nghỉ = tư thế nghỉ của chính A18 (không hạ tay thêm).
Modifier của A18: một Armature, preserve volume TẮT → LBS là đúng cách biến dạng gốc (trừ B-bone nếu có).

Chạy: PYTHONPATH=D:/single-person-v4 python xuong/vang_py/_moc_tham_chieu_a18.py <scratch moc>  → <scratch>/da/moc_a18.npz
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chung  # noqa: E402

CHI = ("upper_arm", "forearm", "thigh", "shin")


def main(scratch: str) -> None:
    from newcharmorph.nap import xuong as nx
    from bo_xuong import ten_vrm
    from bo_xuong._tu_ncm_khung import dau_duoi, dung_nghi
    from bo_xuong.tu_ncm import da_tu_csr

    z = np.load(Path(scratch) / "a18_tho.npz")
    xoay = np.diag([-1.0, -1.0, 1.0])
    dinh = z["dinh"] @ xoay.T
    bt = [s.removesuffix("_rig") for s in z["xuong_ten"]]
    dau, duoi = z["dau"] @ xoay.T, z["duoi"] @ xoay.T
    bi = {t: i for i, t in enumerate(bt)}
    # khớp joint_<X>_{head,tail} từ xương DEF-<X>
    vt, pos = {}, []
    for t in bt:
        if not t.startswith("DEF-"):
            continue
        x = t[4:]
        phan = x.split(".")
        if len(phan) >= 3 and phan[-1].isdigit() and phan[0] in CHI:
            continue                                  # đoạn .001 của chi: chỉ lấy đuôi qua xương chính
        seg = f"DEF-{x}.001"
        cuoi = bi[seg] if (phan[0] in CHI and seg in bi) else bi[t]
        for k, p in ((f"joint_{x}_head", dau[bi[t]]), (f"joint_{x}_tail", duoi[cuoi])):
            vt[k] = len(pos)
            pos.append(p)
    pos = np.array(pos)
    ten, cha, kd, kc = nx._dung_cay(vt, True)
    # nhóm đỉnh → CSR theo nhóm
    tn = [s.removesuffix("_rig") for s in z["ten_nhom"]]
    hang, nhom, w = z["hang"], z["nhom"], z["w"]
    o = np.lexsort((hang, nhom))
    hang, nhom, w = hang[o], nhom[o], w[o]
    con_tro = np.concatenate([[0], np.cumsum(np.bincount(nhom, minlength=len(tn)))])
    n = len(dinh)
    c, x, ts = nx._trong_so_da(tn, con_tro, hang, w, n, {t: i for i, t in enumerate(ten)})
    da, cat = da_tu_csr(c, x, ts, 0)
    d, du, tam = dau_duoi(cha, kd, kc, pos)
    nghi, dai = dung_nghi(cha, d, du)
    vrm = ten_vrm.anh_xa(ten)
    print("xương", len(ten), "đỉnh", n, "tam giác", len(z["tam"]), "xương/đỉnh tối đa", da.chi_so.shape[1],
          "thiếu VRM bắt buộc", ten_vrm.thieu_bat_buoc(vrm))
    ct = np.concatenate([[0], np.cumsum((da.trong_so > 0).sum(1))])
    m = da.trong_so > 0
    vao = {"dinh": chung.doi_truc_diem(dinh), "tam": z["tam"].astype(np.int32),
           "da.con_tro": ct.astype(np.int64), "da.xuong": da.chi_so[m].astype(np.int32), "da.trong_so": da.trong_so[m],
           "khung.ten": ten, "khung.cha": np.asarray(cha, np.int32), "khung.nghi": chung.doi_truc_ma_tran(nghi),
           "khung.dai": dai, "khung.lop": ["chinh"] * len(ten), "khung.vrm_ten": list(vrm),
           "khung.vrm_xuong": np.array([ten.index(b) for b in vrm.values()], np.int32)}
    p = chung.ghi_vang("da", "moc_a18", vao, {}, chung.mo_ta_chuan("_moc_tham_chieu_a18.py", [Path(scratch) / "a18_tho.npz"]),
                       goc=Path(scratch))
    print("ĐÃ GHI", p)


if __name__ == "__main__":
    main(sys.argv[1])
