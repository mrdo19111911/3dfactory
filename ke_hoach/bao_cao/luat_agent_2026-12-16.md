# Luật chung cho agent (đợt 2026-12-16, giao diện + app nặng)

- Dự án `D:\single-person-v4\xuong` KHÔNG có git. Trước khi sửa tệp nào: sao lưu bằng `cp -n` vào thư mục sao lưu ghi trong lời giao việc. Không xoá tệp nào (kể cả nháp, sao lưu, bản cũ); rác do mình tạo thì để trong `_thu/` và báo tên.
- Chỉ sửa tệp trong phần được giao. Cần sửa tệp của agent khác thì nêu trong báo cáo, không tự sửa.
- Cargo: luôn `--offline -p <crate>`; không `--workspace`, không `cargo clean`, không thêm crate, không tạo `target-*` mới. Cả máy tối đa 2 cargo cùng lúc: trước khi chạy, xem `tasklist | grep -i cargo`, đã có 2 LỆNH thì chờ (một lệnh cargo hiện thành HAI dòng `cargo.exe`: vỏ rustup ~1–9 MB và cargo thật ~70 MB; vậy 2 dòng = 1 lệnh, 4 dòng mới là đủ 2 lệnh). Không chạy test của `xuong-vrm`.
- KHÔNG mở cửa sổ người dùng nhìn thấy, không giành tiêu điểm/chuột/phím. Chạy app chỉ với `XUONG_XEM_AN_CUA_SO=1` hoặc `XUONG_XEM_NGOAI_MAN_HINH=1`, luôn kèm `XUONG_XEM_THOAT_SAU=<giây>`. Không tắt tiến trình không do mình mở. Không đụng cổng 8010.
- Chỉ đọc: `quan_ao/`, `models/`, `newcharmorph/`, `bo_xuong/`, `viewer/`, `.claude/`, `_cho_xoa/`, `vang/`. Không ghi đè đáp án.
- Không nới ngưỡng, không bỏ qua test, không vá theo tên bộ đồ/mảnh/chỉ số đỉnh (sửa code theo luật chung, không sửa model).
- Chỉ nguồn Antonia, dáng người lớn; không xử lý model học sinh/vị thành niên, `huyen*`, Marie Rose; không đưa thanh nào làm trẻ đi thành "thanh chính".
- Ưu tiên ít code nhất: không code < code đơn giản < code phức tạp. File ≤ 300 dòng, hàm ≤ 100 dòng. Chú thích và tên theo kiểu sẵn có (tiếng Việt, tên không dấu).
- Làm theo lượt: code xong hết → biên dịch → test một lượt → gom lỗi sửa một lượt.
- Số trong báo cáo phải là số vừa đo, kèm đường dẫn log. Không đạt thì nói không đạt. Không tự duyệt ảnh là "đẹp": mô tả điều nhìn thấy.
- Báo MỘT lần khi xong, ≤ 30 dòng: đã sửa tệp nào, số trước/sau, test qua/trượt, còn dở gì.
- **Từ 17:45: thử và chụp ảnh dùng `--profile thu` thay `--release`/debug** (3 tệp test 14 s thay vì hơn 8 phút; exe ở `target/thu/xuong-app.exe`). Chỉ chạy test của phần mình; test trọn crate để lúc ghép.
