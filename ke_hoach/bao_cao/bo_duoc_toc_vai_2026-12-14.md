# Danh sách "bỏ được" — miền Tóc–quần áo (xuong-vai, xuong-toc, xuong-pbd, xuong-va-cham, xuong-phu)

Ngày: 2026-12-14. Chỉ đọc: không sửa, không xoá file khác, không chạy cargo, không tải mạng.
Phạm vi quét: `xuong/crates/<5 crate>/{src,tests,examples,benches}` (bỏ `target/`) và `xuong/kiem/cong/*.toml`.

Phương pháp:
- Đếm định danh (token) của mọi `pub fn/struct/enum/const/type/trait` trong `src/` trên toàn `xuong/crates` (trừ `target`), tách theo vị trí xuất hiện: trong file định nghĩa, `src/` khác, `tests/`, crate khác.
- Đọc `lib.rs` và các `mod`/`#[path]` để kiểm file chết.
- Đối chiếu test với các lệnh cổng `cargo test ... --test X` trong `kiem/cong/vai.toml`, `toc.toml`, `da.toml` (chỉ `da.toml` có `xuong-phu`; đã đếm: 10 lần nhắc, không file cổng nào khác).
- Số dòng của mục "hàm/struct" là ước lượng theo đếm ngoặc `{}`; số dòng file là đếm thật.
- Giới hạn: đếm token tính cả comment và chuỗi, nên tên chung (`moi`, `bat`, `tron`, `mo`...) luôn ra "DUNG" dù không ai gọi. Kết luận chỉ đáng tin với tên đặc thù.

## 1. File chết (không khai báo `mod`)

Kết quả: **không có file `.rs` nào trong `src/` của 5 crate thiếu khai báo `mod`** (đã kiểm tất cả file, kể cả `#[path]`).

| Ứng viên ban đầu | Kết quả | Bằng chứng |
|---|---|---|
| `xuong-vai/src/ke_tam.rs` | KHÔNG chết | `pub mod ke_tam;` (lib.rs:36); được `bam_mat_chon`, `bam_mat_than`, `ghim_than`, `vay_lo_xo`, `lam_deu`, `day_nhanh`... dùng |
| `xuong-vai/src/mat_tam.rs` | KHÔNG chết | `pub mod mat_tam;` (lib.rs:45); `o_than*.rs`, `day_ao.rs`, `gian_vuot.rs`, `than_khung.rs` dùng `MatTam` |
| `xuong-vai/src/vua_dang_cu.rs` | KHÔNG chết | `pub mod vua_dang_cu;` (lib.rs:64); `vua_dang.rs:31-32` dùng `mot_luot`, `co_no_cu` |
| `xuong-phu/src/ngon/ho.rs` | KHÔNG chết | `mod ho;` (ngon.rs:45); `ngon.rs:158` gọi `ho::them_phan_ho` |
| `xuong-phu/src/ngon/gian_k.rs` | KHÔNG chết | `pub mod gian_k;` (ngon.rs:41); `ngon/thu.rs:20` gọi `gioi_han_k` |
| `xuong-pbd/tests/tam_chan_doan.rs` | Không phải mod | Là test target của Cargo (tự nhận). Không nằm trong cổng nào (xem mục 5) |

Phát hiện mới: **`xuong-vai/src/khau_vo.rs`** (62 dòng) được khai báo qua `#[path]` trong `vai_rong.rs:13-14`, nhưng hàm `khau_vo(` **không có chỗ gọi nào** trong `crates/xuong-vai` (grep `khau_vo\(` chỉ ra định nghĩa). Các chỗ còn lại chỉ là comment (`vo_theo.rs:3`, `vai_rong.rs:61` ghi "CHƯA NỐI", "Đã thử và bỏ"). Đây là code chết thật.

## 2. Hàm/struct `pub` không ai dùng ngoài file của nó

Mục đã lọc theo đếm token. Bảng dưới là các mục **đã kiểm tay 0 tham chiếu** ngoài định nghĩa (kể cả `kiem/cong`):

| Đường dẫn · hàm | Số dòng (ước lượng) | Bằng chứng | Rủi ro nếu bỏ |
|---|---|---|---|
| `xuong-vai/src/cau_phong_dui.rs` · `them_cau_phong` | 26 | đếm token: 0 nơi khác (crates, kiem/cong) | thấp |
| `xuong-vai/src/vo_bam_than.rs` · `bam_vo_than` | 52 | 0 nơi khác; file còn lại vẫn cần kiểm riêng | thấp |
| `xuong-vai/src/vua_dang_mat.rs` · `nang_mat` | 35 | 0 nơi khác | thấp |
| `xuong-vai/src/phan_loai_manh.rs` · `theo_hinh` | 3 | 0 nơi khác | thấp |
| `xuong-vai/src/khau_vo.rs` · `khau_vo` (cả file) | 62 | 0 lời gọi, chỉ comment | thấp (xem mục 1) |
| `xuong-va-cham/src/luoi_bam.rs` · `tim_gan` | 32 | 0 nơi khác (crates, kiem/cong) | thấp |
| `xuong-toc/src/mo_phong.rs` · `va_cham_the_gioi` | 3 | 0 nơi khác | thấp |
| `xuong-pbd/src/trac_dia_mat.rs` · `neo_tu_kc` | 6 | 0 nơi khác | thấp |

Tổng mục này: **219 dòng** (vai 178 gồm khau_vo; toc 3; pbd 6; va-cham 32).

Nhóm "chỉ test gọi" (`CHI_TEST`), cần bỏ cùng test, không bỏ riêng: vai 72 mục (~957 dòng ước lượng), toc 21 (~221), pbd 20 (~135), va-cham 7 (~50), phu 53 (~482). Ví dụ đáng chú ý: `xuong-vai/src/vua_dang_chon.rs` · `chon_lien_tuc` (77 dòng, chỉ test); `vay_lo_xo.rs` · `thu_vay_thanh_lo_xo` (63 dòng); `anh_da_lo.rs` · `do_da_lo_huong` (45); `mat_na_an.rs` · `thu_mat_na_an_nhin` (45); `do_rong.rs` · `chay_di_bo` (43); `proxy.rs` · `thu_dung_proxy` (31); `nap_kho.rs` · `doc_ket_qua_dem` (30). Hàm tên `thu_*` là hàm thử nghiệm, chỉ phục vụ test.

Nhóm "chỉ dùng nội bộ file" (`CHI_NOI_BO`): vai 121 mục (~405 dòng), toc 22 (~163), pbd 5 (~21), va-cham 4 (~49), phu 17 (~151). Không cần xoá: chỉ cần bỏ `pub` hoặc để riêng tư. Không tính vào tổng "bỏ được".

## 3. `#[allow(dead_code)]`

**Không có cái nào** trong `xuong-vai/src` (grep trả 0). Ghi chú "~12" trong yêu cầu không khớp với mã hiện tại.

## 4. Cờ/nhánh thử nghiệm đang TẮT mặc định (xuong-vai)

Mỗi cờ đã kiểm: mặc định, nơi bật, test nào bật, và cổng nào chạy test đó.

| Cờ · file | Mặc định | Ai bật trong test | Test đó có trong cổng? | Dòng chỉ phục vụ nhánh | Rủi ro nếu bỏ |
|---|---|---|---|---|---|
| `ThamSoGioiHan.bat` · `om_gioi_han.rs` | `false` | `tests/vua_goc.rs:95`, `tests/kiem_anh.rs:200` | KHÔNG (cả hai không có trong vai.toml) | 186 (cả file; `bam_om.rs` vẫn dựng `GioiHanOm` dù tắt) | vừa: `chung_that/om.rs` và 2 test dùng kiểu `ThamSoGioiHan` |
| `ThamSoVua.tiep_tuyen` · `vua_dang_tt.rs` | `false` | Không test nào đặt `true` (chỉ `tests/vua_mau.rs:103` in ra) | không ai bật | 206 (cả file) + ~12 dòng trong `vua_dang.rs:164-173` | thấp |
| `ThamSoBamMat.poisson` / `ThamSoChon.bat` · `bam_poisson.rs`, `chon_om.rs` | `false` | Không test nào đặt `true`. `tests/bam_mat.rs:134` gọi trực tiếp `BamPoisson::moi` (bam_mat không có trong cổng) | không | 196 (`bam_poisson`) + ~28 (`kep_truot`, `chon_p`, `diem_vuot`) của `chon_om.rs`; `ThamSoChon` còn là field nên giữ struct | vừa: có test gọi trực tiếp |
| `ThamSoBamMat.day_tron` · `bam_mat_day.rs` | `false` | Không test nào đặt `true`. `tests/bam_mat.rs:144` gọi trực tiếp `day_tron` | không | ~45 (`day_tron`) + `MU_DAY_TRON`; `LoangDay` là đường mặc định, giữ | vừa |
| `KHUNG_DINH` (const) · `khung_dinh_proxy.rs` | `false` | Không ai (0 test trong file; `khung_dinh(mp, true)` không được gọi trong test) | không | 149 (cả file) + 6 (`khung_dinh` trong `day_dep.rs`) | thấp |
| `TRON` (const) · `day_dep_tron.rs` | `false` | `tests/rong_giai_doan.rs:136` (có 1 `#[ignore]`, không cổng) | không | 73 (cả file) | vừa |

Không bỏ: `TRUOT = true` (mặc định bật), nên `day_dep_gioi.rs` (105 dòng) vẫn dùng. `giai_lap.rs` (300 dòng) dùng chung với đường mặc định (`LapLuoi`), chỉ `giai_man` (15 dòng) là nội bộ.

Lưu ý: các cờ này có ghi chú lý do đo đạc trong code (ví dụ `om_gioi_han.rs` ghi "MẶC ĐỊNH TẮT (2026-12-13)" kèm số đo). Quy ước dự án yêu cầu đọc file `SO_SANH_*.md`/`doi_mac_dinh.md` trước khi bỏ; bỏ nhánh là mất khả năng bật lại để đo.

Tổng nhóm 4 (ước lượng): file cả — 186 + 206 + 196 + 149 + 73 = **810 dòng**; phần hàm trong file còn lại — 28 + 45 + 6 = **79 dòng**; dòng gọi/field ở `bam_om.rs`, `vua_dang.rs`, `day_dep.rs`, `bam_mat.rs` — **~40 dòng** (ước lượng). Tổng ~**930 dòng**.

## 5. Test không nằm trong lệnh cổng nào

Đối chiếu `vai.toml`, `toc.toml`, `da.toml` (phần `xuong-phu`). Số dòng là số dòng file.

**xuong-vai — 29 file, 4171 dòng, 43 `#[ignore]`** (không có trong cổng nào):
bam_mat(167), chan_doan(244), chan_doan_bam(181), chan_doan_proxy_rong(167), chan_doan_rong(292), chan_doan_vua(143), chong_than(108), cung_theo(150), dau_cuoi(90), do_thoi_gian(247), gian_vuot(78), kiem_anh(265), kiem_dau_vao(49), mat_na_cd(294), mat_na_cd_phu(117), mat_na_ngoai(64), mat_na_nhom(267), mat_na_px(72), proxy_cung(132), rong_giai_doan(192), so_bit(63), toan_kho(51), trong_so_sach(64), vo_theo(69), vua_canh(237), vua_goc(121), vua_goc_chi(68), vua_mau(118), vua_soi(61).

Chú ý: `mat_na_px.rs` **không có `#[test]` nào** (chỉ có hàm `ve`, `thung_tap`), nên chạy `cargo test` cũng không kiểm gì.

**xuong-pbd — 2 file, 114 dòng, 2 `#[ignore]`:** `tam_chan_doan.rs` (24, bản nháp chẩn đoán; `vai.toml` ghi rõ "không đưa vào cổng") và `trac_dia_mat.rs` (90).

**xuong-phu — 18 file, 1820 dòng** (da.toml chỉ gate 14 file khác): co_ngua(76), de_xuat_20(104), ghi_chu(81), khuyu_18(77), khuyu_vai_15(48), kiem_da_2_dot3(164), kiem_da_2_dot6(157), kiem_gioi_han(49), kiem_ke(94), ngon(154), ngon_cai(106), ngon_goc(122), ngon_ke(173), ngon_ke2(135), nuong_ke_chan(37), uc_don_19(97), vai_16(86), vai_17(60).

**xuong-toc, xuong-va-cham:** mọi file test đều có trong cổng.

**Test trong `src/` không cổng nào chạy:** 15 `#[test]` nằm trong `src/` của xuong-vai (giai_lap 4, kiem_dau_vao 3, lech_cung 3, lop_hinh 2, om_gioi_han 2, chon_om 1). Các cổng đều dùng `--test X`, không có `--lib`, nên không chạy các test này.

Tổng chẩn đoán không cổng: vai 4171 + pbd 114 + phu 1820 = **6105 dòng** (49 file). Đây là danh sách "không ai chạy", không phải "bỏ được ngay": nhiều file là chẩn đoán có ý đồ. Chỉ `tam_chan_doan.rs` (24 dòng) được chính cổng ghi là nháp.

Trùng lặp: không có file nào trùng nội dung (md5 khớp 0 cặp). Có 20 cặp **tên hàm test** giống nhau trong cùng crate (ví dụ `lap_lai_tung_bit` ở 4 file xuong-vai; `mac_dinh_tat_trung_tung_bit` ở 6 file xuong-phu). Chỉ là trùng tên, nội dung chưa so sánh.

## 6. File sao lưu/nháp

**Không có** file `.bak`, `.truoc_*`, `.orig`, `_cu`, `_tam`, `_bo` nào trong 5 crate (trừ `target`). Các tên khớp mẫu đều là tên module hợp lệ: `ke_tam.rs`, `mat_tam.rs`, `vua_dang_cu.rs`, `di_bo_gia.rs`, `lech_cung.rs`, `dau_cuoi.rs`, `ba_bo.rs`, `proxy_cung.rs`. Các file `.bak` có trong `xuong/kiem/cong/` nằm ngoài phạm vi.

## Tổng kết dòng "bỏ được" (chỉ tính nhóm chắc)

| Nhóm | Dòng (ước lượng) | Ghi chú |
|---|---|---|
| A. Chết thật (mục 2 bảng + khau_vo) | 219 | rủi ro thấp; cần kiểm lại trước khi xoá |
| B. Cờ/nhánh tắt mặc định (mục 4) | ~930 | rủi ro vừa; cần đọc hồ sơ thí nghiệm trước |
| C. Chỉ test gọi (bỏ cùng test) | ~1845 | cần duyệt tay từng hàm |
| D. Test không cổng (mục 5) | 6105 | chỉ `tam_chan_doan.rs` (24) chắc chắn là nháp |
| **Tổng nhóm A + B** (chắc nhất) | **~1148** | |
| Tổng A+B+C | ~2993 | |

Ngoài tổng: nhóm `CHI_NOI_BO` (~789 dòng) chỉ cần bỏ `pub`, không xoá.

## Chưa chắc (chưa kiểm đủ)

- Comment-only: đếm token tính cả comment, nên các mục "DUNG" có thể chỉ được nhắc trong doc (như `khau_vo`). Chưa lọc hết.
- Tên chung (`moi`, `bat`, `tron`, `mo`, `ThamSoX::default`...) không đánh giá được bằng đếm token; danh sách mục 2 chỉ gồm tên đặc thù đã kiểm tay.
- Số dòng hàm là ước lượng theo đếm ngoặc, chưa phải số dòng thật.
- Không chạy cargo nên chưa biết cổng hiện có qua hay không, và chưa biết test ignore có còn chạy được không.
- Không kiểm `mat_na_px.rs` có bị file nào khác dùng qua đường khác hay không.
- Không so sánh nội dung các cặp test trùng tên; chỉ kết luận về md5 (không có).
- `mat.toml`, `dong.toml`, `kiem.toml`, `xem.toml` không đối chiếu với test; đã kiểm bằng grep là chỉ `da.toml` nhắc `xuong-phu`.
- Các tác dụng ngoài Rust (script Python, `xuong/_thu`, `ke_hoach/`) không kiểm.
- Không kiểm các mục `CHI_TEST` (mục 2) từng hàm có đáng giữ như công cụ thí nghiệm không.
