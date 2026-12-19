# Quy ước chung cho bộ thiết kế + checklist (mọi agent viết miền phải theo)

## Sản phẩm đích
Một app Rust duy nhất (workspace `D:\single-person-v4\xuong`) để tạo nhân vật nữ 3D mức phim:
kéo thanh trượt ra thân người → xương chuẩn VRM + xương phụ → da → mặt (ARKit 52 nút gạt +
xương mặt 150–200) → tóc, quần áo → chuyển động → xem trong cửa sổ → xuất GLB/VRM.

## Hiện trạng (đọc trước khi viết)
- Phần tính toán đang là Python: `D:\single-person-v4\bo_xuong` (`KE_HOACH.md`, `kieu.py`, các module, `_thu/SOI_DA.md`).
- Nguồn hình người: gói Python `D:\single-person-v4\newcharmorph` (CHỈ ĐỌC).
- Phần xem là Rust: `xuong/crates/xuong-xem` (`src/kieu.rs`); CLI plugin: `xuong/README.md`.
- Handoff: `C:\Users\Ryzen\.claude\handoffs\d-single-person-v4-xuong.md`.
- Người dùng đã quyết: chuyển hết sang Rust, bản Python giữ làm đáp án đối chiếu; được tải crate `zip`
  (đọc .npz); mọi crate khác phải xin phép (ghi vào mục 8 của file miền).

## Ba yêu cầu của người dùng (bắt buộc)
1. Checklist có step, substep, TIÊU CHUẨN PASS đo được (con số, lệnh chạy, ảnh so sánh có ngưỡng).
   Không viết "chạy ổn", "đẹp".
2. Tối đa tính module: mỗi module CỰC KỲ đơn giản, chỉ import module con; mỗi module chạy ĐỘC LẬP được
   (interface + dữ liệu giả để chạy và test riêng, không cần module khác xong).
3. Tối đa subagent song song: mỗi mục ghi tập file nó SỞ HỮU (không hai mục cùng sửa một file),
   phụ thuộc mục nào, song song được với mục nào.

## Quy ước kỹ thuật
- Mỗi miền = một hoặc vài crate `xuong-<ten>` trong `xuong/crates/`. Mỗi crate: `src/lib.rs` chỉ khai
  `pub mod`; `src/kieu.rs` = interface công khai; `src/gia.rs` = dữ liệu giả; còn lại là module con nhỏ.
  File < 200 dòng (trần 300), hàm < 100 dòng. Tên tiếng Việt không dấu, chú thích có dấu.
- Kiểu dùng chung (toán, khung xương, da CSR, lưới, hình biến dạng, hoạt ảnh, tư thế) thuộc crate lõi
  `xuong-kieu` do miền LÕI sở hữu. Miền khác không định nghĩa lại; cần gì ghi vào "Yêu cầu gửi miền LÕI".
- Hệ trục trong Rust: glTF (mét, y lên, mặt +z), quaternion (x,y,z,w). Nơi duy nhất đổi trục từ hệ
  Python (z lên, mặt −y) là miền NGUỒN.
- Crate chỉ phụ thuộc `xuong-kieu` và (nếu cần) trait của miền khác, không phụ thuộc phần cài đặt của
  miền khác. Ghép nối chỉ ở crate ứng dụng.
- Mã miền: LOI, NGUON, DA, DONG, MAT, TOC, VAI, XEM, GD, XUAT, KIEM. Mã mục: `<MIỀN>-<bước>.<bước con>`.
- Mỗi mục checklist là một dòng bảng:
  `ID | việc | tiêu chuẩn pass | file sở hữu | phụ thuộc (ID) | cỡ (S/M/L) | trạng thái (xong/đang/chưa)`.
  Một mục = việc vừa cho MỘT subagent làm trong một lần.
- Phần chuyển từ Python: pass mặc định = "cùng đầu vào, lệch so với bản Python < ngưỡng ghi rõ" bằng
  file đáp án (golden) do Python sinh.
- Quy tắc dự án: sửa code theo luật chung, không sửa dữ liệu model; không dùng MB-Lab, không lấy file
  của Epic; không xử lý model học sinh/vị thành niên hay danh sách loại trong
  `nguoi3d/vi_du/_thong_ke_ds.py`; file nguồn chỉ đọc; dự án rất nặng, không git — không quét toàn cây,
  không đọc file nhị phân.

## Bố cục file miền (< 260 dòng, tiếng Việt, ngắn gọn)
1. Mục đích miền (3–5 dòng).
2. Cây crate/module, mỗi file một dòng trách nhiệm.
3. Interface: chữ ký Rust chính (struct/trait/hàm) + dữ liệu giả có gì.
4. Phụ thuộc vào/ra.
5. Bảng checklist.
6. Các đợt song song của riêng miền và số agent tối đa cùng lúc.
7. Yêu cầu gửi miền khác.
8. Crate ngoài cần xin phép tải (tên + lý do), rủi ro, câu hỏi mở.

## Cách làm việc của agent viết miền
Chỉ viết tài liệu: KHÔNG viết/sửa code, không chạy build, không tải mạng, không xoá file.
Chỉ ghi đúng MỘT file của mình trong `D:\single-person-v4\xuong\ke_hoach\`.
Báo cáo cuối 5–8 dòng: số mục checklist, số agent song song tối đa, yêu cầu gửi miền khác quan trọng
nhất, câu hỏi mở.
