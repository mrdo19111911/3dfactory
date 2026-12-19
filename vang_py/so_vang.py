"""So sánh bản vàng npz mới sinh với bản trên đĩa, BỎ trường `ngay` trong `_mo_ta`.

Gọi: python so_vang.py <thu_muc_moi> <thu_muc_vang> <ten1.npz> [<ten2.npz> ...]
     python so_vang.py --tu_thu        (tự chứng minh 8 tình huống)
Quy tắc mỗi file: cùng tập khoá + cùng thứ tự; mỗi khoá dữ liệu cùng dtype, shape và trùng từng byte
(NaN cũng trùng bit); khoá `_mo_ta`: giải JSON, bỏ đúng một trường `ngay`, phần còn lại phải bằng nhau.
Thoát 0 nếu khớp hết, 1 nếu lệch (in rõ file/khoá/lý do). Chỉ dùng numpy + thư viện chuẩn.
"""
import json
import os
import sys
import tempfile
from pathlib import Path

import numpy as np

KHOA_MO_TA = "_mo_ta"
TRUONG_BO = "ngay"


def _doc(tep: Path) -> dict:
    """Đọc npz → dict khoá → mảng, giữ thứ tự khoá trong file."""
    with np.load(tep, allow_pickle=False) as z:
        return {k: z[k] for k in z.files}


def _so_mo_ta(a, b):
    """So `_mo_ta` hai bên sau khi bỏ `ngay`; trả chuỗi lý do hoặc None nếu khớp."""
    try:
        ja, jb = json.loads(str(a)), json.loads(str(b))
    except ValueError as e:
        return f"_mo_ta không phải JSON ({e})"
    if not isinstance(ja, dict) or not isinstance(jb, dict):
        return "_mo_ta không phải đối tượng JSON"
    # Cả hai bên phải cùng có hoặc cùng không có `ngay`; lệch là trượt.
    if (TRUONG_BO in ja) != (TRUONG_BO in jb):
        ben = "mới" if TRUONG_BO in ja else "vàng"
        return f"_mo_ta lệch trường `{TRUONG_BO}`: chỉ có ở bên {ben}"
    ja.pop(TRUONG_BO, None)
    jb.pop(TRUONG_BO, None)
    # So theo chuỗi JSON chuẩn hoá: phân biệt 1 / 1.0 / true, đệ quy dict/list (thứ tự khoá dict không có nghĩa, như trước).
    cd = lambda v: json.dumps(v, sort_keys=True, ensure_ascii=False)
    if cd(ja) == cd(jb):
        return None
    khac = sorted(k for k in set(ja) | set(jb) if k not in ja or k not in jb or cd(ja[k]) != cd(jb[k]))
    return f"_mo_ta khác ở trường {khac}"


def so_mot_file(moi: Path, vang: Path) -> list:
    """So một cặp file; trả danh sách lỗi (rỗng = khớp)."""
    loi = []
    for tep in (moi, vang):
        if not tep.is_file():
            loi.append(f"thiếu file {tep}")
    if loi:
        return loi
    dm, dv = _doc(moi), _doc(vang)
    if set(dm) != set(dv):
        loi.append(f"khác tập khoá: chỉ có ở mới {sorted(set(dm) - set(dv))}, chỉ có ở vàng {sorted(set(dv) - set(dm))}")
        return loi
    if list(dm) != list(dv):
        loi.append("cùng tập khoá nhưng khác thứ tự khoá")
    for k in dv:
        a, b = dm[k], dv[k]
        if k == KHOA_MO_TA:
            ly_do = _so_mo_ta(a, b)
            if ly_do:
                loi.append(f"khoá {k}: {ly_do}")
        elif a.dtype != b.dtype:
            loi.append(f"khoá {k}: khác dtype ({a.dtype} so với {b.dtype})")
        elif a.shape != b.shape:
            loi.append(f"khoá {k}: khác shape ({a.shape} so với {b.shape})")
        elif a.tobytes() != b.tobytes():
            loi.append(f"khoá {k}: khác dữ liệu (byte)")
    return loi


def so_nhieu(thu_muc_moi, thu_muc_vang, ten_files) -> int:
    """So danh sách file; in lỗi từng file; trả mã thoát 0/1."""
    tong_loi = 0
    for ten in ten_files:
        loi = so_mot_file(Path(thu_muc_moi) / ten, Path(thu_muc_vang) / ten)
        for d in loi:
            print(f"LỆCH {ten}: {d}")
        tong_loi += len(loi)
    if tong_loi:
        print(f"TRƯỢT: {tong_loi} lỗi trong {len(ten_files)} file")
        return 1
    print(f"ĐẠT: {len(ten_files)} file khớp (bỏ trường `{TRUONG_BO}` của {KHOA_MO_TA})")
    return 0


def _ghi(tep: Path, mo_ta: dict, x, ten_khoa="ra.x"):
    """Ghi npz thử với `_mo_ta` JSON và một mảng dữ liệu."""
    np.savez(tep, **{"_dinh_dang": np.array("thu"), KHOA_MO_TA: np.array(json.dumps(mo_ta)), ten_khoa: x})


def tu_thu() -> int:
    """Chứng minh 8 tình huống trong thư mục tạm; trả 0 nếu cả 8 đúng kỳ vọng."""
    with tempfile.TemporaryDirectory(prefix="so_vang_") as d:
        d = Path(d)
        x = np.arange(6, dtype=np.float64).reshape(2, 3)
        x[0, 0] = np.nan
        mt = {"ngay": "2026-12-10", "hash": "abc", "lenh": "z"}
        _ghi(d / "vang.npz", mt, x)
        x2 = x.copy()
        x2.view(np.uint64)[1, 1] ^= 1  # lật đúng 1 bit
        ca = [
            ("a) chỉ khác ngay", dict(mt, ngay="2026-12-12"), x, "ra.x", True),
            ("b) khác 1 bit dữ liệu", mt, x2, "ra.x", False),
            ("c) khác trường khác của _mo_ta", dict(mt, hash="xyz"), x, "ra.x", False),
            ("d) thiếu khoá", mt, x, "ra.y", False),
            ("e) khác dtype", mt, x.astype(np.float32), "ra.x", False),
            ("f) một bên thiếu ngay", {k: v for k, v in mt.items() if k != "ngay"}, x, "ra.x", False),
            ("g) 1 so với 1.0", dict(mt, n=1.0), x, "ra.x", False, dict(mt, n=1)),
            ("h) 1 so với true", dict(mt, n=True), x, "ra.x", False, dict(mt, n=1)),
        ]
        ok = True
        for c in ca:
            ten, m, arr, khoa, mong_dat = c[:5]
            _ghi(d / "vang.npz", c[5] if len(c) > 5 else mt, x)
            _ghi(d / "moi.npz", m, arr, khoa)
            dat = not so_mot_file(d / "moi.npz", d / "vang.npz")
            dung = dat == mong_dat
            ok &= dung
            print(f"{'ĐÚNG' if dung else 'SAI '} {ten}: {'đạt' if dat else 'trượt'} (kỳ vọng {'đạt' if mong_dat else 'trượt'})")
    print("TỰ THỬ: " + ("QUA cả 8" if ok else "THẤT BẠI"))
    return 0 if ok else 1


def main(argv) -> int:
    """Điểm vào dòng lệnh."""
    if len(argv) == 2 and argv[1] == "--tu_thu":
        return tu_thu()
    if len(argv) < 4:
        print(__doc__)
        return 2
    return so_nhieu(argv[1], argv[2], argv[3:])


if __name__ == "__main__":
    sys.exit(main(sys.argv))
