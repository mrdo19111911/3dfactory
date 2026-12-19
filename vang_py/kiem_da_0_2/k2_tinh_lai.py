"""K2: tính lại FK + ma trận da + LBS CSR bằng numpy thuần CHỈ từ khoá vao.* (nhóm LBS) hoặc
vao.dinh + ra.khung_phu/da_phu/xoay/tinh_tien (nhóm phụ). Ngưỡng 1e-9. Thử cả 2 cách hiểu tinh_tien."""
from __future__ import annotations

import json

from _kc import CA_LBS, CA_PHU, doc, fk, lbs, lech, ten_tu_the

NGUONG = 1e-9


def _mot_ca(ca, phu):
    d = doc(ca)
    kp = "ra.khung_phu" if phu else "vao.khung"
    dp = "ra.da_phu" if phu else "vao.da"
    cha, nghi = d[f"{kp}.cha"], d[f"{kp}.nghi"]
    ct, xs, ws = d[f"{dp}.con_tro"], d[f"{dp}.xuong"], d[f"{dp}.trong_so"]
    nguon_q = "ra" if phu else "vao"
    kq = {"the_gioi": 0.0, "ma_tran_da": 0.0, "dinh": 0.0, "the_gioi_cach_cuc_bo": 0.0, "so_tu_the": 0}
    for t in ten_tu_the(d):
        q, tt = d[f"{nguon_q}.xoay.{t}"], d[f"{nguon_q}.tinh_tien.{t}"]
        W, M = fk(cha, nghi, q, tt, "cong")
        W2, _ = fk(cha, nghi, q, tt, "cuc_bo")
        kq["the_gioi"] = max(kq["the_gioi"], lech(W, d[f"ra.the_gioi.{t}"]))
        kq["ma_tran_da"] = max(kq["ma_tran_da"], lech(M, d[f"ra.ma_tran_da.{t}"]))
        kq["the_gioi_cach_cuc_bo"] = max(kq["the_gioi_cach_cuc_bo"], lech(W2, d[f"ra.the_gioi.{t}"]))
        kq["dinh"] = max(kq["dinh"], lech(lbs(d["vao.dinh"], ct, xs, ws, M), d[f"ra.dinh.{t}"]))
        kq["so_tu_the"] += 1
    if phu:  # chuyển động gốc (vao.xoay) trên khung gốc: chỉ để biết phụ thay đổi bao nhiêu
        kq["dinh_phu_vs_lbs_thuong_max_m"] = max(
            lech(lbs(d["vao.dinh"], d["vao.da.con_tro"], d["vao.da.xuong"], d["vao.da.trong_so"],
                     fk(d["vao.khung.cha"], d["vao.khung.nghi"], d[f"vao.xoay.{t}"], d[f"vao.tinh_tien.{t}"])[1]),
                 d[f"ra.dinh.{t}"]) for t in ten_tu_the(d))
    kq["dat"] = all(kq[k] <= NGUONG for k in ("the_gioi", "ma_tran_da", "dinh"))
    return kq


def main():
    out = {ca: _mot_ca(ca, False) for ca in CA_LBS}
    out.update({ca: _mot_ca(ca, True) for ca in CA_PHU})
    print(json.dumps(out, ensure_ascii=False, indent=1))
    print("OK" if all(v["dat"] for v in out.values()) else "LOI")


if __name__ == "__main__":
    main()
