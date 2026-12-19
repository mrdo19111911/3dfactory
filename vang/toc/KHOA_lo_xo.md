# KHOA `xuong/vang/toc/lo_xo.npz` — golden TOC-2.7 (lò xo VRM 1.0)

> **BẢN THAM CHIẾU VIẾT LẠI theo đặc tả VRMC_springBone-1.0 — không phải mã có sẵn, tác giả không đọc code Rust**
> (không mở `xuong-lo-xo/`, `xuong-toc/`, `xuong-va-cham/`). Nguồn duy nhất: đặc tả VRMC_springBone-1.0 (thuật toán
> tham chiếu kiểu three-vrm/UniVRM) + `xuong/ke_hoach/05_toc_vai.md`. Bỏ hoàn toàn VRM 0.x secondaryAnimation.

## Lệnh chạy (từ `D:\single-person-v4`)
```
set OPENBLAS_NUM_THREADS=1 & set PYTHONIOENCODING=utf-8
python xuong/vang_py/sinh_toc.py                 # ghi xuong/vang/toc/lo_xo.npz; đã có thì dừng (không ghi đè)
python xuong/vang_py/sinh_toc.py --ra <x.npz>    # ghi chỗ khác để so băm
```
Môi trường đã sinh: Python 3.13.17 (MSC v.1944, 64 bit), numpy 2.5.5, Windows 10 19045. Chạy ~3 s.
Script `xuong/vang_py/sinh_toc.py` (273 dòng) sha256 `0d160ddb36c7fe1db65ffbfb77af56b912f7ebfdbf72038ba5390c209346af46`.

**SHA-256 npz: `acfc8413f63c431ebb368dc4f7ba8dc48624d1cafa0d21cec93bb0ff77c5e87b`** (1 652 366 byte; 3 lần chạy trùng).
Zip ghi tất định: ZIP_STORED, ngày giờ mục zip cố định 1980-01-01, `_mo_ta.ngay` cố định "2026-12-11"
(không dùng `chung.ghi_vang` vì `np.savez` nhúng giờ hiện tại vào zip → băm đổi mỗi lần). Định dạng khoá giống
`chung.ghi_vang` (`_dinh_dang`, `_phien_ban`, `_truc`="gltf", `_mo_ta` JSON; `vao.*`, `ra.*`), đọc được bằng
`chung.doc_vang("toc", "lo_xo")`. `_mo_ta` có thêm `bam_tep_sinh`, `python`, `numpy`.
Chỉ số kiểm tự chạy: 2640 lần đẩy va chạm, 584/600 bước có đẩy, sai độ dài đốt tương đối max 5.7e-15,
`vi_tri_khop[:, j+1] − duoi` ≤ 4.4e-16, vận tốc đuôi max 2.8 m/s; cả 4 collider đều có tiếp xúc.

## Quy ước
- Hệ **glTF**: y lên, +z trước. Mét, giây, radian, float64. dt = 1/60 cố định, 600 bước.
- Ma trận 4×4 lưu hàng-cột numpy, vectơ CỘT: p' = M @ [p, 1] (glam cột-chính: CHUYỂN VỊ khi nạp).
- **Quaternion thứ tự (x, y, z, w)** mọi nơi. R(q) chuẩn (Hamilton), q_a ⊗ q_b = áp b trước rồi a.
- Chỉ số thời gian i = 0..600: i = 0 là trạng thái đầu (t = 0, tư thế nghỉ, chưa bước); i ≥ 1 là SAU bước i, t = i·dt.
- Khớp j = 8c + k (chuỗi c = 0..3, k = 0..7). k = 0..6 mô phỏng (đốt j → j+1), k = 7 là ĐUÔI (không mô phỏng).

## Mảng
| khoá | shape | dtype | nghĩa |
|---|---|---|---|
| `vao.dt` | (1,) | f64 | 1/60 s |
| `vao.so_buoc` | (1,) | i32 | 600 |
| `vao.xuong_goc.ten` | (2,) | <U | "Dau", "Nguc" |
| `vao.xuong_goc.the_gioi` | (601,2,4,4) | f64 | ma trận thế giới xương gốc tại t = i·dt (công thức đóng bên dưới) |
| `vao.chuoi.khop_dau` | (4,) | i32 | 0, 8, 16, 24 |
| `vao.chuoi.so_khop` | (4,) | i32 | 8 |
| `vao.chuoi.xuong_goc` | (4,) | i32 | xương gốc làm cha khớp k=0 (đều 0 = Dau) |
| `vao.chuoi.mat_na_va_cham` | (4,4) | bool | [chuỗi, collider]; chuỗi 2 KHÔNG va collider 1 |
| `vao.khop.cha` | (32,) | i32 | −1 = cha là xương gốc của chuỗi; khác = chỉ số khớp cha |
| `vao.khop.nghi_t` | (32,3) | f64 | dịch cục bộ nghỉ (trong hệ cha), m |
| `vao.khop.nghi_q` | (32,4) | f64 | xoay cục bộ nghỉ, xyzw |
| `vao.khop.nghi_trong_goc` | (32,3) | f64 | vị trí nghỉ trong hệ xương Dau (tham khảo, suy ra được từ t, q) |
| `vao.khop.stiffness` | (32,) | f64 | stiffness |
| `vao.khop.drag_force` | (32,) | f64 | dragForce ∈ [0,1] |
| `vao.khop.gravity_power` | (32,) | f64 | gravityPower |
| `vao.khop.gravity_dir` | (32,3) | f64 | gravityDir đơn vị, hệ THẾ GIỚI |
| `vao.khop.hit_radius` | (32,) | f64 | hitRadius, m |
| `vao.khop.mo_phong` | (28,) | i32 | chỉ số khớp được mô phỏng (k ≤ 6), thứ tự cột của `ra.duoi` |
| `vao.va_cham.loai` | (4,) | <U | "cau" / "vien_nang" |
| `vao.va_cham.xuong` | (4,) | i32 | xương gốc gắn (0 Dau, 1 Nguc) |
| `vao.va_cham.tam` | (4,3) | f64 | offset trong hệ cục bộ xương gắn, m |
| `vao.va_cham.duoi` | (4,3) | f64 | tail viên nang (cục bộ); với cầu = bản sao `tam`, không dùng |
| `vao.va_cham.ban_kinh` | (4,) | f64 | bán kính, m |
| `ra.duoi` | (601,28,3) | f64 | currentTail thế giới của từng khớp mô phỏng, m |
| `ra.q_cuc_bo` | (601,32,4) | f64 | xoay cục bộ khớp (xyzw); khớp đuôi luôn = nghỉ |
| `ra.vi_tri_khop` | (601,32,3) | f64 | vị trí đầu khớp thế giới (sau cập nhật xoay), m |
| `ra.so_lan_day` | (601,) | i32 | số lần đẩy va chạm trong bước (chẩn đoán) |

## Cảnh (đủ để tái hiện không cần script)
Xương gốc b: M_b(t) = T(p) · Ry(a) · Rx(β) · Rz(γ), τ = 2π:
- Dau: p = (0.12 sin(0.8τt), 1.55 + 0.04 sin(1.7τt + 0.5), 0.08 sin(0.6τt + 1.0));
  a = 0.70 sin(0.5τt), β = 0.35 sin(1.1τt + 0.3), γ = 0.25 sin(0.7τt + 2.0).
- Nguc: p = (0.10 sin(0.8τt), 1.30 + 0.03 sin(1.7τt), 0.06 sin(0.6τt + 1.0));
  a = 0.30 sin(0.5τt), β = 0.10 sin(0.9τt), γ = 0.10 sin(0.7τt + 2.0).

Chuỗi c (hệ Dau): đầu P0, hướng h, cong g; đốt k dài ℓ = 0.02 + 0.04·((3k + 2c) mod 7)/6 (2–6 cm) theo
chuẩn(h + k·g). c0: P0 (0.05,0.08,−0.07), h (0.1,−1,−0.4), g (0,0,0.05); c1: (−0.05,0.08,−0.07), (−0.1,−1,−0.4),
(0,0,0.05); c2: (0.10,0.02,0), (0.3,−1,0.05), (0,0,−0.05); **c3 lệch hướng**: (−0.07,0.07,0.04), (−1,0.2,0.5), (0,−0.15,0).
q0_j = xoay quanh chuẩn(1, 2, 3 + c) góc 0.1·(k+1)·(−1)^c; t0_j = (Wr_cha)ᵀ(P_j − P_cha) với Wr tích q0 dọc chuỗi.
Tham số (s = min(k,6)/6): stiffness = (1.2,1.0,0.8,2.0)[c]·(1 − 0.6s); dragForce = (0.5 | c3: 0.6) − 0.3s;
gravityPower = (0.4,0.6,0.2,0.8)[c]·(0.5 + 0.5s); gravityDir = (0,−1,0), c3: chuẩn(0.3,−1,0.2); hitRadius = c2: 0.02,
còn lại 0.012 + 0.008s. Collider: 0 cầu Dau (0,0.02,0) r 0.09; 1 cầu Dau (0,−0.08,0.03) r 0.08;
2 viên nang Nguc (0,0,0)→(0,0.15,0) r 0.05; 3 viên nang Nguc (−0.2,0.02,−0.01)→(0.2,0.02,−0.01) r 0.07.

## Một bước (chi tiết đầy đủ ở docstring `sinh_toc.py`)
Chuỗi 0..3, khớp gốc → ngọn; W_cha = khung cha ĐÃ cập nhật trong bước này. dau = W_cha·t0_j; Rn = rot(W_cha)·R(q0_j);
truc = t0_{j+1}/|t0_{j+1}|, L = |t0_{j+1}|.
ke = cur + (cur − prev)(1 − drag) + dt·stiffness·Rn·truc + dt·gravityPower·gravityDir → chiếu về độ dài L quanh dau →
va chạm từng collider → prev = cur, cur = ke → q_j = q0_j ⊗ tu_vecto_don_vi(truc, chuẩn(Rnᵀ(ke − dau))) → W_j.
Khởi tạo: cur = prev = vị trí khớp con nghỉ dưới M(0).

## Điểm đặc tả để ngỏ và lựa chọn
1. **Thứ tự nhiều collider**: tuần tự theo chỉ số collider tăng dần (gộp mọi colliderGroup của chuỗi), mỗi lần đẩy
   CHIẾU LẠI ngay về độ dài đốt (như three-vrm). Hệ quả: collider sau có thể đẩy đuôi vào lại collider trước —
   golden có thâm nhập dư tới ~1 cm ở viên nang vai; KHÔNG lặp đến hội tụ.
2. **Collider "inside"** (cầu/viên nang trong, thuộc VRMC_springBone_extended_collider): KHÔNG hỗ trợ (không có trong 1.0 lõi).
3. **Va chạm chỉ xét điểm đuôi** (sphere-vs-tail với r + hitRadius), không xét thân đốt; hitRadius lấy của khớp ĐẦU đốt.
4. **Tham số khớp đuôi** (k = 7) không dùng; đốt j → j+1 dùng tham số khớp j. Không có đuôi ảo kéo dài.
5. **Độ dài đốt 0**: không có trong cảnh; quy ước chọn: khớp đó giữ q0 và đuôi = đầu (script giả định L > 0).
6. **Chuẩn hoá vectơ 0**: |ke − dau| < 1e-12 → dùng hướng nghỉ Rn·truc; |ke − P| < 1e-12 → bỏ qua collider đó.
7. **Hướng đối song song** trong tu_vecto_don_vi: kiểu three.js setFromUnitVectors (r < 1e-15 → trục ⊥ cố định).
8. **Không có center/scale**: mô phỏng ở hệ thế giới (= hệ nhân vật), mọi scale = 1; stiffness/gravity nhân dt
   tuyến tính (không chuẩn hoá theo độ dài đốt hay scale).
9. **Hướng stiffness** lấy theo xoay cha HIỆN TẠI (sau khi cha đã cập nhật trong cùng bước) nhân q0 của khớp.
10. **Va chạm theo collider ở thời điểm hiện tại** (M(t) của bước), không nội suy giữa khung; không giới hạn vận tốc.
11. **Mặt nạ**: thay cho colliderGroups, dạng bool [chuỗi, collider].
12. f64 toàn bộ; Rust f32 so theo dung sai (mục tiêu TOC-2.7: < 1e-4 m sau 300 bước, so `ra.duoi[300]`).
