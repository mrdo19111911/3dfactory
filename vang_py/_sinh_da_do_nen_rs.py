"""DA-3.15 — in bảng Rust `xuong-do-da/src/nen_o_k<k>.rs` từ golden nền Python (chép số, không tính gì thêm).

    python xuong/vang_py/_sinh_da_do_nen_rs.py nen_antonia_phu_k6_v4 > xuong/crates/xuong-do-da/src/nen_o_k6_v4.rs
    python xuong/vang_py/_sinh_da_do_nen_rs.py nen_antonia_phu14_k6_v5 > xuong/crates/xuong-do-da/src/nen_o_k6_v5.rs
Số f32 in ngắn nhất mà vẫn trùng bit (`np.format_float_positional(..., unique=True)`).
"""
from __future__ import annotations

import re
import sys

import numpy as np

sys.path.insert(0, __file__.rsplit("\\", 1)[0].rsplit("/", 1)[0])
import chung  # noqa: E402


def so(x):
    return np.format_float_positional(np.float32(x), unique=True, trim="0")


def main(ca):
    vao, ra, mt, _ = chung.doc_vang("da", ca)
    k = int(mt["chung"]["k"])
    hoa = re.sub(r"^NEN_ANTONIA_(PHU_)?", "", ca.upper())     # phu_k6_v4 → K6_V4; phu14_k6_v5 → PHU14_K6_V5
    n = len(vao["o.tu_the"])
    print(f"//! Bảng nền cổng N, k = {k} — CHÉP MÁY từ golden Python `xuong/vang/da/{ca}.npz` bằng")
    print(f"//! `python xuong/vang_py/_sinh_da_do_nen_rs.py {ca}` (không sửa tay). Thước {mt.get('thuoc', 'v3')};")
    print("//! cắt k bằng bản Python của luật `xuong_da::cat_k` (trùng Rust tới làm tròn f32).")
    kiem = "tests/chot_da.rs" if "phu14" in ca else "tests/nen_cong.rs"
    print(f"//! Kiểm chép đúng: `{kiem}`. Xem `nen_o.rs`.\n")
    print("use super::{o, NenO};\nuse crate::kieu::NguongChung;\n")
    print(f"/// {n} ô = mọi vùng của 17 tư thế chuẩn: (tư thế, vùng, V/V0, r/r0, [lật, xuyên, nếp, giãn>2, bẹp<0,5],")
    print("/// cạnh max, lồi mm, lõm mm).")
    print(f"pub const BANG_{hoa}: [NenO; {n}] = [")
    for i in range(n):
        d = ", ".join(str(int(ra[f"o.{c}"][i])) for c in ("lat", "xuyen", "nep", "gian2", "bep05"))
        f = [so(ra[f"o.{c}"][i]) for c in ("v", "r", "canh_max", "loi", "lom")]
        print(f'    o("{vao["o.tu_the"][i]}", "{vao["o.vung"][i]}", {f[0]}, {f[1]}, [{d}], {f[2]}, {f[3]}, {f[4]}),')
    print("];\n")
    c = {x: so(ra[f"chung.{x}"][0]) for x in ("lech_tp_mm", "the_tich_than", "w_bo_max", "lech_cat_mm")}
    print("/// Nền toàn cục (cùng golden): lệch T/P lớn nhất (mm), |V/V0 − 1| thân lớn nhất, cắt k: w bỏ khỏi hàng lớn nhất")
    print("/// (nghĩa gốc) và lệch LBS da cắt vs da đủ lớn nhất (mm) trên 17 tư thế.")
    print(f"pub const NEN_CHUNG_{hoa}: NguongChung = NguongChung {{\n    lech_trai_phai_mm: Some({c['lech_tp_mm']}),")
    print(f"    the_tich_than: Some({c['the_tich_than']}),\n    cat_k: Some({k}),")
    print(f"    cat_k_w_max: Some({c['w_bo_max']}),\n    cat_k_lech_mm: Some({c['lech_cat_mm']}),\n}};")


if __name__ == "__main__":
    main(sys.argv[1])
