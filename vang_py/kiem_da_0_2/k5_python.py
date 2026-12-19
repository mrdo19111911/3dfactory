"""K5: đối chiếu Python gốc — dựng lại nhân vật theo `_mo_ta`, chạy bo_xuong.dong_hoc / bo_xuong.phu, đổi trục
(C = [[1,0,0],[0,0,1],[0,-1,0]]) rồi so với golden. Ghi md5 phu.py/_phu_*.py hiện tại vs `_mo_ta.md5_phu`."""
from __future__ import annotations

import hashlib
import json

import numpy as np

from _kc import CA_PHU, GOC, doc, lech, ten_tu_the

C = np.array([[1.0, 0, 0], [0, 0, 1], [0, -1, 0]])
C4 = np.eye(4)
C4[:3, :3] = C


def _nv(ca):
    from bo_xuong._phu_khop_gia import hang_gia, vai_gia
    from bo_xuong._phu_ong import ong_thu
    from bo_xuong.gia import nhan_vat_gia
    if "antonia" in ca:
        import newcharmorph
        from bo_xuong.tu_ncm import tu_newcharmorph
        from newcharmorph.kho_tep import nap_nhan_vat_npz
        from pathlib import Path
        tep = Path(newcharmorph.__file__).resolve().parent / "du_lieu" / "antonia_e.npz"
        return tu_newcharmorph(nap_nhan_vat_npz(str(tep)), None, ha_tay_do=50.0, so_xuong_moi_dinh=0)
    return {"lbs_ong": nhan_vat_gia, "phu_ong": ong_thu, "phu_vai": vai_gia, "phu_hang": hang_gia}[ca]()


def _cd(kh, d, ds, nguon="vao"):
    from bo_xuong.kieu import chuyen_dong_nghi
    cd = chuyen_dong_nghi(kh, len(ds))
    for f, t in enumerate(ds):
        cd.xoay[f], cd.tinh_tien[f] = d[f"{nguon}.xoay.{t}"], d[f"{nguon}.tinh_tien.{t}"]
    return cd


def _csr(da):
    co = da.trong_so > 0
    return np.concatenate([[0], np.cumsum(co.sum(1))]), da.chi_so[co], da.trong_so[co]


def _so_nv(nv, d, kp, dp, ds, cd, nguon_dinh="ra.dinh"):
    from bo_xuong import dong_hoc as dh
    kh = nv.khung
    r = {"so_xuong": kh.so_xuong, "ten_trung": [str(x) for x in d[f"{kp}.ten"]] == list(kh.ten),
         "cha_trung": bool(np.array_equal(d[f"{kp}.cha"], kh.cha)),
         "nghi": lech(d[f"{kp}.nghi"], C4 @ kh.nghi), "dinh_nghi": lech(d["vao.dinh"], nv.dinh @ C.T)}
    ct, xs, ws = _csr(nv.da)
    r["da_csr_trung"] = bool(np.array_equal(d[f"{dp}.con_tro"], ct) and np.array_equal(d[f"{dp}.xuong"], xs)
                             and np.array_equal(d[f"{dp}.trong_so"], ws.astype(np.float32)))
    Mda = dh.ma_tran_da(kh, cd)
    r["dinh_lbs"] = max(lech(dh.lbs(nv, Mda[f]) @ C.T, d[f"{nguon_dinh}.{t}"]) for f, t in enumerate(ds))
    r["so_tu_the_so"] = len(ds)
    return r


def _the_tich(nv):
    v, t = nv.dinh, nv.tam
    return float(np.einsum("ij,ij->i", v[t[:, 0]], np.cross(v[t[:, 1]], v[t[:, 2]])).sum() / 6)


def md5_hien_tai():
    ds = [GOC / "bo_xuong" / "phu.py"] + sorted((GOC / "bo_xuong").glob("_phu_*.py"))
    return {f"bo_xuong/{p.name}": hashlib.md5(p.read_bytes()).hexdigest() for p in ds}


def main():
    from bo_xuong import phu
    out = {}
    for ca in ("lbs_ong", "lbs_antonia"):
        d, nv = doc(ca), _nv(ca)
        ds = ten_tu_the(d)
        out[ca] = _so_nv(nv, d, "vao.khung", "vao.da", ds, _cd(nv.khung, d, ds))
    md5 = md5_hien_tai()
    for ca in CA_PHU:
        d, nv = doc(ca), _nv(ca)
        ds = ten_tu_the(d)
        p = phu.them_sua_khop(phu.them_xoan(nv))
        cd_phu = phu.nuong(nv, p, _cd(nv.khung, d, ds))
        r = _so_nv(p, d, "ra.khung_phu", "ra.da_phu", ds, cd_phu)
        r["xoay_nuong"] = max(lech(cd_phu.xoay[f], d[f"ra.xoay.{t}"]) for f, t in enumerate(ds))
        r["tinh_tien_nuong_he_cha"] = max(lech(cd_phu.tinh_tien[f][p.khung.cha >= 0],
                                               d[f"ra.tinh_tien.{t}"][p.khung.cha >= 0]) for f, t in enumerate(ds))
        r["the_tich_python_goc_m3"] = _the_tich(nv)
        mt = d["_mt"].get("md5_phu", {})
        r["md5_khac"] = sorted(k for k in set(md5) | set(mt) if md5.get(k) != mt.get(k))
        out[ca] = r
    out["md5_hien_tai"] = md5
    print(json.dumps(out, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
