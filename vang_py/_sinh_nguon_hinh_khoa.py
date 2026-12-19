"""Viết xuong/vang/nguon/KHOA_HINH.md: bảng khoá (shape, dtype, ý nghĩa) của 4 golden NGUON-6.1, đọc thẳng từ file.
Gọi từ sinh_nguon_hinh.py sau khi đủ 4 file. Ý nghĩa tra theo tên khoá (tiền tố nhân vật gia/antonia → <nv>)."""
from __future__ import annotations

import json
import re

import numpy as np

CA = ("npz_tom_tat", "trong_so", "luoi_nghi", "tu_the")
Y_NGHIA = {
    "vao.tep": "đường dẫn antonia_d.npz tương đối từ gốc dự án (sha256 trong `_mo_ta.tep_nguon`)",
    "vao.tep_chu_T": "đường dẫn tham_so_makima_chu_T.json",
    "vao.kep": "(2,) = [True, False] ứng chiều 0 của ra.<nv>.vc / ra.<nv>.w",
    "ra.so_khoa": "số khoá của antonia_d.npz (41)",
    "ra.khoa": "tên khoá theo thứ tự trong zip", "ra.dtype": "dtype numpy dạng chuỗi (`<f4`, `|b1`, `<U7`, …)",
    "ra.loai": "so_nguyen | so_thuc | bool | chuoi", "ra.ndim": "số chiều (0 = vô hướng)",
    "ra.shape": "shape, đệm −1 tới 3 chiều", "ra.so_phan_tu": "số phần tử (vô hướng = 1)",
    "ra.tong_nguyen": "nguyên/bool: tổng chính xác (bool = số True); chuỗi: tổng số ký tự; thực: 0",
    "ra.tong_thuc": "math.fsum trên f64 (nguyên cũng điền); chuỗi: 0", "ra.tong_abs": "math.fsum(|x|) f64",
    "ra.dau_nguyen": "phần tử đầu (phẳng, C-order) nếu nguyên/bool", "ra.cuoi_nguyen": "phần tử cuối nếu nguyên/bool",
    "ra.dau_thuc": "phần tử đầu ép f64 (số)", "ra.cuoi_thuc": "phần tử cuối ép f64 (số)",
    "ra.dau_chuoi": "phần tử đầu nếu chuỗi, không thì \"\"", "ra.cuoi_chuoi": "phần tử cuối nếu chuỗi",
    "vao.<nv>.bo.v": "giá trị thanh TRƯỚC meta/kẹp, đủ K thanh theo thứ tự thanh.ten (tu_the.antonia: = MayNumpy.v)",
    "vao.<nv>.bo.meta": "giá trị meta (trước kẹp [−1,1]), theo meta.ten", "vao.<nv>.bo.kieu": "chỉ số kiểu thân",
    "vao.<nv>.bo.kieu_ten": "tên kiểu thân (ThamSo.kieu)", "vao.<nv>.bo.kep": "cờ kẹp (luoi_nghi: (20,), i chẵn → True)", "vao.<nv>.goc":
    "trục-góc (rad) mỗi xương, hệ Python; hàng = tư thế", "vao.antonia.ti_le": "ti_le của json chữ T (bước 7)",
    "vao.antonia.tinh_tien": "tinh_tien của json chữ T (bước 7)",
    "ra.<nv>.vc": "(2, 20, K) giá trị thanh cuối sau bước 1 (meta + kẹp) = MayNumpy._vc; chiều 0 theo vao.kep",
    "ra.<nv>.w": "(2, 20, M) trọng số morph sau bước 2 = MayNumpy._w (TAT/không bật → 0)",
    "ra.<nv>.day_du": "lưới nghỉ đầy đủ (bộ đầu) f64 hệ Python", "ra.<nv>.chi_so_mau": "chỉ số đỉnh lấy mẫu",
    "ra.<nv>.mau": "lưới nghỉ tại chi_so_mau, cả 20 bộ", "ra.<nv>.tong": "fsum x/y/z toàn lưới mỗi bộ",
    "ra.<nv>.chuan": "sqrt(fsum(x²)) toàn lưới", "ra.<nv>.max_abs": "max |toạ độ| toàn lưới",
    "ra.<nv>.luoi_nghi": "lưới nghỉ đầu vào bước 4–6 (f64)", "ra.<nv>.khop": "khớp J×3 = Σ k_trong_so·đỉnh + k_lech",
    "ra.<nv>.G": "(T, B, 3, 4) ma trận FK thế giới [R | t] mỗi xương", "ra.<nv>.dinh": "(T, N, 3) lưới sau LBS",
    "ra.<nv>.do_dich_max": "max |dinh − luoi_nghi| mỗi tư thế (kiểm nhanh)",
    "ra.antonia.luoi_chu_T_f32": "MayNumpy.luoi() trọn bước 4–7 cho chữ T (f32; = dinh[5]·ti_le + tinh_tien)",
}

DAU = """# KHOA_HINH — golden NGUON-6.1 (`xuong/vang/nguon/`)

Sinh bởi `python xuong/vang_py/sinh_nguon_hinh.py` (từ `D:\\single-person-v4`). Đọc: `chung.doc_vang("nguon", ca)`.
Mọi file `_truc = "py"`: **hệ Python** (mét, z lên, mặt −y, trái nhân vật x > 0); KHÔNG đổi trục (Rust so từng bước
trước `doi_truc`). `_mo_ta` (JSON): lenh, ngay, seed, numpy, ghi_chu, tep_nguon [{duong_dan, kich_thuoc, bam sha256+md5}].
Số vô hướng trong `vao.*`/`ra.*` có shape (1,). Chuỗi = `<U`. `<nv>` = `gia` | `antonia`.

## Đáp án Python và ngưỡng Rust
| file | hàm Python | Rust | ngưỡng |
|---|---|---|---|
| npz_tom_tat | `np.load(antonia_d.npz)` | `xuong_npz::Npz` (NGUON-1.2) | nguyên/chuỗi/shape/dtype bằng tuyệt đối; thực \\|Δ\\| ≤ 1e-9·max(tong_abs,1) |
| trong_so | `MayNumpy(nv, kep).dat_tham_so(P)` → `_vc`, `_w` | `thanh.rs` (NGUON-3.1) | ≤ 1e-12 |
| luoi_nghi | `MayNumpy.luoi_nghi()` | `may.rs` `luoi_nghi_py` (NGUON-3.2) | ≤ 1e-9 m; tong/chuan ≤ 1e-9·N |
| tu_the | `TuTheNumpy.khop / fk / lbs` | `khop.rs`, `tu_the_ncm.rs` (NGUON-3.3) | ≤ 1e-9 |

Mọi đáp án đã được đối chiếu chéo với bản tham chiếu numpy thuần `newcharmorph.gia.trong_so_tham_chieu` /
`sinh_tham_chieu` (lệch ≤ 2e-15) trước khi ghi.

## Rust dựng lại đầu vào thế nào
- **antonia**: nạp `vao.tep` (= `newcharmorph/du_lieu/antonia_d.npz`) bằng `doc_ncm::nap`; kiểm sha256 trong `_mo_ta`.
  385 thanh, tất cả DON, 0 meta, 1 kiểu thân ("Default").
- **gia**: KHÔNG đọc file ngoài — mọi trường NhanVat nằm ở `vao.gia.nv.<khoá>` đúng tên khoá `kho_tep.py`
  (`tam`, `nen`, `kieu_ten`, `kieu_mac_dinh`, `bat`, `canh_bao`, `ten`, `kho.*`, `thanh.*`, `meta.*`, `xuong.*`).
  Lưu ý kiểu sau `chung.ghi_vang`: `thanh.loai` int8 → **int32**; `kieu_mac_dinh`, `kho.n_dinh` → int64 shape (1,);
  `ten` → chuỗi shape (). Đây là `newcharmorph.gia.nhan_vat_gia()` (12 đỉnh, 2 kiểu "Kieu1"/"Kieu2", DON, DUONG, AM,
  4 TO_HOP, bản riêng kiểu 2, meta "tuoi", 4 xương goc/lung/co/tay) + 1 morph TAT "Tat_thu" (không trục, có delta,
  bật cả 2 kiểu) → đủ 5 loại. Xương KHÔNG mang tên rigify (bộ giả có sẵn của newcharmorph dùng tên riêng).
- **ThamSo**: `gia_tri` = {thanh.ten[k]: v[k]} cho MỌI k; `meta` = {meta.ten[e]: meta[e]}; `kieu` = kieu_ten (tên);
  ti_le = 1, tinh_tien = 0, tu_the rỗng (trừ ca tu_the). Giá trị thanh vượt khoảng (±1.5× khoảng) để kẹp có tác dụng;
  ~25 % ô bằng đúng mặc định; meta trong [−1.5, 1.5] (bước 1 kẹp meta về [−1, 1]).
- **luoi_nghi**: bộ i dùng kẹp = `vao.<nv>.bo.kep[i]` (i chẵn → True). Antonia chỉ lưu đầy đủ 4 bộ đầu
  (`ra.antonia.day_du`, 4×36030×3 f64) + 2000 đỉnh mẫu cố định (`chi_so_mau`, tăng dần) cho cả 20 bộ + tổng/chuẩn/max
  toàn lưới (để file ≤ 8 MB); gia lưu đầy đủ 20 bộ.
- **tu_the**: lưới nghỉ cho sẵn ở `ra.<nv>.luoi_nghi` (Rust có thể dựng lại bằng MayHinh rồi so, hoặc dùng thẳng để
  thử riêng khop/fk/lbs). antonia: lưới nghỉ = `dat_tham_so(tham_so_makima_chu_T.json)` kẹp True (vao.antonia.bo.v);
  tư thế 0–4 ngẫu nhiên ≤ 40° mọi xương (cả gốc), tư thế 5 = `tu_the` của json (chữ T). FK: T_b(p) = R_b(p − h_b) + h_b,
  h_b = khop[khop_dau[b]] (khop_dau = −1 → 0), G_b = G_cha ∘ T_b; R Rodrigues, |góc| < 1e-12 → I. LBS dày (N·B nhỏ).
"""


def _y_nghia(khoa: str) -> str:
    k = re.sub(r"^(vao|ra)\.(gia|antonia)\.", r"\1.<nv>.", khoa)
    if khoa in Y_NGHIA:
        return Y_NGHIA[khoa]
    if k in Y_NGHIA:
        return Y_NGHIA[k]
    return ""


def _o(x) -> str:
    return str(x).replace("|", "\\|")              # ký tự | trong ô bảng markdown


def _bang_nv(z) -> list[str]:
    """Bảng các khoá vao.gia.nv.* (một lần, lấy từ trong_so.npz)."""
    d = ["", "## Nhân vật giả `vao.gia.nv.*` (giống hệt trong trong_so, luoi_nghi, tu_the)", "",
         "| khoá | shape | dtype |", "|---|---|---|"]
    return d + [f"| `{k}` | {tuple(z[k].shape)} | {_o(z[k].dtype.str)} |" for k in z.files
                if k.startswith("vao.gia.nv.")]


def viet(thu_muc) -> int:
    dong = DAU.splitlines()
    for ca in CA:
        p = thu_muc / f"{ca}.npz"
        with np.load(p, allow_pickle=False) as z:
            mt = json.loads(str(z["_mo_ta"]))
            dong += ["", f"## {ca}.npz ({p.stat().st_size / 1e6:.2f} MB)", "", f"{mt.get('ghi_chu', '')}", "",
                     "| khoá | shape | dtype | ý nghĩa |", "|---|---|---|---|"]
            so_nv = 0
            for k in z.files:
                if k.startswith("vao.gia.nv."):
                    so_nv += 1
                elif not k.startswith("_"):
                    dong.append(f"| `{k}` | {tuple(z[k].shape)} | {_o(z[k].dtype.str)} | {_o(_y_nghia(k))} |")
            if so_nv:
                dong.append(f"| `vao.gia.nv.*` ({so_nv} khoá) | — | — | NhanVat giả đầy đủ, xem bảng cuối |")
    with np.load(thu_muc / "trong_so.npz", allow_pickle=False) as z:
        dong += _bang_nv(z)
    dong += ["", "## Chưa có", "- Không có golden bước 7 riêng ngoài `ra.antonia.luoi_chu_T_f32` (f32).",
             "- Bộ giả không theo tên rigify; NGUON-2.5 (`gia.rs`) được phép khác, test dựng gia từ `vao.gia.nv.*`."]
    (thu_muc / "KHOA_HINH.md").write_text("\n".join(dong) + "\n", encoding="utf-8")
    return len(dong)
