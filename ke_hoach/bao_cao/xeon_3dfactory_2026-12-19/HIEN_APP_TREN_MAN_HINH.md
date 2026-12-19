# Hiện ba app (AST, XCE, Humanoit) trên màn hình xeon — 2026-12-19

## Gốc: vì sao người thử không thấy
Đo trong phiên màn hình (tác vụ lên lịch chạy một lần, chỉ ghi cửa sổ có tiêu đề khớp từ khoá):
- Trước khi sửa chỉ có **1 cửa sổ Chrome hiện**, tiêu đề "XCE · Studio 4.3 - Google Chrome" (cửa sổ có tab). AST và Humanoit **không có cửa sổ nào**; nếu có thì chỉ là tab lẫn trong cửa sổ đó, không ai thấy. Máy chủ cả ba đều sống, chỉ nghe 127.0.0.1.
- Lối tắt chỉ nằm trong thư mục con `Desktop\Thu app 3D\`, trên Desktop chỉ có `3Dfactory.lnk`.
- Cửa sổ 3Dfactory (pid 3812) đang hiện, không thu nhỏ.
Kết luận: trang mở thành tab lẫn trong cửa sổ Chrome sẵn có (hoặc không mở), lối tắt khuất trong thư mục con.

## Đã sửa
| Tệp (trên xeon) | Sửa | Bản sao lưu |
|---|---|---|
| `H:\thu_app_3d\mo_cua_so_app.ps1` (mới) | mở địa chỉ bằng `chrome.exe --app=<địa chỉ>` (tìm Chrome qua registry App Paths, không có thì `start` như cũ) | — |
| `H:\thu_app_3d\xce_ast\cong_cu\mo_ast.ps1` | 2 chỗ `Start-Process <url>` → gọi helper | `.truoc_hien` |
| `H:\thu_app_3d\xce_ast\_vo_xce\mo.ps1` | 2 chỗ như trên | `.truoc_hien` |
| `H:\thu_app_3d\humanoit\MO_humanoit.cmd` | đặt `HUMANOIT_KHONG_MO=1` cho node, rồi tự gọi helper mở `http://localhost:5848/editor` (vẫn tôn trọng `HUMANOIT_KHONG_MO` do người dùng đặt). `cong_cu\mo.mjs` đã thử sửa nhưng cách spawn trong node không hiện cửa sổ nên đã khôi phục nguyên bản | `MO_humanoit.cmd.truoc_hien` |
| `xce_ast\DUNG_THU.md`, `humanoit\DUNG_THU.md` | thêm đoạn "Mở app" | — |
Máy chủ đang chạy thì bấm lối tắt chỉ mở cửa sổ, không bật máy chủ thứ hai (đã thử, pid không đổi).

## Lối tắt mới (Desktop của Administrator)
`AST - Mo.lnk` (imageres.dll,18), `XCE - Mo.lnk` (imageres.dll,109), `Humanoit - Mo.lnk` (imageres.dll,68), chạy thu nhỏ. Biểu tượng cùng tên trong `Thu app 3D\` đã đổi khớp. Không đụng lối tắt nào khác.

## Kết quả đo sau khi sửa (19:14)
Cửa sổ hiện, không thu nhỏ: "AST Public", "XCE · 4.3 Character Preview", "Humanoit Editor" (cửa sổ riêng), thêm "Humanoit Editor - Google Chrome" (cửa sổ có tab cũ); 3Dfactory vẫn hiện. 4 cổng vẫn chỉ nghe 127.0.0.1, máy chủ không đổi.
Lưu ý: cửa sổ "XCE · Studio 4.3 - Google Chrome" lúc đầu biến mất giữa chừng (không phải do tôi đóng; nhiều khả năng người thử đã dùng nó để mở trang khác). Số tiến trình Chrome có `--app=` đếm ra 0 vì Chrome giao cửa sổ cho tiến trình đang chạy, nên không dùng làm thước đo.

## Tác vụ lên lịch
Đã tạo và xoá: `thu_app_3d_hien_kiem1/2/3`, `thu_app_3d_hien_mo`, `thu_app_3d_hien_hum/2`. Còn lại duy nhất `thu_app_3d_st_384` (của agent khác, không đụng).

## Quay về như cũ
Chép `*.truoc_hien` đè lên tệp gốc cùng tên; xoá 3 lối tắt mới trên Desktop; `mo_cua_so_app.ps1` có thể xoá. Tệp nháp của tôi: `H:\thu_app_3d\xce_ast\tmp\` (kiem.ps1, moi.ps1, v.v.) và `xce_ast\log\hien_kiem*.txt`.

## Chưa kiểm được
Không chụp ảnh nên không biết cửa sổ có đè lên nhau hay nằm ở màn hình nào; chưa thử bấm đúp lối tắt Desktop thật (chạy qua tác vụ tương đương `MO_*.cmd`). Mỗi lần chạy kiểm thêm một cửa sổ app trùng có thể xuất hiện (có thể có cửa sổ trùng).
