"""Đợt 13 (đổi cổng da) — golden NỀN cổng N v6: `xuong/vang/da/nen_antonia_phu18_k6_v6.npz` + mục trong `nen_tong_k6_v6.json`.

v6 = v5 (`nen_antonia_phu14_k6_v5.npz`, KHÔNG sửa) TỪNG SỐ, trừ các ô đổi nền (điều phối quyết, chỉ ô #16/#18 tác động +
nắm tay, vai 150° đổi tư thế): mọi ô khuỷu, gối 120°, ngồi xổm cẳng chân (phần gối), vai 90°, vai 150° (lượt 2, nhịp vai–đòn), 30 ô nắm tay. Số đo của các ô đó lấy từ
thước cổng RUST (`xuong/crates/xuong-do-da/tests/nen_v6.rs`, mặc định mới = `them_mac_dinh` = #14 + #18 + #16, tư thế
`nam_tay` mới), vì Python CHƯA có #16/#18 (bo_xuong chỉ có #14). Chỉ số không đo theo tư thế (R, Rm, so_tam: hình học vùng
lúc nghỉ, xương không đổi) và nền toàn cục giữ v5, TRỪ |V thân − 1| (dòng `_chung the_tich_than` của tsv; phải < 1 %; điều
phối quyết lượt 3 vì tư thế vai 150° mới dời đòn).

    python xuong/vang_py/_sinh_da_do_nen_v6.py <tsv> [--ghi-de]
    python xuong/vang_py/_sinh_da_do_nen_rs.py nen_antonia_phu18_k6_v6 > xuong/crates/xuong-do-da/src/nen_o_k6_v6.rs
<tsv> = tệp do `NEN_V6_TSV=<tsv> cargo test -p xuong-do-da --release --test nen_v6 -- --ignored` ghi (f32 in khứ hồi).
Ghi FILE MỚI (đã có → LOI, trừ `--ghi-de`); v5 và `nen_tong_k6_v5.json` không đụng. Dòng cuối `OK`.
"""
from __future__ import annotations

import argparse
import csv
import json
import sys
from pathlib import Path

import numpy as np

VP = Path(__file__).resolve().parent
sys.path.insert(0, str(VP))
import chung  # noqa: E402

V5, V6 = "nen_antonia_phu14_k6_v5", "nen_antonia_phu18_k6_v6"
COT_SO = ("v", "r", "canh_max", "canh_min", "loi", "lom")
COT_DEM = ("lat", "xuyen", "nep", "gian2", "bep05")
# nền |V thân − 1| riêng theo tư thế (Rust: `nen_o::NEN_V_THAN_RIENG_V6`; không nằm trong npz)
THE_TICH_THAN_RIENG = {"vai_150": 0.010467}
SO_O_DOI = 48   # 10 khuỷu + 2 gối 120° + 2 ngồi xổm cẳng chân + 2 vai 90° + 2 vai 150° (tư thế đổi, lượt 2) + 30 nắm tay


def doi_nen(tu_the: str, vung: str) -> bool:
    """Như Rust `tests/nen_v6.rs::doi_nen`."""
    return (tu_the.startswith("khuyu_") or tu_the in ("goi_120", "vai_90", "vai_150", "nam_tay")
            or (tu_the == "ngoi_xom" and vung.endswith("LowerLeg")))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("tsv")
    ap.add_argument("--ghi-de", action="store_true")
    a = ap.parse_args()
    dich = chung.thu_muc_goc() / "da" / f"{V6}.npz"
    if dich.exists() and not a.ghi_de:
        print(f"{dich.name} đã có — không ghi đè\nLOI")
        return 1
    vao, ra, mt5, truc = chung.doc_vang("da", V5)
    tt, vg = [str(x) for x in vao["o.tu_the"]], [str(x) for x in vao["o.vung"]]
    with open(a.tsv, encoding="utf-8", newline="") as f:
        dong = list(csv.DictReader(f, delimiter="\t"))
    moi = {k: np.array(v, copy=True) for k, v in ra.items()}
    da_doi = set()
    chung_moi = dict(mt5["chung"])
    for d in [x for x in dong if x["tu_the"] == "_chung"]:   # nền toàn cục đo lại riêng (lượt 3: chỉ the_tich_than)
        if d["vung"] != "the_tich_than" or not float(d["v"]) < 0.01:
            raise RuntimeError(f"dòng toàn cục lạ hoặc ≥ 1 %: {d}")
        moi["chung.the_tich_than"][...] = float(np.float32(d["v"]))
        chung_moi["the_tich_than"] = float(np.float32(d["v"]))
    dong = [x for x in dong if x["tu_the"] != "_chung"]
    for d in dong:
        o = (d["tu_the"], d["vung"])
        if not doi_nen(*o) or o in da_doi:
            raise RuntimeError(f"ô {o} không thuộc danh sách đổi nền hoặc lặp")
        i = next(i for i in range(len(tt)) if (tt[i], vg[i]) == o)
        for c in COT_SO:
            moi[f"o.{c}"][i] = float(np.float32(d[c]))
        for c in COT_DEM:
            moi[f"o.{c}"][i] = int(d[c])
        da_doi.add(o)
    can = {(t, v) for t, v in zip(tt, vg) if doi_nen(t, v)}
    if da_doi != can or len(can) != SO_O_DOI:
        raise RuntimeError(f"thiếu/thừa ô: tsv {len(da_doi)}, danh sách {len(can)} (cần {SO_O_DOI})")
    for k, v in ra.items():   # ô ngoài danh sách + toàn cục (trừ the_tich_than đo lại): TRÙNG v5 từng bit
        if k == "chung.the_tich_than":
            continue
        giu = [i for i in range(len(tt)) if (tt[i], vg[i]) not in can] if k.startswith("o.") else slice(None)
        if not np.array_equal(np.asarray(v)[giu], moi[k][giu], equal_nan=v.dtype.kind == "f"):
            raise RuntimeError(f"{k}: ô ngoài danh sách khác v5")
    nguon = [VP / "_sinh_da_do_nen_v6.py", VP / "chung.py", chung.thu_muc_goc() / "da" / f"{V5}.npz", Path(a.tsv),
             VP.parent / "crates" / "xuong-do-da" / "tests" / "nen_v6.rs"]
    mt = chung.mo_ta_chuan(f"python xuong/vang_py/_sinh_da_do_nen_v6.py {Path(a.tsv).name}", nguon)
    mt.update(chung=chung_moi, chung_v5=mt5["chung"], thuoc="v4; ô đổi nền đo bằng thước cổng Rust (cùng định nghĩa, Rust–Python ≤ 1e-4 ở v5)",
              cau_hinh="them_mac_dinh = #14 + #18 (trần bản lề 0,30 theo góc) + #16 (K khớp cầu theo đoạn chi); nam_tay mới",
              o_doi=sorted(f"{t}/{v}" for t, v in can),
              ghi_chu="v6 = v5 từng số trừ ô o_doi (v, r, canh_max, canh_min, loi, lom, 5 số đếm) và toàn cục the_tich_than (đo lại "
                      "riêng, lượt 3); R/Rm/so_tam + toàn cục khác = v5. Lồi/lõm ô đổi nền đo bằng thước có tam_cha (đợt 13 lượt 3)")
    p = chung.ghi_vang("da", V6, vao, moi, mt, truc=truc)
    tong_p = chung.thu_muc_goc() / "da" / "nen_tong_k6_v6.json"
    tong = json.loads(tong_p.read_text(encoding="utf-8")) if tong_p.exists() else {}
    cot = [k[2:] for k in moi if k.startswith("o.")]
    tong[V6] = dict(chung=chung_moi, o_doi=mt["o_doi"], the_tich_than_rieng=THE_TICH_THAN_RIENG,
                    the_tich_than_rieng_ghi_chu="Nền |V thân−1| RIÊNG theo tư thế (điều phối 2026-12-12); 16 tư thế còn lại dùng chung.the_tich_than. "
                                                "Trần cứng 0,011. Bản trước: nen_tong_k6_v6c.json",
                    o=[dict(tu_the=tt[i], vung=vg[i], **{c: moi[f"o.{c}"][i].item() for c in cot}) for i in range(len(tt))])
    tong_p.write_text(json.dumps(tong, ensure_ascii=False, indent=1, allow_nan=True), encoding="utf-8")
    print(f"{p.name}: {len(tt)} ô, đổi {len(can)} ô; ô khác + toàn cục trùng v5 từng bit\nOK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
