# KIẾN TRÚC GỘP — xưởng dựng người (Rust)

Bản gộp 7 file miền (`01`…`07`) theo `00_quy_uoc.md` và quyết định đã chốt trong `00_subchat.md` (cao nhất).
Khi file miền và file này khác nhau, **file này thắng**.
Bảng việc + đợt chạy: `CHECKLIST.md`. Câu hỏi cho người dùng: `CAU_HOI.md`.

## 1. Danh sách crate cuối cùng (37 crate mới — 4 đã có thư mục: kieu, npz, vang, nguon — + 5 crate cũ)
Tầng: crate chỉ được phụ thuộc crate ở tầng THẤP hơn (không có cạnh ngược, không vòng).

| crate | tầng | trách nhiệm (một dòng) | miền | phụ thuộc nội bộ ; ngoài |
|---|---|---|---|---|
| xuong-kieu | 0 | kiểu dùng chung, FK, LBS tham chiếu, trait xuyên miền, dữ liệu giả | LOI | — ; glam, serde (tuỳ chọn) |
| xuong-npz | 0 | đọc .npy/.npz (ghi chỉ trong test) — đã có, 15 test | LOI | — ; zip |
| xuong-vang | 1 | nạp + so đáp án golden, bảng kết quả (chỉ làm dev-dependency) | LOI | npz ; glam, serde_json |
| xuong-anh | 1 | ảnh PNG/BMP/PPM đọc–ghi, so 2 ảnh (% điểm lệch, PSNR), mipmap CPU | KIEM | kieu ; png |
| xuong-glb | 1 | GLB: ghi tầng thấp (accessor, sparse) + ĐỌC ra NhanVat/UV/ảnh/vật liệu (XEM dùng chung) | XUAT | kieu ; gltf, serde_json |
| xuong-kiem-vrm | 1 | bộ kiểm VRM 1.0 tự viết, bin `kiem-vrm` (độc lập bộ ghi) | KIEM (mục XUAT-4.x) | — ; gltf, serde_json |
| xuong-nguon | 2 | newcharmorph → NhanVat glTF, máy thanh trượt, khung VRM, dữ liệu mặt/mốc | NGUON | kieu, npz ; serde_json |
| xuong-da | 2 | cài trait GanDa: LBS CSR nhanh, DQS, tâm xoay (CoR), đa luồng, cắt k theo luật | DA | kieu |
| xuong-phu | 2 | xương phụ: xoắn, bản lề, khớp cầu, ngón, nướng lên ChuyenDong | DA | kieu |
| xuong-dong | 2 | nền động tác: trait BoSinhDongTac, xoay thế giới, khớp, giới hạn | DONG | kieu |
| xuong-mat | 2 | interface mặt, bảng 52 ARKit, trộn, nướng, bảng preset VRM | MAT | kieu |
| xuong-mat-hinh | 2 | toán tử bề mặt (trắc địa, khung đỉnh, trượt/phồng/xoay/khép) | MAT | kieu |
| xuong-va-cham | 2 | cầu/viên nang, lưới băm, khoảng cách có dấu, suy collider | TOC | kieu |
| xuong-ve | 2 | bộ vẽ wgpu (cửa sổ + ngoài màn hình), vật liệu, đèn, bóng, chọn, gizmo, gắn da GPU | XEM | kieu, anh ; wgpu, winit, egui, egui-wgpu, egui-winit, bytemuck, pollster |
| xuong-bang | 2 | các bảng egui; chỉ đọc dữ liệu xem, chỉ phát `Lenh` | GD | kieu ; egui |
| xuong-xuat | 2 | trait BoXuat + bộ "glb" | XUAT | kieu, glb, anh ; serde_json |
| xuong-kiem | 2 | bin `xuong-kiem`: cổng, đo, cỡ file, đáp án cũ, biên bản | KIEM | vang, anh, npz ; toml, serde_json |
| xuong-do-da | 3 | bộ đo da, 17+6 tư thế chuẩn, cổng N/P, dò hệ số | DA | kieu, da, phu |
| xuong-dong-ik | 3 | IK hai đoạn, đặt chân, với tay, nhìn theo, bám sàn | DONG | kieu, dong |
| xuong-dong-tron | 3 | nội suy, đổi fps, trộn, chuyển tiếp, lớp, dòng thời gian | DONG | kieu, dong |
| xuong-dong-do | 3 | đo trượt/chìm/lặp/gia tốc/đối xứng, báo cáo, SVG | DONG | kieu, dong |
| xuong-mat-xuong | 3 | 83 xương rigify + lớp xương phim 150–200, trọng số | MAT | kieu, mat, mat-hinh |
| xuong-mat-vung | 3 | 8 vùng cài trait VungMat | MAT | kieu, mat, mat-hinh |
| xuong-mat-khop | 3 | khớp bảng lái theo L3, hình sửa, phối hợp | MAT | kieu, mat, mat-hinh |
| xuong-mat-tach | 3 | tách mắt/răng/lưỡi/lợi + xương riêng | MAT | kieu, mat |
| xuong-mat-song | 3 | nhìn theo, chớp, liếc, âm vị → viseme | MAT | kieu, mat |
| xuong-mat-nep | 3 | 8 vùng nếp nhăn, độ nén cạnh | MAT | kieu, mat |
| xuong-lo-xo | 3 | spring bone VRM 1.0, dt cố định | TOC | kieu, va-cham |
| xuong-pbd | 3 | vải XPBD | VAI | kieu, va-cham |
| xuong-vrm | 3 | bộ "vrm" (VRMC_vrm 1.0 + springBone 1.0) | XUAT | kieu, glb, xuat |
| xuong-xuat-web | 3 | bộ "web": nướng xương mặt, cắt K, rút khoá, thu ảnh | XUAT | kieu, glb, xuat |
| xuong-hinh-sua | 4 | hình sửa theo tư thế (RBF) — chỉ làm nếu cần | DA | kieu, da, do-da |
| xuong-dong-tac | 4 | 7 động tác (đi, thở, thử biên độ, đứng nghỉ, chạy, ngồi, quay) | DONG | kieu, dong, dong-ik |
| xuong-dong-nhap | 4 | BVH đọc/ghi, bảng tên, gán sang khung VRM | DONG | kieu, dong, dong-ik |
| xuong-toc | 4 | lưới tóc → chuỗi xương + da + collider | TOC | kieu, va-cham, lo-xo |
| xuong-vai | 5 | quần áo: kho, vừa dáng, chuyển trọng số, chống lộ da, mô phỏng | VAI | kieu, va-cham, pbd, toc, glb ; serde_json |
| xuong-app | 6 | nơi DUY NHẤT ghép mọi miền; bin `xuong-xem` | GD | tất cả ; egui, wgpu, serde_json |

Có sẵn, giữ: `xuong-loi` (lõi PLUGIN, không phải lõi kiểu), `xuong-tien-trinh`, `xuong-luong`, `xuong-cli` (tầng 6 như
app; GD-9.1 thêm lệnh `xuat`, `kiem`; GD-9.2 thêm plugin nội bộ `khung_rs.nguoi` dùng xuong-nguon + xuong-xuat). `xuong-xem` cũ: giữ trong workspace làm bản đối chiếu tới khi GD-7.2 đạt; xoá thư mục phải hỏi riêng.
Crate bị bỏ so với file miền: `xuong-gan-da` (gộp vào xuong-da + xuong-ve), `xuong-doc-glb` (gộp vào xuong-glb),
`xuong-npz` của 07 (dùng bản của LÕI).
Phụ thuộc ngoài `zip` của `xuong-npz` (người dùng chốt phương án "A", 2026-12-10): `zip` 9.9 với
`default-features = false, features = ["deflate-flate2"]` + `flate2` (`rust_backend`), CHỈ `xuong-npz` dùng. Crate kéo
theo được chấp nhận: constant_time_eq, getrandom, indexmap, equivalent, hashbrown, memchr, typed-path, windows-sys,
windows-link, zeroize, zeroize_derive, proc-macro2, quote, syn, unicode-ident, crc32fast, cfg-if, adler2, simd-adler32,
miniz_oxide. Không bật thêm tính năng nào của zip, không thêm crate khác khi chưa hỏi.

## 2. Sơ đồ tầng (mũi tên = "được dùng bởi", chỉ đi lên)
```
tầng 0  xuong-kieu   xuong-npz
           │             │
tầng 1  xuong-anh  xuong-glb  xuong-vang(npz)  xuong-kiem-vrm(chỉ crate ngoài)
           │             │            │           │(dev)
tầng 2  nguon  da  phu  dong  mat  mat-hinh  va-cham  ve(anh)  bang  xuat(glb,anh)  kiem(vang,anh,npz)
tầng 3  do-da(da,phu)  dong-ik  dong-tron  dong-do  mat-xuong  mat-vung  mat-khop  mat-tach  mat-song
        mat-nep  lo-xo(va-cham)  pbd(va-cham)  vrm(xuat)  xuat-web(xuat)
tầng 4  hinh-sua(do-da)  dong-tac(dong-ik)  dong-nhap(dong-ik)  toc(lo-xo)
tầng 5  vai(toc, pbd, glb)
tầng 6  xuong-app  ──>  bin xuong-xem   (xuong-cli gọi bin này và gọi xuong-kiem)
```
Luật phụ thuộc:
1. Crate thường: `xuong-kieu` + crate tầng 1 + crate CÙNG MIỀN ở tầng thấp hơn (TOC và VAI tính là một nhóm).
2. Không phụ thuộc phần cài đặt của miền khác. Cần trao đổi xuyên miền → trait/kiểu dữ liệu ở `xuong-kieu`.
3. Dev-dependency (chỉ để test) được dùng thêm: `xuong-vang`, `xuong-anh`, `xuong-nguon` (nạp nhân vật thật),
   `xuong-glb`, `xuong-do-da` (tư thế chuẩn + bộ đo), `xuong-dong-do`. Không crate nào trong danh sách này được
   phụ thuộc ngược lên crate dùng nó → không tạo vòng.
4. `xuong-vang` KHÔNG phụ thuộc `xuong-kieu` (API chỉ dùng glam + số nguyên thuỷ), để `xuong-kieu` dùng nó làm
   dev-dependency mà không sinh hai bản kiểu.
5. `xuong-kiem-vrm` không phụ thuộc `xuong-glb`/`xuong-xuat`/`xuong-vrm` (bộ kiểm độc lập bộ ghi, đọc bằng crate gltf).

## 3. Luật module
- `src/lib.rs` chỉ có `//!` mô tả + `pub mod …;` (+ `pub use` khi cần). Không logic.
- `src/kieu.rs` = toàn bộ interface công khai của crate (struct/enum/trait + chữ ký). `src/gia.rs` = dữ liệu giả để crate
  chạy + test ĐỘC LẬP, không cần miền khác xong. Còn lại: module con nhỏ, mỗi file một trách nhiệm.
- File < 200 dòng (trần 300), hàm < 100 dòng. Kiểm bằng `xuong-kiem co` (KIEM-1.8).
- Mục "khung crate" (DA-1.1, DONG-0.2, MAT-0.2, …) viết ĐỦ chữ ký mọi module với thân giả chạy được, khai đủ `pub mod`
  và đủ phụ thuộc trong `Cargo.toml` của crate. Sau đó không mục nào khác sửa `lib.rs`/`Cargo.toml` của crate đó;
  cần thêm module/phụ thuộc → báo agent chính, agent chính giao lại cho chủ mục khung.
- Trait ở đâu:

| trait | đặt ở | dùng bởi |
|---|---|---|
| MayHinhNguoi | xuong-kieu | NGUON cài; GD, app dùng |
| GanDa | xuong-kieu | DA cài; MAT, VAI, XEM, app dùng |
| BieuCamXuong | xuong-kieu | MAT/app cài; XUAT (vrm, web) dùng |
| BoSinhDongTac | xuong-dong | trong DONG; app gọi |
| XuongPhu | xuong-phu | trong DA; app gọi |
| DoDa | xuong-do-da | trong DA |
| VungMat | xuong-mat | trong MAT |
| TruongKc | xuong-va-cham | TOC, VAI |
| KhoDo | xuong-vai | VAI; app gọi |
| BoVe, UngDung | xuong-ve | XEM; app cài UngDung |
| Bang | xuong-bang | GD |
| BoXuat | xuong-xuat | XUAT; app, CLI dùng qua KhoBoXuat |

## 4. Quy tắc sở hữu file
1. Mỗi file có đúng MỘT mục chủ tại một thời điểm. Chuyển chủ chỉ theo phụ thuộc (mục sau chạy khi mục trước xong).
2. `xuong/Cargo.toml` gốc: chủ duy nhất **LOI-0.1** (miền LÕI). `members = ["crates/*"]` nên crate mới tự vào; mỗi
   miền tự tạo thư mục crate của mình ở mục khung và PHẢI giữ `Cargo.toml` của crate luôn hợp lệ (manifest hỏng làm
   hỏng build của mọi subchat). Phụ thuộc chung khai ở `[workspace.dependencies]` (LOI-0.1).
3. File cổng kiểm: mỗi miền một file `xuong/kiem/cong/<mien>.toml`; chủ: LOI-99.1 (loi, nguon), DA-99.1, DONG-99.1,
   MAT-99.1, TOC-99.1 (toc, vai), XEM-99.1 (xem, gd), KIEM-4.1 (xuat, kiem). Mỗi `[[cong]]` có `id` = ID mục.
4. Biên bản kiểm: `xuong/kiem/bien_ban/<ID>.toml`, chủ là agent kiểm của mục đó (mỗi ID một file).
5. Cột "trạng thái" trong `CHECKLIST.md` và file miền: CHỈ agent chính sửa, sau khi có biên bản "dat".
6. Golden: `xuong/vang_py/sinh_<mien>[_<phan>].py` → `xuong/vang/<mien>/<ca>.npz`; mỗi script và thư mục con thuộc
   đúng một mục (ghi ở file miền). Thư viện chung `xuong/vang_py/chung.py` thuộc LOI-3.2.
7. Ảnh chuẩn: `xuong/kiem/anh_chuan/<mien>/`, ảnh mới `xuong/kiem/anh_moi/` (không giữ lâu). Kết quả đo dạng bảng:
   `xuong/_thu/<mien>/…` theo file của mục.
8. Không ghi vào `bo_xuong/`, `newcharmorph/` (đáp án, chỉ đọc). Không xoá file nào khi chưa hỏi người dùng từng lần.

## 5. Bảng quyết định mâu thuẫn
| # | mâu thuẫn | quyết định | lý do |
|---|---|---|---|
| 1 | `xuong-npz` có ở 01 và 07 | Chủ là miền LÕI (NGUON-1.1/1.2, đã có 15 test); KIEM-1.1 bỏ, tiêu chí gộp vào | chốt ở 00_subchat.md; một crate một chủ |
| 2 | `xuong-gan-da` (06) trùng `xuong-da` (02) | Bỏ `xuong-gan-da`. LBS nhanh port từ `xuong-xem/da.rs` vào `xuong-da` (DA-1.2 gộp XEM-1.2); đa luồng XEM-8.2 → DA-1.9; GPU ở `xuong-ve` (XEM-8.3); `hoat.rs` bỏ (dùng LOI-2.3) | một thuật toán một chỗ; XEM chỉ vẽ |
| 3 | `xuong-doc-glb` (06) trùng `xuong-glb` (07) | Bỏ `xuong-doc-glb`. `xuong-glb` (XUAT) vừa ghi vừa ĐỌC ra NhanVat/UV/ảnh/vật liệu: XEM-1.3 → XUAT-8.1, XEM-3.1 → XUAT-8.2; `xuong-xem/src/doc` giữ tới khi XUAT-8.1 đạt; kiem-vrm đọc bằng `gltf` | chốt ở 00_subchat.md |
| 4 | tên `xuong-loi` | `xuong-loi` giữ nghĩa lõi plugin; lõi kiểu là `xuong-kieu`; mã miền "LOI" = lõi kiểu | không đổi tên crate đang chạy |
| 5 | golden `xuong-vang` (01) vs `xuong-kiem` (07) | Một định dạng: `xuong/vang/<mien>/<ca>.npz` (khoá `vao.*`, `ra.*`, `_mo_ta` có sha256 nguồn). So mảng ở `xuong-vang` (KIEM-1.3 gộp vào LOI-3.1, KIEM-2.1 gộp vào LOI-3.2). `xuong-kiem` chỉ chạy cổng + báo "đáp án cũ" (KIEM-1.4). Bỏ `kiem/dap_an/`, `kiem/sinh/`, `dap_an/` trong crate | một nguồn sự thật |
| 6 | f32 (01) vs f64 (03) | Kiểu lõi f32. NGUON, DONG tính f64 bên trong (glam DVec3/DQuat), ép f32 ở đầu ra. Hàm f64 nội bộ so golden ≤ 1e-9; đầu ra f32 so bằng `nguong` lõi (2e-5 m, 1e-4 rad) | glTF/GPU là f32; độ chính xác giữ bên trong |
| 7 | ảnh: `so_anh` ở xuong-ve (06) và anh.rs (07); PNG tự viết (07) vs crate png (06) | Crate mới `xuong-anh` (KIEM-1.5) dùng crate `png` (đã có trong Cargo.lock, nén sẵn). XEM-2.2, XUAT-1.6 bỏ | một bộ so ảnh; PNG nhỏ, hết cần xin flate2 |
| 8 | thư mục + ngưỡng ảnh chuẩn | `xuong/kiem/anh_chuan/<mien>/`; mặc định: kênh lệch > 8/255 mới tính, ≤ 0,5 % điểm, PSNR ≥ 35 dB; cùng mã cùng máy: 0 % | 06 và 07 khác nhau |
| 9 | biến môi trường chụp | Bộ chung: `XUONG_XEM_DT, _GIAY, _GOC, _CO, _AN_BANG, _CHUP, _QUAY, _KHONG_VSYNC, _THOAT_SAU`; XEM-1.1 thêm vào crate cũ; xuong-app giữ nguyên | KIEM-1.6 và XEM dùng chung |
| 10 | `xuong/Cargo.toml` có trong XEM-1.0 | Chỉ LOI-0.1 (miền LÕI) sở hữu; `members = ["crates/*"]` nên crate mới tự vào; XEM-1.0 bỏ file này | một file một chủ (00_subchat.md) |
| 11 | trạng thái + cổng là file dùng chung | xem mục 4.3–4.5 | một file một chủ |
| 12 | 55 tên VRM ở NGUON (01), DONG/TOC/XUAT cũng cần | `enum TenVrm` ở `xuong-kieu` (LOI-1.8); NGUON-4.1 chỉ còn ánh xạ rigify→VRM | ba miền dùng chung |
| 13 | cắt K ở 3 nơi (LOI-1.4, DA-1.7, XUAT-2.4) | `Da::cat_k` (sắp ổn định) là cắt đơn giản duy nhất; DA-1.7 = cắt theo luật (giữ xương sửa); XUAT-2.4 chỉ đóng gói CSR → mảng K (bội 4, u8/u16) | khớp Python một chỗ |
| 14 | lấy mẫu hoạt ảnh ở LOI-2.3, DONG-5.1, xem | HoatAnh: `xuong-kieu::doi_hoat`; ChuyenDong: `xuong-dong-tron`; cả hai dùng `toan::slerp_ngan` của lõi | không lặp thuật toán |
| 15 | trục bản lề cần cho DA-3.13 và DONG-1.2 | `khop_tn.rs` ở lõi (LOI-2.5): trục bản lề tự nhiên + góc gập; DONG-1.2 xây phần mượt trên đó | DA không được phụ thuộc DONG |
| 16 | bộ tư thế thử: 17 (DA) + 6 (TOC/VAI) | Một thư viện `xuong-do-da::tu_the_chuan` (DA-3.13) có cả 6 tư thế TOC; TOC/VAI dùng dev-dep | không hai bộ tư thế |
| 17 | vòng `xuong-phu` ↔ `xuong-do-da` | `tim_he_so.rs` chuyển sang `xuong-do-da` (DA-2.9) | phá vòng |
| 18 | MAT-7.3 phụ thuộc "DA-mặt nạ" (không mục nào làm) | MAT tự tính mặt nạ vùng mặt + luật B1 trong MAT-4.4; bỏ phụ thuộc | MAT sở hữu trọng số mặt |
| 19 | MAT, TOC, VAI cần dữ liệu NGUON chưa có mục | Mục mới NGUON-7.1 (L3 33 hình, 93 nhóm đầu, vật liệu từng mặt, 48 mốc mặt, khớp rigify dạng tổ hợp đỉnh), NGUON-7.2 (13 mốc thân) | yêu cầu chưa được đáp ứng |
| 20 | lò xo/va chạm: XUAT muốn kiểu ở lõi, TOC định nghĩa riêng | Kiểu dữ liệu lò xo + va chạm ở `xuong-kieu`; TOC tính, XUAT ghi JSON. Chỉ VRM 1.0 (bỏ 0.x ở TOC-3.7) | XUAT không phụ thuộc TOC |
| 21 | biểu cảm xương mặt cho XUAT | trait `BieuCamXuong` ở lõi; mục mới MAT-7.4: bảng ARKit → 18 preset VRM | XUAT không phụ thuộc MAT |
| 22 | vật liệu, ảnh, nhóm lưới (06, 07) | `MoTaVatLieu`, `AnhRgba8`, `Anh`, `NhomLuoi` ở lõi; `NhanVat.nhom` | XEM, XUAT, VAI dùng chung |
| 23 | ngưỡng tổng trọng số: 1e-6 (DA, XUAT), 1e-5 (LOI, TOC), 1e-4 (MAT) | Một ngưỡng `nguong::TONG_TRONG_SO = 1e-5` | f32 cộng 8–15 ô không đạt 1e-6 chắc chắn |
| 24 | LBS Antonia: DA-1.2 ≤ 1e-5 m vs LOI-2.2 ≤ 2e-5 m | Theo LOI-2.2: max ≤ 2e-5 m, RMS ≤ 5e-6 m | cùng phép tính |
| 25 | trễ thanh trượt 150 ms (GD-2.3) vs CoR 3 s (DA-1.5), dung 150 ms (NGUON-4.5) | Khi kéo: lưới nghỉ + LBS với khung cũ, ≤ 50 ms; khung xương + CoR tính lại ở luồng nền, xong ≤ 3,5 s sau khi thả | hai ngưỡng không cùng đạt được |
| 26 | GD-7.1 "ghép mọi miền" quá lớn cho một agent | Tách: GD-7.1 thân+khung+cảnh, GD-7.3 da, GD-7.4 mặt, GD-7.5 tóc+vải, GD-7.6 động tác+xuất; file `ghep/<tang>.rs` riêng | một agent một tầng |
| 27 | `chup.rs` có 3 chủ (XEM-1.4, 2.2, 7.1); `tep.rs` 2 chủ (GD-4.1, 4.2) | XEM-1.4 giữ `chup.rs` (BMP/PPM); XEM-7.1 file mới `chup_lon.rs`; GD-4.2 sở hữu `nang_cap.rs`, `tu_luu.rs` | một file một chủ |
| 28 | kiem-vrm dựng mẫu bằng bộ ghi XUAT-1.3 | 7 mẫu viết JSON + byte tay; bỏ phụ thuộc XUAT-1.3 | bộ kiểm độc lập |
| 29 | tóc sợi XEM-5.1 không có nguồn dữ liệu | XEM-5.1 tuỳ chọn, không chặn; XEM-5.2 (tóc thẻ) chỉ cần XEM-4.1 | không kéo dài đường găng |
| 30 | "bản Python mới nhất" ở DA-0.1, DONG-0.1 | GHEP-0.3 chốt bản Python một lần cho mọi miền: `xuong/vang/CHOT_PYTHON.md` (đã có); DA-0.1 bỏ | một lần chốt |
| 31 | script đo da nằm ở thư mục nháp (dễ mất) | GHEP-0.2 chép `scratchpad\soi\`, `scratchpad\kiem\` vào `bo_xuong/_thu/soi_py/` (đã làm, chờ kiểm) | giữ bằng chứng |
| 32 | golden ghi vào `bo_xuong/` (MAT-0.3) hoặc trong crate (DA, DONG) | Mọi golden: `xuong/vang_py/sinh_*.py` → `xuong/vang/<mien>/` | Python đáp án chỉ đọc |
| 33 | ChuyenDong thiếu meta (03) | thêm `meta: BTreeMap<String,String>` (giá trị là JSON) | như `kieu.py` |
| 34 | trait `DiemDaDeChan` (03 → DA) | Hoãn; DONG đo trên điểm tì xương | tránh phụ thuộc chéo |
| 35 | `Lenh::ApMau` cần kiểu của app | `DuAnTomTat` định nghĩa ở `xuong-bang::kieu` | tránh vòng bang → app |
| 36 | VAI chưa có "lớp đồ" (GD-3.4 cần) | thêm `lop: LopDo` vào `Manh`/`BoDo` (VAI-0.2) | báo xung đột lớp |
| 37 | DONG-8.1, MAT, TOC cần nhân vật thật | dùng dev-dep `xuong-nguon` hoặc golden `xuong/vang/nguon/bx_*.npz` | không phụ thuộc cài đặt lúc chạy |
| 38 | mỗi miền thiếu mục viết file cổng | 6 mục mới `<MIEN>-99.1` | KIEM-4.2 cần cổng mọi miền |

## 6. Bổ sung interface lõi (`xuong-kieu`), giao cho LOI-1.1 (chữ ký) và mục ghi bên phải (thân hàm)
| bổ sung | yêu cầu từ | mục làm |
|---|---|---|
| `enum TenVrm` (55 tên VRM 1.0) + `ten()`, `tu_ten()`, `bat_buoc()`, `ben()`, `doi_ben()`, `cha_chuan()`; `BoKhung.ten_vrm: Vec<(TenVrm, usize)>` | DONG, TOC, XUAT, NGUON | LOI-1.8 |
| `KhopDinh { chi_so: Vec<u32>, trong_so: Vec<f32>, lech: Vec3 }` + `vi_tri(&[Vec3])` | MAT, NGUON | LOI-1.8 |
| `NhomLuoi { tam: Range<u32>, vat_lieu: u32, loai: LoaiBe }`, `enum LoaiBe { Da, Mat, Rang, Luoi, Loi, Toc, Vai, Khac }`; `NhanVat.nhom` | XEM, XUAT, MAT | LOI-1.8 (+ kiểm ở LOI-1.5) |
| `MoTaVatLieu` (PBR thuần dữ liệu), `AnhRgba8`, `enum Anh { Ma { byte, mime }, Tho(AnhRgba8) }` | XEM, XUAT | LOI-1.8 |
| `KhopLoXo, ChuoiLoXo, Cau, VienNang, HinhVaCham, BoVaCham` (thuần dữ liệu, nghĩa VRMC_springBone 1.0) | TOC, XUAT | LOI-1.8 |
| trait `GanDa { fn chuan_bi(&mut self, nv: &NhanVat); fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]); }` | DA, MAT, VAI, XEM | LOI-1.8 (DA cài) |
| trait `BieuCamXuong { fn so(&self) -> usize; fn ten(&self, i) -> &str; fn xuong_mat(&self) -> &[usize]; fn tu_the(&self, i, ra: &mut TuThe); }` | XUAT | LOI-1.8 |
| `MayHinhNguoi::thanh_doi_xuong(&self, k) -> bool` (thanh có làm khung xương bẩn không) | GD | LOI-1.1 (NGUON-3.4 cài) |
| `ChuyenDong.meta: BTreeMap<String, String>` | DONG | LOI-1.6 |
| `toan::slerp_ngan(a, b, t)` (chọn bán cầu) | DONG, XEM | LOI-1.2 |
| `khop_tn::{truc_ban_le_tu_nhien(k, i) -> Vec3, goc_gap(k, the_gioi, i) -> f32}` | DA, DONG | LOI-2.5 |
| `ke::ke_dinh(tam, n) -> (Vec<u32>, Vec<u32>)` (kề đỉnh CSR) | MAT, TOC | LOI-2.5 |
| `bam::bam_f32(&[f32]) -> u64` (FNV-1a trên bit) | TOC, VAI, KIEM | LOI-2.5 |
| `nguong::TONG_TRONG_SO = 1e-5`, `Da::kiem` dùng hằng này | mọi miền | LOI-1.4 |
| `#[derive(Clone, Debug, PartialEq)]` mọi kiểu; feature `serde` tuỳ chọn | GD | LOI-1.1 |
Không nhận (đã có tương đương): `DaCsr` u16 (giữ `Da` u32), `nghi` f64 (giữ f32), ô `bo_sung` (dùng `NhanVat.ghi_chu`),
kênh hình theo tên (HoatAnh dùng chỉ số), `cuc_bo()` (= `tu_the_khung`), `LenhCam`/`Doan` (ở lại `xuong-ve`).

## 7. Quy trình "agent tác giả + agent kiểm độc lập"
1. Agent chính giao cho tác giả: ID, việc, tiêu chuẩn pass, danh sách file sở hữu, file miền + `KIEN_TRUC.md`.
2. Tác giả chỉ sửa file sở hữu; chạy `cargo test -p <crate>` (+ cổng của mục nếu `xuong-kiem` đã có). Xong → báo.
3. Agent kiểm là agent MỚI: chỉ nhận ID + tiêu chuẩn pass + danh sách file (không nhận tóm tắt của tác giả); không sửa
   code; chạy cổng của mục và `xuong-kiem co`; đọc code đối chiếu luật module; ghi `xuong/kiem/bien_ban/<ID>.toml`
   (`ket_luan = "dat"|"truot"`, `so_do`, `ly_do`, `ngay`). Trượt → danh sách lỗi về cho tác giả (tối đa 3 vòng, sau đó
   báo agent chính).
4. Chỉ biên bản "dat" mới cho phép agent chính đánh "xong". Bộ kiểm VRM (XUAT-4.x) do agent KHÁC agent viết XUAT-3.x,
   chỉ đọc đặc tả VRM 1.0.
5. Trước khi có `xuong-kiem` (đợt 0–2), cổng của mục là lệnh ghi trong cột pass (`cargo test -p …`, script Python).

## 8. Build song song (một thư mục build chung — theo 00_subchat.md)
- Cargo khoá thư mục build khi đang build: hai lệnh cargo trên cùng `xuong/target` chạy lần lượt, không song song thật.
- Mỗi subchat tối đa 6 subagent viết song song, nhưng tối đa **2 agent chạy cargo cùng lúc**; chỉ
  `cargo check -p <crate mình>` rồi `cargo test -p <crate mình>`; không `--workspace`, không tạo `target-*` riêng.
- Giảm nghẽn: viết xong cả mục rồi mới build; `check` trước `test`; agent Python/tài liệu không tính hạn mức;
  crate wgpu/egui (`xuong-ve`, `xuong-bang`, `xuong-app`) chỉ build khi thật cần vì biên dịch lâu.
- Đo tốc độ (`--release`, `--ignored do_`) chỉ lúc chốt đợt, một agent. `cargo test --workspace` chỉ phiên điều phối
  chạy khi chốt đợt. sccache dùng chung theo `~/.cargo/config.toml`.
