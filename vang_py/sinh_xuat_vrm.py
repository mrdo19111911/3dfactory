"""Sinh đáp án XUAT-3.2/3.3: xuong/vang/xuat/vrm_humanoid.json (+ vrm_meta.json) từ bo_xuong._glb_vrm.vrm_mo_rong.

Chạy từ D:\\single-person-v4 (Bash):
    OPENBLAS_NUM_THREADS=1 PYTHONIOENCODING=utf-8 PYTHONPATH=D:/single-person-v4 SP4_GOC='D:\\single-person-v4' \\
        python xuong/vang_py/sinh_xuat_vrm.py
Ca:
  - `nguoi_k8`: khung người thật dựng như ca `nguoi_k8` của sinh_xuat.py (nguồn mặc định của ghep.nap_nguon, chỉ khung).
  - `khung_gia_55`: khung giả 55 xương VRM (tên "x_<tênVRM>", thứ tự xáo bằng seed cố định, mọi cha = −1) + 2 xương
    không thuộc VRM — để chỉ số nút KHÔNG trùng thứ tự bảng VRM.
  - `thieu`: khung_gia_55 bỏ vài xương bắt buộc khỏi ten_vrm → lỗi ValueError của Python + danh sách tên thiếu.
Mỗi ca lưu `ten_xuong` (đúng thứ tự nút = thứ tự xương), `cha`, `ten_vrm` (VRM → tên xương), `humanoid`, `bo_qua`.
Không ghi ngày giờ → chạy lại cho file trùng byte (băm nguồn để biết đáp án sinh từ đâu).
"""
from __future__ import annotations

import json, os, sys  # noqa: E401
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
GOC = Path(os.environ.get("SP4_GOC") or Path(__file__).resolve().parents[2])
sys.path.insert(0, str(GOC))

import chung  # noqa: E402
from _sinh_xuat_ca import tep_nguon_mac_dinh  # noqa: E402
from bo_xuong import _glb_vrm  # noqa: E402
from bo_xuong.kieu import BoKhung  # noqa: E402

MIEN, HAT = "xuat", 20261211
THIEU = ("spine", "leftFoot", "rightHand", "head")   # bỏ khỏi ten_vrm ở ca `thieu`
LENH = "python xuong/vang_py/sinh_xuat_vrm.py"


def khung_nguoi() -> BoKhung:
    """Khung người thật: tu_newcharmorph(nguồn mặc định, ha_tay_do=50, so_xuong_moi_dinh=8) như ca nguoi_k8."""
    from newcharmorph.kho_tep import nap_nhan_vat_npz
    from bo_xuong import tu_ncm
    tep = tep_nguon_mac_dinh()
    if not tep.is_file():
        raise FileNotFoundError(f"không thấy nguồn mặc định {tep}")
    return tu_ncm.tu_newcharmorph(nap_nhan_vat_npz(str(tep)), None, ha_tay_do=50.0, so_xuong_moi_dinh=8).khung


def khung_gia_55() -> BoKhung:
    """55 xương VRM xáo thứ tự + 'toc_0' (đầu) và 'phu_0' (giữa), mọi cha = −1, nghi = I, dai = 0.1."""
    rng = np.random.default_rng(HAT)
    ten = [f"x_{t}" for t in _glb_vrm.MOI_XUONG]
    ten = [ten[i] for i in rng.permutation(len(ten))]
    ten.insert(0, "toc_0")
    ten.insert(30, "phu_0")
    b = len(ten)
    tv = {t: f"x_{t}" for t in _glb_vrm.MOI_XUONG}
    return BoKhung(ten, -np.ones(b, np.int32), np.tile(np.eye(4), (b, 1, 1)), np.full(b, 0.1), ten_vrm=tv)


def mo_ta_ca(k: BoKhung) -> dict:
    ext, la = _glb_vrm.vrm_mo_rong(k, "nhan_vat")
    return dict(ten_xuong=list(k.ten), cha=[int(c) for c in k.cha], ten_vrm=dict(k.ten_vrm),
                humanoid=ext["humanoid"], bo_qua=list(la), so_xuong=k.so_xuong)


def ca_thieu(k: BoKhung) -> dict:
    tv = {a: b for a, b in k.ten_vrm.items() if a not in THIEU}
    k2 = BoKhung(list(k.ten), k.cha.copy(), k.nghi.copy(), k.dai.copy(), ten_vrm=tv)
    try:
        _glb_vrm.vrm_mo_rong(k2, "nhan_vat")
    except ValueError as e:
        thieu = [t for t in _glb_vrm.BAT_BUOC if t not in tv]
        return dict(khung="khung_gia_55", bo_khoi_ten_vrm=list(THIEU), loi=str(e), thieu=thieu)
    raise RuntimeError("vrm_mo_rong không báo thiếu xương bắt buộc")


def meta_py() -> dict:
    """Meta Python của vrm_mo_rong (tối thiểu) — Rust meta_json phải chứa đủ các khoá/giá trị này."""
    return _glb_vrm.vrm_mo_rong(khung_gia_55(), "nhan_vat")[0]["meta"]


def ghi(ten: str, du: dict) -> Path:
    p = chung.thu_muc_goc() / MIEN / ten
    p.parent.mkdir(parents=True, exist_ok=True)
    noi_dung = json.dumps(du, ensure_ascii=False, indent=1) + "\n"
    tam = p.with_name(p.name + ".dang_ghi")
    tam.write_bytes(noi_dung.encode("utf-8"))
    os.replace(tam, p)
    return p


def mo_ta_nguon() -> list:
    tep = [GOC / "bo_xuong" / f"{t}.py" for t in ("_glb_vrm", "kieu", "tu_ncm", "_tu_ncm_khung", "ten_vrm")]
    tep += [Path(__file__).resolve(), tep_nguon_mac_dinh()]
    return [dict(duong_dan=str(t).replace("\\", "/"), bam=chung.bam_tep(t)) for t in tep if Path(t).is_file()]


def main():
    nguon = mo_ta_nguon()
    kg = khung_gia_55()
    ca = {"nguoi_k8": mo_ta_ca(khung_nguoi()), "khung_gia_55": mo_ta_ca(kg)}
    for ten, c in ca.items():
        hb = c["humanoid"]["humanBones"]
        if any(c["ten_xuong"][v["node"]] != c["ten_vrm"][t] for t, v in hb.items()):
            raise RuntimeError(f"{ten}: node không khớp tên xương")
        print(f"{ten}: {c['so_xuong']} xương, {len(hb)} humanBones, bỏ qua {c['bo_qua']}")
    du = dict(_mo_ta=dict(lenh=LENH, dap_an="bo_xuong._glb_vrm.vrm_mo_rong(khung, 'nhan_vat')['humanoid']",
                          tep_nguon=nguon, bat_buoc=list(_glb_vrm.BAT_BUOC)),
              ca=ca, thieu=ca_thieu(kg))
    print(f"thieu: {du['thieu']['loi']}")
    p1 = ghi("vrm_humanoid.json", du)
    p2 = ghi("vrm_meta.json", dict(_mo_ta=dict(lenh=LENH, dap_an="vrm_mo_rong(...)['meta']", tep_nguon=nguon[:1]),
                                   meta=meta_py()))
    for p in (p1, p2):
        print(f"{p}: {p.stat().st_size} byte, {chung.bam_tep(p)}")
    print("OK")


if __name__ == "__main__":
    main()
