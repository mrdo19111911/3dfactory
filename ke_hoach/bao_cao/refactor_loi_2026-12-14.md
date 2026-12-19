# Refactor miền Lõi–nguồn (2026-12-14)

Chỉ đổi cấu trúc. Sao lưu: `ke_hoach/bao_cao/refactor_sao_luu_2026-12-14/loi/` (cây `crates/...` + baseline/sau_*.txt).

## Hàm dùng chung mới
`xuong_vang::goc_du_an() -> PathBuf` — file `xuong/crates/xuong-vang/src/goc.rs` (37 dòng, có 1 test
`goc::thu::goc_du_an_uu_tien_sp4_goc_roi_manifest`). Ưu tiên: `SP4_GOC` (`var_os`, không kiểm rỗng), nếu không có
thì `CARGO_MANIFEST_DIR/../../..`. Chỉ dùng trong test/công cụ (dev-dependency). `lib.rs` thêm `pub mod goc;` + `pub use goc::goc_du_an;`.

## File đổi (trước → sau, số dòng)
| File | Trước | Sau |
|---|---|---|
| xuong-vang/src/lib.rs | 32 | 34 (2 dòng khai báo) |
| xuong-vang/src/goc.rs (MỚI) | - | 37 |
| xuong-nguon/src/thanh_vang.rs | 89 | 89 (wrapper `pub(crate) goc_du_an` gọi hàm mới; bỏ import `Path`) |
| xuong-nguon/src/doc_mat_vang.rs | 159 | 152 (bỏ wrapper, gọi thẳng hàm mới; đổi CRLF → LF) |
| xuong-nguon/src/doc_ncm_thu.rs | 154 | 150 (bỏ wrapper, gọi thẳng hàm mới; đổi CRLF → LF) |
| xuong-nguon/src/tham_so_thu.rs | 119 | 115 (bỏ wrapper, gọi thẳng hàm mới) |
| xuong-nguon/tests/do_thoi_gian.rs | 162 | 158 (bỏ wrapper và import `Path`) |
Cả 5 bản cũ đã đọc: giống hệt nhau. Trạng thái cuối: chỉ `thanh_vang.rs` còn wrapper `pub(crate) goc_du_an` 3 dòng (89 dòng); 4 file còn lại đã bỏ wrapper. Ghi chú: `doc_mat_vang.rs` và `doc_ncm_thu.rs` đổi CRLF → LF, cần bỏ CR khi diff. Không sửa Cargo.toml (xuong-vang đã là dev-dep của xuong-nguon; mọi nơi đổi đều là test).
File ≤ 300 dòng, hàm ≤ 100 dòng.

## Cổng trước / sau
| | Trước | Sau |
|---|---|---|
| `cong --mien loi` | 21 ĐẠT, 1 TRƯỢT (LOI-3.3) | 22 ĐẠT |
| `cong --mien nguon` | 21 ĐẠT, 1 TRƯỢT (NGUON-6.1) trong lần chạy đầu; lần chạy lại cuối baseline: 22 ĐẠT | 22 ĐẠT |
| test xuong-nguon (BAT_BUOC=1) | 94 passed, 0 failed, 4 ignored (+1 ignored doc-test) | y hệt |
| test xuong-vang | (lib: 0 test) | lib 1 passed (test mới), phần còn lại đạt |
| test xuong-npz | - | đạt |
| clippy -p xuong-vang -p xuong-nguon --all-targets -D warnings | - | sạch |
Lưu ý baseline: LOI-3.3 và NGUON-6.1 trượt lúc baseline khi nhiều miền khác chạy cargo/cổng cùng lúc (tranh khoá, máy bận);
có hai chuỗi lệnh baseline chạy chồng nhau (tôi chạy nhầm hai lần) nên `baseline_truoc_nguon.txt` là bản trộn (dòng Tổng 22 ĐẠT nhưng dòng cuối còn sót NGUON-6.1 TRƯỢT của lần trước). Số "21 ĐẠT" nguồn lấy từ đầu ra theo dõi lần chạy đầu. Sau sửa cả hai miền 22/22; không cổng nào xấu đi. Không chạy lại baseline sạch cho LOI-3.3 (nghi do tải máy, chưa xác minh). Kiểm độc lập 2026-12-14 ĐẠT: 22/22 cả hai miền (biên bản `kiem/bien_ban/LOI-NGUON-refactor-2026-12-14.toml`).

## Việc bỏ lại
- `xuong-npz/tests/numpy_that.rs:55`: ưu tiên (`env::var`) và mặc định cứng `D:\...` khác nghĩa, không gộp.
- `xuong-vang/src/nap.rs::thu_muc_goc()` (`XUONG_VANG`, thư mục golden) khác nghĩa, giữ nguyên.
- `XUONG_GOC` (cli/kiem/ve, thư mục `xuong/`) khác nghĩa với `SP4_GOC`, không gộp.
- (b) dữ liệu giả: không có bản sao `nhan_vat_gia`/`chuyen_dong_gia`/`khung_gia` trong miền (grep 0 kết quả); không có `todo!`.
- (c) unwrap: `xuong-nguon/src` thật 0 unwrap/0 expect; 227 là các file `*_vang.rs`/`*_thu.rs` nằm dưới `#[cfg(test)]` (đã kiểm lại ở dòng `mod` của de_chan, doc_mat, dung, tham_so, thanh).
- 5 chú thích `todo!` thuộc miền khác: `xuong-da/src/gia.rs:4`, `xuong-phu/src/gia_toan.rs:3`, `xuong-phu/tests/gia.rs:42`, `xuong-xuat/src/gia.rs:4`, `xuong-xuat/src/gia_thu.rs:5`.

## File đề xuất xoá mới
- Thư mục `D:\single-person-v4\ke_hoach\bao_cao\refactor_sao_luu_2026-12-14\` (nằm nhầm ngoài `xuong/`; bản đúng đã chép sang `xuong\ke_hoach\bao_cao\refactor_sao_luu_2026-12-14\loi\sau_buoc1\`, kiểm cùng kích thước 4/4 file). CHƯA xoá, chờ người dùng duyệt.
