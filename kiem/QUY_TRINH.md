# QUY TRÌNH TÁC GIẢ + KIỂM ĐỘC LẬP (KIEM-5.1)

Áp cho MỌI mục checklist của mọi miền. Mục chỉ được đánh "xong" khi có biên bản `ket_luan = "dat"`.
Luật chung kèm theo: `ke_hoach/00_quy_uoc.md`, `ke_hoach/KIEN_TRUC.md` §7.

## 1. Bốn bước
1. **Tác giả** (một agent): chỉ sửa đúng các file sở hữu của mục (cột "file sở hữu" trong bảng miền).
   Viết interface + dữ liệu giả trước, rồi thân hàm. Sau MỖI lần ghi file: `check --offline -p <crate>` sạch.
2. **Test một lượt** (tác giả): chạy cổng của mục một lần (`xuong-kiem cong --muc <ID>`, hoặc `cargo test -p <crate>`
   khi chưa có cổng). Báo số đo thật, không tự nới ngưỡng. Xong thì bàn giao ID + danh sách file.
3. **Kiểm độc lập** (agent MỚI, không phải tác giả): chỉ nhận ID + tiêu chuẩn pass + danh sách file, KHÔNG nhận
   tóm tắt hay kết luận của tác giả. Không sửa code. Tự chạy lại cổng, tự đo lại số, đọc code đối chiếu quy ước
   (file <=300 dòng, hàm <=100, `lib.rs` chỉ khai báo, không `todo!`/`panic!` trong mã chạy thật), thử vài ca phá,
   chạy `xuong-kiem co <thư mục crate>`. Ghi biên bản `kiem/bien_ban/<ID>.toml`.
4. **Sửa một lượt**: kết luận "truot" thì trả danh sách lỗi cho tác giả; tác giả sửa MỘT lượt rồi quay lại bước 3
   với agent kiểm mới (ghi `vong = 2`). Quá 2 vòng: báo người điều phối, không lặp tiếp.

Ngoại lệ: bộ kiểm VRM (XUAT-4.x) do agent KHÁC agent viết XUAT-3.x, chỉ đọc đặc tả VRM 1.0, không đọc code `xuong-vrm`.

## 2. Định dạng biên bản (`kiem/bien_ban/<ID>.toml`)
Mẫu đầy đủ: `kiem/bien_ban/_mau.toml` (`xuong-kiem bien-ban` bỏ qua file bắt đầu bằng `_`).
| Khoá | Bắt buộc | Ý nghĩa |
|---|---|---|
| `id` | có | mã mục, đúng tên file (vd `XUAT-6.2`) |
| `ket_luan` | có | CHỈ `"dat"`, `"truot"` hoặc `"khong_dat"` (giá trị khác làm `xuong-kiem bien-ban` báo lỗi) |
| `chat_luong` | nên có | nhận xét ngắn về chất lượng code/kết quả (một đoạn) |
| `so_do` | có | bảng `[so_do]`: mỗi số tự đo, tên khoá = đại lượng, trị = số/chuỗi nguyên văn |
| `ly_do` | có | vì sao dat/truot, trích số đo; nêu rõ phần chưa kiểm được |
| `ngay` | có | `"YYYY-MM-DD"` |
| `lenh` | có | mảng lệnh ĐÃ chạy (đủ để chạy lại) |
| `vong` | khi >1 | số vòng kiểm |
| `nguoi_kiem` | nên có | "agent kiểm độc lập (không phải tác giả)" |
| `loi_chan`, `loi_khong_chan`, `ghi_chu` | tuỳ | mảng chuỗi; lỗi chặn khác lỗi nhắc nhở |

Quy tắc đặt `ket_luan`:
- `dat`: MỌI tiêu chuẩn pass đo được đều đạt, 0 lỗi chặn. Ghi chú nhỏ để ở `loi_khong_chan`.
- `truot`: có ít nhất một tiêu chuẩn không đạt hoặc lỗi chặn; `ly_do` nêu số đo và file/dòng.
- `khong_dat`: tiêu chuẩn của mục đo được và KHÔNG đạt, nhưng điều phối/người dùng đã quyết ghi tồn (nêu rõ quyết định
  trong `ly_do`); không dùng để che lỗi chưa sửa.
Không đổi ngưỡng để cho đạt. Số đo không thể lấy (thiếu Unity, thiếu dữ liệu) thì ghi "chưa kiểm", không ghi "dat".

## 3. Lệnh chuẩn của người kiểm
```
bash cargo_xh.sh test --offline -p <crate>            # chạy tuần tự, chỉ crate của mục
bash cargo_xh.sh check --offline -p <crate>
target/debug/xuong-kiem.exe cong --muc <ID>           # cổng của mục (kiem/cong/<miền>.toml)
target/debug/xuong-kiem.exe co crates/<crate>         # kiểm cỡ file/hàm
target/debug/xuong-kiem.exe bien-ban                  # tổng hợp ID xong/đang/chưa
```
Không chạy `--workspace`, không `cargo clean`, không xoá file, không tắt tiến trình không do mình mở.
