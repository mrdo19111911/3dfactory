# TODOS

## Gói dữ liệu (xuong-goi)

### Báo khi gói trong `xuong/goi/` che một gói mặc định đã đổi

**What:** App báo một dòng khi một gói trên đĩa (`xuong/goi/<loai>/<ma>/goi.toml`) đang thay một gói mặc định cùng mã, mà gói mặc định trong app đã khác bản được chép ra trước đó.

**Why:** Gói trên đĩa luôn thắng gói có sẵn trong app nếu trùng mã. Khi app đổi số mặc định (ví dụ cường độ đèn), bản chép cũ trong `xuong/goi/` vẫn được dùng và không có gì báo. Người dùng thấy số cũ mà không biết vì sao.

**Context:** Phát hiện SC-14 của review kỹ thuật ngày 2026-12-17 (`~/.gstack/projects/xuong/unknown-eng-review-20261217-201500.md`, bản ghi R7; người dùng chọn ghi việc này ở câu D25). Chặng A chép sẵn một bản gói mặc định ra `xuong/goi/`, nên tình huống này có ngay từ lần đổi mặc định đầu tiên. Chỗ bắt đầu: `crates/xuong-goi` (kho biết gói nào là nhúng, gói nào là đĩa). Một cách làm: lúc chép, ghi kèm dấu của gói nhúng (ví dụ mã băm nội dung) vào tệp chép; lúc mở, gói đĩa có dấu khác gói nhúng hiện tại thì báo một dòng. Cách làm chưa chốt.

**Effort:** S
**Priority:** P2
**Depends on:** Chặng A, bước A0 (kho gói) xong.

## Chặng A — để sau

- Hai lần sửa `goi.toml` cùng kích thước trong cùng một tích đồng hồ của hệ tệp (FAT/exFAT/ổ mạng ~2 s) có thể bị sót lần sau: dấu tệp chỉ là giờ sửa + kích thước (`crates/xuong-goi/src/lib.rs:54`).
- Thư mục gói là symlink/junction bị bỏ qua im lặng, không có dòng lỗi: `DirEntry::file_type()` không theo liên kết (`crates/xuong-goi/src/kho.rs:110`).
- Thân mở từ GLB lúc chạy chỉ nhận hai bộ đồ nhúng, bỏ qua gói đồ trên đĩa (`crates/xuong-app/src/ghep/mac_san_glb.rs:63`).
- `than_antonia` nhớ kết quả theo tệp (`nhan_tep`), nên gói đồ thêm sau lần gọi đầu không được xét lại (`crates/xuong-app/src/ghep/vai_that.rs:237`).
- Test chập chờn CÓ TỪ TRƯỚC chặng A: `ung_dung_dung_nhieu_khong_bi_thu_hoi` (`crates/xuong-ve/tests/kiem_dot6_ve_b.rs:136`) thỉnh thoảng trượt vì các test cùng tệp chạy song song, dùng chung kho tĩnh tối đa 8 ứng dụng của `ve_ngoai` (`crates/xuong-ve/src/ngoai_man_chung.rs:7, 51-53, 67-68`). Cách sửa gọn nhất: một khoá tĩnh chung trong `tests/kiem_chung` để các test gọi `ve_ngoai` chạy tuần tự. Chi tiết: `ke_hoach/bao_cao/goi_a/sua_3_ve_xong.txt`.

## Chặng C — để sau

Nguồn: review ngày 2026-12-18 (`ke_hoach/bao_cao/goi_c/review_c1.txt`, `review_c2.txt`).

- Gói có `[[tham_so]]` mà nội dung sai kiểu: số dòng trong lời báo lỗi tính theo văn bản kho đã ghi lại, không theo tệp gốc (đoạn trích trong lời báo vẫn đúng khoá). Cả 8 gói mặc định giờ đều có khối này (`crates/xuong-goi/src/tham_so.rs`).
- Chưa có kiểu tham số "màu" và "chọn" như thiết kế nhắc tới; chưa gói nào có khoá cần (K13).
- Khoá mồ côi trong `DuAn.tham_so` (gói đã xoá) nằm mãi trong tệp dự án; giao diện không có cách xoá.
- Số vô cực trong tệp dự án không bị lọc khi mở; lỗi cùng lớp có sẵn ở các bảng khác.
- Kịch bản cửa sổ ẩn: `go <chữ>` gõ vào ô ĐẦU TIÊN theo vai, không theo tên (`crates/xuong-app/src/kich_ban_buoc.rs`), nên chưa thử tự động được công cụ cần gõ tham số (`sculta.eval`, `bonedry.eval`).
- Bảng Công cụ: tên tệp ra ghép `<plugin>_<lenh>` có thể đụng nhau (`a_b.c` và `a.b_c`); khi có lỗi bảng ẩn danh sách tệp ra; không có chữ "đang huỷ"; hàm `tuyet_doi` trùng giữa `xuong-tien-trinh/src/tim.rs` và `xuong-cli/src/kho.rs`.
- Kịch bản cửa sổ ẩn (thấy ở lượt thử 1812a, `ke_hoach/bao_cao/k1812a_xong.txt`): `cuon` không cuộn được bảng Công cụ (phải đặt `XUONG_KICH_BAN_CO=1280x1900`); `cho_xong` trả về ngay khi công cụ còn chạy (trạng thái "Sẵn sàng" không tính công cụ); không mở được mục "Màu sắc" (có từ 1712g).
- Chọn chế độ Ánh sáng làm đóng popup "Chỉnh đèn"; vừa mở thẻ Công cụ thì thanh trên thoáng hiện "Đang ghép hình…".
- Plugin `hullyeah` (mã ở ngoài dự án) ghi hỏng tên vật liệu có dấu tiếng Việt trong GLB trả về và thêm vật liệu `collision_hull`.
- Lệnh có cổng vào bắt buộc thứ hai (`bonedry.chay_tep`) và lệnh không nhận lưới (`humancreator.*`, `khung.nguoi`, `ffmpeg.ghep`) chưa hiện trong bảng Công cụ (D27).

## Completed
