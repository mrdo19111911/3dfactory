# KHOA_HINH — golden NGUON-6.1 (`xuong/vang/nguon/`)

Sinh bởi `python xuong/vang_py/sinh_nguon_hinh.py` (từ `D:\single-person-v4`). Đọc: `chung.doc_vang("nguon", ca)`.
Mọi file `_truc = "py"`: **hệ Python** (mét, z lên, mặt −y, trái nhân vật x > 0); KHÔNG đổi trục (Rust so từng bước
trước `doi_truc`). `_mo_ta` (JSON): lenh, ngay, seed, numpy, ghi_chu, tep_nguon [{duong_dan, kich_thuoc, bam sha256+md5}].
Số vô hướng trong `vao.*`/`ra.*` có shape (1,). Chuỗi = `<U`. `<nv>` = `gia` | `antonia`.

## Đáp án Python và ngưỡng Rust
| file | hàm Python | Rust | ngưỡng |
|---|---|---|---|
| npz_tom_tat | `np.load(antonia_d.npz)` | `xuong_npz::Npz` (NGUON-1.2) | nguyên/chuỗi/shape/dtype bằng tuyệt đối; thực \|Δ\| ≤ 1e-9·max(tong_abs,1) |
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

## npz_tom_tat.npz (0.03 MB)

tóm tắt 41 khoá của newcharmorph/du_lieu/antonia_d.npz; tổng thực = math.fsum f64; so: nguyên bằng tuyệt đối, thực |Δ| ≤ 1e-9·max(tong_abs, 1)

| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep` | () | <U34 | đường dẫn antonia_d.npz tương đối từ gốc dự án (sha256 trong `_mo_ta.tep_nguon`) |
| `ra.so_khoa` | (1,) | <i8 | số khoá của antonia_d.npz (41) |
| `ra.khoa` | (41,) | <U16 | tên khoá theo thứ tự trong zip |
| `ra.dtype` | (41,) | <U4 | dtype numpy dạng chuỗi (`<f4`, `\|b1`, `<U7`, …) |
| `ra.loai` | (41,) | <U9 | so_nguyen \| so_thuc \| bool \| chuoi |
| `ra.ndim` | (41,) | <i4 | số chiều (0 = vô hướng) |
| `ra.shape` | (41, 3) | <i8 | shape, đệm −1 tới 3 chiều |
| `ra.so_phan_tu` | (41,) | <i8 | số phần tử (vô hướng = 1) |
| `ra.tong_nguyen` | (41,) | <i8 | nguyên/bool: tổng chính xác (bool = số True); chuỗi: tổng số ký tự; thực: 0 |
| `ra.tong_thuc` | (41,) | <f8 | math.fsum trên f64 (nguyên cũng điền); chuỗi: 0 |
| `ra.tong_abs` | (41,) | <f8 | math.fsum(\|x\|) f64 |
| `ra.dau_nguyen` | (41,) | <i8 | phần tử đầu (phẳng, C-order) nếu nguyên/bool |
| `ra.cuoi_nguyen` | (41,) | <i8 | phần tử cuối nếu nguyên/bool |
| `ra.dau_thuc` | (41,) | <f8 | phần tử đầu ép f64 (số) |
| `ra.cuoi_thuc` | (41,) | <f8 | phần tử cuối ép f64 (số) |
| `ra.dau_chuoi` | (41,) | <U22 | phần tử đầu nếu chuỗi, không thì "" |
| `ra.cuoi_chuoi` | (41,) | <U22 | phần tử cuối nếu chuỗi |

## trong_so.npz (0.34 MB)

20 ThamSo ngẫu nhiên × {gia, antonia} × kẹp {True, False}; vc = MayNumpy._vc (bước 1: meta + kẹp), w = MayNumpy._w (bước 2); đối chiếu gia.trong_so_tham_chieu ≤ 1e-12

| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep` | () | <U34 | đường dẫn antonia_d.npz tương đối từ gốc dự án (sha256 trong `_mo_ta.tep_nguon`) |
| `vao.kep` | (2,) | \|b1 | (2,) = [True, False] ứng chiều 0 của ra.<nv>.vc / ra.<nv>.w |
| `vao.gia.bo.v` | (20, 4) | <f8 | giá trị thanh TRƯỚC meta/kẹp, đủ K thanh theo thứ tự thanh.ten (tu_the.antonia: = MayNumpy.v) |
| `vao.gia.bo.meta` | (20, 1) | <f8 | giá trị meta (trước kẹp [−1,1]), theo meta.ten |
| `vao.gia.bo.kieu` | (20,) | <i8 | chỉ số kiểu thân |
| `vao.gia.bo.kieu_ten` | (20,) | <U5 | tên kiểu thân (ThamSo.kieu) |
| `vao.antonia.bo.v` | (20, 385) | <f8 | giá trị thanh TRƯỚC meta/kẹp, đủ K thanh theo thứ tự thanh.ten (tu_the.antonia: = MayNumpy.v) |
| `vao.antonia.bo.meta` | (20, 0) | <f8 | giá trị meta (trước kẹp [−1,1]), theo meta.ten |
| `vao.antonia.bo.kieu` | (20,) | <i8 | chỉ số kiểu thân |
| `vao.antonia.bo.kieu_ten` | (20,) | <U7 | tên kiểu thân (ThamSo.kieu) |
| `ra.gia.vc` | (2, 20, 4) | <f8 | (2, 20, K) giá trị thanh cuối sau bước 1 (meta + kẹp) = MayNumpy._vc; chiều 0 theo vao.kep |
| `ra.gia.w` | (2, 20, 9) | <f8 | (2, 20, M) trọng số morph sau bước 2 = MayNumpy._w (TAT/không bật → 0) |
| `ra.antonia.vc` | (2, 20, 385) | <f8 | (2, 20, K) giá trị thanh cuối sau bước 1 (meta + kẹp) = MayNumpy._vc; chiều 0 theo vao.kep |
| `ra.antonia.w` | (2, 20, 385) | <f8 | (2, 20, M) trọng số morph sau bước 2 = MayNumpy._w (TAT/không bật → 0) |
| `vao.gia.nv.*` (38 khoá) | — | — | NhanVat giả đầy đủ, xem bảng cuối |

## luoi_nghi.npz (4.54 MB)

20 bộ → MayNumpy.luoi_nghi() f64 hệ Python; kep = (i chẵn); antonia: 4 bộ đầu đầy đủ + 2000 đỉnh mẫu cả 20 bộ + tổng/chuẩn/max toàn lưới; gia: đầy đủ cả 20; đối chiếu gia.sinh_tham_chieu ≤ 1e-9

| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep` | () | <U34 | đường dẫn antonia_d.npz tương đối từ gốc dự án (sha256 trong `_mo_ta.tep_nguon`) |
| `vao.gia.bo.v` | (20, 4) | <f8 | giá trị thanh TRƯỚC meta/kẹp, đủ K thanh theo thứ tự thanh.ten (tu_the.antonia: = MayNumpy.v) |
| `vao.gia.bo.meta` | (20, 1) | <f8 | giá trị meta (trước kẹp [−1,1]), theo meta.ten |
| `vao.gia.bo.kieu` | (20,) | <i8 | chỉ số kiểu thân |
| `vao.gia.bo.kieu_ten` | (20,) | <U5 | tên kiểu thân (ThamSo.kieu) |
| `vao.gia.bo.kep` | (20,) | \|b1 | cờ kẹp (luoi_nghi: (20,), i chẵn → True) |
| `vao.antonia.bo.v` | (20, 385) | <f8 | giá trị thanh TRƯỚC meta/kẹp, đủ K thanh theo thứ tự thanh.ten (tu_the.antonia: = MayNumpy.v) |
| `vao.antonia.bo.meta` | (20, 0) | <f8 | giá trị meta (trước kẹp [−1,1]), theo meta.ten |
| `vao.antonia.bo.kieu` | (20,) | <i8 | chỉ số kiểu thân |
| `vao.antonia.bo.kieu_ten` | (20,) | <U7 | tên kiểu thân (ThamSo.kieu) |
| `vao.antonia.bo.kep` | (20,) | \|b1 | cờ kẹp (luoi_nghi: (20,), i chẵn → True) |
| `ra.gia.chi_so_mau` | (12,) | <i8 | chỉ số đỉnh lấy mẫu |
| `ra.gia.mau` | (20, 12, 3) | <f8 | lưới nghỉ tại chi_so_mau, cả 20 bộ |
| `ra.gia.tong` | (20, 3) | <f8 | fsum x/y/z toàn lưới mỗi bộ |
| `ra.gia.chuan` | (20,) | <f8 | sqrt(fsum(x²)) toàn lưới |
| `ra.gia.max_abs` | (20,) | <f8 | max \|toạ độ\| toàn lưới |
| `ra.gia.day_du` | (20, 12, 3) | <f8 | lưới nghỉ đầy đủ (bộ đầu) f64 hệ Python |
| `ra.antonia.chi_so_mau` | (2000,) | <i8 | chỉ số đỉnh lấy mẫu |
| `ra.antonia.mau` | (20, 2000, 3) | <f8 | lưới nghỉ tại chi_so_mau, cả 20 bộ |
| `ra.antonia.tong` | (20, 3) | <f8 | fsum x/y/z toàn lưới mỗi bộ |
| `ra.antonia.chuan` | (20,) | <f8 | sqrt(fsum(x²)) toàn lưới |
| `ra.antonia.max_abs` | (20,) | <f8 | max \|toạ độ\| toàn lưới |
| `ra.antonia.day_du` | (4, 36030, 3) | <f8 | lưới nghỉ đầy đủ (bộ đầu) f64 hệ Python |
| `vao.gia.nv.*` (38 khoá) | — | — | NhanVat giả đầy đủ, xem bảng cuối |

## tu_the.npz (6.57 MB)

khop = TuTheNumpy.khop(luoi_nghi), G = fk(khop, goc) (B,3,4), dinh = lbs(G, luoi_nghi); hệ Python; antonia: lưới nghỉ từ tham_so_makima_chu_T.json, tư thế 0–4 ngẫu nhiên ≤ 40°, tư thế 5 = chữ T của json

| khoá | shape | dtype | ý nghĩa |
|---|---|---|---|
| `vao.tep` | () | <U34 | đường dẫn antonia_d.npz tương đối từ gốc dự án (sha256 trong `_mo_ta.tep_nguon`) |
| `vao.tep_chu_T` | () | <U46 | đường dẫn tham_so_makima_chu_T.json |
| `vao.gia.goc` | (5, 4, 3) | <f8 | trục-góc (rad) mỗi xương, hệ Python; hàng = tư thế |
| `vao.gia.bo.v` | (4,) | <f8 | giá trị thanh TRƯỚC meta/kẹp, đủ K thanh theo thứ tự thanh.ten (tu_the.antonia: = MayNumpy.v) |
| `vao.gia.bo.meta` | (1,) | <f8 | giá trị meta (trước kẹp [−1,1]), theo meta.ten |
| `vao.gia.bo.kieu` | (1,) | <i8 | chỉ số kiểu thân |
| `vao.gia.bo.kep` | (1,) | \|b1 | cờ kẹp (luoi_nghi: (20,), i chẵn → True) |
| `vao.antonia.goc` | (6, 54, 3) | <f8 | trục-góc (rad) mỗi xương, hệ Python; hàng = tư thế |
| `vao.antonia.bo.v` | (385,) | <f8 | giá trị thanh TRƯỚC meta/kẹp, đủ K thanh theo thứ tự thanh.ten (tu_the.antonia: = MayNumpy.v) |
| `vao.antonia.bo.kep` | (1,) | \|b1 | cờ kẹp (luoi_nghi: (20,), i chẵn → True) |
| `vao.antonia.ti_le` | (1,) | <f8 | ti_le của json chữ T (bước 7) |
| `vao.antonia.tinh_tien` | (3,) | <f8 | tinh_tien của json chữ T (bước 7) |
| `ra.gia.luoi_nghi` | (12, 3) | <f8 | lưới nghỉ đầu vào bước 4–6 (f64) |
| `ra.gia.khop` | (4, 3) | <f8 | khớp J×3 = Σ k_trong_so·đỉnh + k_lech |
| `ra.gia.G` | (5, 4, 3, 4) | <f8 | (T, B, 3, 4) ma trận FK thế giới [R \| t] mỗi xương |
| `ra.gia.dinh` | (5, 12, 3) | <f8 | (T, N, 3) lưới sau LBS |
| `ra.gia.do_dich_max` | (5,) | <f8 | max \|dinh − luoi_nghi\| mỗi tư thế (kiểm nhanh) |
| `ra.antonia.luoi_nghi` | (36030, 3) | <f8 | lưới nghỉ đầu vào bước 4–6 (f64) |
| `ra.antonia.khop` | (250, 3) | <f8 | khớp J×3 = Σ k_trong_so·đỉnh + k_lech |
| `ra.antonia.G` | (6, 54, 3, 4) | <f8 | (T, B, 3, 4) ma trận FK thế giới [R \| t] mỗi xương |
| `ra.antonia.dinh` | (6, 36030, 3) | <f8 | (T, N, 3) lưới sau LBS |
| `ra.antonia.do_dich_max` | (6,) | <f8 | max \|dinh − luoi_nghi\| mỗi tư thế (kiểm nhanh) |
| `ra.antonia.luoi_chu_T_f32` | (36030, 3) | <f4 | MayNumpy.luoi() trọn bước 4–7 cho chữ T (f32; = dinh[5]·ti_le + tinh_tien) |
| `vao.gia.nv.*` (38 khoá) | — | — | NhanVat giả đầy đủ, xem bảng cuối |

## Nhân vật giả `vao.gia.nv.*` (giống hệt trong trong_so, luoi_nghi, tu_the)

| khoá | shape | dtype |
|---|---|---|
| `vao.gia.nv.ten` | (1,) | <U3 |
| `vao.gia.nv.tam` | (8, 3) | <i4 |
| `vao.gia.nv.kieu_ten` | (2,) | <U5 |
| `vao.gia.nv.nen` | (2, 12, 3) | <f4 |
| `vao.gia.nv.kieu_mac_dinh` | (1,) | <i8 |
| `vao.gia.nv.bat` | (2, 9) | \|b1 |
| `vao.gia.nv.canh_bao` | (0,) | <U1 |
| `vao.gia.nv.kho.ten` | (9,) | <U15 |
| `vao.gia.nv.kho.n_dinh` | (1,) | <i8 |
| `vao.gia.nv.kho.con_tro` | (10,) | <i8 |
| `vao.gia.nv.kho.chi_so` | (39,) | <i4 |
| `vao.gia.nv.kho.delta` | (39, 3) | <f4 |
| `vao.gia.nv.thanh.ten` | (4,) | <U8 |
| `vao.gia.nv.thanh.nho_nhat` | (4,) | <f8 |
| `vao.gia.nv.thanh.lon_nhat` | (4,) | <f8 |
| `vao.gia.nv.thanh.mac_dinh` | (4,) | <f8 |
| `vao.gia.nv.thanh.nguon` | (4,) | <U9 |
| `vao.gia.nv.thanh.loai` | (9,) | <i4 |
| `vao.gia.nv.thanh.tr_con_tro` | (10,) | <i8 |
| `vao.gia.nv.thanh.tr_thanh` | (12,) | <i4 |
| `vao.gia.nv.thanh.tr_dau` | (12,) | <f8 |
| `vao.gia.nv.meta.ten` | (1,) | <U4 |
| `vao.gia.nv.meta.con_tro` | (2,) | <i8 |
| `vao.gia.nv.meta.thanh` | (2,) | <i4 |
| `vao.gia.nv.meta.c0` | (2,) | <f8 |
| `vao.gia.nv.meta.c1` | (2,) | <f8 |
| `vao.gia.nv.xuong.ten` | (4,) | <U4 |
| `vao.gia.nv.xuong.cha` | (4,) | <i4 |
| `vao.gia.nv.xuong.khop_dau` | (4,) | <i4 |
| `vao.gia.nv.xuong.khop_duoi` | (4,) | <i4 |
| `vao.gia.nv.xuong.khop_ten` | (4,) | <U6 |
| `vao.gia.nv.xuong.k_con_tro` | (5,) | <i8 |
| `vao.gia.nv.xuong.k_chi_so` | (9,) | <i4 |
| `vao.gia.nv.xuong.k_trong_so` | (9,) | <f8 |
| `vao.gia.nv.xuong.k_lech` | (4, 3) | <f8 |
| `vao.gia.nv.xuong.d_con_tro` | (13,) | <i8 |
| `vao.gia.nv.xuong.d_xuong` | (21,) | <i4 |
| `vao.gia.nv.xuong.d_trong_so` | (21,) | <f8 |

## Chưa có
- Không có golden bước 7 riêng ngoài `ra.antonia.luoi_chu_T_f32` (f32).
- Bộ giả không theo tên rigify; NGUON-2.5 (`gia.rs`) được phép khác, test dựng gia từ `vao.gia.nv.*`.
