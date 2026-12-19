# Luật chung cho agent viết mã đợt 1812d (lượt "nút Tách + sửa gom")

App Rust ở `D:\single-person-v4\xuong` (KHÔNG có git). Mỗi lệnh Bash bắt đầu bằng `cd /d/single-person-v4/xuong &&`.

1. Chỉ sửa / tạo tệp trong danh sách của mình. Tệp của agent khác đang được sửa song song: nếu lỗi biên dịch nằm ở tệp
   không phải của mình thì `sleep 60` rồi thử lại (tối đa 8 lần); vẫn lỗi thì ghi vào báo cáo, KHÔNG sửa tệp người khác.
2. Cargo: chỉ `cargo check|test --offline --profile thu -p <crate> …`. Cấm `cargo clean`, `--workspace`, `--release`,
   `cargo update`, `cargo build` bản giao. Không sửa `Cargo.toml` gốc, không thêm crate / thư viện ngoài.
   Cả máy tối đa 2 lệnh cargo: trước MỖI lệnh cargo chạy `tasklist | grep -i -c cargo.exe`; ra ≥ 2 thì `sleep 30` rồi kiểm lại.
3. Đây là lượt CODE: viết mã + test của mình, `cargo check` crate của mình, và chỉ chạy test của RIÊNG mình
   (`--test <tên>`). Không chạy cả bộ test (lượt test chung chạy sau, một lần).
4. Sao lưu trước khi sửa tệp đã có: `cp -n --parents <tệp> ke_hoach/bao_cao/giao_dien_sao_luu_2026-12-15/sua_1812d_tach/`.
   Không xoá tệp nào.
5. Tệp ≤ 300 dòng, hàm ≤ 100 dòng. Theo phong cách sẵn có (tên tiếng Việt không dấu, chú thích tiếng Việt). Chỉ đụng thứ
   buộc phải đụng; không refactor, không "cải thiện" mã bên cạnh. Ít mã nhất mà đúng; ưu tiên tốc độ thuật toán.
6. Không đổi `kiem/**`, không nới ngưỡng, không sửa ảnh chuẩn, không sửa `tests/moc_b0.rs`. Test không đạt thì BÁO số đo.
7. Không mở cửa sổ nhìn thấy; không tắt tiến trình `xuong-app*` nào; không tạo / chụp ảnh nhân vật.
8. Giữ nguyên hành vi mặc định từng bit (dự án không tách: tệp dự án, tệp xuất, cảnh vẽ y như trước).
9. Báo cáo ≤ 40 dòng vào `ke_hoach/bao_cao/dot_1812d/<tên>_xong.txt`: tệp đã sửa, test thêm + kết quả, chỗ lệch hợp đồng,
   chỗ chưa chắc. Câu trả lời cuối cho agent chính: ≤ 10 dòng, nói thẳng đạt / chưa đạt.

Tài liệu: hợp đồng nút Tách `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TACH.md`; hợp đồng xuất `GIAO_DIEN_XUAT.md`;
kết quả review lượt 1 `review_A.txt`, `review_B.txt`; test lượt 1 `test_1.txt`; điều tra áo trong `d37_dieu_tra.txt` (cùng thư mục).
