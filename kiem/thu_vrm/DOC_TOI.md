# Thử file .vrm bằng three-vrm 3.6.1 (trình duyệt thật)

Chạy một lệnh (không tải mạng; cần Edge hoặc Chrome đã cài):

    python D:\single-person-v4\xuong\kiem\thu_vrm\chay.py [tep.vrm ...]

- Mặc định thử mọi `ra\*.vrm`; kết quả `ra\<ten>.json` + `ra\<ten>.png`; in `DO thu_vrm_khong_bieu_cam=<số tệp>` và `DO thu_vrm_so_loi=<số>`.
  Trình duyệt quá giờ (240 s) tính là 1 lỗi của tệp đó, vẫn in dòng DO sạch.
- Máy chủ tĩnh cổng 8031 gốc `xuong\` (script tự mở và tự tắt nếu do nó mở).
- Sinh lại tệp .vrm: `cargo_xh.sh test --offline -p xuong-vrm --test ghi_tep_vrm` (ghi `ra\nguoi_k8.vrm`, `nguoi_phu.vrm`, và
  `nguoi_gia.vrm` là người GIẢ có biểu cảm, chỉ để thử đường kiểm biểu cảm).
- Mở tay: chạy máy chủ rồi vào `http://127.0.0.1:8031/kiem/thu_vrm/index.html?tep=/kiem/thu_vrm/ra/nguoi_k8.vrm`;
  `document.title` = `XONG dat` / `XONG dat_thieu_bieu_cam` / `XONG truot` / `LOI`, JSON ở `<pre id="ket_qua">`.
- Kiểm: nap, humanoid, tu_the (tay <= 3 độ như XUAT-3.7; chân <= 10 độ), luoi, bieu_cam, hoat_anh, ve.
- `luoi` (kiem_luoi.js): lưới sau skinning ở tư thế nghỉ so với POSITION thô. Trượt khi tỉ lệ cạnh nhỏ nhất < 0,25 HOẶC số cạnh
  đổi góc nhị diện > 20 độ vượt 100 (người kiểm đo: lỗi cũ 0,043 / 209 cạnh; k8 0,53 / 28; phu sau sửa 0,61 / 21). Cả hai số nằm trong JSON.
- `hoat_anh`: không NaN, có dịch chuyển, và chiều cao hộp bao lệch <= 20 % so với nghỉ (bắt lưới nổ). JSON có dịch chuyển lớn nhất mỗi khung và cao min/max.
- Biểu cảm: file KHÔNG có biểu cảm (người thật hiện nay) là thiếu DỮ LIỆU (chờ miền Mặt), không phải lỗi nạp. JSON ghi
  `bieu_cam.trang_thai = "khong_co"`, tiêu đề `XONG dat_thieu_bieu_cam`, không tính vào `so_loi`; `chay.py` in thêm
  `DO thu_vrm_khong_bieu_cam=<số tệp>`. File CÓ biểu cảm mà biểu cảm nào không dịch đỉnh vẫn là lỗi (XONG truot).
