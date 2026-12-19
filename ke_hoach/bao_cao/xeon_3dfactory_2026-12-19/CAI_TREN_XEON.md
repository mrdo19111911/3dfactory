# Cài 3Dfactory (exe 1812h) lên máy xeon — 2026-12-19

## Kết quả
- App **đang mở trên màn hình xeon**: pid 3812, mở lúc 17:21:06 (giờ xeon). Phiên màn hình số 1 (console, Administrator).
  Kiểm lúc 17:21:38 từ chính phiên đó: tiêu đề cửa sổ `3Dfactory`, có phản hồi, đang hiện, không thu nhỏ, khoảng 290 MB RAM.
  Ngoài cửa sổ app không có cửa sổ đen nào có tiêu đề.
- Nhật ký của app trên xeon trùng với lần chạy ở máy dựng (10:05 cùng ngày): 67 kiểu tóc tệp, ẩn 5 mã; chân tóc 69 kiểu, 0 lỗi;
  Antonia 709 thanh, 36.030 đỉnh, 52 núm mặt, chia mặt mi/mày "có", 7 kiểu tóc, 2 món đồ, 7 clip.
  Tóc mở đầu `white_hair_arraged_to_one_side_with_bones` đặt đúng như ở máy dựng (co 0,9615, đẩy 215 đỉnh, xa nhất 14,3 mm).
  Không có dòng thiếu tệp hay lỗi. stderr ghi card: `Radeon RX 580 Series (Dx12)`.
  Độ trễ khung hình p50 khoảng 19,5 ms.
- Exe: SHA-256 ở xeon `AC2EED27…4FDF75`, trùng bản gốc. Exe có đúng 1 biểu tượng nhúng (`ExtractIconEx` = 1), và kiểu chương trình là GUI (subsystem 2) nên tự nó không mở cửa sổ đen.

## App tìm dữ liệu thế nào (bằng chứng trong mã)
- Gốc dữ liệu đọc từ biến **`SP4_GOC`**; nếu không có biến thì dùng cứng `D:\single-person-v4`. Xem `crates/xuong-app/src/ghep/mod.rs:52-55`.
  Xeon không có ổ D:, nên mình **đặt `SP4_GOC`** trong tệp mở app. Không cần `subst`, và không kèm DLL nào vì xeon đã có sẵn vcruntime140, vcruntime140_1 và msvcp140 trong System32.
- Các tệp app đọc, tính từ `SP4_GOC`:
  - nhân vật `newcharmorph\du_lieu\antonia_e.npz`: `ung_dung_chay.rs:69,175`;
  - `antonia_e.toc.npz`: `ghep/mat_mi_soi.rs:165`;
  - mặt: `nhan_vat_A\charmorph\tai\CharMorph\data\characters\Antonia\` và `thu_vien_net\ra\truot1\mau.npz` (`xuong-nguon/src/doc_mat.rs:44-48`);
  - danh mục tóc `xuong/toc_tep/danh_muc.toml`, có thể đổi bằng biến `XUONG_TOC_TEP` (`ghep/toc_tep.rs:19-21,121-126`);
  - `chan_toc.toml` nằm cạnh danh mục tóc;
  - trong danh mục, mỗi kiểu có `tep`, `anh`, `dau_mau`; mốc của đầu mẫu là `<đầu mẫu>.moc.toml` (`ghep/toc_xuyen_tam.rs:29-30,118`);
  - tóc mở đầu `models/white_hair_…glb` (`ung_dung_chay.rs:84-91`, `xuong-toc/src/kieu.rs:124,130`);
  - đồ: `xuong/do_mac/` (`ghep/vai_that.rs:106-116`), `xuong/do_lot/` (`ghep/do_lot.rs:83`), `quan_ao/_ket_qua.json` (`ghep/vai_that.rs:143-144`);
  - gói `xuong/goi`, có thể đổi bằng `XUONG_GOI` (`xuong-goi/src/lib.rs:120-130`).
- Nơi app ghi: thư mục `%USERPROFILE%\.xuong\`, gồm `xuong.log`, `nhat_ky\`, `tu_luu\`, `du_an\`, `xuat\` (`tu_luu.rs:39-40`, `ung_dung_chay.rs:57-66,187,193`).
  Tệp mở app đặt `USERPROFILE=H:\thu_app_3d\3Dfactory\nha` chỉ cho tiến trình app, nên mọi thứ app ghi nằm trong thư mục cài.
  Mình cũng tạo sẵn `nha\AppData\Local\{NVIDIA\DXCache, AMD\DxCache}`, theo mẹo tránh treo trước khung hình đầu trong handoff tóc.
- Tên card đồ hoạ chỉ in ra stderr (`xuong-ve/src/thiet_bi.rs:48`), nên tệp mở app chuyển stderr vào `nha\.xuong\stderr_<giờ>.txt`.
- Chuỗi trong exe khớp các đường trên. Đã soi bằng PowerShell, tìm `newcharmorph/du_lieu/antonia_e.npz`, `XUONG_TOC_TEPxuong/toc_tep/danh_muc.toml`, `bra.glbpanties.glb`.

## Đã chép (tar qua ssh, khoảng 34 giây)
- `H:\thu_app_3d\3Dfactory\xuong-app-1812h.exe` (24,5 MB).
- `H:\thu_app_3d\3Dfactory\du_lieu\`: 208 tệp, **347,5 MB**, giữ nguyên đường dẫn tương đối như dưới `D:\single-person-v4`.
  Danh sách sinh bằng `scratchpad\xeon_3df\liet_ke.py`. Thành phần:
  - 2 npz newcharmorph (38 MB);
  - thư mục CharMorph Antonia (36 tệp, 39 MB);
  - `mau.npz`;
  - 2 GLB trong `models\`;
  - `xuong\toc_tep\` (2 tệp);
  - GLB tóc trong `glb_khop_v2`, ảnh và đầu mẫu (có `.moc.toml`) trong `glb\` của `xuong\ngoai\makehuman_toc\`, tất cả do danh mục trỏ tới;
  - `xuong\do_mac\` (50 MB), `xuong\do_lot\`, `xuong\goi\` (18 toml);
  - `quan_ao\_ket_qua.json` cùng `gloria__bo_cong_so.glb` và `quiet__do_chien.glb`.
- Không chép: tệp `.moc.toml` của hai GLB trong `models\` vì ở máy dựng cũng không có. Nhật ký xeon không báo thiếu.
- Lưu ý: `danh_muc.toml` hiện tại có giờ sửa 10:07, muộn hơn exe (02:32). Exe vẫn đọc được 67 kiểu, 0 lỗi. Các GLB trong `glb_khop_v2` cũ hơn exe.
- Toàn thư mục cài trên xeon: 232 tệp, 371 MB, gồm log và các script phụ.

## Tệp do mình viết ở xeon (đều trong `H:\thu_app_3d\3Dfactory\`)
- Tệp chính:
  - `mo_3Dfactory.vbs`: đặt `SP4_GOC`, `USERPROFILE` và thư mục làm việc. Sau đó mở PowerShell **ẩn**, và PowerShell gọi `Start-Process` exe với cửa sổ thường, ghi stdout và stderr ra tệp.
  - `HUONG_DAN.md`
  - `dang_chay.txt`
- Script phụ, giữ lại để chạy lại:
  - `cai_dat.ps1`: tạo thư mục `nha`, tạo lối tắt, kiểm hash;
  - `kiem.ps1` và `kiem_an.vbs`: kiểm cửa sổ trong phiên màn hình;
  - `chay_tac_vu.cmd`: tạo tác vụ, chạy, rồi xoá;
  - `sau_chay.ps1`: soi log, ghi `dang_chay.txt`.
- Lối tắt:
  - `C:\Users\Administrator\Desktop\3Dfactory.lnk` và `Desktop\Thu app 3D\3Dfactory.lnk`: đích `wscript.exe "H:\thu_app_3d\3Dfactory\mo_3Dfactory.vbs"`, thư mục làm việc `H:\thu_app_3d\3Dfactory`, biểu tượng `xuong-app-1812h.exe,0`. Đã đọc ngược thuộc tính.
  - `Desktop\Thu app 3D\3Dfactory - Huong dan.lnk`: mở `HUONG_DAN.md` bằng notepad.

## Lệnh chính (chạy từ máy này)
```
cmd /c "tar -cf - -C D:\single-person-v4 -T danh_sach.txt | ssh xeon "tar -xf - -C H:\thu_app_3d\3Dfactory\du_lieu""
cmd /c "tar -cf - -C D:\single-person-v4\xuong\target\release xuong-app-1812h.exe | ssh xeon "tar -xf - -C H:\thu_app_3d\3Dfactory""
scp mo_3Dfactory.vbs HUONG_DAN.md cai_dat.ps1 kiem.ps1 kiem_an.vbs chay_tac_vu.cmd sau_chay.ps1 xeon:H:/thu_app_3d/3Dfactory/
ssh xeon "powershell -NoProfile -ExecutionPolicy Bypass -File H:\thu_app_3d\3Dfactory\cai_dat.ps1"
ssh xeon "H:\thu_app_3d\3Dfactory\chay_tac_vu.cmd mo mo"        # mở app trong phiên màn hình
ssh xeon "H:\thu_app_3d\3Dfactory\chay_tac_vu.cmd kiem kiem"    # ghi nha\kiem_ketqua.txt
ssh xeon "powershell ... H:\thu_app_3d\3Dfactory\sau_chay.ps1"
```
Tác vụ lên lịch đã tạo: `thu_app_3d_3df_mo` và `thu_app_3d_3df_kiem` (`/sc once /it /ru Administrator`, chế độ "Interactive only").
Cả hai **đã xoá** ngay sau khi chạy. Kiểm lại thì còn 0 tác vụ `thu_app_3d_3df_*`.

## Chưa kiểm được
- Chưa ai nhìn màn hình xeon và chưa có ảnh. Bằng chứng chỉ gồm tiến trình, tiêu đề cửa sổ và log.
- Chưa bấm đúp chính tệp `.lnk`. Tác vụ đã chạy đúng lệnh mà `.lnk` gọi (wscript + vbs), nhưng không đi qua `.lnk`.
  Lúc chạy cũng chưa có ai nhìn xem có cửa sổ đen thoáng hiện hay không.
- Chưa thử đổi tóc, đổi đồ, chạy hoạt ảnh hay xuất tệp trên xeon. Dữ liệu cho 67 kiểu tóc và 2 bộ đồ đã có đủ tệp.
- Driver AMD hoặc Windows có thể vẫn ghi bộ nhớ shader vào `C:\Users\Administrator\AppData\Local` thật, vì `LOCALAPPDATA` không bị đổi.

## Gỡ sạch
Đóng app bằng nút X, hoặc `taskkill /pid <pid trong dang_chay.txt>`. Sau đó xoá:
- thư mục `H:\thu_app_3d\3Dfactory\`;
- `C:\Users\Administrator\Desktop\3Dfactory.lnk`;
- `Desktop\Thu app 3D\3Dfactory.lnk` và `Desktop\Thu app 3D\3Dfactory - Huong dan.lnk`.

Không đụng gì khác trong `Thu app 3D`, vì agent XCE/AST cũng để lối tắt ở đó. Không có registry, PATH hay dịch vụ nào cần gỡ.

## Cập nhật khi có exe mới
1. Đóng app ở xeon.
2. Chép exe mới bằng lệnh tar ở trên.
3. Nếu tên tệp exe đổi, sửa tên trong `mo_3Dfactory.vbs` (một chỗ), `cai_dat.ps1` (`$exe`) và `kiem.ps1` / `sau_chay.ps1` (`-Name`). Chạy lại `cai_dat.ps1` để lối tắt lấy biểu tượng mới.
4. Nếu bản mới cần thêm dữ liệu, chạy lại `liet_ke.py` (scratchpad `xeon_3df\`) rồi tar lại `du_lieu`. Tar ghi đè các tệp cùng tên.
5. Mở lại bằng `chay_tac_vu.cmd mo mo`, rồi kiểm bằng `chay_tac_vu.cmd kiem kiem` + `sau_chay.ps1`.
