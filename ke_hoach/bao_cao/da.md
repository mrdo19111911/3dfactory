# Báo cáo miền DA — 2026-12-10 (hết đợt 8 (2026-12-10))

ĐÓNG 2026-12-10, MỞ LẠI 2026-12-12 (có tồn; xem mục 0, 6e, 6f)

Đã làm: **đợt 0** DA-0.2, 0.3; **đợt 1** DA-1.1, 2.1, 3.1; **đợt 2** (15 mục) DA-1.2, 1.3, 1.4, 1.9, 3.2, 3.3, 3.5–3.13;
**đợt 3** (6 mục) DA-2.2…2.7 (xương phụ Rust theo `bo_xuong` vòng 1); **làm thêm** kiểm xương phụ Python (vòng 1 GIỮ);
**đợt 4–7** DA-1.5–1.8, 2.8–2.10, 3.4, 3.14, 3.15, 5.1; **đợt 8** DA-5.2 + đổi mặc định xương phụ sang #14 + lượt dọn gom.
Hai mục KHÔNG ĐẠT tiêu chuẩn nhưng TỒN THEO QUYẾT ĐỊNH NGƯỜI DÙNG 2026-12-10: DA-2.10, DA-5.2 (mục 6e). Cập nhật 2026-12-12 (đợt 10, mục 6h):
DA-4.1 ĐẠT; DA-4.2 TRƯỢT (vòng 2 người kiểm); DA-5.2 KHÔNG ĐẠT (tốt nhất F 48/67); DA-2.10 KHÔNG ĐẠT (vòng 5); DA-99.1 đã đạt (mục 6f). Sau mỗi đợt đã gom sửa lỗi "nên sửa" của biên bản (mục 3). Test mới nhất (người kiểm
đợt 8, 0 trượt):
`cargo test -p xuong-phu --no-fail-fast` → 86 qua;
`cargo test -p xuong-da --no-fail-fast` → 66 qua, 15 bỏ qua (ignored = đo tốc độ release);
`cargo test -p xuong-do-da --release --no-fail-fast` → 149 qua, 46 bỏ qua.
Clippy 3 crate (`--release --all-targets`): 0 lỗi, 68 cảnh báo.

## 0. Bảng đủ mọi mục của miền (theo `02_da.md`)

Biên bản nằm ở `xuong/kiem/bien_ban/<ID>.toml`. Chi tiết số và lệnh kiểm: mục 1 (đợt 0–3) và các mục 6b–6e.

| ID | trạng thái | biên bản |
|---|---|---|
| DA-0.1 | bỏ (đã gộp sang GHEP-0.3 theo `02_da.md`) | không có biên bản |
| DA-0.2 | đạt | `DA-0.2.toml` |
| DA-0.3 | đạt, cổng ĐẠT từ 2026-12-12 (`sinh_da_do.py --chi_sinh` rồi `so_bit.py`, 19/19 trùng bit; phần so bảng gốc tách sang DA-0.3b); đã sinh lại 2 golden đi bộ 2026-12-11, người dùng quyết giữ bản mới (xem mục 6f) | `DA-0.3.toml` |
| DA-1.1 | đạt | `DA-1.1.toml` |
| DA-1.2 | đạt | `DA-1.2.toml` |
| DA-1.3 | đạt | `DA-1.3.toml` |
| DA-1.4 | đạt | `DA-1.4.toml` |
| DA-1.5 | đạt | `DA-1.5.toml` |
| DA-1.6 | đạt | `DA-1.6.toml` |
| DA-1.7 | đạt (k = 6; k = 4 không đạt, người dùng chốt k = 6); vòng 4 (2026-12-12): `cat_k` tăng tốc, trùng từng bit bản cũ, kiểm độc lập ĐẠT (mục 6g) | `DA-1.7.toml` |
| DA-1.8 | đạt (vòng 2; người dùng chốt LBS + xương phụ 2026-12-10) | `DA-1.8.toml` |
| DA-1.9 | đạt; cổng tốc độ chập chờn quanh ngưỡng 4 ms, ĐÃ QUYẾT 2026-12-12 (đo theo lượt nhanh nhất trong 5 lượt, ngưỡng 4 ms giữ; chưa đo lại) | `DA-1.9.toml` |
| DA-2.1 | đạt | `DA-2.1.toml` |
| DA-2.2 | đạt | `DA-2.2.toml` |
| DA-2.3 | đạt | `DA-2.3.toml` |
| DA-2.4 | đạt | `DA-2.4.toml` |
| DA-2.5 | đạt | `DA-2.5.toml` |
| DA-2.6 | đạt | `DA-2.6.toml` |
| DA-2.7 | đạt | `DA-2.7.toml` |
| DA-2.8 | đạt (tuỳ chọn; nay bật trong mặc định #14) | `DA-2.8.toml` |
| DA-2.9 | đạt (vòng 2: đổi mặc định sang #14) | `DA-2.9.toml` |
| DA-2.10 | tồn theo quyết định người dùng 2026-12-10 (`ket_luan = "khong_dat"`, `trang_thai = "ton_theo_quyet_dinh_nguoi_dung"`); mở lại 2026-12-12: vòng 3–6 KHÔNG ĐẠT (vòng 6 `GOC_KE` thiếu 10, Σ lật 251; mục 6j), vẫn thiếu 13 ô (vòng 5: `GOC_GON` thiếu 10, chưa thay mặc định; mục 6h) | `DA-2.10.toml` (vòng 4 ở đầu) |
| DA-3.1 | đạt | `DA-3.1.toml` |
| DA-3.2 | đạt | `DA-3.2.toml` |
| DA-3.3 | đạt | `DA-3.3.toml` |
| DA-3.4 | đạt | `DA-3.4.toml` |
| DA-3.5 | đạt | `DA-3.5.toml` |
| DA-3.6 | đạt | `DA-3.6.toml` |
| DA-3.7 | đạt | `DA-3.7.toml` |
| DA-3.8 | đạt | `DA-3.8.toml` |
| DA-3.9 | đạt | `DA-3.9.toml` |
| DA-3.10 | đạt | `DA-3.10.toml` |
| DA-3.11 | đạt | `DA-3.11.toml` |
| DA-3.12 | đạt | `DA-3.12.toml` |
| DA-3.13 | đạt | `DA-3.13.toml` |
| DA-3.14 | đạt | `DA-3.14.toml` |
| DA-3.15 | đạt (k = 6) | `DA-3.15.toml` |
| DA-4.1 | ĐẠT (kiểm độc lập 2026-12-12; hình sửa, tuỳ chọn; crate `xuong-hinh-sua`) | `DA-4.1.toml` |
| DA-4.2 | TRƯỢT vòng 2 người kiểm (2026-12-12): cổng P tại mẫu 24 → 28/67, ngoài mẫu 0 ô tệ đi; chữ kế hoạch đã đổi (mục 6h) | `DA-4.2.toml` |
| DA-5.1 | đạt (vòng 2; nhóm B ghi tồn) | `DA-5.1.toml` |
| DA-5.2 | tồn theo quyết định người dùng 2026-12-10 (`ket_luan = "khong_dat"`, `trang_thai = "ton_theo_quyet_dinh_nguoi_dung"`); mở lại 2026-12-12: vòng 3–4 KHÔNG ĐẠT (vòng 4 F/G/H/I đều 48/67; mục 6j), tốt nhất F = 48/67 (71,64 %), cần 61 ô (vòng 2: D 52, nay 45 do luật không-làm-xấu; mục 6h) | `DA-5.2.toml` (vòng 2 ở đầu) |
| DA-99.1 | đạt (file cổng đủ 42 cổng, lệnh chạy hết, in bảng) | biên bản `DA-99.1.toml` |

Biên bản kèm (không phải mục `02_da.md`): `DA-phu-python.toml`, `DA-vang-f32.toml` (đạt).

## 1. Bảng trạng thái

| ID | trạng thái | lệnh kiểm | kết quả (nguyên văn / số của người kiểm) | file biên bản kiểm độc lập |
|---|---|---|---|---|
| DA-0.2 | đạt — có biên bản | `XUONG_VANG=<tam> python xuong/vang_py/sinh_da_phu.py` + `xuong/vang_py/kiem_da_0_2/k1…k6_*.py` | dòng cuối `OK`; 40 file, 714/714 mảng trùng bit golden; 46,3 s | `xuong/kiem/bien_ban/DA-0.2.toml` |
| DA-0.3 | đạt — có biên bản | `XUONG_VANG=<tam> python xuong/vang_py/sinh_da_do.py` + `kiem_da_0_3/{so_bit,in_bang,tinh_lai}.py` | `nhóm khong_phu: 393/393 ô đạt, 0 ô không tính lại được, lệch V lớn nhất (ô đạt) 4.99e-04` / `nhóm khong_phu (phải ổn định): ĐẠT` / `LECH` (mã thoát 1, lượt 2026-12-10; cổng nay đã sửa 2026-12-12, xem mục 6f); 19/19 npz trùng bit | `xuong/kiem/bien_ban/DA-0.3.toml` |
| DA-1.1 | đạt — có biên bản | `cargo test -p xuong-da -- --nocapture` | `test result: ok. 6 passed; 0 failed; …` (khung.rs) và `test result: ok. 4 passed; 0 failed; …` (kiem_da_1_1.rs); LBS cứng lệch 1,67e-7 m | `xuong/kiem/bien_ban/DA-1.1.toml` |
| DA-2.1 | đạt — có biên bản | `cargo test -p xuong-phu -- --nocapture`; `python xuong/vang_py/kiem_da_2_1/kiem_gia.py`; `sinh_da_gia.py` | `test result: ok. 7 passed` (gia.rs), `5 passed` (kieu.rs), `3 passed` (kiem_da_2_1.rs), `0 passed` (lib) — tổng 15; giả trùng golden lệch 0,0 (f64), ≤ 5,95e-8 (f32) | `xuong/kiem/bien_ban/DA-2.1.toml` |
| DA-3.1 | đạt — có biên bản | `cargo test -p xuong-do-da -- --nocapture` | `test result: ok. 8 passed; …` (khung.rs) và `test result: ok. 5 passed; … finished in 3.47s` (kiem_da_3_1.rs); trụ 64 phân đoạn lệch πr²h −0,1606 % | `xuong/kiem/bien_ban/DA-3.1.toml` |
| DA-1.2 | kiểm đạt | `cargo test -p xuong-da --no-fail-fast`; `--release --test kiem_da_1_dot2 -- --ignored` | `kiem_da_1_dot2.rs: test result: ok. 11 passed; 0 failed; 2 ignored`; Antonia 17 tư thế (54 xương) max 3,9e-7 m (≤ 2e-5), RMS 6,1e-8 (≤ 5e-6); trùng bit bản xem cũ 17 × 36 030 đỉnh; 0,28 ms/khung 1 luồng (≤ 2) | `xuong/kiem/bien_ban/DA-1.2.toml` |
| DA-1.3 | kiểm đạt | `cargo test -p xuong-da --no-fail-fast` | `dqs.rs: test result: ok. 5 passed` (nay 6, thêm test hàng suy biến); vặn 180° r/r0 DQS 1,0000 / LBS 0,0000; uốn 120° chu vi 1,000 / LBS 0,771; q/−q lệch 0; so công thức tự viết 1,2e-7 m | `xuong/kiem/bien_ban/DA-1.3.toml` |
| DA-1.4 | kiểm đạt | `cargo test -p xuong-da --no-fail-fast` | `cor_tam.rs: test result: ok. 5 passed`; tâm vùng trộn cách trục 5,3e-10 m (≤ 1 mm); đỉnh 1 xương tâm = đỉnh trùng bit; tất định trùng bit; so Le&Hodgins tự viết 7,3e-9 m | `xuong/kiem/bien_ban/DA-1.4.toml` |
| DA-1.9 | kiểm đạt | `cargo test -p xuong-da --no-fail-fast`; `--release --test kiem_da_1_dot2 -- --ignored` | `song_song.rs: test result: ok. 3 passed; 1 ignored`; 300k đỉnh mọi số luồng trùng bit; 500k/8 luồng LBS 1,0 + pháp 2,4 = 3,38–3,44 ms (≤ 4, lưới cục bộ); 36k không chậm hơn | `xuong/kiem/bien_ban/DA-1.9.toml` |
| DA-3.2 | kiểm đạt | `cargo test -p xuong-do-da --test kiem_da_3_dot2 -- --nocapture` | `test result: ok. 42 passed; 0 failed`; 33 vùng tập tam giác trùng 100 %; họ 980 xương/40 cây trùng định nghĩa Python | `xuong/kiem/bien_ban/DA-3.2.toml` |
| DA-3.3 | kiểm đạt | như trên | 33 vùng V/V0 lệch 1,45e-7 (≤ 1e-4); trụ n=64 lệch πr²h ≤ 0,5 %; cầu −0,40 % | `xuong/kiem/bien_ban/DA-3.3.toml` |
| DA-3.5 | kiểm đạt | như trên | 165 số r0/r1/(r/r0) lệch 7,4e-7 (≤ 1e-4); ống thon xoay lệch giải tích ≤ 2e-6 | `xuong/kiem/bien_ban/DA-3.5.toml` |
| DA-3.6 | kiểm đạt | như trên | 30 nhóm mặt nạ lật trùng 100 %; Antonia nghỉ 0/71 980 lật; ống gập đếm 40 = hằng | `xuong/kiem/bien_ban/DA-3.6.toml` |
| DA-3.7 | kiểm đạt | như trên | BVH = vét cạn 100 % trên 12 lưới (đòi 10); tất định | `xuong/kiem/bien_ban/DA-3.7.toml` |
| DA-3.8 | kiểm đạt | như trên (+ `--release` cho tốc độ) | 30 nhóm cặp xuyên trùng 100 %; Antonia 71 980 tam giác 18,8–20,0 ms/tư thế release (≤ 50); ống gập 51 cặp | `xuong/kiem/bien_ban/DA-3.8.toml` |
| DA-3.9 | kiểm đạt | như trên | 30 nhóm giãn/bẹp/cạnh lệch 0; ngưỡng ngặt 2 và 0,5 đúng | `xuong/kiem/bien_ban/DA-3.9.toml` |
| DA-3.10 | kiểm đạt | như trên | 30 nhóm nếp + nhị diện ≤ 1e-7°; lưới 8×8 gập 90° đúng 8 nếp | `xuong/kiem/bien_ban/DA-3.10.toml` |
| DA-3.11 | kiểm đạt | như trên | 60 số lồi/lõm lệch 0,000 mm (≤ 0,05) | `xuong/kiem/bien_ban/DA-3.11.toml` |
| DA-3.12 | kiểm đạt | như trên | 10 tư thế đối xứng max 0,01983 mm (≤ 0,05); giả lệch 1 mm đo 0,99997–1,00000; bảng gương = cKDTree 100 % | `xuong/kiem/bien_ban/DA-3.12.toml` |
| DA-3.13 | kiểm đạt | như trên | góc đo lại lệch 0,0000° (≤ 0,5); trục khuỷu/gối 0,0000° (≤ 1); 17 tư thế so golden ≤ 1,83e-7 m | `xuong/kiem/bien_ban/DA-3.13.toml` |
| DA-2.2 | kiểm đạt | `cargo test -p xuong-phu --no-fail-fast`; riêng: `--test kiem_da_2_dot3 -- --nocapture`; đáp án Python-ép-f32: `python xuong/crates/xuong-phu/tests/kiem_dot3/sinh_f32.py` | `kiem_da_2_dot3.rs: test result: ok. 17 passed; 0 failed`; bộ ba ↔ CSR golden lệch 5,96e-8 (Antonia); \|Σw−1\| ≤ 4,47e-8; cắt k=4 ≤ 4 ô/hàng; múi trùng 5,96e-8 | `xuong/kiem/bien_ban/DA-2.2.toml` |
| DA-2.3 | kiểm đạt | như trên | Antonia xoắn 8 / bản lề 4 / khớp cầu 4 (= Python), ngón 30; đổi tên xương b0..b53 cùng chỉ số; thiếu rightLowerArm → (7, 3) | `xuong/kiem/bien_ban/DA-2.3.toml` |
| DA-2.4 | kiểm đạt | như trên | góc vặn nướng 0 rad, 1 khung 4,2e-8 rad; unwrap 7,6e-7 / 3,8e-7 rad; da vs Python-ép-f32 **0**; vs golden f64 1,013e-6 (Python f64↔f32 tự lệch 1,073e-6) | `xuong/kiem/bien_ban/DA-2.4.toml` |
| DA-2.5 | kiểm đạt | như trên | ghi lệch ≤ 6,6e-9; bảng K 3/4 khớp trùng, forearm.R 1 ô lật làm tròn (cách biên 2,5e-9); đỉnh khuỷu 45–140° + gối 120° ≤ 4,34e-7 m; da vs golden 2,62e-6, vs Python-ép-f32 **0**; K đo trước cầu 0,0 / sau cầu 6,0e-5 | `xuong/kiem/bien_ban/DA-2.5.toml` |
| DA-2.6 | kiểm đạt | như trên | ghi lệch ≤ 8,5e-9; đỉnh 8 tư thế vai/háng giả + Antonia 17 tư thế ≤ 4,3e-7 m; \|V/V0−1\| Rust vs Python ≤ 1,18e-7 (đo kín, ≪ 1e-4); upper_arm.R hàng φ=180° 2 ô lệch golden 0,165 nhưng 0 ô vs Python-ép-f32 (hàng suy biến) | `xuong/kiem/bien_ban/DA-2.6.toml` |
| DA-2.7 | kiểm đạt | như trên (+ `--release` cho tốc độ) | Antonia 174 xương (54 + 24 + 96) tên/cha/lớp trùng; nướng 17 tư thế xoay 6,1e-8 rad; đỉnh ≤ 4,34e-7 m; tính 1 khung = nướng 1,3e-7; release 0,039 ms/khung (≤ 0,2) | `xuong/kiem/bien_ban/DA-2.7.toml` |
| DA-phu-python | vòng 1 GIỮ (kèm ghi chú); vòng 2 KHÔNG chép; vòng 3 DỪNG, KHÔNG chép | `python -m pytest -q -p no:cacheprovider bo_xuong/tests` + `xuong/vang_py/kiem_da_phu/*.py` | vòng 1: `153 passed in 27.69s` | `xuong/kiem/bien_ban/DA-phu-python.toml`, `xuong/ke_hoach/bao_cao/da_kiem_phu_python.md` |

## 2. Xương phụ Python — người dùng ĐÃ CHỐT hướng 1

Giữ `bo_xuong` bản **vòng 1** (174 xương = 54 chính + 24 xoắn + 96 sửa; md5 14 file nhóm phu ở `bao_cao/da_kiem_phu_python.md`,
DA-0.2 trùng `_mo_ta` golden 14/14). Vòng 2 (`xuong/_thu/da/phu_v2/`) và vòng 3 (`xuong/_thu/da/phu_v3/`, dừng: không luật
chung bảng K nào vừa giữ V vai trái vừa giữ gồ vai phải) **không chép**; chỉ còn là hồ sơ.

**TỒN (kèm số), do dữ liệu lưới nguồn, không do code:**
- Vai lệch gương **2,56 mm (90°) / 4,30 mm (150°)**: lưới nách/sườn nguồn lệch T/P (cách khớp 8–20 cm: phải 78 tam giác, trái
  30); soi gương cả nhân vật rồi chạy lại code xương phụ → biến dạng khớp gương 0,000000 mm (code đối xứng).
- Vai 150° cắt 4 xương còn lệch gương 0,090 mm (đích 0,05; không cắt k0 = 0,039).
- Lật khi đi bộ: trái 3–4 / phải 0 mỗi khung; 4 tam giác lật trái nằm trong tập LBS thuần cũng lật ở MỌI khung; 368 đỉnh mỗi bên
  vùng vai không có cặp gương trong 1e-5 m (lệch tới 6,34 mm).

## 3. Sửa sau kiểm (gom lỗi "nên sửa" của biên bản)

**Đợt 3** (`xuong/crates/xuong-phu`; mọi test cũ giữ ngưỡng, thêm `tests/sua_dot3.rs`):

| chỗ sửa | nguồn | việc làm |
|---|---|---|
| `khop_cau.rs` + `khop_cau_tinh.rs`: cờ chỉ-lắc | DA-2.6 (d) | lúc THÊM khớp cầu ghi `bo_sung["chi_lac"]` = "1"/"0" theo đúng điều kiện nướng/Python (`duoi` ∈ {tren của xoắn có `nguon == tren`}, đọc từ `ghi_chu`); `tinh_khop` đọc cờ, chỉ đoán theo khung khi ghi cũ không có cờ. Test: luật xoắn tuỳ chỉnh (UpperArm có `duoi`), UpperArm lắc 0,6 + vặn 0,9 rad: `tinh` vs `nuong` 1,3e-7 (cách đoán cũ lệch 0,68) |
| `chuoi.rs` `them_chuoi` + trait `them_khong_cat` | DA-2.5 | Python `them_sua_khop(khop_cau=True)` chỉ cắt `k_toi_da` sau khớp cầu → bản lề có khớp cầu theo sau thì không cắt (kiểm: da = xoắn → bản lề không cắt → cầu cắt 4). Cắt nằm ở `xoan/ban_le/khop_cau.rs`, không ở `can.rs` |
| `tests/chung_b` `the_tich` | DA-2.6 | Σdet/6 gốc (0,0,0) không nắp → công thức `_the_tich_kin` (gốc tâm đỉnh, đóng nắp quạt vòng biên); vai giả Rust vs Python 3,2e-8 |
| `chuoi.rs` `kiem_xuong_chinh_dau`, `nuong_chuoi_kiem` | DA-2.7 | nướng giả định xương chính đứng đầu → kiểm, trả `LoiPhu::GhiHong` rõ ràng; `nuong_chuoi` (không lỗi) khi sai giả định chỉ chép xương chính |
| `chuoi.rs` `mac_dinh()` / `ba_loai()` | DA-2.7 | ghi rõ "ngon" còn thân giả (0 ghi) nên đáp án 174 chỉ của 3 loại; thêm `ba_loai()` để so Python |
| `xoan_tinh.rs` doc `tinh_xoan`; `lib.rs` chú thích | DA-2.4, 2.7 | 1 khung không nối liền góc (vặn > 180° nhảy 2π, như Python F = 1), mọi lỗi trả `LoiPhu`; bỏ dòng "thân giả" lỗi thời |
| `tests/sua_dot3.rs` `da_tinh_tu_dau_vao_so_golden` | DA-2.2 | da Rust tính từ `vao.*` so bộ ba golden: ống/háng 6,6e-7, vai 1,73e-6 (≤ 2e-6), khác tập 0 |
| chú thích ngưỡng da 2e-6 / 5e-6 trong `tests/{xoan,ban_le,chuoi}.rs` | DA-2.4/2.5/2.7 | KHÔNG đổi ngưỡng; trỏ biên bản, chờ quyết (mục 7 câu 3) |

**Đợt 2** (`xuong-do-da`, `xuong-da`, `02_da.md`): `ONG_GAP_90_XUYEN` 53 → 51 (quy ước module thật) + hàm `cat` trong test nới
f64; thiếu golden → panic có thông báo; `doi_xung::gan_nhat` lưới ô O(k³) → cây k-d chính xác (24 000 đỉnh 0,12 s debug);
`dqs_csr` bộ đệm theo luồng; lời `02_da.md` DA-1.2/1.4/1.9/3.8.

Còn ghi nhận, chưa sửa (không chặn): `tu_the_chuan.rs` 297 dòng sát trần 300; `bvh.rs` 212 dòng; DA-1.4 bản thô O(N·T) chậm
(DA-1.5 lo); DA-1.9 biên tốc độ 10–15 %; DA-3.2 Python cộng họ f32, Rust f64; DA-3.11 đáp án dùng tâm biến thể BẬT; DA-1.2
xương ngoài khung không chia lại trọng số; hàng φ=180° bảng K suy biến (có thể làm mượt từ hàng 150° — đổi thuật toán, chưa làm).

## 4. Sản phẩm trên đĩa và điều chưa đạt

Crate (`xuong/crates/`):
- `xuong-da`: THẬT `kieu`, `gia`, `lbs`, `dqs`, `cor_tam` (bản thô), `song_song`, `phap`. TẠM: `cor.rs`, `cor_nhanh.rs`, `cat_k.rs`.
- `xuong-do-da`: THẬT `kieu`, `gia`, `vung`, `the_tich`, `ban_kinh`, `lat`, `bvh`, `xuyen`, `gian`, `nep`, `mom`, `doi_xung`,
  `tu_the_chuan`. TẠM: `the_tich_than`, `nguong`, `cong`, `bao_cao`, `tim_he_so`.
- `xuong-phu`: THẬT `kieu`, `gia*`, `ghi_chu`, `trong_so`, `luat`, `xoan*`, `ban_le*`, `can`, `khop_cau*`, `chuoi`.
  TẠM: `ngon.rs` (thân giả, chưa có bản Python), `vung_tron.rs` (DA-2.8).
- Test của người kiểm: `xuong-da/tests/kiem_da_1_{1,dot2}.rs`, `xuong-phu/tests/kiem_da_2_{1,dot3}.rs` (+ `tests/kiem_dot3/`),
  `xuong-do-da/tests/kiem_da_3_1.rs`, `kiem_da_3_dot2.rs` (+ `tests/kiem_dot2/`).

Đáp án `xuong/vang/da/` (148 MB): `lbs_*` 19 file 17,9 MB; `phu_*` 21 file 22,0 MB (theo vòng 1 — nay là bản chốt); `do_*` 19 file
113,4 MB; `gia_*` 4 file 0,5 MB. Script sinh: `xuong/vang_py/sinh_da_{phu,do,gia}.py`; script kiểm `xuong/vang_py/kiem_da_*/`.
Đáp án Python-ép-f32 của người kiểm: `xuong-phu/tests/kiem_dot3/f32chain.npz` (sinh bằng `sinh_f32.py`).

Chất lượng da (xương phụ vòng 1, `da_kiem_phu_python.md` mục 4–7): khuỷu 120° V 0,928 (đích ≥ 0,94); háng 90° đẩy 40 mm
(đích < 25), lật 51 / xuyên 89; vai lệch gương 2,56 / 4,30 mm (tồn, mục 2); hồi quy khuỷu 140° V 0,885 < cũ 0,909; gối 140°
xuyên 62 > LBS 56; K chạm trần 0,15 ở cả 8 khớp.
Đáp án bộ đo còn thiếu: cổ nghiêng, ngồi xổm, vặn thân/cẳng tay, nắm tay, thể tích toàn thân (DA-3.4), chuyển động cục bộ
mỗi tư thế, biến thể phụ k=0 (91 lá số SOI_DA). `do_khuyu_dibo_f15/f31.npz` TẠM (md5 `_dong_*` đã đổi).
`ong_thu` (golden) 100 % tam giác quay vào trong — lỗi nguồn `bo_xuong/_phu_ong.py`, không chặn.

## 5. Việc còn lại

- **Việc tiếp theo (miền MỞ LẠI 2026-12-12; đã xong đợt 10, mục 6h): DA-4.1 đạt; DA-4.2 trượt; DA-5.2 và DA-2.10 không đạt, ghi tồn; các tồn đã liệt kê (mục 0, 6e, 6f, 6h).**
  (Trước đó: DA-99.1, file cổng `xuong/kiem/cong/da.toml`, đã xong ở mục 6f.) DA-5.2 và lượt dọn gom đã xong (mục 6e).
  Ghi chú DA-3.15: thêm trường `chung: KetQuaChung` vào `KetQuaCong` (chỉ số toàn thân: lệch T/P, thể tích toàn thân, cắt k).
- **Luật ngón** (DA-2.10): đã làm, không đạt, ghi tồn (mục 6e.4).
- **DA-4.1/4.2**: DA-4.1 ĐẠT; DA-4.2 TRƯỢT vòng 2 (28/67 tại mẫu) — crate `xuong-hinh-sua`, mục 6h. Trước đó hoãn theo quyết định 2026-12-10.

## 6. Yêu cầu gửi miền khác

- **LÕI**: chốt md5/sha256 nhóm `phu.py` + `_phu_*.py` theo bản ĐANG ở `bo_xuong` (vòng 1; người dùng đã chọn hướng 1); vòng 2,
  vòng 3 không chép. Chi tiết + md5/sha256 14 file: `xuong/ke_hoach/yeu_cau/da_gui_loi.md`.
- **DONG**: quyết chia góc giơ tay cho xương đòn (golden vai 90/150 KHÔNG chia); `test_dong_vai.py::test_that_vai_gio_tay[90.0]`
  là test dùng để chặn bản xương phụ mới; khi `_dong_*` ổn định thì sinh lại `do_khuyu_dibo_f15/f31.npz`.

## 6b. Đợt 4–5 (2026-12-10)

**1. Đạt đợt 4** (biên bản `xuong/kiem/bien_ban/`):
- DA-1.5 (CoR nhanh): trùng bản thô từng bit trên 7 lưới nhỏ × 6 số luồng; Antonia 54 xương 8 luồng 0,318 s, Antonia 174 xương 0,211 s (≤ 3 s).
- DA-1.6 (CoR): lệch công thức Le&Hodgins tự viết 4,9e-8 … 1,74e-7 m; vặn 180° r/r0 CoR 1,0000 (LBS 0,000); 0,874–1,001 ms/khung (≤ 3).
- DA-3.4 (thể tích thân): cầu UV lệch −0,138 % (≤ 0,5 %); Antonia nghỉ 5 thành phần, giữ 1, bỏ 4 (mỗi cái < 2 %); V0 = 0,060460927 m³ trùng Python.
- DA-3.14 (ngưỡng cổng): 216 ô đối chiếu bảng A đều đúng (108 ô P trùng tuyệt đối, 108 ô N đúng luật); nền mới trong `NEN.md` trùng số in ra.
- Đáp án f32 (DA-vang-f32): da Rust vs f32 xoắn 2,98e-8, chuỗi/bản lề 0, bảng K 0; vs f64 6,6e-7 … 2,6e-6.

**2. DA-1.7 cắt trọng số.** Vòng 1 và vòng 2 KHÔNG ĐẠT ở k=4 (2,618 → 2,588 mm, đích ≤ 1 mm). k=5 được 0,833 mm nhưng
ngoài bộ 17 tư thế tới 1,74 mm; k=6 được 0,179 mm. **NGƯỜI DÙNG QUYẾT 2026-12-10: dùng k = 6.**
Vòng 3 ĐẠT: 0,179 mm trên 17 tư thế; 0,198 mm lớn nhất trên 23 tư thế ngoài bộ; w bỏ 3,94 %; `cat_k()` trả "w bỏ" theo
nghĩa gốc; Python trùng bit Rust.

**3. NGƯỜI DÙNG QUYẾT 2026-12-10:** nới ngưỡng "w cắt" của cổng P từ 3 % lên 5 %.

**4. DA-3.15 cổng.** Vòng 1 không đạt (nền khác thước). Vòng 2–3 ĐẠT: nền do Python sinh cùng thước, riêng trái/phải, k=6.
- Cổng N: bật phụ 67/67; tắt phụ trượt 28/67. Phóng 0,8× / 1,0× / 1,2× đều đạt.
- Thước xuyên mới bỏ 1 905 tam giác đã chạm nhau lúc nghỉ (2,6 %), vẫn đếm đúng ca xuyên thật.
- Thử phá 4 kiểu đều bị bắt (độ nhạy theo ô thấp, chủ yếu nhờ chỉ số lệch trái/phải).
- Cổng P: trượt 53/67 ô; toàn cục chỉ còn trượt lệch trái/phải 4,299 mm.

**5. DA-1.8 so sánh LBS / DQS / CoR: ĐẠT có ghi chú.** Bảng tóm tắt từ `xuong/crates/xuong-do-da/SO_SANH_GAN_DA.md`:

| cách | xương | N đạt | P đạt | thể tích thân lệch | lệch T/P mm | ms/khung |
|---|---|---|---|---|---|---|
| LBS+phụ | 174 | 67/67 | 14/67 | 0,01088 | 4,299 | 0,356 |
| DQS+phụ | 174 | 20/67 | 10/67 | 0,00461 | 4,468 | 1,389 |
| CoR+phụ | 174 | 19/67 | 9/67 | 0,00658 | 4,335 | 0,958 |
| LBS | 54 | 39/67 | 16/67 | 0,07611 | 0,048 | 0,314 |
| DQS | 54 | 3/67 | 11/67 | 0,01896 | 0,048 | 1,308 |
| CoR | 54 | 2/67 | 11/67 | 0,01523 | 6,060 | 0,822 |

Kết luận: mặc định LBS + xương phụ. DQS chỉ đáng bật ở bàn tay/ngón (chưa đo bản trộn theo vùng). CoR không làm mặc định.
Người kiểm kết luận CoR KHÔNG lỗi: lệch 6,06 mm ở vai là do trọng số vai Antonia không đối xứng bị CoR khuếch đại.

**6. DA-5.1 ba dáng: ĐÃ XONG ở đợt 6** (xem mục 6c). Lúc đợt 4–5 mới có dáng mặc định (N 170/170, P 147/170, không NaN);
hai file dáng cực trị (`dang_cuc_tri_{1,2}.npz`) do phiên điều phối cho làm thay miền Nguồn; miền Da không tự tạo.

**7. Chất lượng code** (quy tắc: file ≤ 300 dòng, hàm ≤ 100 dòng): ba biên bản mới đều `chat_luong = "dat"`. Đang tách
`tests/kiem_da_1_dot2.rs` (496 dòng). Khoảng 20 file 201–300 dòng để dành lượt dọn gom trước DA-99.1.

**8. DA-2.8 đã xong ở đợt 6** (nới vùng trộn, tuỳ chọn mặc định tắt; xem mục 6c). DA-2.10 cũng đã làm ở đợt 6 (không đạt).
DA-2.9 đã xong ở đợt 7 (mục 6d). Kế: DA-5.2.

**9. Lỗi "nên sửa, không chặn" đang gom:**
- In lại bảng trong `NEN.md` và `SO_SANH_GAN_DA.md` (còn câu "w cắt > 3 %").
- Ghi nguyên nhân CoR lệch vai vào `SO_SANH_GAN_DA.md`.
- `xuyen::tam_cham` trùng ~8 dòng dựng BVH.
- Hằng `TO_HOP_TOI_DA = 5000` cắt im lặng tập ứng viên.
- Bộ nạp trong `tests/ba_dang/dang.rs` trùng `chung_cong`.
- `tests/kiem_da_3_dot4.rs` 298 dòng, sát trần.
- Gom thêm ở đợt 6 (xem mục 6c):
  - `NEN.md` ghi sai "+24" cặp tự cắt của dáng 2 (đúng: tổng +10 theo `KHOA_DANG.md`; người kiểm đo +5 bằng giao cắt chặt). CHƯA sửa.
  - `NEN.md` câu "w bỏ 3,94 → 4,23 %" cần ghi rõ là so ngưỡng N (nền × 1,05), không phải ngưỡng P 5 %. CHƯA sửa.
  - `SO_SANH_GAN_DA.md` còn ghi "DA-2.10 chưa làm". CHƯA sửa.
  - `gap.rs` và `vanh.rs` cùng dựng mặt nạ họ trên/dưới. CHƯA sửa.
  - `vung_tron_cong.rs` và `ngon_cong.rs` lặp hàm chạy. CHƯA sửa.
  - Test `cong.rs` bản debug chạy > 25 phút, quá chậm. CHƯA sửa.
  - Khoảng 20 file 201–300 dòng. CHƯA sửa.
  - ĐÃ XONG: `kiem_da_1_dot2.rs` (496 dòng) đã tách thành 6 file; `SO_SANH_GAN_DA.md` đã in lại ngưỡng w cắt 5 %, ghi nguyên nhân CoR lệch vai (DA-1.8 vòng 2); `xuyen::tam_cham` và bộ nạp `ba_dang/dang.rs` đã dùng chung hàm (`xuyen::cap_loc`, `chung_cong::nap_nv`).

## 6c. Đợt 6 (2026-12-10)

**1. DA-2.8 nới vùng trộn: ĐẠT (kiểm độc lập).** Tuỳ chọn, mặc định tắt (tắt = trùng từng bit, cổng N 67/67).
- Bật: khuỷu 120° lồi +5,23 → +5,00 mm; V 0,928 → 0,966; nếp mới 0; gối 120° giãn>2 35/36 → 11; ô P 14 → 24/67; 174 → 206 xương.
- Mặt trái khi bật: cổng N lệch 6/67 ô. Nên CHƯA bật mặc định được nếu không đo lại nền N.

**2. DA-2.10 xương sửa đốt ngón: KHÔNG ĐẠT** (tác giả dừng, người kiểm xác nhận). Mặc định tắt.
- Nắm tay đạt P 0 → 10/30 ô; V nhỏ nhất 0,488 → 0,657; lật 717 → 196; xuyên 4917 → 3909; giãn>2 123 → 373 (xấu đi); 174 → 414 xương.
- Người kiểm xác nhận: tiêu chuẩn "lồi ≤ 2 mm" không với tới ở 18/30 ô, ngay cả với da cứng hoàn toàn. Lý do: thước lồi của ngón
  dùng bán kính 7 cm × cỡ người, không theo độ dài đốt. Thử bán kính 0,5–1 × độ dài đốt vẫn còn 8–10 ô > 2 mm.
- Còn 20/30 ô trượt P do lật/xuyên/giãn/V thật.

**3. DA-5.1 ba dáng: ĐẠT tiêu chuẩn mục** (không panic, không NaN, đủ bảng 3 × 17 × 10).

| dáng | cao (m) | 17 × 10 đạt N | 17 × 10 đạt P | toàn cục |
|---|---|---|---|---|
| mặc định | 1,7468 | 170 | 147 | đạt |
| cực trị 1 | 2,0710 | 122 | 144 | N trượt: lệch T/P 6,432 mm (ngưỡng 5,352), lệch cắt 0,332 (0,223) |
| cực trị 2 | 1,4859 | 123 | 149 | N trượt: w cắt 4,233 % (ngưỡng N 4,139 %), lệch cắt 0,186 (0,160) |

- Hai file dáng cực trị (do phiên điều phối cho làm thay miền Nguồn): sinh lại trùng md5; thanh trượt trong biên; đều là người lớn
  (cao 2,071 m và 1,486 m; tỉ lệ đầu 0,888× và 1,048× mặc định); cùng topology.
- Phân loại ô N mất (A = vẫn đạt P hoặc tệ hơn không đáng kể; B = mất ô P hoặc lật/xuyên vọt; C = tệ hơn đáng kể nhưng P không đổi trạng thái):
  - dáng 1 = 48 ô (A 38, B 4, C 6);
  - dáng 2 = 47 ô (A 42, B 3, C 2).
- Nhóm B, từng ô:
  - dáng 1: vai 90°/giãn>2 (10 → 12); cúi cổ 40°/bẹp 0,5 (12 → 19); vặn thân 45°/lật (0 → 1); vặn thân 45°/bẹp 0,5 (0 → 13);
  - dáng 2: gối 120°/V (0,971 → 0,944); gối 120°/lật (0 → 17).
- Nghi vấn chưa kết luận: ở dáng cực trị, xương phụ giảm lật nhưng không về 0 (gối 120° dáng 2: 25 → 17; vai 150° dáng 1: 39 → 16;
  dáng mặc định về 0). Không thấy lưới hỏng nhìn thấy được.
- Không có hằng mm/mét tuyệt đối trong `xuong-phu/src`, `xuong-da/src`.
- Nghi vấn "ngưỡng 5 % bị nhân theo cỡ người" là SAI: 4,14 % là ngưỡng N = nền 3,94 % × 1,05; ngưỡng P vẫn 5 %.

**4. DA-1.8 vòng 2: ĐẠT** (`ket_luan = "dat"`). Ba lỗi "nên sửa" của vòng 1 đã hết.

**5. Chất lượng code:** 4 biên bản `chat_luong = "dat"`. `kiem_da_1_dot2.rs` 496 dòng đã tách thành 6 file (dài nhất 118 dòng, 13 test trước/sau).

**6. Test:**
- `xuong-phu`: 81 qua, 0 trượt.
- `xuong-da`: 66 qua, 0 trượt, 15 bỏ.
- `xuong-do-da` (release): 136 qua, 0 trượt, 34 bỏ. Ghi chú: bản debug của `xuong-do-da/tests/cong.rs` chạy > 25 phút.

## 6d. Đợt 7 (2026-12-10)

Mọi số dưới đây là của NGƯỜI KIỂM ĐỘC LẬP (đã tự đo lại, khớp số tác giả). Biên bản: `xuong/kiem/bien_ban/DA-2.10.toml` (vòng 2),
`DA-2.9.toml`, `DA-5.1.toml` (vòng 2). Cả ba `chat_luong = "dat"` (file lớn nhất 242 dòng, hàm dài nhất 45 dòng).

**1. Thước lồi khớp ngón v4: ĐẠT.** Bán kính đo = 0,5 × độ dài đốt; loại đỉnh có ≥ 0,5 trọng số trên con cháu của đốt; ngưỡng 2 mm giữ.
- Rust khớp golden Python v4 67/67. Chỉ 30 ô nắm tay đổi (lồi/lõm); 37 ô còn lại trùng từng bit v3; golden v3 còn nguyên.
- Da cứng bị báo lồi > 2 mm: 18/30 → 2/30 ô.
- Thử phá (đẩy 5 đỉnh quanh khớp ra 3 mm): bị bắt 30/30 khớp.
- Golden mới: `nen_antonia_phu_k6_v4.npz`, `nen_antonia_lbs_k0_v4.npz`, `nen_tong_k6_v4.json`.

**2. DA-2.10 vòng 2, xương sửa đốt ngón: KHÔNG ĐẠT, DỪNG (không làm vòng 3).** Mặc định TẮT; tắt trùng từng bit.

| nắm tay Antonia | tắt | vòng 1 | vòng 2 |
|---|---|---|---|
| ô P | 0/30 | 12/30 | 17/30 |
| giãn > 2 (Σ) | 123 | 373 | 123 |
| lật (Σ) | 717 | 196 | 166 |
| xuyên (Σ) | 4917 | 3909 | 3910 |
| V nhỏ nhất | 0,488 | 0,657 | 0,658 |
| ô N | 67/67 | 37/67 | 43/67 |
| xương | 174 | 414 | 414 |

- Còn thiếu 13 ô P:
  - 8 ô khớp gốc (index/middle/ring/pinky.01 hai bên): V 0,659–0,849, lật 13–20, ring.01 lồi 3,23 mm;
  - 4 ô ngón cái thumb.01/.02 hai bên (lật 5–10);
  - 1 ô pinky.02.R (lật 1).
- 24 ô N mất khi bật: 8 tệ thật (index.01, index.03, thumb.01, thumb.02 hai bên); 16 chỉ lệch nền do nền lồi ≈ 0.
- Hai dáng cực trị: không NaN; P nắm tay 0 → 16 và 2 → 12.
- **CẦN NGƯỜI DÙNG QUYẾT (qua điều phối):** ghi tồn hay nới tiêu chí. Hướng còn lại: luật riêng cho khớp gốc ngón và ngón cái, hoặc hình sửa DA-4.

**3. DA-2.9 dò hệ số xương phụ: ĐẠT.** 108 cấu hình × 3 dáng, khoảng 105 s.
- Mặc định `CauHinhPhu::default()` trùng từng bit bản cũ trên cả ba dáng; bảng `xuong-phu/SO_SANH_PHU.md` tái hiện 324/324 dòng.
- 24 cấu hình đạt trên Antonia; chỉ 3 đạt cả ba dáng: #14 (K_TRAN 0,10 · RONG 2 · SO_VONG 3 · nới bật), #41 (K 0,15 · R 2 · V 3 · nới bật), #48 (K 0,15 · R 2,5 · V 3 · nới tắt).
- Đề xuất #14: ô P 14 → 24 (Antonia), 11 → 18 (dáng 1), 18 → 26 (dáng 2); lồi max Antonia 8,39 → 5,42 mm; |V thân−1| 0,0109 → 0,0046;
  lật gối 120° dáng 2 Σ 32 → 8; xương 174 → 206; ô N Antonia 67 → 58.
- Lợi ích chủ yếu từ nới vùng trộn (DA-2.8). CHƯA bật mặc định, để DA-5.2 quyết (bật thì phải đo lại nền N; Python đã chốt không có luật nới).

**4. Nhóm B (lật ở dáng cực trị): GHI TỒN, DA-5.1 giữ "dat".**
- Vai 150° dáng 1: lật trái 16 = 6 (tam giác hỏng lúc nghỉ) + 8 (kề 1 vòng) + 2 (kề 2 vòng) + 0 (da lành); phải 6 = 2+4+0+0. Do lưới nghỉ, không sửa bằng luật.
- Gối 120° dáng 2: lật 15 và 17, toàn ở da lành → do luật.
- Luật thử "cân bằng lặp trên tư thế khó" (`xuong-phu/src/can_lap.rs`, mặc định tắt, tắt trùng từng bit): gối vẫn 17; bật thì dáng mặc định mất 10 ô N
  (170 → 160), háng 90° V 0,998 → 0,772, |V thân−1| 0,0109 → 0,0819, lệch cắt 0,179 → 1,51 mm → KHÔNG nhận.
- Thứ giảm được lật gối là cách chia vòng (#14 của DA-2.9: 32 → 8).

**5. Việc kèm.** Test tốc độ BVH `thoi_gian_toan_than_antonia` đo lại 3 lần: 21,7 / 20,8 / 19,6 ms (< 50 ms); lần trượt 57 ms trước là do máy bận.
`kiem_da_3_15_v3.rs` đã trỏ golden v4.

**6. Test sau đợt 7:** `xuong-phu` 83 qua; `xuong-da` 66 qua / 15 bỏ; `xuong-do-da` (--release) 146 qua / 39 bỏ; đều 0 trượt.

**7. Lỗi "nên sửa" gom cho lượt dọn:**
- (1) Thêm assert "da cứng lồi > 2 mm ≤ 2/30 ô" vào test tác giả `thuoc_ngon.rs` (test `loi_dong_hoc_cung` đã bỏ, hiện chỉ file kiểm `kiem_da_dot7.rs` giữ).
- (2) `tests/ba_dang.rs` dòng 26 đổi sang golden v4.
- (3) Dọn tuỳ chọn thử không dùng trong `xuong-phu/src/ngon.rs` (`hinh`, `vanh`, `gian_k`, `VONG_1`, `goc`, `chi_duoi`).
- (4) `NEN.md` cập nhật số ngón cuối: P 17/30, N 43/67.
- (5) `can_lap.rs` ghi tác hại toàn cục khi bật và sửa câu "còn 16" (chỉ đúng cho gối dáng 2).
- (6) Tiêu chí DA-2.9 đặt ngưỡng cải thiện tối thiểu ≥ 1 %.
- (7) Chỉ số |V−1| xấu nhất không phân biệt được cấu hình.

**8. File đề nghị xoá, CHỜ NGƯỜI DÙNG QUYẾT (chưa xoá):** `xuong/crates/xuong-phu/src/ngon/gian_k.rs` (mặc định không dùng;
xoá thì phải sửa kèm `ngon.rs` và `tests/ngon.rs`).

**9. Cần người dùng quyết cho DA-5.2:** có bật #14 làm mặc định không; DA-2.10 ghi tồn hay nới. → **Đã quyết 2026-12-10** (mục 6e.1).

**10. Việc tiếp theo (lúc đó):** DA-5.2, lượt dọn gom, DA-99.1. → DA-5.2 và lượt dọn đã xong ở đợt 8; nay chỉ còn DA-99.1.

## 6e. Đợt 8 (2026-12-10)

Mọi số do NGƯỜI KIỂM ĐỘC LẬP đợt 8 đo lại, khớp số tác giả. Biên bản: `DA-5.2.toml`, `DA-2.9.toml` (vòng 2), `DA-2.10.toml`
(vòng 3). Cả ba `chat_luong = "dat"`.

**1. Quyết định người dùng 2026-12-10 (qua điều phối):**
- DA-2.10: ghi tồn.
- Mặc định xương phụ ĐỔI sang cấu hình #14 (K_TRAN 0,10 · RONG 2 · SO_VONG 3 · nới vùng trộn mức 1; 206 xương trên Antonia).
  Cấu hình cũ giữ tên `CauHinhPhu::V1` (174 xương).
- DA-1.8 chốt LBS + xương phụ.
- DA-5.2 mức P ghi tồn, nguyên văn: "tạm thế này đã, sau này nâng cấp au". Tiêu chuẩn 90 % GIỮ NGUYÊN (không ai sửa ngưỡng).

**2. Đổi mặc định (kiểm độc lập ĐẠT).**
- Python sinh nền #14 bằng file mới `vang_py/_sinh_da_do_nen_noi.py`, `_sinh_da_do_nen_phu14.py` (sửa `sinh_da_do_nen.py`,
  `_sinh_da_do_nen_rs.py`).
- Golden MỚI: `vang/da/phu14_antonia_f32.npz`, `nen_antonia_phu14_k6_v5.npz`, `nen_tong_k6_v5.json`. Không ghi đè file cũ; sinh lại
  trùng từng bit.
- Rust mặc định: |Δw| = 0 so Python; cổng N 67/67 so nền v5.
- V1 tái lập: N 67/67 so nền v4, P 14/67. Tắt xương phụ: N 39/67 (cổng bắt được).
- `bo_xuong/` không bị sửa (Python chỉ thay tạm `can_bang` trong bộ nhớ rồi khôi phục).
- Danh sách file này cũng là danh sách gửi miền Lõi để chốt mã băm (`yeu_cau/da_gui_loi.md`).

**3. Bảng V1 → #14 trên ba dáng (bảng 17 × 10):**

| chỉ số | mặc định (Antonia) | cực trị 1 | cực trị 2 |
|---|---|---|---|
| ô N / 170 | 170 → 170 | 122 → 126 | 123 → 130 |
| ô P / 170 | 147 → 154 | 144 → 149 | 149 → 155 |
| lệch trái/phải (mm) | 4,299 → 2,883 | 6,432 → 6,032 | 3,046 → 2,264 |
| \|V thân−1\| | 0,0109 → 0,0046 | (không có số trong nguồn đợt này) | (không có số trong nguồn đợt này) |
| ô P / 67 | 14 → 24 | 11 → 18 | 18 → 26 |

Ba cách gắn với phụ #14 (Antonia, k = 6): LBS+phụ N 67 P 24; DQS+phụ N 18 P 19; CoR+phụ N 14 P 17; LBS thuần N 39 P 16.

**4. DA-2.10 tồn.** `ket_luan = "khong_dat"`, `trang_thai = "ton_theo_quyet_dinh_nguoi_dung"`. Ngón mặc định TẮT; tắt trùng từng bit.
Bật thì nắm tay P 17/30 (vòng 2), thiếu 13 ô; số này đo trên V1, chưa đo lại trên #14.

**5. DA-5.2: có `xuong-da/SO_SANH_DA.md`, cấu hình chốt vào code** (`CauHinhPhu::default()` = #14, k = 6, ngón tắt, cân lặp tắt,
nền v5). Tiêu chí "cổng P ≥ 90 % ô" KHÔNG đạt: **24/67 = 35,8 %**; ghi tồn. Cách đếm 17 × 10 cho 154/170 (90,6 %), 149/170, 155/170
nhưng tiêu chí mục tính theo ô cổng, nên không dùng số 17 × 10 thay. Cả 43/43 ô trượt có lý do xếp nhóm (mục 6e.7).

**6. Lượt dọn gom (kiểm ĐẠT).** Không file `.rs` nào > 300 dòng; hàm dài nhất 87 dòng (`json_doc.rs::gia_tri`); `lib.rs` cả 3 crate chỉ
`mod`/`pub use`. 9 file đã tách (nêu trong biên bản: `tu_the_chuan`, `can`, `ban_le`, `nguong`, `chung_cong/chay`, `kiem_da_3_dot4`,
`kiem_da_1_dot4`, …). Số test không giảm. Còn 13 file 201–243 dòng:
- src: `xuong-do-da/src/cong.rs` 212, `bvh.rs` 212;
- tests `xuong-da`: `kiem_da_1_1.rs` 243, `cor.rs` 203;
- tests `xuong-do-da`: `kiem_dot2/lat_gian_nep.rs` 242, `kiem_dot2/tu_the.rs` 227, `kiem_dot2/mom_doi_xung.rs` 227, `can_lap_cong.rs` 216,
  `kiem_da_3_1.rs` 206, `tu_the_chuan.rs` 203;
- tests `xuong-phu`: `kiem_dot3/t_a.rs` 234, `kiem_dot3/mod.rs` 225, `kiem_dot3/t_b.rs` 222.

**7. DANH SÁCH TỒN (điểm xuất phát cho lần nâng cấp sau).**

*Mức P mặc định 24/67 ô* (thiếu so với 90 % = 61 ô). 43 ô trượt = 30 nắm tay (chưa có xương ngón) + 4 khuỷu 120°/140° (chỉ số V, do trần K)
+ 4 vai 90°/150° (luật khớp cầu) + 1 cổ ngửa (cổ không có xương phụ) + 4 háng 90°/ngồi xổm (da chạm da thật, thước chưa phân biệt va chạm hợp lệ).
Bảng từng ô trượt (đo / ngưỡng P; thiếu = chênh so ngưỡng), nguồn `DA-5.2.toml`:

| ô | chỉ số | đo | ngưỡng P | thiếu / ghi chú |
|---|---|---|---|---|
| khuỷu 120° T / P | V | 0,916 / 0,915 | ≥ 0,95 | 0,034 / 0,035 |
| khuỷu 140° T / P | V | 0,864 / 0,863 | ≥ 0,95 | 0,086 / 0,087 |
| vai 90° T / P | V | 0,968 / 0,935 | ≥ 0,97 | 0,002 / 0,035 |
| vai 150° T | V | 0,879 | ≥ 0,95 | |
| vai 150° T | bẹp | 112 | ≤ 37 | |
| vai 150° T | cạnh max | 4,72 | ≤ 3,0 | |
| vai 150° T | cạnh min | 0,21 | ≥ 0,43 | |
| vai 150° P | V, bẹp, cạnh min | 0,858 ; 108 ; 0,25 | ≥ 0,95 ; ≤ 37 ; ≥ 0,43 | cạnh max đạt |
| cổ ngửa 40° | V | 0,960 | ≥ 0,97 | 0,010 |
| háng 90° T / P | lật | 47 / 49 | ≤ 20 | |
| háng 90° T / P | xuyên | 89 / 80 | ≤ 30 | |
| háng 90° T / P | bẹp | 96 / 100 | ≤ 60 | |
| ngồi xổm đùi T / P | lật | 103 / 107 | ≤ 20 | |
| ngồi xổm đùi T / P | xuyên | 233 / 237 | ≤ 30 | |
| ngồi xổm đùi T / P | bẹp | 130 / 134 | ≤ 60 | |
| nắm tay, 30 ô (15 khớp × 2 tay) | V | trượt ở 28 ô; thấp nhất 0,488 (index.02), 0,55 (middle.02), 0,61 (ring.02), 0,65 (pinky.02), 0,71 (thumb.02); đốt .03 0,74–0,84; đốt .01 0,66–0,85 | ≥ 0,93 | chỉ thumb.01 không trượt V |
| nắm tay | lật | > 0 ở 20 ô (đốt .01 tới 80, đốt .02 10–22, ngón cái 1–4) | 0 | |
| nắm tay | lồi | ring.01 3,23 mm hai tay | ≤ 2,0 | |

*Toàn cục P:* lệch trái/phải (ngưỡng 0,05 mm): 4,3 mm ở cấu hình cũ V1, 2,883 mm ở mặc định mới #14; do lưới và trọng số vai nguồn không đối xứng.

*DA-2.10:* nắm tay bật ngón 17/30 ô P (thiếu 13: 8 khớp gốc, 4 ngón cái, 1 pinky.02.R); số này đo trên V1, chưa đo lại trên #14.

*Nhóm B (lật ở dáng cực trị):* vai 150° dáng 1 do lưới nghỉ; gối 120° dáng 2 do luật (mục 6d.4).

*DA-4.1/4.2 (hình sửa, tuỳ chọn): DA-4.1 đạt, DA-4.2 trượt vòng 2 (cập nhật 2026-12-12, mục 6h; trước đó hoãn theo quyết định 2026-12-10).* Điểm xuất phát nâng cấp: mức P 24/67 ô;
hình sửa nhắm khuỷu/vai (V), háng/ngồi xổm (tiếp xúc da–da), nắm tay.

*File chờ phép xoá:* `xuong-phu/src/ngon/gian_k.rs` (chưa xoá).

**8. "Nên sửa" còn lại (không chặn):**
- lời đầu `kiem_da_3_15_v2.rs` ghi k = 0 nhưng chạy k = 6;
- `SO_SANH_DA.md` mục 4: dòng ô N/P dáng cực trị trích [BB 2.9] nhưng số là so nền v5 → đổi nguồn thành [đo 5.2];
- 68 cảnh báo clippy (21 `chunks_exact`, 8 doc list, 7 so sánh phủ định float, 6 assign op, 5 type phức tạp, 3 clone slice...);
- 13 file > 200 dòng (mục 6e.6);
- cách thay tạm `can_bang` trong Python (`_sinh_da_do_nen_phu14.py`) không an toàn nếu chạy đa luồng (nó gán lại hàm trong bộ nhớ rồi khôi phục).

**9. Câu chờ người dùng (sau đợt 8):**
- xoá `xuong-phu/src/ngon/gian_k.rs` (chưa xoá; xoá phải sửa kèm `ngon.rs` và `tests/ngon.rs`);
- Q9 cho DA-4.1 (hình sửa, đang làm từ 2026-12-12);
- có đối xứng hoá trọng số vai nguồn không (lệch trái/phải 2,883 mm).

**10. Việc tiếp theo:** mở lại 2026-12-12: DA-4.1, DA-4.2, DA-2.10 vòng 3 (trên #14), tăng tốc `cat_k` trùng bit, bài đo DA-5.2 vòng 2 (`xuong-do-da/tests/da_5_2_v2.rs`). DA-99.1 đã xong (mục 6f).

## 6f. DA-99.1 – cổng miền

Lệnh: `cd xuong && cargo run -q -p xuong-kiem -- cong --mien da` (~8 phút).

Kết quả người kiểm: `Tổng 42 cổng: 36 ĐẠT, 6 TRƯỢT, 0 BỎ QUA, 0 LỖI CHẠY` (tác giả đo 37/5; chênh do DA-1.9 chập chờn).

Sáu cổng trượt:
- DA-2.10 (thiếu 13 ô, đích 0) và DA-5.2 (35,82 %, đích ≥ 90): tồn theo quyết định người dùng.
- DA-4.1, DA-4.2: hoãn (lúc đó; cập nhật 2026-12-12: đang làm).
- DA-0.3: đã sinh lại 2026-12-11, người dùng quyết giữ bản mới (xem dưới). DA-1.9: đã quyết 2026-12-12. Cập nhật 2026-12-12: DA-0.3 nay ĐẠT (xem dưới).

**DA-0.3.** Golden `do_khuyu_dibo_f15/f31` (ghi lúc 14:19 ngày 2026-12-10) không tái lập vì `bo_xuong/_dong_di.py`, `_dong_khop.py`,
`_dong_thu.py` (14:52) và `dong_tac.py` (14:22) đổi sau đó. Các file này thuộc miền khác. Lệch đỉnh lớn nhất 52 mm (tư thế đi bộ đổi
thật); 17 file `do_*` còn lại trùng từng bit. Hai hướng: sinh lại 2 golden đi bộ (ghi đè file cũ, cần phép người dùng) hoặc chốt lại
bản các file động tác.
**Đã sinh lại 2026-12-11, người dùng quyết "Giữ bản mới".** Kiểm sau khi sinh lại (2026-12-11): chỉ 3 file đổi (2 golden đi bộ + do_tong.json, chỉ mục đi bộ và tổng nhóm dong_tac_doi 56→61 ô đạt); sinh lại vào thư mục tạm: 19/19 npz và do_tong.json trùng bit với bản hiện tại (so_bit: KET_QUA TRUNG_BIT); cổng DA-0.3 chạy qua xuong-kiem vẫn TRƯỢT (mã thoát 1) vì sinh_da_do.py thoát 1 (dòng cuối LECH khi so số SOI_DA) làm chuỗi && dừng trước so_bit; test xuong-do-da đọc đủ 19 golden (11 file test) đều đạt, không test nào ghi cứng số đi bộ cũ.
Ghi chú: nếu Python động tác (`bo_xuong/_dong_di.py`, `_dong_khop.py`, `_dong_thu.py`, `dong_tac.py`) đổi tiếp thì hai golden đi bộ này sẽ lại lệch; bản cũ ở `xuong/vang/da/_cu_2026-12-10/`.

**DA-0.3 – chẩn đoán LECH (2026-12-12).** Kết luận: không còn lỗi, `LECH` cũ nằm ở bước so bảng SOI_DA đã tách khỏi cổng. `da.toml`
hiện (sửa 2026-12-12 11:20) cho cổng DA-0.3 gọi `sinh_da_do.py --chi_sinh` (không so bảng, in `SINH_XONG`, thoát 0) rồi `so_bit.py`;
phần so bảng thành cổng DA-0.3b (`so_da_goc.py`, bảng gốc mới `do_da_goc_2026-12-11.json`). Chạy lại vào thư mục tạm (không ghi `xuong/vang/`):
(1) `sinh_da_do.py` đầy đủ: 486/486 khong_phu, 485/485 co_phu, 130/130 dong_tac_doi đạt, thiếu/thừa 0, dòng cuối `OK`, thoát 0;
(2) chuỗi cổng `--chi_sinh` + `so_bit.py`: `KET_QUA TRUNG_BIT`, 19/19 khác 0. Chỉ lệch khi so với bảng SOI_DA cũ
(`do_soi_da_goc_cu_2026-12-11.json`, mã 12: xương phụ 174 thay 110, động tác đi bộ đổi) = khong_dat có chủ ý, không liên quan hai golden đi bộ.
Ghi chú: `so_bit.py` báo 5 file nguồn Python (`_dong_di`, `_dong_khop`, `_dong_thu`, `dong_tac`, `sinh_da_do`) đã đổi băm so với `_mo_ta`
nhưng kết quả vẫn trùng bit (chỉ cảnh báo). Bảng đầu file đã sửa theo kết quả này.

**DA-1.9.** 5 lần đo riêng: 3,588 / 3,757 / 3,925 / 3,589 / 4,073 ms (ngưỡng ≤ 4 ms; đạt 4/5). **Đã quyết 2026-12-12:** người dùng duyệt cách đo mới (lấy lượt nhanh nhất trong 5 lượt, ngưỡng 4 ms giữ nguyên; miền Xuất sẽ đo; chưa đo lại). Trước đó có hai hướng: tối ưu phần pháp tuyến,
hoặc đo trung vị nhiều lần.

**Cổng yếu** (người kiểm liệt kê, chưa sửa):
- DA-3.8: vế ≤ 50 ms chỉ in, không khẳng định.
- DA-1.7: cổng chạy k = 6 theo quyết định người dùng, `02_da.md` còn ghi k = 4; không khẳng định w.
- DA-1.9: vế đa luồng chỉ in.
- DA-0.2: vế < 120 s không kiểm.
- DA-2.9, DA-1.8: khẳng định gián tiếp.

**File mới:** `xuong/kiem/cong/da.toml`, `xuong-do-da/tests/cong_da_99.rs`, `vang_py/sinh_da_so_lai.py`, `ke_hoach/bao_cao/da_99_1.md`.

## 6g. Đợt 9 (2026-12-12) – mở lại miền

Mọi số dưới đây lấy từ biên bản người kiểm độc lập (`DA-4.1.toml`, `DA-4.2.toml`, `DA-5.2.toml` vòng 2, `DA-2.10.toml` vòng 4,
`DA-1.7.toml` vòng 4) và `xuong-hinh-sua/SO_SANH_HINH_SUA.md`. Nền: Antonia + phụ #14, LBS, k = 6, nền v5.

**1. DA-4.1 (RBF + kích): ĐẠT** (kiểm độc lập). RBF đúng mẫu 1,40e-15 (≤ 1e-9); kích không đổi khi chỉ vặn 1,06e-7 rad (≤ 1e-5).
Thử phá: đổi 1 hệ số RBF 1e-3 → lệch mẫu 1,0e-3 (bị bắt); dời 1 tâm 0,01 → 3,0e-3 (bị bắt); thêm lắc 5° → kích đổi 0,0873 rad (đúng).
Clippy 0 lỗi, 4 cảnh báo lib. Ghi chú: RBF Gauss không có đa thức nên xen giữa góc mẫu chỉ "mượt về 0".

**2. DA-4.2 (hình sửa theo tư thế): TRƯỢT.**
- Đạt 2 vế: áp lại tại mẫu lệch đích 7,0e-5 mm (≤ 0,1); 41 hình / 35 khớp, nhiều nhất 2 hình/khớp (≤ 8).
- Trượt vế "tư thế mẫu đạt cổng P": tắt 24/67 → bật **39/67** (58,2 %), còn 28 ô trượt (nắm tay 23, háng 2, ngồi xổm 2, vai 150° 1).
  Lệch T/P 2,882822 mm cả tắt lẫn bật; |V thân−1| 0,004634 → 0,008843.
- **Ngoài mẫu** (người kiểm tự dựng 24 ô, tư thế xen giữa như khuỷu 100°/130°, vai 60°/120°, gối 90°, ngồi xổm nửa): đạt 19 → **22/24 ô**,
  nhưng **11 ô có chỉ số tệ đi > 5 %** (lồi mm tăng ở vai/cổ/khuỷu; bẹp khuỷu 130° L; nếp đùi trái ngồi xổm nửa). Tệ nhất là **vai 120°**:
  lật 0 → 7/5, xuyên 0 → 4/0, nếp 0 → 38/36, lồi 4,1/1,1 → 9,9/7,7 mm; ô này trượt cả tắt lẫn bật, bảng P vai không có ngưỡng lật/nếp nên cổng không bắt.
  Số ô tăng chủ yếu nhờ bước "thổi về V/V0 = 1", chưa phải nội suy đúng hình dạng.
- **LÀM KHÁC CHỮ KẾ HOẠCH:** kế hoạch ghi hình đích = CoR. Người kiểm đo đúng chữ (CoR + phụ làm đích trên mặt nạ mềm mọi ô, 17 tư thế):
  cổng P **17/67**, kém cả tắt (24/67). Tác giả chọn đích THEO TỪNG Ô bằng thước cổng ({LBS, CoR, DQS} + phụ × {thô, mượt, thổi, giữ cạnh}),
  là luật chung (code không ghi cứng tên ô/xương/model). **Nguy cơ vòng tròn** (chọn đích bằng đúng thước chấm; 39/67 đo trên chính tập mẫu dùng để chọn)
  là có thật, nên cách này **cần chủ kế hoạch duyệt bằng chữ**.
- Dáng cực trị 1 (cùng topology): cổng P tắt 18 → bật **37/67**; lệch T/P 6,0323 mm bằng nhau; |V thân−1| 0,00407 → 0,00652. Chưa thử model khác khung.
- Thời gian dựng ≈ 127 s (một lần, offline); áp 1 khung = LBS + Σ hình (thưa).
- Lỗi chặn: tiêu chí 39/67 chưa đủ 67/67; vai 120° xấu đi. Nên sửa: thêm tư thế xen giữa vào bộ kiểm cổng, chặn lồi trong điểm chọn đích,
  thêm hạng tuyến tính cho RBF, ghi 17/67 và bảng ngoài mẫu vào `SO_SANH_HINH_SUA.md`.

**3. DA-5.2 vòng 2: KHÔNG ĐẠT** (cổng P ≥ 90 % ô, cần ≥ 61/67 ô; ngưỡng và cách chấm giữ nguyên).

| tổ hợp | ô P / 67 | tỉ lệ |
|---|---|---|
| A mặc định | 24 | 35,82 % |
| B = A + xương ngón | 41 | 61,19 % |
| C = A + hình sửa | 39 | 58,21 % |
| D = B + hình sửa (tốt nhất) | 52 | 77,61 % |

Thiếu 9 ô so với 61. Toàn cục cả 4 tổ hợp: chỉ trượt lệch T/P 2,883 mm (trọng số vai NGUỒN không đối xứng); |V thân−1| A/B 0,0046, C/D 0,00884;
`cat_k_w_max` C/D 0,0394 (đạt). Ngón + hình sửa cộng hưởng (D 52 > B 41 và D 52 > C 39). Nắm tay: A 0/30, B 17/30, C 7/30, D 20/30.
**15 ô còn trượt ở D** và lý do:
- háng 90° T/P: lật 36/38 (≤ 20), xuyên 47/45 (≤ 30), bẹp 88/85 (≤ 60) – va chạm da–da, hình sửa theo khớp không giải được;
- ngồi xổm đùi T/P: lật 95/98, xuyên 215/211, bẹp 140/146 – cùng lý do;
- vai 150° T: cạnh max 4,58 (≤ 3,0);
- nắm tay 10 ô: gốc ngón .01 (index, middle, ring, pinky × T/P) V 0,68–0,79 (< 0,93) + lật 4; index/middle/ring .01 thêm lồi 3,31–3,64 mm (≤ 2);
  thumb.02 T/P V 0,767/0,766. Lý do: khớp gốc ngón cố ý không có xương sửa (`goc = false`).
Đo: A, B ở `xuong-do-da/tests/da_5_2_v2.rs`; C, D ở `xuong-hinh-sua/tests/da_5_2_cd.rs` (#[ignore], release, ~230 s). Mức P vẫn TỒN theo quyết định 2026-12-10.

**4. DA-2.10 vòng 3–4: KHÔNG ĐẠT.** Nắm tay P 17/30, thiếu 13 ô (13 → 13, không cải thiện; vòng 3 thử `phan_ho` không đổi kết quả; mặc định `phan_ho = false`).
Người kiểm tự xác nhận: xương phụ 86 qua; ngon_cong 6 qua; tắt ngón trùng từng bit; 13 ô trượt đều là gốc ngón .01 (index/middle/ring/pinky) và thumb, lật > 0,
8 ô thêm V thấp, ring.01 lồi 3,23 mm. **Nguyên nhân (LỜI TÁC GIẢ, CHƯA KIỂM):** lật nằm ở kẽ giữa hai chuỗi ngón liền kề; khớp gốc không có xương sửa
(`goc = false` cố ý); bật `goc` thì vượt giới hạn cắt k. Thêm hình sửa lên nhân vật có ngón (tổ hợp D của DA-5.2) nâng nắm tay lên 20/30 (thiếu 10 ô).
`ho.rs` (114 dòng): thử nghiệm đo ra tệ hơn (docstring: P 17 → 0, lật 166 → 510; lời tác giả, chưa kiểm), mặc định tắt.

**5. `cat_k` tăng tốc, trùng từng bit (DA-1.7 vòng 4): ĐẠT** (kiểm độc lập). Bản mới trùng từng bit bản tham chiếu cũ: 240 ca ngẫu nhiên của người kiểm
(hạt riêng, 592 hàng thật sự bị cắt, 0 NaN) + khoảng 70 ca của tác giả + Antonia k = 4, 6, 8; golden Python vẫn trùng. Số cũ tái lập: k = 4/5/6 lệch 2,588/0,833/0,179 mm;
w bỏ 28,06/14,03/3,94 %. Tất định theo số luồng (1, 2, đủ lõi cùng băm `754021cf7381652e`). Thử phá: đổi hằng 1e-7 tương đối bị bắt ngay; 1 ulp f64 không bắt được
(đầu ra ép f32 nên không đổi kết quả công khai). Tốc độ (tác giả, máy rảnh): 77 đỉnh k = 4 từ 289 → 20,7 ms; Antonia k = 4 từ 813 → 68,5 ms
(khoảng 12–14 lần); người kiểm đo lúc máy bận 31–46 ms và 91–153 ms, chưa đo lại bản cũ cùng lúc, nên tỉ lệ 12–14 lần chưa xác nhận, chỉ nhất quán. Chữ ký công khai không đổi
(`xuong-do-da`, `xuong-xuat` vẫn qua `cargo check`). Clippy `xuong-da` 0 lỗi, 7 cảnh báo (2 ở `cat_k/mau.rs`). Nên sửa: test `antonia_trung_bit` chạy 196 s bản debug, nên `#[ignore]`.

**6. DA-0.3:** cổng ĐẠT (đã ghi ở mục 6f).

**7. Đang làm tiếp (đợt 10):** (a) sửa hình sửa để không làm xấu ô ngoài mẫu (DA-4.2 vòng 3);
(b) khớp gốc ngón gọn xương + kẽ ngón (DA-2.10 vòng 5).

**8. File mới của đợt:**
- crate `xuong/crates/xuong-hinh-sua/` (src: `ap`, `cham`, `dich`, `gia`, `guong`, `kich`, `kieu`, `lib`, `nuong`, `phong`, `rbf`, `sinh`, `ung_vien`; `SO_SANH_HINH_SUA.md`);
  tests tác giả: `kich_rbf.rs`, `sinh_gia.rs`, `antonia.rs`, `da_5_2_cd.rs`;
- `xuong-da/src/cat_k/mau.rs`, `cat_k/qp.rs` (cùng `cat_k.rs` đã sửa); tests `xuong-da/tests/cat_k_trung_bit.rs` + `cat_k_trung_bit/` (bản cũ `cu*`),
  `kiem_cat_k_bit.rs` (người kiểm);
- `xuong-do-da/tests/da_5_2_v2.rs`;
- tests người kiểm `xuong-hinh-sua/tests/kiem_da_4_ngoai_mau.rs` + `kiem_da_4_ngoai_mau/` (`nap.rs`, `tu_the.rs`);
- `xuong-phu/src/ngon/ho.rs`.

**9. File chờ phép xoá của người dùng (chưa xoá):** `xuong-phu/src/ngon/gian_k.rs` (mặc định không dùng) và `xuong-phu/src/ngon/ho.rs`
(thử nghiệm đo ra tệ hơn, mặc định tắt). Xoá thì phải sửa kèm `ngon.rs` và `tests/ngon.rs`.

## 6h. Đợt 10 (2026-12-12)

Số lấy từ biên bản người kiểm độc lập đầu `DA-4.2.toml`, `DA-2.10.toml`, `DA-5.2.toml`, `xuong-hinh-sua/SO_SANH_HINH_SUA.md`, mục "Vòng 5" của `xuong-phu/SO_SANH_PHU.md`.

**1. DA-4.2 vòng 2 (người kiểm): TRƯỢT.** Bật hình sửa không còn làm ô nào tệ > 5 % (ngoài mẫu 11 → 0 ô, trong mẫu 2 → 0), nhưng:
ô P tại mẫu tắt 24 → bật **28/67** (vòng 1 là 39); ngoài mẫu tắt 19 → bật **19/24**; cực trị 1: 37 → **23/67**. Lệch T/P và |V thân−1| bằng lúc tắt;
11 hình / 7 khớp (≤ 8 hình/khớp, đạt); áp lại tại mẫu lệch 9,0e-5 mm (đạt); dựng ~120 s.
**ĐỔI CHỮ KẾ HOẠCH (điều phối quyết):** cũ "đích = CoR" → mới "đích chọn theo luật chung bằng thước, có kiểm ngoài mẫu". Lý do: CoR thuần 17/67 < tắt 24/67.
Điều kiện siết: cổng phải chạy bộ tư thế ngoài mẫu và TRƯỢT nếu bật làm bất kỳ chỉ số nào tệ hơn tắt > 5 % ở bất kỳ ô nào — test
`xuong-hinh-sua/tests/ngoai_mau_cong.rs` (in `DO so_o_te_di=0`; đạt). Tiêu chí "tư thế mẫu đạt cổng P" giữ nguyên nên mục vẫn TRƯỢT.

**2. DA-2.10 vòng 5: KHÔNG ĐẠT.** `KHUYEN_DUNG` vẫn thiếu 13 ô nắm tay. Ứng viên `GOC_GON` (khớp gốc 2 múi + giới hạn 6 xương/đỉnh) thiếu 10, tổng P 44/67,
nhưng Σ lật 166 → 226, lồi 3,23 → 4,92 mm, N 43 → 39 nên CHƯA thay mặc định. Ngón vẫn mặc định tắt (tắt trùng từng bit).
Lời "không mất trọng số" của giới hạn 6 xương/đỉnh là nói quá: đo 148/1400 đỉnh mất tổng trọng số thô (tối đa ~0,10) trước khi chuẩn hoá; đã sửa chú thích (`ngon/gioi_han.rs`, `ngon.rs`, `SO_SANH_PHU.md`).

**3. DA-5.2 vòng 3: KHÔNG ĐẠT** (cần 61/67). Bảng A–F, đo ở `xuong-hinh-sua/tests/da_5_2_v3.rs`:

| tổ hợp | ô P / 67 |
|---|---|
| A mặc định | 24 |
| B = A + ngón KHUYEN_DUNG | 41 |
| C = A + hình sửa | 28 |
| D = B + hình sửa | 45 |
| E = A + ngón GOC_GON | 44 |
| F = E + hình sửa (tốt nhất) | 48 |

D tụt 52 → 45 so vòng 2 (C 39 → 28) vì luật không-làm-xấu của hình sửa; đổi lại ngoài mẫu không còn ô tệ đi. Thiếu 13 ô so với 61.
**19 ô trượt của F:** khuỷu 140° T/P (V 0,872/0,871 < 0,95); háng 90° T/P (lật 47/49, xuyên 89/80, bẹp 96/100); vai 90° P (V 0,953 < 0,97);
vai 150° T/P (V 0,901/0,880, bẹp, cạnh max 4,79, cạnh min 0,32/0,35); ngồi xổm đùi T/P (lật 103/107, xuyên 233/237, bẹp 130/134);
nắm tay 10 ô (gốc ngón .01 index/ring/pinky T/P lật 23–24 + lồi 2,12–4,92 mm; middle T/P V ~0,82 + lật; thumb.01 T/P lật 19).
Toàn cục: chỉ trượt lệch T/P 2,883 mm (trọng số vai nguồn không đối xứng).

**4. TỒN (điều phối quyết, chưa mở mục mới):** 4 ô da chạm da (háng 90° T/P, ngồi xổm đùi T/P) cần đích có va chạm. `ngon/ho.rs`, `ngon/gian_k.rs` giữ nguyên,
không xoá, mặc định tắt.

**5. Nên sửa còn lại (không chặn):** sàn lồi/lõm của `ngoai_mau_cong.rs` (0,1 mm) lỏng hơn sàn dựng (0,05 mm); bộ ngoài mẫu nên thêm tư thế ngẫu nhiên hạt giống cố định;
2 cảnh báo clippy ở `xuong-da/src/cat_k/mau.rs`; `xuong-do-da/tests/da_5_2_v2.rs` còn in C/D `CHUA_NOI` (đã có `xuong-hinh-sua/tests/da_5_2_v3.rs` thay).

**6. Cổng `da.toml`:** thêm cổng phụ `DA-4.2b` chạy `ngoai_mau_cong` và đòi `so_o_te_di = 0` (không bớt, không nới gì ở cổng cũ).

## 6i. Đề xuất: đích hình sửa có va chạm (chờ người dùng quyết)

**Vấn đề.** 4 ô P còn trượt vì da chạm da: háng 90° T/P (lật 47/49, xuyên 89/80, bẹp 96/100) và ngồi xổm đùi T/P (lật 103/107,
xuyên 233/237, bẹp 130/134). Mọi nguồn đích hiện có (LBS/CoR/DQS × mượt/thổi/giữ cạnh) đều để đùi lọt vào bụng/bắp chân.

**So các cách.**

| cách | chất lượng ở chỗ chạm | tốc độ / tư thế | độ khó |
|---|---|---|---|
| A. Chiếu vị trí kiểu PBD (đẩy hai mảng về mặt giữa + giữ cạnh + bù thể tích, vài vòng) | tốt khi xuyên nông–vừa; sâu thì cần loang để chọn đúng phía | ~10–50 ms | ~300–400 dòng, dùng lại BVH `xuong-do-da`, `phong::giu_canh/thoi` |
| B. Implicit skinning (Vaillant 2013, trường HRBF mỗi xương, phép hợp có tiếp xúc) | đẹp nhất cho da–da (có cả phồng tiếp xúc) | nhanh khi chạy, dựng trường lâu | rất cao (>1 500 dòng, khớp HRBF, toán tử hợp) |
| C. IPC / FEM vỏ có rào va chạm (kiểu libuipc, ipc-toolkit) | bảo đảm 0 xuyên | giây–phút | cao, cần CCD + năng lượng vỏ; quá tay cho đích tĩnh |
| (D. ICM — Volino 2006, rút ngắn đường cắt) | gỡ được xuyên sâu | chậm hội tụ | vừa; giữ làm phương án dự phòng cho bước loang của A |

**Chọn A**, vì: đích chỉ cần tính một lần ở tư thế mẫu (không cần thời gian thực hay mô phỏng động); dùng lại hết hạ tầng có sẵn
(BVH + phép thử cắt của `xuong-do-da::xuyen`, mặt nạ/giữ cạnh/thổi của `phong`); kết quả là MỘT NGUỒN MỚI cho `ung_vien`
(“vc”, rồi × mượt/thổi như nguồn khác), nên vẫn qua cổng “không làm xấu” và kiểm chéo ngoài mẫu như cũ. Luật chung: hai mảng
“khác nhau” khi lúc nghỉ đỉnh–tam giác cách nhau > `xa_nghi`·cỡ (không dùng tên ô/xương); Jacobi để tất định và đối xứng.

**Interface (đã viết, stub, CHƯA NỐI):** `xuong-hinh-sua/src/va_cham.rs` (175 dòng): `CauHinhVaCham`, `DauVaoVaCham`, `KetQuaVaCham`,
`giai_va_cham` (stub trả lưới không đổi), `cap_xuyen_mat_na`, dữ liệu giả `gia_hai_tam` (hai tấm xuyên nhau); 3 test chạy + 1 test
`#[ignore]` “sau giải không còn xuyên” cho người làm thật bật. Thêm `pub mod va_cham;` vào `lib.rs`. Hành vi crate không đổi.

**Công sức ước lượng.** Code ~1 ngày agent (cài `giai_va_cham` + nối nguồn “vc” trong `thu::mot_tu_the`), đo ~0,5 ngày
(`antonia` 2,5 phút, `ngoai_mau_cong` 2 phút, `kiem_da_4_ngoai_mau` 7 phút). Chi phí dựng thêm: mặt nạ ~5–10 nghìn tam giác,
≤ 8 vòng × (dựng BVH + truy điểm gần + 4 lần giữ cạnh) ≈ 10–50 ms/tư thế; phần lớn là đo cổng cho 8 biến thể ⇒ dựng ≈ +5–15 s
(nay ≈ 128–154 s).

**Rủi ro.** (1) Bẹp/lật ở ngồi xổm có thể một phần do LBS sụp chứ không chỉ do xuyên ⇒ có thể chỉ háng 90 đạt. (2) Nội suy: hình
đẩy ở tư thế mẫu nhưng ở góc xen giữa chưa chạm ⇒ phồng sớm; `kiem_giua` sẽ chèn mẫu “giữ nguyên” và có thể triệt tiêu lợi ích.
(3) Đối xứng: lưới nền lệch T/P 2,88 mm ⇒ kết quả T/P khác nhau, cần `doi_xung_hoa` ở tư thế đối xứng. (4) Xuyên sâu (233 cặp) dễ
đẩy nhầm phía ⇒ bước loang; nếu vẫn sai thì phải sang ICM (D). (5) Cổng không-làm-xấu có thể bác vì nếp/cạnh ở mép mặt nạ.

**Tiêu chí nhận.** 4 ô (háng 90° T/P, ngồi xổm đùi T/P) đạt P; 0 ô tệ đi > 5 % ở mọi chỉ số (tại mẫu, `ngoai_mau_cong`,
`kiem_da_4_ngoai_mau`); lệch T/P và |V thân−1| không tăng; ≤ 8 hình/khớp; áp lại tại mẫu ≤ 0,1 mm; dựng thêm ≤ 30 s.

**Câu hỏi cần quyết:** làm thật cách A ngay (đợt 12), hay để tồn mục “da chạm da” và giữ stub? Nếu làm: có chấp nhận chỉ đạt háng 90
(2/4 ô) nếu ngồi xổm còn trượt vì LBS sụp không?

## 6j. Đợt 11 (2026-12-12)

Số lấy từ biên bản người kiểm đầu `DA-2.10.toml` (vòng 6), `DA-5.2.toml` (vòng 4), mục "Vòng 6" và "Khuỷu/vai (đợt 11)" của `xuong-phu/SO_SANH_PHU.md`.

**Điều phối quyết:** giữ `KHUYEN_DUNG` cũ; `GOC_GON` là ứng viên (chưa thay mặc định).

**1. Xương kẽ ngón (`GOC_KE`, mặc định tắt) — KHÔNG ĐẠT.** Interface chứa được trong cấu trúc cũ (ghi "ngon" thêm khoá `ke_b`, tắt thì trùng từng bit). Nhưng thiếu nắm tay vẫn 10
(`KHUYEN_DUNG` 13), Σ lật 226 → 251. Mọi biến thể (số kẽ, số nút, t, trộn quaternion kép) chỉ dời lật giữa phía cái và phía trỏ, tổng không giảm.
Đường nướng chưa hỗ trợ kẽ: người kiểm bắt được `nuong_chuoi` coi kẽ như bản lề đơn, lệch 30° mà không báo. Nay `chuoi::nuong_chuoi_kiem` trả `LoiPhu::Khac` rõ ràng khi gặp ghi kẽ
(test mới `xuong-phu/tests/nuong_ke_chan.rs`; `cargo test -p xuong-phu` qua hết; test cũ của người kiểm `nuong_voi_ghi_ke_lech_im_lang` ghi hành vi `nuong_chuoi` trần, giữ nguyên).
Lưu ý: `nuong_chuoi` trần (không trả Result) vẫn không chặn; phải gọi bản `_kiem`. Chưa làm nướng thật cho kẽ.

**2. Khuỷu/vai.** Nguyên nhân khuỷu = bảng K bản lề bị kẹp trần 0,10. `DE_XUAT_15` (trần bản lề 0,30, mặc định tắt): khuỷu 140° V 0,864 → 0,963 nhưng 2 ô ngồi xổm cẳng chân trượt
(xuyên 31/32 > 30), lồi max 5,42 → 6,66 mm; trong cổng có hình sửa G = F = 48 nên KHÔNG có lợi ròng.
Vai: chỉ chẩn đoán — phụ giúp trái (+0,037), gần như không giúp phải (+0,002), cùng gốc lệch T/P 2,883 mm; vai 150° trượt do lưới nách, không do trọng số.
Đề xuất chưa làm: giải K khớp cầu theo thể tích đoạn chi (thay vì toàn thân).

**3. DA-5.2 vòng 4: KHÔNG ĐẠT.** F/G/H/I đều 48/67 (71,64 %), cần 61; thiếu 13. Nhóm ô trượt còn lại: háng 90° và ngồi xổm đùi T/P (da chạm da), vai 150° T/P và vai 90° P,
nắm tay 10 ô gốc ngón (cộng khuỷu 140° ở F/H, cẳng chân ngồi xổm ở G/I).

**4. Sổ sách.** `da_99_1.md` nay 44 cổng; mô tả DA-4.1/4.2 trong `da.toml` đã sửa; cổng `DA-4.2b` chạy qua trình chạy cổng ĐẠT (`so_o_te_di = 0`) sau khi sửa cách in mỗi `DO` một dòng.

**5. Kết luận đợt.** Ba hướng chỉnh trọng số (kẽ ngón, trần K, số vòng) đã hết dư địa. Còn lại cần cách khác: hình sửa cho lật kẽ ngón,
đích có va chạm (mục 6i, chờ người dùng quyết), đối xứng hoá trọng số vai.

## 6k. Đợt 12 (2026-12-12) – TẠM DỪNG giữa chừng theo lời người dùng ("tạm dừng nhé")

Trạng thái lúc dừng. Chưa ghi biên bản nào của đợt 12; mặc định không đổi (24/67, nắm tay thiếu 13); `vang/da` và tư thế `nam_tay` của cổng CHƯA bị đụng; không xoá file.

**1. Vai – ĐÃ kiểm độc lập (tái hiện đúng từng số), chưa ghi biên bản.** `DE_XUAT_16` = #14 + cờ `k_doan_chi` (giải K khớp cầu theo thể tích đoạn chi), mặc định TẮT.
P 24 → 26/67; vai 90° T V 0,968 → 0,984, P 0,935 → 0,995 (ngưỡng thật của `vai_90` là V ∈ [0,97; 1,03]); lệch T/P 2,883 → 1,574 mm (vẫn trên ngưỡng); 0 ô đang đạt bị trượt; ô háng chỉ đổi V ≤ 0,008.
Cờ đối xứng hoá trọng số không đổi số nào → bỏ; chẩn đoán đợt 11 "trọng số vai không đối xứng" là SAI. Vai 150° vẫn trượt (lưới nách).
Nên thêm: test cờ bật trên Antonia thật, test thể tích đóng kín của nắp quạt (`can/doan.rs`).

**2. Chẩn đoán nắm tay – ĐÃ kiểm độc lập: ĐÚNG.** Tư thế `nam_tay` của cổng tự xuyên ở mức XƯƠNG: capsule cái–trỏ +13,3 → −17,3 mm, cái–giữa −12,7, cái–nhẫn −8,2;
bán kính × 0,7 vẫn −11,4 mm. Gập riêng 4 ngón hoặc riêng ngón cái không xuyên. Ô gốc ngón đếm lật trong R = 70,1 mm (dài xương bàn): 4 ô gốc ngón đếm CÙNG một tập
(`GOC_GON`: hợp = giao = 23/24; Σ theo ô 111/115, lật thực 23/24). Test: `xuong-do-da/tests/nam_tay_cd.rs`, `kiem_nam_tay.rs` (người kiểm).
Lỗi còn: `nam_tay_cd.rs::cac_o` lọc `"proximal"` sai nên dòng hợp/giao in 0 (đã giao sửa trong vòng 2, chưa xác nhận).

**3. Tư thế ứng viên `nam_tay_vat_ly` – vòng 1 kiểm độc lập: CHƯA ĐỦ điều kiện thay vào cổng.** File `xuong-do-da/tests/nam_tay_vat_ly.rs` + `nam_tay_vat_ly/*` (chỉ là test, chỉ in).
Đạt: trông là nắm tay (4 ngón y nguyên, đầu cái trên lưng đốt giữa trỏ/giữa), da cái xuyên da ngón 508/513 cặp → 0, đối xứng gương, lật thực `GOC_GON` 23/24 → 12/14.
Trượt: (a) trục gập/dạng tự định nghĩa khác `xuong-dong/src/gioi_han.rs`; đo theo bảng thì CMC xoắn +36,6 (±30), dạng −43,2 (±40), IP dạng −15,7 (±10);
(b) hở không có biên an toàn (bán kính × 1,15: cái–giữa −2,1 mm); (c) ô đạt 20 → 18/30 vì `thumb.02.L/R` trượt (V 0,981 → 1,624, lồi 1,61 → 9,8 mm).
Vòng 2 (ĐANG DỞ lúc dừng, chưa có số): tìm lại góc theo đúng trục của bảng, hở ≥ 0 với bán kính × 1,15 và phân vị 75 %, phạt biến dạng `thumb.01/02`; không có nghiệm thì nói thẳng, không nới giới hạn.
Đã viết nhưng CHƯA nối `mod`, CHƯA biên dịch: `nam_tay_vat_ly/{goc_bang.rs, ban_kinh.rs, da_phat.rs}`; `capsule.rs` thêm `doan_bk`/`ho_cap_bk` (chưa biên dịch lại). `tim.rs` và `nam_tay_vat_ly.rs` vẫn là bản vòng 1 (trục sai).
Còn lại: viết lại `tim.rs` (giữ chữ ký `Tay::moi/.tim()`, `Goc{p,kha_thi}`, `ung_vien` vì `kiem_nam_tay.rs` dùng), nối `mod` + test assert (tự kiểm 10/30/20, góc trong giới hạn, hở 3 loại bán kính), sửa `nam_tay_cd.rs::cac_o`, chạy một lệnh cargo.

**4. Đích hình sửa có va chạm – có số TÁC GIẢ, CHƯA kiểm độc lập: KHÔNG có lợi.** Code ở `xuong-hinh-sua/src/va_cham.rs` + `va_cham/{tim,gan,chieu,kiem}.rs`, `tests/va_cham_cong.rs`, `tests/va_cham_chan.rs` (chẩn đoán); cờ `CauHinhDich::va_cham` mặc định `None`.
`cargo test -p xuong-hinh-sua` qua (đơn vị 8/8); `va_cham_cong` 2/2 qua (375 s): ô P tắt 28 = bật 28/67; 0 ô tệ đi > 5 % trong và ngoài mẫu; dựng 119,0 → 135,4 s; 4 ô da chạm da KHÔNG đổi
(háng 90° đùi T/P lật 47/49, xuyên 89/80; ngồi xổm đùi T/P lật 103/107, xuyên 233/237). Lý do: háng – bộ giải gỡ cặp "khác mảng" 80 → 10 nhưng thước cổng tệ hơn (xuyên 89 → 186, lật 47 → 69) nên luật "không làm xấu" bác;
phần lớn xuyên là nếp gấp cách nhau < 3 cm lúc nghỉ, luật "khác mảng" không xét; hạ `xa_nghi` thì phân kỳ. Ngồi xổm – xuyên sâu 697 cặp, mọi biến thể đều tăng sau vòng 1, trả lưới không đổi. Hướng tiếp nếu làm: ICM / implicit skinning.
CHƯA chạy: `antonia` cờ tắt (bị dừng giữa chừng; câu "antonia cờ tắt 24 → 28" ở mục 7 `SO_SANH_HINH_SUA.md` lấy số từ `va_cham_cong`, phải sửa sau khi chạy thật), clippy.

**5. Việc nhỏ đã xong:** `nuong_chuoi` trần panic rõ khi gặp ghi kẽ; `DA-4.2b` có trong `02_da.md` và `da.toml`.

**Phép của người dùng (qua điều phối, nguyên văn "okie, accepted, please keep going"):** được đổi tư thế thử nắm tay của cổng sang tư thế đúng vật lý + cập nhật golden `vang/da`;
ngưỡng, vùng đếm 70 mm, cách chấm khác GIỮ NGUYÊN. Trước khi ghi đè `vang/da` vẫn hỏi lại người dùng một câu tại phiên miền Da; golden cũ sao lưu `_cu_<ngày>`, không xoá.

**Bước tiếp khi được gọi lại:** (1) gọi lại agent đích có va chạm lấy kết quả 4 lệnh (test crate, `va_cham_cong` tắt/bật trong + ngoài mẫu, `antonia` cờ tắt 24 → 28/67, clippy);
(2) gọi lại tác giả ứng viên làm xong vòng 2; (3) MỘT lượt kiểm độc lập: phần D va chạm + ứng viên vòng 2, bảng DA-5.2 theo tổ hợp (thêm `DE_XUAT_16`, cờ va chạm, tư thế cũ lẫn mới);
(4) nếu ứng viên qua kiểm: hỏi người dùng, sao lưu golden, thay tư thế vào cổng, chạy lại toàn bộ cổng da; (5) ghi biên bản DA-2.10, DA-4.2, DA-5.2 một lần; hình sửa nắm tay chỉ làm nếu còn ô trượt ở tư thế mới.
Tối đa 2 lệnh cargo cùng lúc (miền Xuất đo tốc độ).

## 7. Câu hỏi chờ người dùng quyết

**Cập nhật đợt 11 (2026-12-12):** vẫn chờ quyết mục 6i (đích có va chạm); thêm: có làm đối xứng hoá trọng số vai và hình sửa cho lật kẽ ngón không (mục 6j). 48/67 vẫn là tốt nhất của DA-5.2.

**Cập nhật đợt 10 (2026-12-12):** chữ kế hoạch DA-4.2 đã đổi (điều phối quyết, mục 6h). *(Đợt 9, nay đã xử lý:)* chờ chủ kế hoạch duyệt bằng chữ việc DA-4.2 "chọn đích theo ô bằng thước cổng" thay cho "đích = CoR" (mục 6g.2);
xoá `ho.rs` và `gian_k.rs` (mục 6g.9).

**Cập nhật DA-99.1 (2026-12-10), hai câu mới chờ người dùng/điều phối:**
- DA-0.3: ĐÃ QUYẾT 2026-12-11, người dùng giữ bản mới (đã sinh lại 2 golden đi bộ; kết quả kiểm ở mục 6f). Nếu Python động tác đổi tiếp thì hai golden này lại lệch.
- DA-1.9: ĐÃ QUYẾT 2026-12-12: lấy lượt nhanh nhất trong 5 lượt, ngưỡng 4 ms giữ nguyên; miền Xuất sẽ đo; chưa đo lại.

**Cập nhật đợt 8 (2026-12-10): các câu sau ĐÃ QUYẾT 2026-12-10:** bật #14 làm mặc định; DA-2.10 ghi tồn; cách đọc DA-1.8 (LBS + xương phụ);
DA-5.2 ghi tồn (mục 6e.1). Còn chờ: xoá `gian_k.rs`, Q9 cho DA-4.1, đối xứng hoá trọng số vai (mục 6e.9).

**Cập nhật đợt 7 (lịch sử):** (g) đã làm (thước lồi v4, mục 6d.1); (i) đã thử, KHÔNG nhận
(mục 6d.4); (j) DA-2.9 đã xong; (h) "có bật #14 làm mặc định không" → đã quyết ở đợt 8.

**Cập nhật đợt 4–5:** hai câu cũ về chọn k và ngưỡng w cắt 3 % đã quyết (mục 6b.2, 6b.3). Còn chờ quyết / chờ điều phối:
- (a) ĐÃ QUYẾT 2026-12-10: DA-1.8 chốt LBS + xương phụ (tác giả loại LBS thuần vì trượt thể tích thân 7,6 %).
- (b) Có đối xứng hoá trọng số vai không (liên quan tồn lệch trái/phải, nay 2,883 mm, và CoR). Còn chờ.
- (c) Ngưỡng P đề xuất: gối 60° / 140°, háng 45°.
- (d) 5/17 tư thế có nền còn "chờ kiểm".
- (e) Thiếu đáp án Python cho thể tích thân, luật ngón, DQS/CoR.
- (f) `02_da.md` ghi `SO_SANH_GAN_DA.md` ở `xuong-da/` nhưng thực tế đặt ở `xuong-do-da/` (vì bộ đo nằm ở đó).
- (g) DA-2.10: ĐÃ QUYẾT 2026-12-10: ghi tồn.
- (h) DA-2.8: ĐÃ QUYẾT 2026-12-10: bật nới vùng trộn trong mặc định #14, nền N v5 đã sinh lại.
- (i) Luật cân cân lặp K: đã thử, KHÔNG nhận (mục 6d.4).
- (j) DA-2.9, DA-5.2: đã xong ở đợt 8.

**Câu cũ (giữ nguyên):**

1. Có tách phần chung của đáp án bộ đo 113 MB ra `do_chung.npz` (còn ~40–60 MB) không?
2. Ngưỡng cổng P cho gối 60°, gối 140°, háng 45° (đang "chưa đặt (DA-3.14)") — đặt bây giờ hay chờ DA-3.14?
3. **ĐÃ QUYẾT (2026-12-10): thêm đáp án f32.** Vấn đề cũ: da/trọng số Rust lệch đáp án f64 tới 1,01e-6 (xoắn) và 2,6e-6 (chuỗi)
   > 1e-6 của `02_da.md` chỉ vì `NhanVat` lưu f32. Đã sinh 21 file `xuong/vang/da/phu_<ca>_f32.npz` (ống, vai, háng, Antonia +
   17 file tư thế Antonia; 22,1 MB) bằng `python xuong/vang_py/sinh_da_phu.py --f32` (`_sinh_da_phu_f32.py`: đỉnh, khung nghỉ,
   độ dài ép f32; tất định — 2 lần chạy trùng bit mọi mảng; file cũ không đổi md5). Test tác giả (xoan, ban_le, chuoi,
   khop_cau, can) so CHÍNH với `_f32` ở ngưỡng gốc, PHỤ với đáp án f64 ở 2e-6 / 5e-6. Kết quả Rust so f32: da xoắn 2,98e-8,
   da chuỗi/bản lề **0**, khung 0, bảng K 0 (hàng φ=180° cũng trùng; còn 1 ô Antonia lật làm tròn 5 số lẻ, thô lệch ≤ 6e-6,
   như bản f64); `cargo test -p xuong-phu`: 67 qua, 0 trượt.


## Đợt 13–14 và đóng miền (2026-12-12/13)

Tóm tắt từ `da_kiem_dot14_cong.md`, `da_nguong_de_xuat.md` (mục 6), `da_nguong_kiem.md`, `da_nen_v6d.md`, `da_nen_v6e.md`, `da_nguong_loi_*.md`, `SO_SANH_PHU.md` (3 mục cuối), `SO_SANH_HINH_SUA.md` (8d, 8e, 9), `SO_SANH_DA.md` (mục 12) và biên bản `DA-2.10/4.2/5.2` (vòng cuối).

**Quyết định người dùng 2026-12-12:** "chấp nhận Da ở mức hiện tại, ghi ba mục là "bỏ" hoặc "đạt có ghi chú", kèm danh sách từng ô trượt và lý do". Ba mục DA-2.10, DA-4.2, DA-5.2 được ghi là BỎ (`ket_luan` vẫn giữ đúng số đo, không ghi "đạt").

### 1. Bảng cổng hiện tại (ngưỡng mức A + thước hiện tại, LBS, k = 6, Antonia)
P cũ→mới /67 · nắm tay P /30 · N /67:
| cấu hình | P | nắm tay | N |
|---|---|---|---|
| A mặc định | 32→32 | 2 | 67 |
| B = A + GOC_GON | 48→48 | 18 | 37 |
| C = B + DE_XUAT_CAI | 49→50 | 20 | 39 |
| D = A + DE_XUAT_CO | 33→33 | 2 | 65 |
| E = B + CO | 49→49 | 18 | 35 |
| F = GOC_GON + CAI + CO (tốt nhất, không hình sửa) | 50→51 (76,1 %) | 20 | 37 |
Có hình sửa: A+hs 33/67 · 2/30; GOC_GON+hs 49 · 18 (cũng 49 · 18 trên DE_XUAT_19). Bật `nep` trên bảng mức A: CHƯA đo (~5 phút/tổ hợp). Toàn cục P luôn trượt `lech_trai_phai_mm` (2,609 mm); toàn cục N đạt. Mặc định app giữ nguyên `them_mac_dinh` (ngón/CO/hình sửa TẮT).

### 2. Ngưỡng mức A đã áp, phần đã bác
- **Áp:** A3–A7, đúng 22 ô / 32 giá trị đổi (khuỷu 120/140, gối 120, vai 90/150, nắm tay: lật gốc .01 ≤ 4, thumb.01 lật ≤ 1, thumb.02 V ≤ 1,25 và lồi ≤ 4). Người kiểm xác nhận đủ: mọi trường khác trùng `BangP::Cu`; mặc định cổng = `Moi`. Phá thử độc lập: khuỷu 140/vai 90/vai 150/gối 120 từ lọt (0/12) thành bắt 12/12.
- **Bác:** B (đếm ngoài "dải nếp" — vùng mù: lật 80 tam giác hoặc mảng xuyên 5 tam giác sâu 20 mm vẫn lọt; "+3 ô" chỉ do tham số w = 0,05), A1 (bẹp ngồi xổm ≤ 165 — không đổi ô nào, 165 ≈ bẹp của chính `nep`), A2 (vai 150 bẹp ≤ 45 — lỏng gấp đôi mốc A18), DQS (không vào cổng/GLB; chỉ gỡ V gốc giữa/út, 0/8 ô gốc).
- Mốc đã biết: "không mốc nào vượt app nên ngưỡng quá cao" không đứng vững (người kiểm); ngưỡng P không có nguồn đo thật; thumb.02 với ngưỡng cũ là bất khả theo thước.

### 3. Thước đã đổi
- **Vai 150°:** đo theo TÂM CHA (đã chốt trước; hai ô vai_150 lồi/lõm).
- **Gốc nhẫn (nắm tay):** thước vùng kề 0,5 — loại đỉnh có ≥ 0,5 trọng số trên chuỗi anh em kề (`cong/vung_ke.rs`, `O_VUNG_KE`); chỉ đổi lồi, 65 ô còn lại trùng từng bit (nền v6d).
- **Gốc trỏ:** thử ngưỡng kề 0,1 (nền v6e) rồi RÚT LẠI. Lý do: loại 43 % đỉnh / 34 % diện tích ô (đúng da kẽ cái–trỏ); số đo thay `loi_ke_mm` gần như không bắt gì (0/270 ở 3 mm); lợi 0 ô P. Đã gỡ `loi_ke_mm`/`NEN_LOI_KE_V6`/`dat_ke`; nền v6 trùng từng byte bản `_v6e`; `bao_cao.rs` chỉ khác `_truoc_v6f` ở các dòng `loi_ke_mm`. Cơ chế ngưỡng riêng theo ô giữ lại.

### 4. Ứng viên đang TẮT (mặc định tắt trùng bit) và lý do
- `DE_XUAT_CO` (cổ ngửa): ĐẠT, nhưng chưa bật. V neck ngửa 0,9602→0,9995; P +1; 0/66 ô-tư thế tệ hơn ngoài mẫu. Điều kiện bật: cần nền N riêng cho 2 chỉ số lồi neck (`co_ngua_40` 3,62 mm, `co_xoay_40` 0,14–0,3 mm); N 67→65 nếu chưa có.
- `DE_XUAT_20` (bẹp đùi ngồi xổm): KHÔNG ĐẠT — bẹp ~99–100 là cận dưới giữ bán kính; hạ bẹp phải đổi lấy lõm nếp ~4 cm, N 67→63.
- `DE_XUAT_GOC` (thang gốc 4 ngón): không thêm ô nào; V giữa/nhẫn/út dừng ở 0,84–0,89.
- `DE_XUAT_CAI` (ngón cái): thêm 1–2 ô, nhưng chỉ khớp một tư thế nắm tay; giữ như công cụ (có trong cấu hình C/F).
- `GOC_KE2`, hình sửa `nep` (háng 90° đạt ô nhưng lún bụng tới 35 mm, mục 8d–8e; dừng hướng bụng), hình sửa `ke` (da kẽ cái–trỏ, mục 9: lồi trỏ 12,7→2,0 nhưng lật 13/17, V cái 1,83, KHÔNG ĐẠT; cờ tắt), `vc`: đều tắt.

### 5. 16 ô còn trượt của cấu hình F (mức P) và phân loại
- **Lỗi thật của app, có hướng sửa nhưng ngoài luật hiện hành (6 ô):** háng 90 đùi T/P (lật 47/49 > 20, xuyên 91/83 > 30, bẹp 97/102 > 60 — `nep` gỡ ô được nhưng lún bụng 35 mm); vai 150 cánh tay T/P (bẹp 63/53 > 37; cạnh min 0,297/0,307 < 0,43; T thêm cạnh max 4,19 > 3).
- **Mâu thuẫn giữa các chỉ số — bất khả bằng xương phụ LBS (2 ô):** ngồi xổm đùi T/P (lật 105/108, xuyên 227/231, bẹp 129/134; bẹp ≥ ~100 khi giữ bán kính, xuống < 60 phải phồng).
- **Da kẽ cái–trỏ / thước nắm tay (8 ô):** f_index.01 T/P (lật 5/9 > 4, lồi 12,57 > 2 (thước cũ sau khi rút gốc trỏ; da kẽ cái–trỏ)), f_middle.01, f_ring.01, f_pinky.01 (V 0,85–0,91 < 0,93, lật 5/9; pinky lồi 2,92); thumb.02 T/P (lồi 7,66 > 4; da kẽ phải giãn khi dạng 39°, ngưỡng gần như bất khả theo thước).
Không ô nào được CHỨNG MINH là "ngưỡng sai làm trượt oan" ngoài thumb.01 P (đã nới lật ≤ 1). Đường tăng /67 là sửa app (hình sửa háng, bẹp vai, thể tích ngón), không phải đổi ngưỡng.

### 6. Hướng mở (không làm trong đợt này)
- Ngưỡng lồi/lõm mức P cho háng 90/ngồi xổm/vai 150 ("lớp (i)": đề xuất hang_90 1,0/−6,5; ngoi_xom 1,0/−8,5; vai_150 6,5/−6,5) — người kiểm: áp được, rẻ, nhưng tác dụng bằng 0 hiện nay vì ô đã trượt chỉ số khác; mù < 5 mm, mảng nhỏ, trượt cầu.
- Số đo lệch pháp tuyến phía thân (lớp (ii)) — người kiểm: phải làm BẤT ĐỐI XỨNG (lún ≥ −2,5 mm, phồng ≤ 6–8 mm) vì |d| ≤ 1,5 đối xứng trượt oan `DE_XUAT_19` và `DE_XUAT_CO`; cần quy trình chụp lại nền.
- Độ gồ Laplace ở kẽ cái–trỏ (người kiểm: bắt 265/270 ở 3 mm; chưa kiểm giả dương).
- Đo xuyên theo độ sâu (B6) và đổi ngưỡng đếm sang % vùng (B3, cần trước khi dùng nhân vật khác; A18 lệch tới ×2,5 số tam giác).
- Nền N riêng cho `DE_XUAT_CO` để bật được.

### 7. Việc đã dọn / còn dở
- Test: `kiem_nam_tay` biên dịch lại; `kiem_lat_mot_o` 2 test `#[ignore]` (luật A đã thay bằng luật D); `kiem_dem_mot_o::f_o_doi_trang_thai` và `kiem_doi_cong3::pham_vi` cập nhật theo luật mới (người kiểm siết lại test mà tác giả lỡ nới, không nới). `kiem_dot14` xanh (k1, k2a, k2c, k2d, k7_bang); `xuong-phu --release` xanh.
- **DA-1.9 ĐẠT sau kiểm độc lập (2026-12-14):** biên bản `DA-1.9.toml` vòng 4 `dat`, đã gỡ dòng bỏ. Bên đo 1: 5/5 lượt p90 2,96–3,34 ms; người kiểm độc lập: 5/5 lượt p90 3,01–3,22 ms (≤ 4 ms, lề ≥ 0,78 ms), nền 1–5 %, 0 cargo lạ; trùng bit qua; 36k rơi về 1 luồng không chậm hơn. Cổng NHẠY TẢI: có cargo lạ chen thì rớt 4,5–6,2 ms; vòng 3 (nền 10–38 %) không ổn định.
- **Ba cổng DA-3.12/3.13/5.1:** chạy lại đúng lệnh cổng đều ĐẠT; số "trượt" cũ do đo trùng lúc mã đang sửa dở (xem `da_ba_cong.md`; lỗi 0xC0000374 ở DA-3.13 chưa tái hiện, đang loại trừ).
- Danh sách file đề xuất xoá: `da_de_xuat_xoa.md` (chưa xoá gì).

## Hai cổng DA-0.2 và DA-2.9 (2026-12-14)

**DA-0.2 đạt lại.** Cổng trượt 3/3 lần với 61 lỗi `_mo_ta khác` (0 mảng khác bit) vì `vang_py/_sinh_da_phu_tu_the.py` bị sửa 2026-12-12 19:29 (7 690 → 13 851 byte; đợt 13 thêm cờ `nam_tay_moi`, `vai_150_moi`, mặc định tắt) và `sinh_da_phu.py` 8 226 → 9 577 byte, nên mã băm nguồn ghi trong golden cũ. Cách sửa: chỉ cập nhật mã băm nguồn, thay 61 golden `lbs_*`/`phu_*` bằng bản sinh lại; bản cũ ở `vang/da/_truoc_mo_ta_2026-12-14/`. Người kiểm độc lập: 1 203/1 203 mảng trùng bit, `_mo_ta` chỉ khác `tep_nguon` và `ngay`, cổng chạy 3/3 lần mã thoát 0, dòng cuối OK. Biên bản `DA-0.2.toml` vòng 2 = dat.

**DA-2.9 trượt.** Cổng mã thoát 101; test trượt `do_antonia_ba_dang` (tim_he_so.rs:134): N 57/67, đòi 67/67. Số ô N đạt /67 của #14 trên Antonia:

| Điều kiện | N /67 |
|---|---|
| nền v5 + tư thế cũ + thước cũ (lúc chốt 12-10) | 67 |
| mặc định hiện tại: nền v6 + tư thế mới + thước mới | 57 |
| nền v5 + tư thế mới + thước mới | 51 |
| nền v6 + tư thế cũ + thước cũ | 45 |

10 ô trượt ở mặc định hiện tại: khuyu_120 trái/phải LowerArm (v_min, lom); khuyu_140 trái/phải LowerArm (v_min, bep05, lom); goi_120 trái/phải LowerLeg (v_min); vai_90 trái/phải UpperArm (v_min); vai_150 trái UpperArm (v_min), phải UpperArm (v_min, bep05). Nguyên nhân (suy từ số đo và ngày sửa file): ngày 12-12 đổi tư thế chuẩn, thước lồi và nền mặc định, test không được cập nhật theo. Quyết định của điều phối 2026-12-14: đo theo mặc định đang chạy, giữ nguyên test và ngưỡng 67, không mở hướng sửa da cho 10 ô. Test đo: `kiem_da_2_9_nen.rs`, `kiem_da_2_9_doc_lap.rs`. Biên bản `DA-2.9.toml` vòng 3 = truot. DA-2.9 ghi "bỏ" theo lời người dùng 2026-12-14 (điều phối hỏi, người dùng trả lời nguyên văn: "okie, accepted, please keep going"); kết luận đo vẫn là trượt 57/67.

## Sinh lại đáp án đi bộ do tay 9° (2026-12-14)

**Lý do.** Góc dang tay đi bộ `TAY_NGOAI` đổi 8° -> 9° trong `bo_xuong/_dong_di.py` (người dùng đồng ý 2026-12-14 qua điều phối: "okie, accepted, please keep going"). Sinh lại và chép đè 4 file trong `xuong/vang/da/`: `do_khuyu_dibo_f15.npz`, `do_khuyu_dibo_f31.npz`, `do_tong.json`, `do_da_goc_2026-12-11.json`. Bản cũ nằm ở `xuong/vang/da/_truoc_tay_9do_2026-12-14/` (4 file). 17 file `do_*.npz` khác không bị chép.

**Bằng chứng chỉ đổi do góc tay** (người kiểm độc lập tự đo). `_dong_di.py` khác bản cũ đúng hằng số 8.0 -> 9.0 và một dòng chú thích. Xương đổi là đúng tập hậu duệ `upper_arm` hai bên (bộ tắt 38/54, bộ bật 98/174); đầu, cột sống, chân, vai-đòn trùng bit; upper_arm.L/.R xoay 1,0000°. Đỉnh đổi 9 011 (tắt) / 9 009 (bật) trên 36 030, tất cả có trọng số xương tay > 0, đỉnh không dính xương tay trùng bit, dời lớn nhất 0,01126 m. Tập tam giác nhóm khuỷu (hộp ±12 cm) phụ thuộc tư thế nên một số mảng đổi kích thước (944 -> 947...), giao nhau 99,6-100%. Sinh lại vào thư mục tạm: 19/19 npz trùng bit. Diff json: bảng gốc 92 giá trị đổi (89 đi bộ + 3 mô tả), `do_tong.json` 241 (236 đi bộ + 3 `di_bo` nhiễu 1e-13 + 2 thời gian); ngoài đi bộ và mô tả: 0.

**Sáu ô chính, cũ (8°) -> mới (9°)** (đọc từ `ra.*` của npz, `do_tong.json` và bảng gốc; ba nơi khớp nhau):

| Ô | Cũ (8°) | Mới (9°) |
|---|---|---|
| f15 `lech_bat_tat_mm` | 6,940472 | 6,878915 |
| f15 `lech_trai_phai_mm_tat` | 291,474709 | 291,232991 |
| f15 `lech_trai_phai_mm_bat` | 291,474709 | 291,232991 |
| f31 `lech_bat_tat_mm` | 10,437726 | 10,453713 |
| f31 `lech_trai_phai_mm_tat` | 268,041904 | 267,919948 |
| f31 `lech_trai_phai_mm_bat` | 268,041904 | 267,919952 |

**Cổng.** Trước khi chép đè bảng gốc: DA-0.3b mã 8, `dong_tac_doi` 124/130 (đúng 6 ô trên lệch, vì bảng còn 8°). Sau: DA-0.3 mã 0 (19 trùng bit); DA-0.3b mã 0 (486/486, 485/485, 130/130, thiếu/thừa 0). Biên bản `DA-0.3b.toml` vòng 3 = dat.

**Ghi chú bản ghép `do_tong.json`.** `tu_the`, `di_bo`, `thoi_gian_s`, `md5_ra` (hai tư thế đi bộ) lấy từ lần sinh mới; `so_sanh` (906 ô) và `tong_nhom` giữ bản cũ vì code hiện tại không tái tạo được. Hai khoá này là ảnh chụp so với SOI_DA cũ và ô đi bộ trong đó mang giá trị 8°, không khớp `tu_the` (9°). Không có cổng, test hay script nào đọc chúng.

**Test thời gian `thoi_gian_toan_than_antonia`** (số tác giả đo, người kiểm không đo lại): ngưỡng 50 ms; một lần trượt 312,2 ms; ba lần đo lại mỗi tư thế 18,3-19,4 ms với CPU nền 14-22%, 4 tiến trình cargo khác đang chạy. Người kiểm chạy `kiem_da_3_dot2` một lần: 42 qua.
