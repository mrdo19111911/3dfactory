# Hợp đồng: nhật ký từng bước (log) của app `xuong-app`

Yêu cầu của người dùng (18/12, nguyên văn): "và phải có log nhé. bạn hiểu chứ? vì giờ chúng ta dang develop, nên cần log kĩ càng mọi bước. mãi vè sau mới tắt sau".
Hiện trạng: app chỉ ghi LỖI vào `~/.xuong/xuong.log` (`crates/xuong-app/src/loi.rs`: `ghi_dong`, `cai_hook_panic`; đường ở `ung_dung_chay.rs::duong_log`).
Vì vậy ca 17:38 hôm nay phải suy ra từ giờ sửa tệp và bản tự lưu, không đọc thẳng ra được người dùng đã bấm gì.

## N-1 Mục tiêu
Đọc MỘT tệp log là dựng lại được, theo đúng thứ tự thời gian, mọi việc người dùng đã bấm và mọi việc app đã làm, kèm số liệu chính.
Mặc định BẬT. Chỉ tắt khi đặt biến môi trường `XUONG_NHAT_KY=0`. Không có mức log, không có cấu hình khác.

## N-2 Mô-đun riêng, test độc lập: crate mới `crates/xuong-nhat-ky` (không phụ thuộc crate nào, kể cả crate ngoài)
```rust
/// Mở tệp log của lượt chạy trong `thu_muc`: `buoc_<epoch giây>_<pid>.log`. Gọi MỘT lần (ở `main`). `None` = tắt
/// (`XUONG_NHAT_KY=0`) hoặc không tạo được tệp; khi đó app vẫn chạy bình thường và mọi lệnh ghi là rỗng.
pub fn mo(thu_muc: &Path) -> Option<PathBuf>;
/// Ghi một dòng. CHƯA `mo` thì không làm gì (mọi test hiện có vì thế không ghi gì ra đĩa).
pub fn buoc(nhom: &str, noi_dung: std::fmt::Arguments<'_>);
/// `buoc!("lenh", "DatTach cu={:?} moi={:?}", cu, moi)`
#[macro_export] macro_rules! buoc { ... }
/// Đường tệp đang ghi (để mục Thông tin hiện ra).
pub fn duong() -> Option<PathBuf>;
/// Phần lõi KHÔNG toàn cục để test: ghi vào bất kỳ `Write` nào, cùng định dạng, cùng phép gộp dòng lặp.
pub struct SoGhi<W: std::io::Write> { .. }
```
- Toàn cục bằng `OnceLock<Mutex<..>>` để luồng nền (thợ tính tầng, công cụ, mở tệp, xuất) ghi được mà không phải truyền tay cầm.
- Một dòng: `<epoch giây>.<mili> +<giây kể từ lúc mở, 3 số lẻ> [<nhóm>] <nội dung>`; cùng mốc epoch với `xuong.log` để đối chiếu.
  Dòng đầu tệp ghi thêm ngày giờ UTC dạng đọc được (tính tay từ epoch, không thêm thư viện).
- Ghi nối và đẩy xuống đĩa TỪNG dòng (app bị tắt ngang vẫn còn log). Xuống dòng trong nội dung đổi thành `\n` chữ.
- Dòng lặp y hệt dòng trước (cùng nhóm, cùng nội dung): không ghi lại, chỉ đếm; khi có dòng khác thì ghi `… lặp lại ×N` trước.
- Tệp tới 20 MB thì ghi dòng "đầy, ghi tiếp ở <tên tệp sau>" rồi mở tệp kế (`…_p2.log`, `…_p3.log`…) và ghi tiếp; không bao giờ ngừng ghi giữa chừng. KHÔNG tự xoá tệp log cũ.
- Nơi ghi thật: `~/.xuong/nhat_ky/` (cạnh `xuong.log`); đổi được bằng `XUONG_NHAT_KY_THU_MUC` (cho kịch bản thử ẩn).

## N-3 Những gì BẮT BUỘC phải ghi (mỗi bước một dòng; cấm ghi theo từng khung hình)
| Nhóm | Ghi khi | Nội dung tối thiểu |
|---|---|---|
| `mo_app` | khởi động | tên exe, pid, đối số, mọi biến môi trường `XUONG_*`, thư mục làm việc, đường log |
| `nguon` | mỗi lần nạp / đổi nguồn (khởi động, Mở…, kết quả công cụ, về mặc định) | lý do, tệp, loại máy người (tham số hay GLB cố định), số đỉnh, tam giác, xương, có bảng gắn da không, số thanh, số morph; nguồn CŨ là gì |
| `lenh` | MỌI lệnh sửa dự án (`Lenh`, vào lịch sử); Hoàn tác / Làm lại | tên biến thể + giá trị cũ → mới (Debug cắt còn ≤ 300 ký tự); với Hoàn tác / Làm lại: bước nào |
| `xem` | MỌI lệnh giao diện (`LenhXem`: mở bảng, đổi góc nhìn, bật khung dây, chạy / huỷ công cụ, xem trước tách, chọn tệp…) | tên + tham số. Lệnh phát liên tục khi kéo: ghi lúc bắt đầu và lúc nhả với giá trị cuối |
| `tang` | mỗi lượt tính | gửi: thế hệ, các tầng bẩn, do lệnh nào; nhận từng tầng: thế hệ, mili-giây, số lưới / đỉnh / tam giác; lỗi: nguyên văn. Các PHA CON mà mã `ghep/*` gọi (căn tóc, nâng chân tóc, đẩy tóc, mặc từng mảnh, tách…): tên pha, mili-giây, số liệu chính |
| `cong_cu` | mỗi lượt chạy công cụ | bắt đầu: plugin.lệnh, tham số, dòng lệnh đầy đủ, tệp vào / ra; tệp nào bị xoá hay ghi đè; kết thúc: thành công / lỗi / huỷ, giây, kích thước tệp ra, 20 dòng cuối của lời công cụ; có thay nhân vật không |
| `tep` | mở, lưu, tự lưu, xuất GLB / VRM, ghi ảnh, MỌI lần app xoá hay ghi đè tệp | đường dẫn, kích thước, mili-giây, kết quả |
| `loi` | mọi thứ vào bảng lỗi + panic | nguyên văn (vẫn ghi `xuong.log` như cũ, định dạng tệp đó KHÔNG đổi) |
| `dong_app` | thoát | lý do |

## N-4 Giao diện
Mục Thông tin thêm một dòng `Nhật ký: <đường tệp>` (để biết tệp nào thuộc lượt chạy đang mở).

## N-5 Hiệu năng
Ghi 10 000 dòng < 0,5 s (test). Không khoá log trong lúc tính nặng (dựng chuỗi xong mới khoá). Không dòng nào nằm trong vòng lặp mỗi khung.

## N-6 Test
(a) `SoGhi`: định dạng, đẩy từng dòng, gộp dòng lặp, ngưỡng 20 MB (thử với ngưỡng nhỏ), nội dung nhiều dòng;
(b) app: chạy chuỗi kéo thanh dáng → chọn tóc → kéo Chân tóc → Tách → Hoàn tác → mở một tệp GLB → chạy công cụ giả, rồi đọc log:
    đủ các nhóm, đúng thứ tự, có số liệu (không chỉ có tên);
(c) lỗi tầng lặp nhiều lần chỉ ra một dòng + một dòng đếm;
(d) `XUONG_NHAT_KY=0`: không tạo tệp; (e) chưa `mo`: không ghi gì.

## Ngoài lượt này (ghi lại, làm sau)
Log bên trong các crate thuật toán (`xuong-toc`, `xuong-chia`, `xuong-do-da`… gọi thẳng `xuong_nhat_ky::buoc!`), `xuong-cli`, và phía plugin.
