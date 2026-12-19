# Hướng dẫn dùng gói `xuong` (bản Windows, zip)

Dành cho người nhận file zip `xuong-<phiên bản>-win64.zip`. **Không cần cài Rust (cargo), Python hay Blender.**
Mọi lệnh dưới đã chạy thử thật trên bản giải nén, trong môi trường chỉ có `C:\Windows\System32`, mã thoát như ghi.

## 0. Giải nén và mở PowerShell
Giải nén zip ra một thư mục MỚI bất kỳ (ví dụ `D:\xuong`), rồi mở PowerShell **trong thư mục đó** (nơi có `xuong.exe`).
Mọi đường dẫn dưới đây tính từ thư mục này. Thay chỗ viết `<...>` bằng đường dẫn thật của bạn.
```powershell
Set-Location D:\xuong
```
Trong gói có: `xuong.exe` (dòng lệnh), `xuong-app.exe` (giao diện), `xuong-xem.exe` (cửa sổ xem), `kiem-vrm.exe` (kiểm tệp VRM),
`xuong-kiem.exe` (bộ kiểm cho người phát triển, người dùng gói thường không cần), `luong\` (luồng mẫu), `mau\gia.glb`
(người giả để thử), `plugins\` (khai báo plugin), `GIAY_PHEP_BEN_THU_BA\` (giấy phép).

Windows có thể hiện cảnh báo SmartScreen vì exe chưa ký: chọn "Thông tin thêm" rồi "Vẫn chạy" nếu bạn tin nguồn gói.

## 1. Mở giao diện với người giả
Mở cửa sổ giao diện (không cần dữ liệu thật). Muốn xem các tuỳ chọn mà không mở cửa sổ, thay `--gia` bằng `--help`:
```powershell
.\xuong-app.exe --gia
```
Trong giao diện: ba thẻ bên trái (Tạo, Chuyển động, Xương), nút **Xuất GLB…** và **Xuất VRM…** ở bảng Cài đặt & xuất.
Phím tắt: Ctrl+Z hoàn tác, Ctrl+Y làm lại, Ctrl+S lưu dự án, Space phát/dừng. Mở lại dự án đã lưu:
```powershell
.\xuong-app.exe --mo <tệp.xuong.json>
```
Bản trong gói không kèm dữ liệu nhân vật thật nên chỉ dùng được người giả (và `--nguon <tệp.npz>` nếu bạn tự có tệp nguồn).

## 2. Dựng người bằng luồng
Luồng là tệp `.toml` mô tả các bước. **Luôn thêm `--ra` với một thư mục MỚI của bạn** (không có `--ra` lệnh ghi cạnh tệp luồng).
Chỉ kiểm cú pháp, không chạy, in thứ tự bước (mã thoát 0):
```powershell
.\xuong.exe luong luong\nguoi_khung.toml --kiem
```
Dựng người giả, ra `nguoi_khung.glb` (có hoạt ảnh đi bộ), `nguoi_khung.vrm` và `nguoi_khung.json` (báo cáo) trong `ra_nguoi` (mã thoát 0; lệnh in cảnh báo "dùng NGƯỜI GIẢ" là đúng):
```powershell
.\xuong.exe luong luong\nguoi_khung.toml --ra ra_nguoi
```
Đổi động tác hoặc số xương mỗi đỉnh. Động tác: nghi, di_bo, tho, thu_bien_do, dung_nghi, chay, ngoi, quay_nguoi:
```powershell
.\xuong.exe luong luong\nguoi_khung.toml --ra ra_nguoi_ngoi --bien dong_tac=ngoi --bien k=4
```
Chạy lại cùng lệnh sẽ dùng kết quả nhớ sẵn (ghi "nhớ", 0 ms); thêm `--khong-nho` để chạy lại thật.
Liệt kê các plugin có sẵn trong gói (một số cần chương trình ngoài không kèm gói, xem mục 8):
```powershell
.\xuong.exe plugin
```

## 3. Xuất GLB, VRM, bản web
Lệnh `xuong xuat` không mở cửa sổ và **không bao giờ ghi đè**: tệp ra đã có thì báo lỗi, mã thoát 2.
Thư mục chứa tệp ra phải có sẵn, tạo một lần:
```powershell
New-Item -ItemType Directory -Force ra_glb
```
GLB (người giả, mã thoát 0):
```powershell
.\xuong.exe xuat --dang glb gia ra_glb\nguoi_gia.glb
```
GLB có hoạt ảnh đi bộ và 8 xương mỗi đỉnh:
```powershell
.\xuong.exe xuat --dang glb --clip di_bo --k 8 gia ra_glb\di_bo.glb
```
VRM 1.0 (VRM luôn cắt còn 4 xương mỗi đỉnh; lệnh in cảnh báo meta, xem mục 7):
```powershell
.\xuong.exe xuat --dang vrm gia ra_glb\nguoi_gia.vrm
```
Bản web rút gọn cho trình xem web: `--k 4` (three.js) hoặc `--k 8` (Babylon):
```powershell
.\xuong.exe xuat --dang web --k 8 gia ra_glb\nguoi_gia_web.glb
```
Dạng đủ: `xuong xuat --dang glb|vrm|web <vào> <ra>`, trong đó `<vào>` là chữ `gia`, hoặc tệp `.npz`, hoặc tệp dự án
`.xuong.json` (khi đó thêm `--gia` hoặc `--nguon <tệp.npz>`). Không có `--dang` thì theo đuôi của `<ra>`.

## 4. Kiểm tệp VRM
`kiem-vrm.exe` **chỉ dùng cho tệp `.vrm`**. Đưa GLB thường hoặc bản web vào sẽ báo `META_THIEU_VRM` (thoát 1), đúng như thiết kế.
Mã thoát: 0 đạt, 1 có lỗi, 2 sai đường dẫn hoặc không đọc được. Thêm `--json` nếu muốn máy đọc:
```powershell
.\kiem-vrm.exe ra_glb\nguoi_gia.vrm
```
Kết quả thử thật: `0 lỗi, 0 cảnh báo`.

## 5. Xem tệp GLB bằng `xuong-xem`
`xuong-xem.exe` trong gói là bản dựng mới (ngày 12/12): mở cửa sổ 3D, gắn da bằng CPU, tệp được theo dõi (có bản mới ghi đè
thì tự nạp lại), không đưa tệp thì hiện nhân vật giả. Có thêm chế độ chụp ảnh tự động điều khiển bằng biến môi trường
`XUONG_XEM_*` (không đặt biến nào thì chạy như bình thường; đặt sai cú pháp thì in cảnh báo rồi bỏ qua biến đó).
Hướng dẫn nhanh (không mở cửa sổ): `.\xuong-xem.exe --help`. Mở cửa sổ xem người giả hoặc một tệp GLB:
```powershell
.\xuong-xem.exe
.\xuong-xem.exe ra_glb\nguoi_gia.glb
```
Các biến người dùng gói dùng được (đặt trong cùng cửa sổ PowerShell, ví dụ `$env:XUONG_XEM_CO = "640x480"`):
- `XUONG_XEM_CHUP=<tệp .png|.bmp|.ppm>`: chụp khung hình ra tệp; có `XUONG_XEM_THOAT_SAU` thì chụp ở khung cuối rồi thoát,
  không có thì chụp ở khung thứ 60 rồi vẫn chạy tiếp (cửa sổ phải đóng tay).
- `XUONG_XEM_THOAT_SAU=<giây>` hoặc `<n>k` (ví dụ `10k` = đúng sau 10 khung): tự đóng.
- `XUONG_XEM_CO=<rộng>x<cao>` (điểm ảnh vật lý, ảnh ra đúng cỡ đó), `XUONG_XEM_AN_BANG=1` (không vẽ bảng điều khiển),
  `XUONG_XEM_AN_CUA_SO=1` (cửa sổ ẩn, không hiện lên màn hình).
- `XUONG_XEM_GOC=truoc|ben|sau` (đặt góc nhìn), `XUONG_XEM_GIAY=<t>` (dừng hoạt ảnh ở giây t), `XUONG_XEM_DT=<giây>` hoặc `<a>/<b>`
  (mỗi khung tiến đúng một bước, để hai lần chụp ra cùng từng byte), `XUONG_XEM_KHONG_VSYNC=1` (tắt vsync để đo tốc độ).

Ví dụ chụp ảnh người giả ra tệp, không hiện cửa sổ, tự thoát (đã chạy thử ở máy dựng: in "đã chụp khung 10", thoát mã 0, ra ảnh PNG
320x240; cần có card đồ hoạ chạy được Vulkan/DX; chưa thử ở máy sạch):
```powershell
$env:XUONG_XEM_AN_CUA_SO = "1"; $env:XUONG_XEM_AN_BANG = "1"; $env:XUONG_XEM_CO = "320x240"
$env:XUONG_XEM_DT = "1/60"; $env:XUONG_XEM_GIAY = "0.25"; $env:XUONG_XEM_THOAT_SAU = "10k"
$env:XUONG_XEM_CHUP = "$PWD\anh_gia.png"
.\xuong-xem.exe
```
Xoá biến sau khi dùng để lần mở cửa sổ thường không bị ảnh hưởng: `Remove-Item Env:XUONG_XEM_*`.

## 6. Giấy phép
Giấy phép bên thứ ba: tệp `GIAY_PHEP_BEN_THU_BA.md` (tổng hợp) và thư mục `GIAY_PHEP_BEN_THU_BA\` (mỗi crate một thư mục,
chứa nguyên văn giấy phép). Số liệu bản gói và mã sha256 từng tệp: `GOI.json`, `BANG_SHA256.txt`. Tài liệu cho người có mã nguồn: `HUONG_DAN_NGUON.md`.
Kiểm gói không bị sửa (PowerShell, ví dụ một exe; so với dòng tương ứng trong `BANG_SHA256.txt`):
```powershell
Get-FileHash xuong.exe -Algorithm SHA256
```

## 7. Điều cần biết (còn giữ chỗ)
- **Meta VRM** (tên model, tác giả, giấy phép sử dụng) còn là giá trị giữ chỗ `CHO_NGUOI_DUNG`; lệnh xuất VRM in cảnh báo. Gói này
  chưa có lệnh để điền; tệp VRM ra chỉ dùng để thử, chưa đủ để phát hành khi chưa điền.
- Người thật (dữ liệu nhân vật) **không kèm trong gói**; mọi ví dụ ở đây dùng người giả.
- `xuong-app.exe` chưa mở được tệp `.glb` (dùng `xuong-xem.exe`).
- Gói này do máy phát hành chạy thử, chưa ai bấm thử các cửa sổ giao diện ở máy sạch.

## 8. Sự cố thường gặp
| Hiện tượng | Nguyên nhân | Cách xử |
|---|---|---|
| `lỗi đĩa ... The system cannot find the path` khi xuất | thư mục chứa tệp ra chưa có | `New-Item -ItemType Directory -Force <thư mục>` rồi chạy lại |
| `tệp đã có, không ghi đè` (thoát 2) | tệp ra đã tồn tại | đặt tên tệp ra khác |
| `kiem-vrm` báo `META_THIEU_VRM` | đưa GLB thường vào | chỉ kiểm tệp `.vrm` |
| `kiem-vrm` thoát 2 | sai đường dẫn | kiểm lại đường dẫn tệp |
| Lệnh `xuong plugin` có plugin không chạy được | `bonedry`, `hullyeah`, `jolteon`, `sculta` là chương trình ngoài không kèm gói; `humancreator`, `khung` cần Python và mã nguồn | dùng luồng `nguoi_khung.toml` và `xuong xuat`, không cần các plugin này; muốn dùng thì tự đặt biến `XUONG_SRC` hoặc `SP4_GOC` (xem `plugins\README.md`) |
| `xuong-app.exe` không mở/đứng hình | thiếu card đồ hoạ hỗ trợ | thử `xuong-app.exe --help` (không cần cửa sổ); báo lỗi kèm thông tin máy cho người phát hành |
| Windows chặn exe | SmartScreen | "Thông tin thêm" rồi "Vẫn chạy" nếu tin nguồn gói |
| Nhân vật quay lưng trong Unity | glTF nhìn về +z | xoay gốc 180° quanh trục y (chi tiết `HUONG_DAN_XUAT.md`) |
