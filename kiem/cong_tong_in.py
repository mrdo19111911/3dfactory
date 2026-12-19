"""Phần IN của cổng tổng (KIEM-4.2): bảng theo miền, 10 cổng chậm nhất, cổng không đạt, biên bản."""
from collections import Counter

import cong_tong_chay

TT = ("dat", "truot", "bo_qua", "loi_chay")
TINH_TRANG = {"xong": "xong", "qua_gio": "QUÁ GIỜ", "loi": "LỖI (JSON hỏng/rỗng)", "bi_ngat": "BỊ NGẮT", "chua_chay": "CHƯA CHẠY (hết trần tổng)"}


def bang(tieu_de, hang):
    r = [max(len(str(x)) for x in c) for c in zip(tieu_de, *hang)]
    for h in (tieu_de, ["-" * w for w in r], *hang):
        print(" | ".join(str(x).ljust(w) for x, w in zip(h, r)).rstrip())


def in_cong(cong, kq, tt):
    dem = {m: Counter() for m in cong}
    giay = Counter()
    for k in kq or []:
        dem.setdefault(k.get("mien", "?"), Counter())[k["trang_thai"]] += 1
        giay[k.get("mien", "?")] += cong_tong_chay.giay_cong(k)
    print("== Cổng theo miền (kiem/cong/<miền>.toml) ==")
    bang(["miền", "số cổng", "đạt", "trượt", "bỏ qua", "lỗi chạy", "giây", "tình trạng"],
         [[m, len(cong.get(m, [])), *(dem[m][t] if kq else "-" for t in TT), f"{giay[m]:.1f}" if kq else "-",
           TINH_TRANG.get(tt.get(m, ("", 0))[0], "chưa chạy" if kq is not None else "-")] for m in sorted(dem)])
    return dem


def in_cham_loi(kq):
    """10 cổng chậm nhất và danh sách cổng không đạt (mã thoát, ghi chú, dòng stderr cuối)."""
    print("\n== 10 cổng chậm nhất ==")
    bang(["cổng", "giây", "trạng thái"], [[k.get("id"), f"{cong_tong_chay.giay_cong(k):.1f}", k.get("trang_thai")] for k in sorted(kq, key=lambda k: -cong_tong_chay.giay_cong(k))[:10]])
    xau = [k for k in kq if k.get("trang_thai") != "dat"]  # bo_qua và trạng thái lạ cũng là không đạt
    if xau:
        print(f"\n== {len(xau)} cổng không đạt ==")
        for k in xau:
            e = (k.get("stderr_cuoi") or "").strip().splitlines()
            print(f"  {k.get('id')}: {k.get('trang_thai')}, mã thoát {k.get('ma_thoat', '?')}; {(k.get('ghi_chu') or '')[:70]}" + (f"; stderr: {e[-1][:70]}" if e else ""))


def in_bien_ban(bb):
    print("\n== Biên bản kiểm độc lập theo nhóm ID ==")
    nhom = {}
    for i, k in bb.items():
        nhom.setdefault(i.split("-")[0], Counter())[k] += 1
    bang(["nhóm", "dat", "truot", "khong_dat", "khác"],
         [[n, c["dat"], c["truot"], c["khong_dat"], sum(c.values()) - c["dat"] - c["truot"] - c["khong_dat"]] for n, c in sorted(nhom.items())])
