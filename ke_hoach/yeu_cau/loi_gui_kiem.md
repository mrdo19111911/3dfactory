# LÕI gửi KIỂM (từ LOI-99.1, 2026-12-10)

Không chặn: `cong --mien loi` / `--mien nguon` đã chạy được bằng cách vòng (`cmd /C`). Đề nghị sau để file cổng gọn
và chạy được ngoài Windows.

## 1. `[[cong]]` thiếu ô `env`
- Vấn đề: lệnh cổng chạy không qua shell (`crates/xuong-kiem/src/cong_chay.rs:48` `Command::new(&lenh[0])`), và
  `CongTho` (`crates/xuong-kiem/src/doc_toml.rs:32-42`, `deny_unknown_fields`) không có ô đặt biến môi trường.
  Cổng golden cần `XUONG_VANG_BAT_BUOC=1` (tiêu chí LOI-3.4, NGUON-6.3), cổng Python cần `PYTHONPATH`,
  `PYTHONIOENCODING`, `XUONG_VANG`. Hiện phải viết `["cmd", "/C", "set XUONG_VANG_BAT_BUOC=1&& cargo test ..."]`
  — chỉ chạy trên Windows, khó đọc.
- Đề nghị: thêm `env = { XUONG_VANG_BAT_BUOC = "1" }` (bảng chuỗi → chuỗi, tuỳ chọn) vào `CongTho`/`Cong`
  (`kieu.rs:29`), áp bằng `Command::envs` ở `cong_chay.rs:48`. Có thể cho phép `{goc}` trong giá trị để trỏ thư mục gốc.

## 2. Một ID chỉ được 1 cổng
- Vấn đề: `doc_toml.rs:87` báo lỗi "trùng id" nên mục có nhiều tiêu chí (test + clippy + đo release) phải nối lệnh
  bằng `&&` trong `cmd /C`; bảng chỉ còn 1 dòng, không biết phần nào trượt.
- Đề nghị: cho phép nhiều `[[cong]]` cùng `id` nếu khác `ten` (vd thêm ô `ten = "clippy"`), khoá duy nhất là (id, ten).

## 3. `xuong-kiem bien-ban` còn trả "chưa làm (KIEM-1.10)"
- `crates/xuong-kiem/src/bien_ban.rs:13` (`doc_thu_muc` trả `LoiKiem::ChuaLam`). Cổng LOI-99.1 định dùng
  `bien-ban` để kiểm mọi file cổng đọc được, nay tạm dùng `cong --mien loi --muc LOI-0.1`.
- Đề nghị: khi KIEM-1.10 xong, có lệnh kiểm "mỗi ID trong checklist có ≥ 1 cổng" (đối chiếu bảng checklist với
  `kiem/cong/*.toml`) để LOI-99.1 và các mục `*-99.1` miền khác dùng chung.
