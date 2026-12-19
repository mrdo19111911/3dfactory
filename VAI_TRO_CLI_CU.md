# Vai trò của phần CLI / plugin cũ sau khi có app Rust (XUAT-7.1)

Bảng này nói: phần nào của hệ `xuong` cũ (lệnh `xuong`, plugin dòng lệnh, Python) được **giữ**, phần nào được **thay dần**
bằng phần Rust mới. Đây là bảng đề xuất; miền Giao diện (GD) phải xác nhận trước khi coi là chốt.

XAC_NHAN_GD: 2026-12-12 miền GD (tác giả GD-9.1/9.2: khung_rs.rs + luong/nguoi_khung.toml chạy thật, test xanh)

## Bảng vai trò
| Phần | Quyết định đề xuất | Vì sao |
|---|---|---|
| `xuong-loi` (trait Plugin, KhoPlugin, kiểu Luồng) | GIỮ | khung luồng TOML vẫn dùng để nối máy ngoài |
| `xuong-tien-trinh`, `xuong-luong` | GIỮ | chạy các máy sculta / jolteon / hullyeah / bonedry |
| `xuong-cli` (lệnh `xuong`) | GIỮ; GD thêm lệnh `xuat`, `kiem` | cửa vào dòng lệnh cho máy không mở giao diện |
| plugin `khung` (Python, `bo_xuong.ghep`) | GIỮ làm đáp án đối chiếu tới khi MỌI cổng golden đạt | Rust mới (`khung_rs`) phải trùng với nó |
| plugin `humancreator` | GIỮ | miền NGUỒN còn có thể gọi |
| `luong/nguoi_khung.toml` | ĐỔI sang `dung = "khung_rs.nguoi"`; bước `jolteon.render` thay bằng chụp bằng `xuong-xem` | làm ở mục GD-9.2, không phải ở đây |

## Quy tắc chạy song song (cho tới khi mọi cổng golden đạt)
1. Plugin `khung` (Python) và `khung_rs` (Rust) cùng tồn tại; luồng mặc định vẫn là `khung` cho tới khi GD-9.2 xong.
2. Mỗi lần đổi code Rust của khung, chạy cổng golden của miền (xem `kiem/QUY_TRINH.md`): lệch là lỗi của Rust, Python là đáp án.
3. Chỉ khi mọi cổng golden đạt thì **đề xuất** bỏ `khung` khỏi luồng mặc định. Việc bỏ đó cần người dùng cho phép
   (ghi trong `kiem/de_xuat_xoa.tsv`), không tự làm.

## Trạng thái (2026-12-12)
- GD đã xác nhận bảng này (dòng `XAC_NHAN_GD` ở đầu file). GD-9.1 (lệnh `xuong xuat`, `xuong kiem`) và GD-9.2 (`khung_rs.nguoi`,
  `crates/xuong-cli/src/khung_rs.rs`) đã xong; luồng `luong/nguoi_khung.toml` đã đổi sang Rust, bản Python giữ ở `luong/nguoi_khung_py.toml`.
- Cổng `XUAT-7.1` trong `kiem/cong/xuat.toml` nay đạt.
