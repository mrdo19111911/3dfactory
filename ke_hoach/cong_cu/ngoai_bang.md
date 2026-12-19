Phần Python (`D:\single-person-v4\bo_xuong`) làm đáp án; không có ID riêng trong bảng trên.

| việc (Python) | trạng thái | bằng chứng | liên quan |
|---|---|---|---|
| Đi bộ có đáp gót – lăn – đẩy mũi (`_dong_chan.py`, `_dong_di.py`) | xong | kiểm độc lập đạt (handoff `d-single-person-v4-xuong.md`, phiên điều phối xác nhận) | DONG-0.1 golden, DONG-3.1 (bản Rust). Gối chân trụ còn gập 22–38°, CHƯA kiểm → DONG-3.4 |
| Sửa trục gập khuỷu + nhịp xương đòn (`_dong_*.py`) | trượt (đang sửa) | kiểm độc lập xong (`bao_cao/kiem_truc_khuyu.md`): đi bộ ĐẠT; giơ tay 150° và trục dự phòng CHƯA đạt, đang sửa | DONG-0.1, DONG-1.2, DONG-1.3 |
| Viết lại xương phụ: luật vòng × múi, 174 xương (`phu.py`, `_phu_*.py`; mới `_phu_vong.py`, `_phu_can.py`, `_phu_tu_the.py`, `_phu_do.py`; tác giả báo pytest 153 qua) | xong (chờ kiểm) | tác giả báo xong; kiểm độc lập vừa giao subchat Da | GHEP-0.3 (md5 `_phu_*` phải chốt lại), DA-0.2 golden, DA-2.7 (tiêu chuẩn còn ghi 110 xương) |

Quyết định người dùng: chấp nhận crate `zip` 9.9 và các crate nó kéo theo.

Còn mở từ biên bản kiểm `xuong-xem` (`bao_cao/kiem_xuong_xem.md`), đã giao miền XEM:
- Vừa: `src/doc/luoi.rs:37-40` lưới không skin nhưng là con của xương thì đứng yên (mắt, răng, phụ kiện).
- Vừa: `src/doc/hoat.rs:87` số khung không có trần → file hỏng có thể làm hết RAM/abort thay vì trả Err.
- Nhẹ: accessor thưa không kiểm; nút gạt không tên bị gộp `hinh_k`; bảng rộng ≈ 518 điểm; `tests/kiem_doc_lap.rs` 367 dòng > trần 300.
