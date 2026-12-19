# Lệnh refactor chung cho 7 miền (điều phối, 2026-12-14 ~18:30)

Lời người dùng (nguyên văn): "được, sau đó refactor dự án, rồi demo cho tôi" và "giờ refactor đi".
Phạm vi đã soát: `ke_hoach\bao_cao\pham_vi_refactor_2026-12-14.md` (đọc mục của miền mình trước khi làm).

## Luật chung (bắt buộc)
1. CHỈ đổi cấu trúc. Kết quả số, đáp án (`vang/`), ngưỡng, lệnh cổng, tập test, `#[ignore]` (bật/tắt) KHÔNG đổi. Interface công khai giữa các crate giữ nguyên chữ ký (tách file thì `pub use` lại đúng đường dẫn cũ).
2. Mỗi miền chỉ sửa crate của mình. Cần sửa crate miền khác → không sửa, ghi vào báo cáo, báo điều phối.
3. KHÔNG xoá file nào (kể cả file thừa sau khi gom — đổi thành không dùng và liệt kê vào danh sách đề xuất xoá của miền). Sao lưu file trước khi sửa vào `ke_hoach\bao_cao\refactor_sao_luu_2026-12-14\<mien>\` (giữ cây thư mục), không để bản sao lưu lẫn trong `crates/`.
4. KHÔNG làm: gom/xoá crate mồ côi, đụng `xuong-xem` cũ, gom `gan_nhat`/`trung_vi` (có thể đổi số), gỡ ignore "chờ Python chốt", sửa `Cargo.toml` gốc (thêm phụ thuộc trong Cargo.toml của crate mình thì được nếu không tạo vòng).
5. File ≤ 300 dòng (nhắm ≤ 200 cho file mới tách), hàm ≤ 100 dòng. Tên tiếng Việt không dấu. Theo phong cách sẵn có; không "cải thiện" thứ không nằm trong danh sách.
6. Thay `unwrap()/expect()` trong `src`: chỉ ở đường xử lý lỗi thật (đọc file, phân tích dữ liệu ngoài) → trả `Result` với thông báo rõ; chỗ bất biến nội bộ thì để nguyên hoặc `expect("lý do")`. Không đổi chữ ký hàm công khai mà crate khác đang gọi nếu chưa báo.
7. Nhịp: code hết một lượt (nhiều agent song song, mỗi agent giữ file riêng) → MỘT lượt test (toàn bộ cổng miền qua trình cổng, cả tầng chậm của miền) → MỘT kiểm độc lập (agent khác: diff với sao lưu chỉ là dời chỗ/đổi cấu trúc, không ngưỡng/assert nào đổi, cổng miền y như trước: cùng số đạt, cùng danh sách đỏ đã biết) → sửa gom. Model: sonnet mặc định, haiku việc máy móc, opus chỉ việc khó.
8. Cargo: tối đa 2 lệnh cùng lúc mỗi miền, chỉ `-p <crate>`, không `--workspace`, không `cargo clean`. TRƯỚC khi sửa file hay chạy cargo: chờ tiến trình `python … kiem\cong_tong.py` của miền Xuất kết thúc (kiểm bằng Get-CimInstance; đừng tắt nó).
9. Việc nào không chắc giữ được kết quả số → không làm, ghi lại kèm lý do.
10. Báo điều phối MỘT lần khi xong cả đợt: file đã tách/gom (trước → sau, số dòng), cổng miền trước/sau, kết luận kiểm độc lập, việc bỏ lại + lý do, danh sách file đề xuất xoá mới. Chưa có gì mới thì kết lượt bằng ".".

## Việc theo miền
- **Lõi–nguồn**: (a) thêm hàm dùng chung `goc_du_an()` (đọc SP4_GOC/XUONG_GOC) ở crate lõi phù hợp và dùng nó TRONG crate của miền mình; công bố tên hàm + đường dẫn vào cuối file này để miền khác dùng ở đợt sau (đợt này miền khác chưa đổi). (b) gom dữ liệu giả của miền về `xuong-kieu::gia` nếu không đổi interface; sửa 5 chú thích cũ còn nhắc `todo!`. (c) ~227 `unwrap` trong `xuong-nguon` theo luật 6.
- **Da**: tách file sát trần 250–300 của các crate da (vd `cat_k/qp.rs`), điền lý do cho `#[ignore]` trống (chỉ thêm chuỗi lý do).
- **Chuyển động**: tách `xuong-dong-tron/chuyen_tiep.rs` (300), `gia_toc.rs`, `gioi_han.rs`, `chay.rs`, `gia.rs`, `bvh_doc.rs`; cổng so bit golden phải trùng trước/sau.
- **Mặt**: tách `mi_tiep_ho.rs` và file sát trần khác của `xuong-mat*`; lý do cho ignore trống. Không đụng `moi_tach.rs`.
- **Tóc–quần áo**: tách `xuong-vai` (`giai_lap.rs`, `day_truot.rs`, `day_dep.rs`, `kieu.rs`, `gian_canh.rs`), `xuong-phu/ngon.rs`, `xuong-toc/day_nhanh.rs`; hàm test > 100 dòng (`xuong-vai/tests/chan_doan_rong.rs:168`) tách hàm phụ; lý do cho ignore trống.
- **Xem–giao diện**: gom `phong.rs` về `xuong-bang` cho `xuong-bang` và `xuong-ve` (KHÔNG sửa `xuong-xem` cũ; 3 bản đã lệch → nêu khác biệt, giữ hành vi từng nơi, nếu không gom được mà giữ hành vi thì báo); tách `kho_luoi`, `ngoai_man`, `canh_ve` và test sát trần.
- **Xuất–kiểm**: SAU khi xong đợt KIEM-1.8 đang làm: tách `qt_gltf.rs` và file sát trần của miền; `unwrap` trong `xuong-cli` theo luật 6; lý do cho ignore trống. Sau khi cả 6 miền kia báo xong: chạy MỘT lượt `--tang day-du` + kiểm độc lập toàn dự án.

## Tên hàm dùng chung do Lõi công bố (Lõi điền)
- `xuong_vang::goc_du_an() -> PathBuf` — file `xuong/crates/xuong-vang/src/goc.rs` (khai báo `pub mod goc; pub use goc::goc_du_an;` trong `lib.rs`). Ưu tiên biến `SP4_GOC` (`var_os`, không kiểm rỗng); không có thì `CARGO_MANIFEST_DIR/../../..` (gốc dự án). Chỉ dùng cho test/công cụ (qua dev-dependency `xuong-vang`). KHÔNG thay `XUONG_GOC` (trỏ thư mục `xuong/`, nghĩa khác) và `XUONG_VANG` (thư mục golden, `xuong-vang/src/nap.rs`). Miền khác đang gọi `std::env::var("SP4_GOC")` tự viết có thể đổi sang hàm này ở đợt sau nếu chỉ chạy trong test/công cụ; chỗ nào có mặc định cứng khác (ví dụ `xuong-npz/tests/numpy_that.rs`) thì giữ nguyên.

## Bổ sung 19:xx — nguyên tắc của người dùng (nguyên văn)
"code phức tạp thắng code bug. code đơn giản thắng code phức tạp. Không code thắng code đơn giản."
Áp dụng cho đợt này (diễn giải của điều phối):
- Không thêm lớp trừu tượng, trait, tham số cấu hình mới. Tách file chỉ là dời chỗ; nếu tách làm TĂNG code đáng kể (mặt tiền, bọc lại) thì chọn cách ít code hơn.
- Trong lúc làm, lập danh sách "bỏ được" của miền vào `ke_hoach\bao_cao\bo_duoc_<mien>_2026-12-14.md`: hàm/mod/test/file/crate không ai gọi, bản lặp, `#[allow(dead_code)]` che code chết thật, test trùng nhau — mỗi mục ghi số dòng, bằng chứng không ai dùng, rủi ro. CHỈ LẬP DANH SÁCH, KHÔNG xoá (người dùng duyệt rồi mới bỏ).
- Báo trong báo cáo cuối: tổng dòng trước/sau của miền và tổng dòng "bỏ được".
