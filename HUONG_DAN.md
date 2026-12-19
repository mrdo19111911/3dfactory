# Hướng dẫn dùng xưởng `xuong` — dựng, xem, xuất, kiểm (XUAT-7.3)

Dành cho người mới. Đọc xong file này bạn làm được 5 việc: **dựng** nhân vật, **xem** nó, **xuất** ra GLB, **xuất** ra VRM/web, và
**kiểm** kết quả. Chỗ nào chưa làm được hết vì miền khác chưa xong thì ghi dấu chờ (chữ hoa, trong ngoặc vuông, bắt đầu bằng hai chữ chờ và miền) kèm cách tạm hiện có. Không có chỗ nào
được giả vờ là đã xong. Mọi lệnh dùng **PowerShell**, mỗi lệnh nằm trong một khối riêng để chép nguyên dòng. Chỗ nào ghi `<tệp.glb>`, `<tệp.npz>`, `<thư mục viewer>` là chỗ giữ chỗ: phải thay bằng đường dẫn thật (PowerShell coi dấu `<` là toán tử nên chép nguyên sẽ báo lỗi).

## Đọc trước 1 phút
- Mọi lệnh chạy trong thư mục đã giải nén (nơi có `xuong.exe`) hoặc, nếu làm từ mã nguồn, thư mục gốc của xưởng (nơi có `Cargo.toml`).
- Có hai cách dùng: (a) **bản phát hành** (giải nén file zip, không cần Python hay cargo) — khi người phát hành đưa bạn file `xuong-<phiên bản>-win64.zip`, giải nén ra một thư mục rồi bấm đúp `xuong-app.exe` là mở được giao diện;
  (b) **từ mã nguồn** (máy làm việc, cần Rust). Các ví dụ dưới là cách (b), exe nằm ở `target\release\`; với (a) bỏ phần `cargo`
  và gọi thẳng các file `.exe` trong thư mục đã giải nén.
- Đơn vị: mét. Trục: y hướng lên, mặt nhìn về +z (chuẩn glTF). Chi tiết ở `HUONG_DAN_XUAT.md`.

## Việc 1 — Dựng nhân vật
Làm theo thứ tự các bước dưới. Bước đầu build chương trình (một lần, mất vài phút), các bước sau mở giao diện hoặc dựng bằng luồng cũ.
1. Build các chương trình cần dùng. Kết quả ở `target\release\` (`xuong.exe`, `xuong-kiem.exe`, `kiem-vrm.exe`, `xuong-xem.exe`, `xuong-app.exe`):
```powershell
cargo build --release --offline -p xuong-cli -p xuong-kiem -p xuong-kiem-vrm -p xuong-app -p xuong-xem
```
2. Mở giao diện với người giả (không cần dữ liệu):
```powershell
target\release\xuong-app.exe --gia
```
3. Mở giao diện với nhân vật thật từ tệp nguồn:
```powershell
target\release\xuong-app.exe --nguon <tệp.npz>
```
4. Dựng người hoàn toàn bằng Rust, không cần Python (luồng `luong\nguoi_khung.toml`, bước `khung_rs.nguoi`; bản Python cũ còn ở `luong\nguoi_khung_py.toml` để đối chiếu). **Luôn thêm `--ra` với một thư mục MỚI của bạn**: không có `--ra` lệnh ghi vào `luong\ra\nguoi_khung\`, nơi các bài kiểm khác đang đọc. Lệnh dưới ra ba tệp trong `ra_nguoi`: `nguoi_khung.glb` (có hoạt ảnh đi bộ), `nguoi_khung.vrm` và `nguoi_khung.json` (báo cáo). Muốn chỉ kiểm cú pháp luồng, không chạy, thêm `--kiem`:
```powershell
target\release\xuong.exe luong luong\nguoi_khung.toml --ra ra_nguoi
```
Không đưa dữ liệu thì lệnh dùng **người giả** chỉ để thử, báo cáo `.json` ghi "NGƯỜI GIẢ" và có cảnh báo. Đổi động tác hoặc số xương mỗi đỉnh (chạy được với người giả):
```powershell
target\release\xuong.exe luong luong\nguoi_khung.toml --ra ra_nguoi_ngoi --bien dong_tac=ngoi --bien k=4
```
Động tác: nghi, di_bo, tho, thu_bien_do, dung_nghi, chay, ngoi, quay_nguoi. Nhân vật thật: thêm `--bien "du_lieu=<tệp.npz>"`. Chỉnh thanh thân dạng `--bien "thanh=Tên thanh=0.5"` (nhiều thanh cách nhau dấu `;`); chỉ dùng được khi có nhân vật thật, vì người giả không có thanh nào (nêu tên thanh sai lệnh báo lỗi, mã thoát 2).
Lệnh `xuong` bản `target\release` phải được build lại ở bước 1 mới có luồng này và lệnh `xuat`.

**Trong giao diện** (mở ở bước 2 hoặc 3), cột trái có ba thẻ, bấm để đổi:
- **Tạo**: Tạo thân (kéo thanh, mỗi nhóm có nút "Về mặc định"), Tạo mặt (52 núm ARKit, có ô lọc), Chọn tóc, Chọn đồ, Thư viện mẫu.
- **Chuyển động**: chọn động tác ("Không clip" = đứng nghỉ), nút Phát/Dừng, "Về đầu", ô Tốc độ.
- **Xương**: cây xương, xoay tay từng xương (nút "Về 0", "Về 0 tất cả"), nút gạt.

Dưới các thẻ luôn có bốn bảng: **Góc nhìn** (nút Trước, Bên, Sau, Vừa khung; ô Khung dây, Hiện xương), **Cài đặt & xuất**, **Thông tin** (số xương, đỉnh, thời gian gắn da, thông báo xuất) và **Báo lỗi**. Dải dưới cùng là dòng thời gian (Phát, khoá trước/sau, phóng to/thu nhỏ/Vừa).
Trong bảng **Cài đặt & xuất**: **Cách gắn da** chọn một trong LBS, DQS, CoR (đổi là hình đổi ngay); ô **Mô phỏng vải** bật/tắt mô phỏng vải; hai nút **Xuất GLB…** và **Xuất VRM…** (xem Việc 3 và 4).
**Phím tắt**: Ctrl+Z hoàn tác một bước; Ctrl+Y hoặc Ctrl+Shift+Z làm lại; Ctrl+S lưu dự án (tệp `.xuong.json`, chưa có tệp thì tự đặt tên trong thư mục `.xuong\du_an` ở thư mục người dùng); Space phát/dừng chuyển động. Kéo một thanh liền tay chỉ tính một bước hoàn tác. App cũng tự lưu mỗi 60 giây vào `.xuong\tu_luu`. Mở lại dự án đã lưu: `xuong-app.exe --mo <tệp.xuong.json>`.

## Việc 2 — Xem nhân vật
Có ba cách xem: cửa sổ riêng, trang web, hoặc chụp ảnh tự động để kiểm thử.
1. Cửa sổ xem riêng (xoay: kéo chuột; có nút đổi góc nhìn). `xuong-app.exe` chưa mở được tệp GLB (chỉ mở người giả, `--nguon`, `--mo`); muốn xem GLB hãy dùng `xuong-xem.exe`:
```powershell
target\release\xuong-xem.exe <tệp.glb>
```
2. Xem trên trình duyệt: chạy máy chủ trong thư mục chứa trang xem (thư mục `viewer` đi kèm), rồi mở `http://localhost:8010/xem_song.html`.
Không mở bằng `file://` vì trình duyệt chặn tải GLB:
```powershell
python -m http.server 8010 --directory <thư mục viewer>
```
3. Đưa một GLB lên trang xem sống:
```powershell
target\release\xuong.exe xem <tệp.glb>
```
4. Chụp ảnh tự động (cho kiểm thử): đặt các biến môi trường rồi chạy xem. Hai lần chụp cùng GLB ra cùng ảnh (cùng máy):
```powershell
$env:XUONG_XEM_CHUP='a.bmp'; $env:XUONG_XEM_GOC='truoc'; $env:XUONG_XEM_CO='512x512'; $env:XUONG_XEM_GIAY='0.5'; $env:XUONG_XEM_DT='1/60'; $env:XUONG_XEM_THOAT_SAU='10k'; $env:XUONG_XEM_AN_BANG='1'; target\release\xuong-xem.exe <tệp.glb>
```
Mỗi biến có nghĩa như sau: `XUONG_XEM_CHUP` tệp ảnh ra (chỉ nhận đuôi `.png` (PNG thật), `.bmp` hoặc `.ppm`; đuôi khác thì in cảnh báo và ghi `.bmp` cạnh đó; chụp ở khung thứ 60 rồi cửa sổ vẫn chạy tiếp, chỉ tự thoát khi có `XUONG_XEM_THOAT_SAU`), `XUONG_XEM_GOC` góc nhìn (`truoc`, `ben`, `sau` hoặc `can_mat` = cận mặt: chính diện, đầu chiếm ~70 % khung; bảng cũng có nút "Cận mặt"), `XUONG_XEM_CO` cỡ ảnh rộng x cao, `XUONG_XEM_GIAY` giây của hoạt ảnh cần chụp, `XUONG_XEM_DT` bước thời gian cố định mỗi khung (nhờ vậy hai lần chụp giống hệt nhau), `XUONG_XEM_THOAT_SAU` tự đóng sau bao nhiêu giây hoặc khung (`10k` là 10 khung), `XUONG_XEM_AN_BANG=1` ẩn các bảng. Bộ vẽ mới trong `xuong-app` còn có `XUONG_XEM_QUAY=<thư mục>;<fps>;<giây>` để quay cả dãy ảnh.
File `target\release\xuong-xem.exe` build sẵn từ trước (ngày 10 tháng 12) chưa đủ các biến này, nên hãy build lại bằng bước 1 của Việc 1 rồi mới chụp.
**Xoay và phóng khi xem**: kéo chuột trái để xoay quanh người; kéo chuột phải hoặc chuột giữa để dời; lăn con lăn để phóng to hoặc thu nhỏ; nút "Vừa khung" trong bảng Góc nhìn đưa người về giữa khung.

## Việc 3 — Xuất ra GLB
GLB là file 3D chuẩn glTF 2.0 nhị phân (lưới, xương, da, nút gạt mặt, hoạt ảnh). Bộ xuất là thư viện `xuong-xuat` (bộ tên `glb`).
File mẫu đã xuất sẵn nằm trong cây mã nguồn, thư mục `vang\xuat\` (người giả và một nhân vật thật 54 xương, 8 xương/đỉnh); các tệp này KHÔNG kèm trong gói zip (gói chỉ có `mau\gia.glb`).
1. Tạo thư mục để chứa GLB mới ghi:
```powershell
New-Item -ItemType Directory -Force ra_glb
```
2. Ghi lại các GLB do code Rust hiện tại sinh ra (đường duy nhất hiện có, không cần giao diện). Mỗi ca ghi `ra_glb\<ca>_dac.glb`
(nút gạt dạng đầy đủ), mở bằng bước 1 của Việc 2. Test cũng đo lệch lưới (phải ≤ 0,05 mm):
```powershell
$env:XUAT_B_RA='ra_glb'; cargo test --offline -p xuong-xuat --test bo_glb -- --nocapture
```
3. Nhập vào Blender/Unity/Unreal: làm theo `HUONG_DAN_XUAT.md` (Blender đã kiểm thật; Unity/Unreal chưa kiểm trên động cơ).
4. Dùng cho trình xem web three.js/Babylon: số xương mỗi đỉnh 4 (three.js) hoặc 8 (Babylon) — xem Việc 4, mục web.

Cách ngắn nhất hiện nay là lệnh `xuong xuat` (không mở cửa sổ). Lệnh dưới xuất người giả ra một GLB mới (người giả chỉ để thử):
```powershell
target\release\xuong.exe xuat --dang glb gia ra_glb\nguoi_gia.glb
```
Dạng đầy đủ: `xuong xuat --dang glb <vào> <ra>`. Phần `<vào>` là một trong ba thứ: chữ `gia` (người giả), tệp nguồn `<tệp.npz>`, hoặc tệp dự án `.xuong.json` (khi đó thêm `--nguon <tệp.npz>`, hoặc `--gia` để dùng người giả). Thêm `--clip di_bo` để GLB có hoạt ảnh đi bộ, `--k 8` để chọn số xương mỗi đỉnh. Thư mục chứa `<ra>` phải có sẵn (bước 1 ở trên đã tạo `ra_glb`). Lệnh **không bao giờ ghi đè**: tệp `<ra>` đã có thì lệnh báo lỗi và thoát với mã 2, tệp cũ giữ nguyên. Mã thoát: 0 là xong, 2 là gõ sai hoặc đã có tệp, 1 là lỗi khi tính hoặc ghi. Gõ `xuong tro-giup` để xem đủ tuỳ chọn.
**Trong giao diện**: bấm nút **Xuất GLB…** ở bảng Cài đặt & xuất. App tự chọn nơi ghi (không hiện hộp thoại): cạnh tệp dự án đang mở, chưa có thì trong thư mục `.xuong\xuat` ở thư mục người dùng; tên theo tên dự án, trùng thì thêm `_2`, `_3`. Xuất xong, bảng Thông tin hiện dòng "đã xuất ..." kèm đường dẫn; lỗi thì hiện ở bảng Báo lỗi và không ra tệp. Tệp xuất gồm cả chuyển động của động tác đang chọn.

## Việc 4 — Xuất ra VRM và bản web
**VRM 1.0** (cho VRoid, VTuber, Unity UniVRM…): thư viện `xuong-vrm`.
1. Ghi `.vrm` ra thư mục `kiem\thu_vrm\ra\` (ra `nguoi_k8.vrm`, `nguoi_phu.vrm`, `nguoi_gia.vrm`):
```powershell
cargo test --offline -p xuong-vrm --test ghi_tep_vrm
```
2. Cần biết: VRM luôn cắt **4 xương mỗi đỉnh** (lệch lưới tới 2,6 mm ở tư thế gập mạnh; cần chính xác hơn thì xuất GLB thường);
   nút nghỉ ở dáng chữ T, lưới lưu ở dáng A; có cảnh báo số đỉnh bị cắt khi ghi.
3. Thông tin tác giả/giấy phép trong VRM: `[CHỜ NGƯỜI DÙNG: điền tên tác giả và chọn giấy phép; hiện để CHO_NGUOI_DUNG]`.
4. Biểu cảm: file nhân vật thật (dữ liệu riêng, không kèm gói) chưa có biểu cảm (thiếu dữ liệu từ miền Mặt) — bộ kiểm báo `dat_thieu_bieu_cam`, không phải lỗi.

**Bản web rút gọn** (nhẹ, cho trình xem web): thư viện `xuong-xuat-web` (bộ tên `web`). Bộ này nướng xương mặt thành nút gạt,
gỡ xương mặt, cắt còn 4 hoặc 8 xương/đỉnh, rút bớt khoá hoạt ảnh, thu nhỏ ảnh ≤ 2048.
Mục tiêu cỡ: ≤ 6 MB không ảnh, ≤ 15 MB có ảnh 2048.
5. Chạy test của bộ xuất web:
```powershell
cargo test --offline -p xuong-xuat-web
```
Xuất VRM và bản web bằng lệnh (không mở cửa sổ), ra tệp mới, không ghi đè:
```powershell
target\release\xuong.exe xuat --dang vrm gia ra_glb\nguoi_gia.vrm
target\release\xuong.exe xuat --dang web --k 8 gia ra_glb\nguoi_gia_web.glb
```
Lệnh VRM in cảnh báo về tên tác giả/giấy phép còn là chỗ giữ chỗ (xem mục 3 ở trên). Với `--dang web`, `--k` là 4 (three.js) hoặc 8 (Babylon). Trong giao diện, nút **Xuất VRM…** làm như lệnh VRM; hiện chưa có nút riêng cho bản web nên dùng lệnh trên. Kiểm tệp `.vrm` vừa ra bằng `kiem-vrm.exe` (Việc 5); tệp GLB/web kiểm bằng glTF-Validator (Việc 5, mục 7).

## Việc 5 — Kiểm kết quả
Có bảy cách kiểm, từ nhanh đến toàn diện. Thoát 0 = đạt trong hầu hết lệnh dưới.
1. Kiểm file `.vrm` (bộ kiểm viết riêng theo đặc tả VRM 1.0, 0 lỗi mới đạt). CHỈ dùng cho `.vrm`: GLB thường hay bản web không có khối VRM nên báo lỗi META_THIEU_VRM (thoát 1). Thêm `--json` để máy đọc.
Thoát 0 = đạt, 1 = có lỗi, 2 = sai cú pháp/không đọc được:
```powershell
target\release\kiem-vrm.exe <tệp.vrm>
```
2. Thử bằng trình đọc thật (three-vrm trong Edge/Chrome, không cần mạng). In `DO thu_vrm_so_loi=0` là tốt:
```powershell
python kiem\thu_vrm\chay.py
```
3. Nhập thử vào Blender 5.3 và đo chiều cao/số xương (chỉ máy làm việc, có Blender). Dòng cuối `OK ...` là khớp, `LECH ...` là lệch:
```powershell
python ..\cau_hinh\chay_an_toan.py --gb 4 --min-free 0.7 --max-proc 2 --timeout 600 --log x.log -- -b --python kiem\blender_nhap.py -- <tệp.glb>
```
4. Chạy cổng đạt/trượt của một miền (hoặc một mục: thay bằng `--muc XUAT-3.8`). Bảng in ĐẠT / TRƯỢT / BỎ QUA / LỖI CHẠY, mã thoát 0 = tất cả đạt:
```powershell
target\release\xuong-kiem.exe cong --mien xuat
```
5. Kiểm cả app một lần (chạy mọi miền, ≤ 15 phút). Muốn kiểm nhanh khung thì thêm `--khung` (đọc được hết cổng, biên bản, checklist):
```powershell
python kiem\cong_tong.py
```
6. Kiểm cỡ file code (file > 300 dòng hoặc hàm > 100 dòng là lỗi):
```powershell
target\release\xuong-kiem.exe co crates\xuong-xuat
```
7. Kiểm GLB thường và bản web bằng glTF-Validator của Khronos (chạy sẵn trong `ngoai\gltf-validator`, không cần mạng; in `DO gltf_validator_so_loi=0` là tốt; sửa danh sách tệp trong `kiem\thu_gltf\chay.py` nếu muốn kiểm tệp khác):
```powershell
python -I kiem\thu_gltf\chay.py
```
Về tóc: cổng cuối `TOC-99.1` đã có trong `kiem\cong\toc.toml`; chạy riêng bằng `target\release\xuong-kiem.exe cong --mien toc`.
Phần tóc nằm ở hai crate: `xuong-toc` dựng chuỗi xương tóc có da, collider đầu/cổ/vai và tham số lò xo (`dung_toc::dung_toc`
nhận lưới tóc + thân + `CauHinhToc`, trả `KetQuaToc`); `xuong-lo-xo` là bộ mô phỏng lò xo theo VRMC_springBone 1.0 dùng để lắng tóc và đo xuyên.
Dữ liệu lò xo đưa sang bước xuất qua `xuat_lo_xo` (`XuatLoXo`). Hai model tóc dùng, đọc từ `models/`:
`white_hair_arraged_to_one_side_with_bones.glb` và `voluminous_long_ponytail_with_bones.glb`
(giấy phép CC-BY-4.0, tác giả zHairezt; bắt buộc ghi công, dòng ghi công lấy từ `NguonToc::ghi_cong`).
`[CHỜ NGƯỜI DÙNG: duyệt 12 ảnh chuẩn (KIEM-3.1)]`

## Khi gặp sự cố
| Hiện tượng | Nguyên nhân thường gặp | Cách xử |
|---|---|---|
| Trang xem trắng, console báo CORS | mở bằng `file://` | chạy máy chủ `python -m http.server` như Việc 2 |
| `kiem-vrm` thoát 2 | sai đường dẫn hoặc file không đọc được (GLB thường không có VRM: báo META_THIEU_VRM, thoát 1, đúng như thiết kế) | kiểm lại đường dẫn; thử `--json` xem lời báo |
| `cargo` báo "no matching package" | máy không có mạng | luôn thêm `--offline`; không tự tải thêm |
| Nhân vật quay lưng trong Unity | glTF mặt nhìn +z | xoay gốc 180° quanh y (xem `HUONG_DAN_XUAT.md`) |
| Cổng báo TRƯỢT mục XUAT-7.x/KIEM-3.1/KIEM-4.2 | phần miền khác chưa có | đúng như dự kiến, xem các dòng chờ miền ở trên |

## Đóng gói và dọn dẹp (chỉ người phát hành)
- Gom bản phát hành thử (chế độ khô, ra thư mục mới, không zip); ra zip thì thêm `--zip` (chỉ ra khi đủ exe, đủ giấy phép bên thứ ba
  và hết "chờ miền"; thiếu thì báo thiếu). Chi tiết ở đầu file `phat_hanh\dong_goi.py`:
```powershell
python phat_hanh\dong_goi.py --thu-sach --ra phat_hanh\ra\thu_moi
```
- Danh sách file đề xuất dọn: `kiem\de_xuat_xoa.tsv`. Mọi dòng đều ghi "cần người dùng cho phép"; không ai tự xoá.

## Đọc thêm
`HUONG_DAN_XUAT.md` (Blender/Unity/Unreal, bảng trục/tên xương), `kiem\QUY_TRINH.md` (quy trình tác giả + kiểm độc lập),
`VAI_TRO_CLI_CU.md` (phần cũ còn giữ), `ke_hoach\CHECKLIST.md` (mục nào xong/chưa).
