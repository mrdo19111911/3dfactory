# Hợp đồng: app hiện đúng trên Windows (không cửa sổ đen, có tên, có biểu tượng)

Lời người dùng 18/12 ~18:50 (nguyên văn): "sao khi tôi mở app, có tới 2 cửa sổ cùng mở, trong đó có 1 cái cmd không cần thiết. app mở ra không có tên gọi, không có icon gì hết, không có thumbnail ở taskbar?"

## Nguyên nhân gốc (agent chính đo trên bản 1812e đang chạy, pid 44904, và trong mã)
1. Cửa sổ đen: tệp exe là chương trình console (PE subsystem = 3). `crates/xuong-app/src/main.rs` không có `windows_subsystem`. Windows tự mở console cho mọi lần chạy ngoài terminal (bấm đúp, Start-Process). Đóng console là app tắt theo. Mọi bản trước đều vậy.
2. Không biểu tượng: cửa sổ app (lớp `Window Class`, tiêu đề `xưởng`) có ICON_BIG = 0, ICON_SMALL = 0, biểu tượng lớp = 0; exe không có tài nguyên biểu tượng. `crates/xuong-ve/src/cua_so.rs:30` tạo cửa sổ bằng `Window::default_attributes().with_title(..).with_visible(..)`, không đặt biểu tượng. Không có `build.rs`, không có tệp `.ico` nào trong dự án.
3. Không tên: exe không có thông tin phiên bản (FileDescription, ProductName rỗng) ⇒ Windows chỉ hiện tên tệp `xuong-app-1812e`; tiêu đề cửa sổ là chữ thường `xưởng`.
4. Hình thu nhỏ trên thanh tác vụ: cửa sổ CÓ đăng ký (WS_EX_APPWINDOW, không TOOLWINDOW, không NOREDIRECTIONBITMAP). CHƯA tìm ra lý do riêng; kiểm lại sau khi sửa 1–3.
Có sẵn, không cần tải gì: winit 0.30.13 (`with_window_icon`, Windows: `with_taskbar_icon`), `rc.exe` ở `C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe`.

## X-1 Không còn cửa sổ đen
`main.rs`: `#![cfg_attr(windows, windows_subsystem = "windows")]`. Để chữ in ra terminal (`--help`, lỗi đối số) vẫn thấy khi chạy từ cmd / PowerShell: đầu `main` gọi `AttachConsole(ATTACH_PARENT_PROCESS)` qua khai báo `extern "system"` tự viết (không thêm crate), đặt trong một mô-đun nhỏ của thư viện (`main.rs` chỉ gọi một dòng). Chuyển hướng ra tệp (`> log 2>&1`) phải vẫn hoạt động: mọi kịch bản thử ẩn dựa vào đó.

## X-2 Biểu tượng cửa sổ
Cửa sổ có biểu tượng ở thanh tiêu đề, thanh tác vụ, Alt-Tab: `with_window_icon` + `with_taskbar_icon` (Windows). Dữ liệu ảnh do app đưa vào qua cấu hình cửa sổ của `xuong-ve` (crate vẽ không tự biết biểu tượng của app). Ảnh nhúng bằng `include_bytes!` dạng RGBA thô, không giải mã lúc chạy, không thêm crate.

## X-3 Biểu tượng + tên trong tệp exe
`crates/xuong-app/build.rs` (mới, ≤ 60 dòng): tìm `rc.exe` (biến `XUONG_RC`, không có thì bản mới nhất trong `Windows Kits\10\bin\*\x64`), biên dịch `tai_nguyen/xuong.rc` ra `OUT_DIR`, phát `cargo:rustc-link-arg-bins=<tệp .res>` (chỉ bin, không ảnh hưởng test). Không tìm thấy `rc.exe` ⇒ `cargo:warning` rồi dựng tiếp (app vẫn chạy, chỉ thiếu biểu tượng tệp). `xuong.rc`: ICON + VERSIONINFO (FileDescription = tên app, ProductName = tên app, FileVersion / ProductVersion từ `CARGO_PKG_VERSION`). Tệp `.rc` lưu mã hoá mà `rc.exe` đọc đúng tiếng Việt (kiểm bằng cách đọc lại FileDescription từ exe).

## X-4 Tệp ảnh (`crates/xuong-app/tai_nguyen/`)
`xuong.ico` (16, 24, 32, 48, 64, 256), `xuong_64.rgba` (64×64 RGBA thô cho X-2), `xuong_256.png` (để người xem duyệt), kèm script sinh ra chúng (Python chỉ dùng thư viện chuẩn) đặt ở `crates/xuong-app/tai_nguyen/sinh_bieu_tuong.py`. Hình mặc định: ô vuông bo góc màu xanh nhấn của app, bên trong là hình người đơn giản dạng ký hiệu (đầu tròn + thân, kiểu biển chỉ dẫn; không chi tiết cơ thể), nét trắng, rõ ở cỡ 16 px. Người dùng thay hình sau bằng cách thay tệp.

## X-5 Tên app
Một hằng `TEN_APP` trong `xuong-app` dùng cho tiêu đề cửa sổ; `xuong.rc` ghi cùng chữ đó. **ĐÃ CHỐT 18/12 ~19:00, người dùng gõ nguyên văn: `3Dfactory`** (viết đúng như vậy: số 3, chữ D hoa, "factory" thường, liền nhau). Tiêu đề cửa sổ, FileDescription, ProductName đều là `3Dfactory`; tệp `tai_nguyen/xuong.rc` (đang ghi `Xưởng nhân vật`) phải sửa theo. Tên tệp exe và tên bin KHÔNG đổi.

## X-6 Nhật ký
Nhóm `mo_app`: một dòng ghi tên app, có / không biểu tượng cửa sổ, có gắn được console cha hay không.

## X-7 Test / kiểm (tiêu chí xong)
1. Exe dựng bằng profile `thu`: PE subsystem = 2.
2. Đọc lại từ exe: FileDescription = tên app (đúng dấu tiếng Việt), có tài nguyên biểu tượng.
3. Chạy cửa sổ ẩn ngoài màn hình (`XUONG_XEM_AN_CUA_SO=1 XUONG_XEM_NGOAI_MAN_HINH=1 …`): dò bằng user32 (chỉ đọc) thấy ICON_BIG và ICON_SMALL của cửa sổ khác 0; KHÔNG có cửa sổ lớp `ConsoleWindowClass` nào thuộc tiến trình.
4. `xuong-app.exe --help > tệp`: tệp có nội dung, mã thoát 0; đối số sai: mã thoát 2, lỗi nằm trong tệp stderr.
5. Một kịch bản thử ẩn có sẵn chạy lại: rc = 0, log đầy đủ như trước.
6. Test đơn vị: ảnh RGBA đúng 64 × 64 × 4 byte; hằng tên không rỗng.
7. Cổng GD-8.1 và mọi test hiện có không đổi; không cảnh báo biên dịch mới.
Không kiểm được bằng máy (để người dùng nhìn): hình thu nhỏ khi rê chuột lên thanh tác vụ.
