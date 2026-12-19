# Công cụ sinh `ke_hoach/CHECKLIST.md`

- `muc.txt`: bảng gốc, mỗi dòng `ID|việc|pass|phụ thuộc|cỡ|trạng thái[|ghi chú[|báo cáo kiểm]]`. CHECKLIST.md là file SINH RA — đừng sửa tay.
- Đổi trạng thái + sinh lại: `python cap_nhat.py "XEM-0.1=xong" "LOI-1.1=xong (chờ kiểm)" --ghi-chu "XEM-0.1=..." --bao-cao "XEM-0.1=ke_hoach/bao_cao/x.md"`
- Trạng thái hợp lệ: `chưa`, `đang`, `xong (chờ kiểm)`, `xong`, `chặn (chờ người dùng)`, `trượt` (và `bỏ` cho mục đã gộp). Gõ không dấu cũng được: `chua dang cho-kiem xong chan truot`.
- Luật: chỉ ghi `xong` khi có báo cáo KIỂM ĐỘC LẬP (kèm `--bao-cao`); lời tác giả → `xong (chờ kiểm)`.
- `--thu` = chỉ in thay đổi; `--khong-sinh` = sửa muc.txt mà không sinh lại; `--ghi-chu ID=` (trống) xoá ghi chú.
- Sinh lại bằng tay: `python dot.py` (tính đợt, đường găng → `kq.json`) rồi `python viet.py` (ghi `../CHECKLIST.md`).
- Mục "đã xong" (`xong…`) ra khỏi các đợt, nên số đợt dồn lên; cổng riêng gắn theo mục neo (`NEO` trong `viet.py`).
- Việc không có ID (phần Python…) ghi tay vào `ngoai_bang.md` → thành mục "6. Ghi chú ngoài bảng".
- `dedupe.py <muc.txt>`: bỏ dòng trùng ID (giữ dòng đầu). Bản gốc nằm ở thư mục nháp scratchpad `ck\` (không dùng nữa).
