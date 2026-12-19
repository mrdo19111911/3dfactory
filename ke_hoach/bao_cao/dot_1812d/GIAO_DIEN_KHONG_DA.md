# Hợp đồng: nhân vật không có da / xương (kết quả công cụ dọn lưới, tệp GLB trần)

## Ca thật (18/12 17:38, bản 1812d, ảnh người dùng gửi)
Người dùng chạy Công cụ `hullyeah · don` (dọn lưới `weld() | fix_normals()`). App tự thay nhân vật bằng lưới kết quả
(đúng quyết định cũ "kết quả công cụ tự thay nhân vật"). Lưới này không có xương, không có da. Sau đó app ở trạng thái:
- dòng đỏ trên dải nút: "Không đội được tóc: nhân vật không có da";
- Thông tin: GLB `xuong_ra\cong_cu\hullyeah_don_mesh.glb`, "1 tầng chờ (có lỗi — xem bảng lỗi)", Đỉnh 0, Tam giác 0, Xương 0, "Báo lỗi (2)", dù hình vẫn vẽ ra lưới;
- bảng Dáng người chỉ còn ô tìm + "Không có thanh nào." (mất cả phần Màu sắc), không một lời giải thích;
- không có đường quay về: `doi_nguon` (`crates/xuong-app/src/ung_dung_mo.rs:75`) tạo lịch sử mới nên "Hoàn tác" không trả lại nhân vật cũ;
- tệp `xuong_ra/cong_cu/hullyeah_don_mesh.glb` KHÔNG còn trên đĩa (thư mục chỉ có `_nhap/hullyeah_don/vao.glb` 17:38).
Người dùng vì thế không tìm thấy phần Màu sắc và hỏi "sao tôi không tìm thấy".

## Luật chung phải đúng (không vá theo tên công cụ; áp dụng cho MỌI nguồn không có da: kết quả công cụ, tệp GLB / VRM tĩnh mở bằng "Mở…")
- **K-1 Tóc**: nguồn không có da ⇒ tầng Tóc không phải lỗi. Không đội tóc, không dòng đỏ, không "tầng chờ (có lỗi)", không thêm mục vào bảng lỗi.
- **K-2 Thông tin**: Đỉnh / Tam giác / Xương… là số thật của lưới đang vẽ; không còn tầng nào treo ở trạng thái chờ.
- **K-3 Bảng Dáng người** khi nguồn KHÔNG có thanh nào (phân biệt với "ô tìm / bộ lọc không ra thanh nào", ca đó giữ chữ cũ): hiện
  chữ `Nhân vật này là một lưới tĩnh, không có bộ xương (kết quả công cụ hoặc tệp GLB), nên không có thanh dáng người, màu sắc và tóc.`
  (KHÔNG dùng chữ "da" trong lời báo cho người dùng: họ hiểu "da" là lớp da nhìn thấy, trong khi mã dùng "da" cho bảng gắn điểm vào xương.
  Mọi lời báo còn lại cho ca này, nếu có, cũng nói "không có bộ xương" thay vì "không có da".)
  và nút `Mở nhân vật mặc định` (tên truy cập AccessKit đúng chữ này, dùng được với lệnh kịch bản `bam`).
  Bấm ⇒ bảng phát một lệnh; app nạp lại nguồn mặc định bằng CHÍNH hàm dùng lúc khởi động (không viết đường nạp thứ hai), kể cả tóc mặc định.
- **K-4 Tệp ra biến mất**: tìm vì sao tệp kết quả không còn trên đĩa trong ca thật (`crates/xuong-app/src/cong_cu/luot.rs::chuan_bi` xoá tệp ra cũ
  trước mỗi lượt; xem thêm crate `xuong-tien-trinh`). Nếu là lỗi (ví dụ lượt thứ hai xoá tệp mà nhân vật đang dùng rồi thất bại) thì sửa sao cho
  dòng "GLB:" trong Thông tin không bao giờ chỉ vào tệp không tồn tại; nếu không tái hiện được thì ghi rõ trong báo cáo.
- **K-5 Test** (dữ liệu giả dựng trong test, KHÔNG cần plugin thật, không mở cửa sổ):
  (a) nguồn là lưới tĩnh không da: tính xong không có tầng lỗi, không dòng đỏ, số đỉnh / tam giác trong thông tin khớp lưới;
  (b) bảng: nguồn không thanh ⇒ có chữ + nút, bấm thì phát đúng lệnh; nguồn có thanh nhưng lọc không ra ⇒ vẫn chữ cũ;
  (c) app: từ trạng thái (a) phát lệnh ⇒ nguồn là mặc định, có thanh dáng người, có tóc;
  (d) các bài `cong_cu*` cũ vẫn qua.

## Không làm trong lượt này (chờ người dùng quyết)
Cho "Hoàn tác" trả lại nhân vật trước khi chạy công cụ; hỏi xác nhận trước khi thay; chuyển da / xương của nhân vật cũ sang lưới mới.
