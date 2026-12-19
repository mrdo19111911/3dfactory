# CHECKLIST — xưởng dựng người bằng Rust (bản gộp)

Đây là file chính để duyệt và theo dõi. Chi tiết từng mục (file sở hữu, tiêu chuẩn đầy đủ) nằm trong file miền;
kiến trúc + quyết định mâu thuẫn: `KIEN_TRUC.md`; câu hỏi cho người dùng: `CAU_HOI.md`; luật subchat: `00_subchat.md`.
Chỉ phiên điều phối sửa cột trạng thái. "xong (chờ kiểm)" = đã làm, chưa có biên bản kiểm độc lập.

Cập nhật lần cuối: 2026-12-17 16:31 (sinh bằng `ke_hoach/cong_cu/`, xem README ở đó).

| trạng thái | xong | xong (chờ kiểm) | đang | chưa | bỏ | tổng |
|---|---|---|---|---|---|---|
| số mục | 324 | 0 | 0 | 24 | 18 | 366 |

## 1. Bảng tổng theo miền

| miền | số mục | xong | đang | chưa | bỏ/gộp | agent song song tối đa | file chi tiết |
|---|---|---|---|---|---|---|---|
| GHEP | 2 | 2 | 0 | 0 | 0 | 0 | `file này` |
| LOI | 20 | 20 | 0 | 0 | 0 | 0 | `01_loi_nguon.md` |
| NGUON | 27 | 24 | 0 | 3 | 0 | 3 | `01_loi_nguon.md` |
| DA | 41 | 37 | 0 | 4 | 5 | 2 | `02_da.md` |
| DONG | 43 | 40 | 0 | 3 | 0 | 2 | `03_chuyen_dong.md` |
| MAT | 46 | 44 | 0 | 2 | 0 | 2 | `04_mat.md` |
| TOC | 24 | 24 | 0 | 0 | 0 | 0 | `05_toc_vai.md` |
| VAI | 24 | 22 | 0 | 2 | 3 | 2 | `05_toc_vai.md` |
| XEM | 26 | 26 | 0 | 0 | 5 | 0 | `06_xem_giao_dien.md` |
| GD | 30 | 27 | 0 | 3 | 0 | 3 | `06_xem_giao_dien.md` |
| XUAT | 50 | 45 | 0 | 5 | 1 | 3 | `07_xuat_kiem.md` |
| KIEM | 15 | 13 | 0 | 2 | 4 | 2 | `07_xuat_kiem.md` |
| **Tổng** | **348** | **324** | **0** | **24** | 18 | — | — |

Số đợt toàn cục: 3 (đợt 0 … 2). Agent song song tối đa = 6 mỗi subchat (luật `00_subchat.md`);
cột trên đã chặn trần 6.

## 2. Các đợt toàn cục

Luật chung cho mọi đợt:
- **Mở đợt N** khi cổng đợt N−1 đạt. Tăng tốc được phép: mục của đợt N mà MỌI phụ thuộc đã có biên bản "dat" thì
  chạy sớm nếu subchat còn chỗ (đợt chỉ là mốc kiểm, không phải hàng rào cứng).
- **Cổng chung của đợt**: (1) mọi mục của đợt có biên bản `xuong/kiem/bien_ban/<ID>.toml` = "dat" (agent kiểm độc lập);
  (2) phiên điều phối chạy MỘT lần `cargo test --workspace` xanh; (3) từ đợt 3: `xuong-kiem co` sạch (tệp ≤ 300 dòng,
  hàm ≤ 100 dòng, lib.rs chỉ khai báo) và `xuong-kiem cong --muc <ID của đợt>` in 100 % ĐẠT.
- **Build**: một thư mục build chung `xuong/target` (cargo khoá thư mục khi build → các lệnh xếp hàng). Mỗi subchat
  tối đa 2 agent chạy cargo cùng lúc, chỉ `cargo check/test -p <crate mình>`. Giảm nghẽn: viết xong cả mục rồi mới
  build; `cargo check` trước `cargo test`; đo `--release` chỉ khi chốt đợt; agent Python (sinh golden) và agent tài
  liệu không tính vào hạn mức cargo. Thực tế ≈ 4–6 lệnh cargo chạy thật cùng lúc là trần có ích.

### Đợt 0 — 17 mục, tối đa 17 agent cùng lúc
- Mở khi: — (đợt đầu).
- Cổng riêng: như luật chung.
- [01] NGUON-8.1, NGUON-9.1, NGUON-9.2
- [02] DA-6.1, DA-7.1
- [03] DONG-9.1, DONG-9.2
- [05] VAI-4.1, VAI-4.2
- [06] GD-10.1, GD-10.2, GD-11.1
- [07] XUAT-9.1, XUAT-9.3, XUAT-9.5, KIEM-6.1, KIEM-6.2

### Đợt 1 — 6 mục, tối đa 6 agent cùng lúc
- Mở khi: cổng đợt 0 đạt.
- Cổng riêng: như luật chung.
- [02] DA-7.2
- [03] DONG-9.3
- [04] MAT-11.1, MAT-11.2
- [07] XUAT-9.2, XUAT-9.4

### Đợt 2 — 1 mục, tối đa 1 agent cùng lúc
- Mở khi: cổng đợt 1 đạt.
- Cổng riêng: như luật chung.
- [02] DA-7.3

Chuỗi trong cùng đợt (một agent làm lần lượt): đợt —: MAT-0.1 → MAT-0.2, KIEM-1.2 → KIEM-1.8; đợt —:
TOC-0.1 → TOC-0.2 → TOC-0.3, VAI-0.1 → VAI-0.2; đợt —: LOI-1.1 và LOI-3.1 chạy ngay sau LOI-0.1.

## 3. Đường găng (chuỗi quyết định tổng thời gian; trọng số S = 1, M = 2, L = 4)

DA-6.1 → MAT-11.2  (tổng 6 đơn vị)

Nghĩa là: MẶT là đường dài nhất (cần dữ liệu mặt NGUON-7.1 → 83 xương → lớp xương phim → 8 vùng → khớp L3 →
hình sửa → trộn → viseme). Để rút ngắn: (1) giao NGUON-7.1 sớm nhất có thể ở đợt 3; (2) các vùng MAT-5.x được viết
trên đầu giả ngay từ đợt 2 (chỉ CHẠY tiêu chuẩn thật khi MAT-4.4 xong); (3) MAT-6.1/6.3 (cỡ L) chia sẵn file theo vùng.

## 4. Mốc người dùng nhìn thấy được

| mốc | thấy gì | đợt | cổng pass |
|---|---|---|---|
| M0 | Lõi Rust khớp bản Python (bảng so in ra) | — (LOI-3.4) | `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-kieu` qua |
| M1 | Cửa sổ mới vẽ người (crate xuong-ve) giống bản cũ | — (XEM-2.1) | ảnh trong/ngoài cửa sổ lệch ≤ 0,1 % |
| M2 | Xuất GLB, mở lại được | — (XUAT-2.11) | khứ hồi ≤ 0,05 mm mọi khung |
| M3 | Bảng số "da gập khuỷu/gối/vai" chạy tự động | — (DA-3.15) | đúng số nền ± 1e-4; kết luận ĐẠT N |
| M4 | Kéo thanh trượt — người đổi ngay trong cửa sổ | — (GD-7.1) | mở ≤ 3 s; lưới đổi ≤ 50 ms khi kéo (GD-2.3) |
| M5 | Xuất VRM mở được | — (XUAT-3.8) | `kiem-vrm` 0 lỗi trên người thật |
| M6 | Người thật đi / chạy / ngồi, chân không trượt | — (DONG-8.1) | mọi động tác PASS; trượt ≤ 1 mm |
| M7 | Mặc được một cái áo (3 bộ thật) | — (VAI-3.5) | bảng xuyên/giãn; 0 đỉnh xuyên thân hiển thị |
| M8 | Tóc lắc không xuyên đầu/cổ/vai | — (TOC-3.8) | 6 tư thế: 0 đỉnh xuyên > 3 mm |
| M9 | Mặt đủ 52 nút ARKit | — (MAT-7.1) | 52/52 núm; ≤ 1,5 ms/khung |
| M10 | Bản phát hành Windows chạy ở máy sạch | — (XUAT-7.2) | zip ≤ 60 MB; luồng người → GLB + kiem-vrm 0 lỗi |
| M11 | Cổng toàn dự án xanh | — (KIEM-4.2) | mục "xong" 100 % ĐẠT, ≤ 15 phút |

## 5. Bảng mọi mục (rút gọn; đủ cột ở file miền)

Mục GHEP (phiên điều phối, không có file miền) — file sở hữu: GHEP-0.2 `bo_xuong/_thu/soi_py/` (chép từ
`scratchpad\soi\`, `scratchpad\kiem\`); GHEP-0.3 `xuong/vang/CHOT_PYTHON.md`. LOI-0.1 sở hữu `xuong/Cargo.toml` gốc (duy nhất).

| ID | việc | tiêu chuẩn pass (rút gọn) | phụ thuộc | cỡ | đợt | trạng thái |
|---|---|---|---|---|---|---|
| LOI-0.1 | Cargo gốc: members = crates/*, phụ thuộc chung | `cargo metadata` thấy mọi crate trong crates/; chỉ LÕI sửa tệp này | — | S | — | xong; Cargo.toml có members = crates/* (kiểm: `xuong/kiem/bien_ban/LOI-0.1.toml`) |
| GHEP-0.2 | Chép script đo da vào bo_xuong/_thu/soi_py/ | đủ tệp, sha256 trùng bản nháp | — | S | — | xong (kiểm: `xuong/kiem/bien_ban/GHEP-0.2.toml`) |
| GHEP-0.3 | Chốt bản Python làm đáp án | `xuong/vang/CHOT_PYTHON.md` có sha256; pytest bo_xuong qua | — | S | — | xong; vòng 2 đạt (kiểm: `xuong/kiem/bien_ban/GHEP-0.3.toml`) |
| LOI-1.1 | Interface lõi đầy đủ, thân giả | `cargo check -p xuong-kieu`; trait object-safe; Trs::DON_VI = I | LOI-0.1 | M | — | xong; tác giả: bao_cao/loi_interface.md; thân còn todo! ở 1.2–2.5 (kiểm: `xuong/kiem/bien_ban/LOI-1.1.toml`) |
| LOI-1.2 | toan.rs: quaternion, khung, slerp | 1000 quat ≤ 1e-6; golden loi/toan ≤ 1e-6 | LOI-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-1.2.toml`) |
| LOI-1.3 | khung.rs: BoKhung | 6 test từ chối; vi_tri ≤ 1 µs | LOI-1.1 | S | — | xong; người kiểm đo vi_tri 35,3 ns (kiểm: `xuong/kiem/bien_ban/LOI-1.3.toml`) |
| LOI-1.4 | da.rs: Da CSR, cat_k | cat_k(4) khớp Python; tổng w ±1e-5 | LOI-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-1.4.toml`) |
| LOI-1.5 | luoi.rs: NhanVat kiểm | kiem() bắt đủ 5 loại lỗi | LOI-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-1.5.toml`) |
| LOI-1.6 | chuyen_dong.rs + meta | nghi() = đồng nhất; kiem() 3 test | LOI-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-1.6.toml`) |
| LOI-1.7 | trait MayHinhNguoi | `Box<dyn MayHinhNguoi>` biên dịch | LOI-1.1 | S | — | xong; tác giả: object-safe, có test `Box<dyn …>` (kiểm: `xuong/kiem/bien_ban/LOI-1.7.toml`) |
| LOI-1.8 | TenVrm, KhopDinh, vật liệu, lò xo, trait | 55 tên, 15 bắt buộc; khứ hồi tên đúng | LOI-1.1 | M | — | xong; tác giả: viết thật + test (loi_interface.md) (kiểm: `xuong/kiem/bien_ban/LOI-1.8.toml`) |
| LOI-2.1 | dong_hoc.rs: FK | golden gia_fk ≤ 1e-5 m, ≤ 1e-4 rad | LOI-1.2, LOI-1.3, LOI-1.4, LOI-1.5, LOI-1.6 | M | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-2.1.toml`) |
| LOI-2.2 | lbs.rs: LBS tham chiếu | Antonia max ≤ 2e-5 m, RMS ≤ 5e-6; ≤ 15 ms | LOI-2.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-2.2.toml`) |
| LOI-2.3 | doi_hoat.rs: HoatAnh ↔ ChuyenDong | khứ hồi ≤ 1e-6; lấy mẫu = khung ≤ 1e-6 | LOI-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-2.3.toml`) |
| LOI-2.4 | gia.rs: người giả lõi | trùng golden gia_fk ≤ 1e-6 | LOI-1.2, LOI-1.3, LOI-1.4, LOI-1.5, LOI-1.6, LOI-1.7 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-2.4.toml`) |
| LOI-2.5 | khop_tn, ke_dinh, bam_f32 | trục ⟂ 1e-6; gập 90 ± 0,01°; kề đúng 100 % | LOI-1.2, LOI-1.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-2.5.toml`) |
| LOI-3.1 | crate xuong-vang (so golden) | 6 test + NaN trượt; bảng kết quả in ra | NGUON-1.2 | M | — | xong; 15 test + 2 doctest (kiểm: `xuong/kiem/bien_ban/LOI-3.1.toml`) |
| LOI-3.2 | chung.py ghi golden | `--tu_thu` OK; chạy 2 lần trùng bit; có sha256 | — | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-3.2.toml`) |
| LOI-3.3 | sinh_loi.py: 4 golden lõi | ≤ 60 s, 4 tệp, ≤ 15 MB | LOI-3.2, GHEP-0.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-3.3.toml`) |
| LOI-3.4 | Test golden lõi bắt buộc | `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-kieu` qua | LOI-2.1, LOI-2.2, LOI-2.3, LOI-2.4, LOI-3.1, LOI-3.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-3.4.toml`) |
| LOI-3.5 | Tài liệu + ví dụ lõi | cargo doc 0 cảnh báo; ≥ 3 doc-test qua | LOI-3.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-3.5.toml`) |
| LOI-99.1 | Cổng loi.toml + nguon.toml | mỗi mục ≥ 1 cổng; `xuong-kiem cong --mien loi` chạy | KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/LOI-99.1.toml`) |
| NGUON-1.1 | xuong-npz (miền LÕI): kiểu + đọc npy | 10 dtype + 0 chiều + rỗng; lỗi rõ tên | LOI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-1.1.toml`) |
| NGUON-1.2 | npz.rs: zip, deflate, zip64 | antonia_d 43 khoá khớp; nạp ≤ 300 ms | NGUON-1.1 | M | — | xong; antonia_d thật có 41 khoá, tiêu chuẩn ghi 43 (kiểm: `xuong/kiem/bien_ban/NGUON-1.2.toml`) |
| NGUON-2.1 | Khung crate xuong-nguon | `cargo check -p xuong-nguon` | LOI-1.1, NGUON-1.1 | S | — | xong; crate xuong-nguon mới là khung rỗng (kiểm: `xuong/kiem/bien_ban/NGUON-2.1.toml`) |
| NGUON-2.2 | doc_ncm: đọc nhân vật newcharmorph | 385 thanh, 36 030 đỉnh, 54 xương; ≤ 300 ms | NGUON-1.2, NGUON-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-2.2.toml`) |
| NGUON-2.3 | tham_so: JSON thanh trượt | 9 tệp đọc đúng; ghi-đọc khứ hồi bằng nhau | NGUON-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-2.3.toml`) |
| NGUON-2.4 | doc_bo_xuong: nạp npz Python | đỉnh/nghi ≤ 1e-6 sau đổi trục | NGUON-1.2, NGUON-2.1, NGUON-5.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-2.4.toml`) |
| NGUON-2.5 | gia.rs: nhân vật nguồn giả | chạy qua MayHinh + dung không tệp ngoài | NGUON-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-2.5.toml`) |
| NGUON-3.1 | thanh.rs: trọng số morph | golden trong_so ≤ 1e-12 | NGUON-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-3.1.toml`) |
| NGUON-3.2 | may.rs: cộng hình theo thanh | golden ≤ 1e-9 m; dat_thanh ≤ 1 ms | NGUON-3.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-3.2.toml`) |
| NGUON-3.3 | khop + tu_the_ncm | golden tu_the ≤ 1e-9; ≤ 25 ms | NGUON-2.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-3.3.toml`) |
| NGUON-3.4 | MayHinh qua trait lõi | ≤ 1e-6; đủ 385 thanh; thanh_doi_xuong đúng | NGUON-3.2, NGUON-4.5, NGUON-5.1, LOI-1.7 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-3.4.toml`) |
| NGUON-4.1 | ánh xạ rigify → TenVrm | golden ten_vrm bằng tuyệt đối | NGUON-2.1, LOI-1.8 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-4.1.toml`) |
| NGUON-4.2 | khung_luat: thứ tự, đầu/đuôi | golden khung ≤ 1e-9; vòng lặp → lỗi | NGUON-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-4.2.toml`) |
| NGUON-4.3 | khung_truc: trục xương nghỉ | nghi ≤ 1e-9; đối xứng ≤ 1e-6 | NGUON-2.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-4.3.toml`) |
| NGUON-4.4 | da_csr: da nguồn → Da | K {0,4,8} chỉ số tuyệt đối; w ≤ 1e-6 | NGUON-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-4.4.toml`) |
| NGUON-4.5 | dung: ghép ra NhanVat glTF | golden dung ≤ 1e-5 m; ≤ 150 ms | NGUON-3.2, NGUON-3.3, NGUON-4.1, NGUON-4.2, NGUON-4.3 … (+2) | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-4.5.toml`) |
| NGUON-4.6 | tư thế Python → ChuyenDong | LBS lõi so Python ≤ 2e-5 m | NGUON-4.5, LOI-2.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-4.6.toml`) |
| NGUON-5.1 | doi_truc: Python → glTF | det = 1; khứ hồi ≤ 1e-12 | NGUON-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-5.1.toml`) |
| NGUON-5.2 | hinh_tu_thanh: thanh → Hinh | delta ≤ 1e-7; TO_HOP → lỗi rõ | NGUON-2.1, NGUON-5.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-5.2.toml`) |
| NGUON-6.1 | sinh_nguon_hinh.py | ≤ 90 s; mỗi tệp ≤ 8 MB | LOI-3.2, GHEP-0.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-6.1.toml`) |
| NGUON-6.2 | sinh_nguon_khung.py | ≤ 120 s; mỗi tệp ≤ 8 MB | LOI-3.2, GHEP-0.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-6.2.toml`) |
| NGUON-6.3 | Test golden + đo NGUỒN | bắt buộc qua; mọi ngưỡng ms đạt | NGUON-2.2, NGUON-2.3, NGUON-2.4, NGUON-2.5, NGUON-3.4 … (+6) | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-6.3.toml`) |
| NGUON-7.1 | dữ liệu mặt: L3, nhóm, khớp, mốc | đủ 33/93/48; golden ≤ 1e-6 | NGUON-1.2, NGUON-5.1, LOI-1.8, LOI-3.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-7.1.toml`) |
| NGUON-7.2 | 13 mốc thân có tên | đối xứng ≤ 1 mm; cách da ≤ 5 mm | NGUON-2.2, NGUON-5.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/NGUON-7.2.toml`) |
| NGUON-8.1 | Meta-morph: bảng ánh xạ age/mass/tone → thanh Antonia + 3 thanh meta trong UI | kéo 1 meta đổi ≥ 15 thanh theo cặp hệ số; chế độ tương đối/tuyệt đối; golden mới cho máy thanh | — | M | 0 | chưa; duyệt 2026-12-16 |
| NGUON-9.1 | Combo morph 2^n: hình sửa theo tổ hợp thanh (corrective shape key kiểu CharMorph) | định nghĩa ≥ 3 tổ hợp có dữ liệu; hai thanh cùng kéo = hình đơn + hình sửa (≤ 1e-5 so golden); thanh = 0 thì hình sửa = 0; tổ hợp chưa khai không tốn thời gian; kéo thanh ≤ 50 ms | NGUON-1.2 | M | 0 | chưa; duyệt 2026-12-17 (Bậc 4, đợt 2); có ích ngay với 1 nhân vật |
| NGUON-9.2 | Alt topology: lưới thay thế (ít đỉnh/đổi topology) dùng chung dữ liệu morph | ánh xạ đỉnh lưới thay → lưới gốc; morph/trọng số chuyển sang lưới thay lệch ≤ 1 mm; chọn lưới trong app; khứ hồi về lưới gốc trùng bit | NGUON-1.2 | L | 0 | chưa; duyệt 2026-12-17 (Bậc 4, đợt 2); GẦN NHƯ CẦN nhân vật thứ 2 (đã hoãn, xem CAU_HOI.md "Đã trả lời") nên làm sau nhân vật 2 nếu không có lưới thay riêng |
| DA-0.1 | ~~Chốt Python~~ gộp vào GHEP-0.3 | — | — | S | — | bỏ |
| DA-0.2 | golden xương phụ (Python) | < 120 s; 17 tư thế; có sha256 nguồn | GHEP-0.3, LOI-3.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-0.2.toml`) |
| DA-0.3 | golden bộ đo (Python) | tái tạo SOI_DA ≤ 0,001 V; số đếm trùng | GHEP-0.2, GHEP-0.3, LOI-3.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-0.3.toml`) |
| DA-1.1 | Khung crate xuong-da | ống 1 xương: LBS = biến đổi cứng ≤ 1e-6 | LOI-1.1 | S | — | xong; tác giả: cargo test -p xuong-da 6 qua; đang kiểm độc lập (kiểm: `xuong/kiem/bien_ban/DA-1.1.toml`) |
| DA-1.2 | LBS CSR nhanh (port từ xem) | golden ≤ 2e-5 m; trùng bản cũ từng bit; ≤ 2 ms | DA-1.1, DA-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.2.toml`) |
| DA-1.3 | DQS | vặn 180°: r/r0 ≥ 0,98; q ≡ −q | DA-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.3.toml`) |
| DA-1.4 | Tâm xoay tối ưu, bản thô | tâm trên trục ≤ 1 mm; tất định | DA-1.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.4.toml`) |
| DA-1.5 | Tâm xoay nhanh | lệch bản thô ≤ 1e-6 m; Antonia ≤ 3 s | DA-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.5.toml`) |
| DA-1.6 | Áp tâm xoay mỗi khung | gập 120°: V/V0 ≥ 0,97; ≤ 3 ms/khung | DA-1.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.6.toml`) |
| DA-1.7 | Cắt k theo luật | k=4: w cắt ≤ 3 %, lệch ≤ 1 mm | DA-1.1, DA-2.7 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.7.toml`) |
| DA-1.8 | So sánh 3 cách gắn, chốt | SO_SANH_GAN_DA.md đủ 17 × 4 × 10 ô | DA-1.2, DA-1.3, DA-1.4, DA-1.5, DA-1.6, DA-3.15 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.8.toml`) |
| DA-1.9 | Đa luồng + pháp tuyến nhanh | trùng 1 luồng từng bit; 500k đỉnh ≤ 4 ms | DA-1.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-1.9.toml`) |
| DA-2.1 | Khung crate xuong-phu | dữ liệu giả trùng Python ≤ 1e-9 | LOI-1.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-2.1.toml`) |
| DA-2.2 | Trọng số bộ ba | golden ≤ 1e-6; tổng 1 ± 1e-5 | DA-2.1, DA-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-2.2.toml`) |
| DA-2.3 | Luật xương phụ mặc định | 8 xoắn, 4 bản lề, 4 khớp cầu như Python | DA-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-2.3.toml`) |
| DA-2.4 | Xương xoắn | góc vặn ≤ 1e-5 rad, liên tục | DA-2.2, DA-2.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-2.4.toml`) |
| DA-2.5 | Sửa bản lề khuỷu/gối | đỉnh ≤ 1e-5 m ở 45–140° | DA-2.2, DA-2.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-2.5.toml`) |
| DA-2.6 | Khớp cầu vai/háng | trùng golden; V/V0 ± 1e-4 | DA-2.2, DA-2.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-2.6.toml`) |
| DA-2.7 | Chuỗi xương phụ + nướng | 110 xương; nướng trùng golden; ≤ 0,2 ms | DA-2.4, DA-2.5, DA-2.6 | S | — | xong; Python mới có 174 xương, tiêu chuẩn còn ghi 110 (kiểm: `xuong/kiem/bien_ban/DA-2.7.toml`) |
| DA-2.8 | Nới vùng trộn của múi | khuỷu 120°: lồi ≤ 8 mm, nếp ≤ 15 | DA-2.5, DA-3.15 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-2.8.toml`) |
| DA-2.9 | Dò hệ số theo nhiều chỉ số | ≥ 3 chỉ số tốt hơn, không tệ > 5 % | DA-2.7, DA-2.8, DA-3.15 | M | — | bỏ (kiểm: `xuong/kiem/bien_ban/DA-2.9.toml`) |
| DA-2.10 | Xương sửa đốt ngón | nắm tay đạt cổng P | DA-2.5, DA-3.15 | M | — | bỏ (kiểm: `xuong/kiem/bien_ban/DA-2.10.toml`) |
| DA-3.1 | Khung crate xuong-do-da | trụ kín: thể tích lệch ≤ 0,5 % | LOI-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.1.toml`) |
| DA-3.2 | Vùng/họ xương | tập tam giác trùng golden 100 % | DA-3.1, DA-0.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.2.toml`) |
| DA-3.3 | Thể tích kín | golden ≤ 1e-4 tương đối | DA-3.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.3.toml`) |
| DA-3.4 | Thể tích toàn thân | giả ≤ 0,5 %; ghi số nền | DA-3.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.4.toml`) |
| DA-3.5 | Bán kính lát | golden ≤ 1e-4 | DA-3.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.5.toml`) |
| DA-3.6 | Tam giác lật | số đếm trùng golden 17 tư thế | DA-3.1, DA-0.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.6.toml`) |
| DA-3.7 | Cây hộp bao (BVH) | trùng vét cạn 100 % | DA-3.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.7.toml`) |
| DA-3.8 | Tự xuyên | trùng golden; ≤ 50 ms/tư thế | DA-3.7, DA-0.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.8.toml`) |
| DA-3.9 | Cạnh giãn/co | trùng golden | DA-3.1, DA-0.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.9.toml`) |
| DA-3.10 | Nếp gắt mới | trùng golden | DA-3.1, DA-0.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.10.toml`) |
| DA-3.11 | Độ gồ mỏm | golden ≤ 0,05 mm | DA-3.1, DA-0.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.11.toml`) |
| DA-3.12 | Đối xứng trái/phải | ≤ 0,05 mm; giả 1 mm đo 1 ± 0,01 | DA-3.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.12.toml`) |
| DA-3.13 | 17 + 6 tư thế chuẩn | góc ± 0,5°; trục ≤ 1° | DA-3.1, LOI-2.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.13.toml`) |
| DA-3.14 | Ngưỡng N/P + đo nền | đủ 17 × 10 ô; NEN.md | DA-3.13 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.14.toml`) |
| DA-3.15 | Cổng da + báo cáo | ra đúng số nền ± 1e-4; ≤ 10 s | DA-3.2, DA-3.3, DA-3.4, DA-3.5, DA-3.6 … (+9) | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-3.15.toml`) |
| DA-4.1 | (tuỳ) Hình sửa: kích + RBF | RBF đúng mẫu ≤ 1e-9 | DA-2.9 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DA-4.1.toml`) |
| DA-4.2 | (tuỳ) Sinh + nướng hình sửa | lệch đích ≤ 0,1 mm; ≤ 8 hình/khớp | DA-4.1, DA-1.6, DA-3.15 | L | — | bỏ (kiểm: `xuong/kiem/bien_ban/DA-4.2.toml`) |
| DA-5.1 | Cổng trên 3 dáng người | bảng 3 × 17 × 10; không NaN | DA-3.15, NGUON-4.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-5.1.toml`) |
| DA-5.2 | Chốt cấu hình da mặc định | đạt cổng P ≥ 90 % ô | DA-1.8, DA-2.9, DA-2.10, DA-5.1 | S | — | bỏ (kiểm: `xuong/kiem/bien_ban/DA-5.2.toml`) |
| DA-99.1 | Cổng da.toml | mỗi mục ≥ 1 cổng; `--mien da` chạy | KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DA-99.1.toml`) |
| DA-6.1 | Nướng xương phụ vào GUI (tầng Xuong, xuong-phu::them_mac_dinh) | công tắc trong Cài đặt, mặc định theo quyết định miền DA; bật: khuỷu/gối/vai ra 51·20·37; kéo thanh ≤ 50 ms | — | M | 0 | chưa; duyệt 2026-12-16 |
| DA-7.1 | Nguồn ảnh da thật có giấy phép sạch (CC0/CC-BY) đặt ở ngoai/<ten>/ + NGUON.md | mỗi bộ ảnh có NGUON.md (URL chính thức, giấy phép, tác giả, sha256 từng tệp khớp); tải từ nguồn chính thức; ≥ 3 tông da khác nhau; không có tệp MB-Lab, không có tệp của Epic; ≤ 60 MB tổng | — | S | 0 | chưa; duyệt 2026-12-17 (Bậc 4, đợt 2); CHỈ da vùng thường: KHÔNG làm quầng vú, bộ phận sinh dục, lông vùng kín; chế độ người lớn mặc định TẮT |
| DA-7.2 | Shader da dùng ảnh da (thay màu thủ tục), vẫn giữ nút gạt + RGB chỉnh màu da | nút gạt bật/tắt ảnh da; tắt = như cũ bit-by-bit; RGB chỉnh kẹp trong dải màu da người thật (bảng dải ghi trong mục); đổi RGB ≤ 50 ms; chụp 3 tông da qua XUONG_KICH_BAN khớp ảnh chuẩn | DA-7.1 | M | 1 | chưa; duyệt 2026-12-17 (Bậc 4, đợt 2); CHỈ da vùng thường: KHÔNG làm quầng vú, bộ phận sinh dục, lông vùng kín; chế độ người lớn mặc định TẮT |
| DA-7.3 | Kho vật liệu da (chọn/lưu/nạp vật liệu da trong Cài đặt) | ≥ 6 vật liệu đi kèm, mỗi cái có ảnh nhỏ; chọn = 1 bước hoàn tác; lưu vật liệu riêng khứ hồi trùng bit; vật liệu hỏng báo rõ | DA-7.2 | M | 2 | chưa; duyệt 2026-12-17 (Bậc 4, đợt 2); CHỈ da vùng thường: KHÔNG làm quầng vú, bộ phận sinh dục, lông vùng kín; chế độ người lớn mặc định TẮT |
| DONG-0.1 | golden chuyển động (Python) | ≥ 12 npz; có sha256 nguồn | GHEP-0.3, LOI-3.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-0.1.toml`) |
| DONG-0.2 | Khung 6 crate chuyển động | build + test 6 crate xanh; lib.rs chỉ pub mod | LOI-1.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-0.2.toml`) |
| DONG-0.3 | Khung người giả 54 xương | đối xứng ≤ 1e-12 | DONG-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-0.3.toml`) |
| DONG-1.1 | Hướng, xoay thế giới, tra xương | golden < 1e-9; đổi roll không đổi hướng | DONG-0.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-1.1.toml`) |
| DONG-1.2 | Khớp bản lề | < 1e-9 rad; góc đạt ± 0,01° | DONG-1.1, DONG-0.1, LOI-2.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-1.2.toml`) |
| DONG-1.3 | Xương đòn, tay, đế chân | golden < 1e-9; nâng 150° ± 0,01° | DONG-1.1, DONG-0.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-1.3.toml`) |
| DONG-1.4 | Giới hạn khớp | 30 ca đúng; 0 khung vượt | DONG-1.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-1.4.toml`) |
| DONG-2.1 | IK hai đoạn | 1000 ca < 1e-9; 10⁵ lần < 20 ms | DONG-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-2.1.toml`) |
| DONG-2.2 | Quỹ đạo bước chân | golden < 1e-9 | DONG-1.3, DONG-0.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-2.2.toml`) |
| DONG-2.3 | Đặt chân theo đích | cổ chân sai ≤ 0,1 mm | DONG-2.1, DONG-1.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-2.3.toml`) |
| DONG-2.4 | Tay với điểm đích | 500 đích: sai ≤ 1 mm; pole ± 2° | DONG-2.1, DONG-1.2, DONG-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-2.4.toml`) |
| DONG-2.5 | Nhìn theo điểm | lệch ≤ 1°; kẹp đúng giới hạn | DONG-1.1, DONG-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-2.5.toml`) |
| DONG-2.6 | Bám sàn hậu xử lý | trượt 30 mm → ≤ 2 mm | DONG-2.3, DONG-1.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-2.6.toml`) |
| DONG-3.1 | Đi bộ có đáp gót | golden; trượt ≤ 1 mm; < 10 ms/clip | DONG-2.2, DONG-2.3, DONG-1.2, DONG-1.3 | L | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-3.1.toml`) |
| DONG-3.2 | Thở | golden; gia tốc ≤ 2 m/s² | DONG-1.1, DONG-1.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-3.2.toml`) |
| DONG-3.3 | Thử biên độ khớp | golden; góc đạt ± 0,1° | DONG-1.2, DONG-1.3, DONG-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-3.3.toml`) |
| DONG-3.4 | Gối chân trụ duỗi thẳng | gối trụ 1–6°; tắt = Python | DONG-3.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-3.4.toml`) |
| DONG-4.1 | Đứng nghỉ dồn trọng | trọng tâm trong đế 100 % khung | DONG-2.3, DONG-1.4, DONG-7.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-4.1.toml`) |
| DONG-4.2 | Chạy | pha bay ± 2 %; gia tốc ≤ 250 | DONG-2.2, DONG-2.3, DONG-3.1 | L | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-4.2.toml`) |
| DONG-4.3 | Ngồi xuống / đứng lên | chạm ghế ± 5 mm; chân trượt ≤ 1 mm | DONG-2.3, DONG-1.4, DONG-7.4 | L | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-4.3.toml`) |
| DONG-4.4 | Quay người tại chỗ | hướng cuối ± 1°; trượt ≤ 2 mm | DONG-2.2, DONG-2.3, DONG-2.5 | L | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-4.4.toml`) |
| DONG-4.5 | Đăng ký 7 động tác | đủ 7; thiếu xương → lỗi đúng tên | DONG-3.1, DONG-3.2, DONG-3.3, DONG-3.4, DONG-4.1 … (+3) | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-4.5.toml`) |
| DONG-5.1 | Nội suy + đổi fps | 30→60→30 khứ hồi ≤ 1e-9 | DONG-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-5.1.toml`) |
| DONG-5.2 | Trộn nhiều clip | w = 0/1 y gốc; trượt ≤ 3 mm | DONG-5.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-5.2.toml`) |
| DONG-5.3 | Chuyển tiếp clip | gia tốc mối ≤ 1,5 × hai clip | DONG-5.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-5.3.toml`) |
| DONG-5.4 | Xếp lớp + mặt nạ | lớp nghỉ → không đổi ≤ 1e-12 | DONG-5.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-5.4.toml`) |
| DONG-5.5 | Dòng thời gian | cắt + ghép = gốc; nướng < 20 ms | DONG-5.2, DONG-5.3, DONG-5.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-5.5.toml`) |
| DONG-6.1 | Đọc BVH | 6 tệp giả đúng; 1 MB < 50 ms | DONG-0.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-6.1.toml`) |
| DONG-6.2 | BVH ↔ ChuyenDong | khứ hồi ≤ 1e-6 rad; Blender ≤ 0,1 mm | DONG-6.1, DONG-1.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-6.2.toml`) |
| DONG-6.3 | Bảng tên xương → VRM | 4 bộ tên: 100 % bắt buộc đúng | DONG-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-6.3.toml`) |
| DONG-6.4 | Gán sang khung VRM | hướng đoạn ≤ 1° TB, ≤ 3° max | DONG-6.2, DONG-6.3, DONG-1.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-6.4.toml`) |
| DONG-6.5 | Sau khi nhập | trượt ≤ 3 mm; 0 khung vượt | DONG-6.4, DONG-2.6, DONG-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-6.5.toml`) |
| DONG-7.1 | Đo trượt + chìm | 30 mm đo 30 ± 0,1 | DONG-0.2, DONG-0.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-7.1.toml`) |
| DONG-7.2 | Đo lặp kín + gia tốc | bắt gai > 4; con lắc ≤ 1 % | DONG-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-7.2.toml`) |
| DONG-7.3 | Đo đối xứng, giới hạn, IK | lệch 5 mm đo 5 ± 0,01 | DONG-1.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-7.3.toml`) |
| DONG-7.4 | Trọng tâm | đối xứng: x = 0 ± 1e-9 | DONG-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-7.4.toml`) |
| DONG-7.5 | Ngưỡng + báo cáo + SVG | `do_dong` in PASS/FAIL, mã thoát đúng | DONG-7.1, DONG-7.2, DONG-7.3, DONG-7.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-7.5.toml`) |
| DONG-8.1 | Chạy trên khung thật A | mọi động tác PASS; ảnh cho người duyệt | DONG-7.5, DONG-4.5, NGUON-4.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-8.1.toml`) |
| DONG-8.2 | (chờ duyệt) FBX qua Blender | đọc lại không lỗi; trượt ≤ 3 mm | DONG-6.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-8.2.toml`) |
| DONG-99.1 | Cổng dong.toml | mỗi mục ≥ 1 cổng; `--mien dong` chạy | KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/DONG-99.1.toml`) |
| DONG-9.1 | Mở .bvh từ hộp Mở (nối xuong-dong-nhap) | nạp 1 file Mixamo + 1 file CMU: phát được, bám sàn, 0 khung vượt giới hạn; đuôi lạ vẫn báo lỗi cũ | — | M | 0 | chưa; duyệt 2026-12-16 |
| DONG-9.2 | Chuyển tiếp mượt giữa 7 động tác (nối xuong-dong-tron) | đổi clip giữa chừng: gia tốc mối nối ≤ 1,5× hai clip (xuong-dong-do); đổi lúc dừng = như cũ | — | M | 0 | chưa; duyệt 2026-12-16 |
| DONG-9.3 | Kho pose tĩnh ≥ 10 pose (đứng/ngồi/chụp) dạng mẫu dong/*.json | chọn pose → đúng tư thế ± 1°, chân không xuyên sàn (hạ theo điểm thấp nhất) | GD-10.1 | M | 1 | chưa; duyệt 2026-12-16 |
| MAT-0.0 | Khảo sát + 37 núm bằng Python | pytest test_arkit 7/7 | — | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-0.0.toml`) |
| MAT-0.1 | Interface xuong-mat + giả | 52 tên đúng thứ tự; tron giả chạy | LOI-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-0.1.toml`) |
| MAT-0.2 | Khung 7 crate con mặt | `cargo test -p` 8 crate xanh | MAT-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-0.2.toml`) |
| MAT-0.3 | golden 37 núm (Python) | 37 × 2 × 5 lưới; trùng bit | MAT-0.0, GHEP-0.3, LOI-3.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-0.3.toml`) |
| MAT-1.1 | Bảng 52 núm + đối xứng | 52 tên từng ký tự; 20 cặp | MAT-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-1.1.toml`) |
| MAT-1.2 | Công thức lái ngay + áp | 37 núm < 1e-6 m, 5 dáng | MAT-1.1, MAT-0.3, NGUON-7.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-1.2.toml`) |
| MAT-1.3 | Báo cáo khả năng núm | 37 / 8 / 7 như Python | MAT-1.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-1.3.toml`) |
| MAT-1.4 | Cặp đỉnh gương + đo | ≥ 98 % đỉnh có cặp < 0,5 mm | MAT-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-1.4.toml`) |
| MAT-1.5 | Bảng ngưỡng biên độ | đủ 52 dòng + combo 20 | MAT-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-1.5.toml`) |
| MAT-2.1 | Trắc địa + mặt nạ Gauss | sai < 3 %; 15k đỉnh < 20 ms | MAT-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-2.1.toml`) |
| MAT-2.2 | Khung đỉnh | trực chuẩn < 1e-5; bất biến xoay | MAT-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-2.2.toml`) |
| MAT-2.3 | Trượt / phồng / xoay da | đúng ± 1 %; ngoài mặt nạ 0 | MAT-2.1, MAT-2.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-2.3.toml`) |
| MAT-2.4 | Ràng buộc khép mí/môi | khe 8 mm → ≤ 0,2 mm | MAT-2.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-2.4.toml`) |
| MAT-2.5 | Chuyển hình L3 theo dáng | nhắm mắt: khe ≤ 0,3 mm, 5 dáng | MAT-2.2, MAT-2.4, MAT-1.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-2.5.toml`) |
| MAT-3.1 | Tách mắt/răng/lưỡi/lợi | tổng 36 030 đỉnh; ánh xạ ngược 100 % | MAT-0.2, NGUON-7.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-3.1.toml`) |
| MAT-3.2 | Lọc đỉnh lạc | mỗi nhóm 1 khối chính ≥ 95 % | MAT-3.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-3.2.toml`) |
| MAT-3.3 | Xương mắt/răng/lưỡi | tâm mắt ≤ 0,5 mm; răng theo hàm | MAT-3.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-3.3.toml`) |
| MAT-4.1 | 83 xương rigify | vị trí < 1e-6 m; gốc là head | MAT-0.2, NGUON-7.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-4.1.toml`) |
| MAT-4.2 | Đường trên bề mặt mặt | trên da < 0,1 mm; qua mốc ± 1 mm | MAT-2.1, NGUON-7.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-4.2.toml`) |
| MAT-4.3 | Rải lớp xương phim | 150–200 xương; đều ± 15 % | MAT-4.1, MAT-4.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-4.3.toml`) |
| MAT-4.4 | Trọng số + cắt 8 + mặt nạ B1 | tổng 1 ± 1e-5; mất TB < 1 % | MAT-4.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-4.4.toml`) |
| MAT-5.1 | Vùng mày | biên độ đạt; đối xứng p95 ≤ 0,1 mm | MAT-4.4, MAT-1.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.1.toml`) |
| MAT-5.2 | Vùng mí | nhắm khe ≤ 0,3 mm; không xuyên nhãn cầu | MAT-4.4, MAT-3.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.2.toml`) |
| MAT-5.3 | Vùng nhãn cầu | 8 hướng nhìn ± 0,5° | MAT-3.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.3.toml`) |
| MAT-5.4 | Vùng mũi | cánh mũi ≥ 2,5 mm | MAT-4.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.4.toml`) |
| MAT-5.5 | Vùng má | phồng má ≥ 5 mm; biên độ đạt | MAT-4.4, MAT-2.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.5.toml`) |
| MAT-5.6 | Vùng môi (15 núm) | mỗi núm đạt ngưỡng; 0 xuyên môi | MAT-4.4, MAT-2.3, MAT-2.4 | L | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.6.toml`) |
| MAT-5.7 | Vùng hàm | há miệng 22–30 mm; tâm quay ± 3 mm | MAT-4.4, MAT-3.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.7.toml`) |
| MAT-5.8 | Vùng lưỡi | thè ≥ 15 mm; không xuyên răng | MAT-3.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-5.8.toml`) |
| MAT-6.1 | Khớp bảng lái theo L3 | RMS ≤ 1 mm, max ≤ 3 mm; ≤ 10 s | MAT-5.1, MAT-5.2, MAT-5.3, MAT-5.4, MAT-5.5, MAT-5.6 | L | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-6.1.toml`) |
| MAT-6.2 | Hình sửa từ phần dư | RMS ≤ 0,2 mm, max ≤ 0,8 mm | MAT-6.1, MAT-2.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-6.2.toml`) |
| MAT-6.3 | Hình sửa phối hợp | combo 20: 0 tự cắt; giãn ≤ 2× | MAT-6.2, MAT-5.7 | L | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-6.3.toml`) |
| MAT-7.1 | Trộn toàn mặt | 52/52 núm; ≤ 1,5 ms/khung | MAT-5.1, MAT-5.2, MAT-5.3, MAT-5.4, MAT-5.5 … (+4) | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-7.1.toml`) |
| MAT-7.2 | Nướng 52 nút gạt game | vs rig phim ≤ 0,05 mm; ≤ 300 ms | MAT-7.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-7.2.toml`) |
| MAT-7.3 | Luật chặn lỗi B1 | môi–cằm lệch cứng ≤ 0,05 mm | MAT-7.1, MAT-4.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-7.3.toml`) |
| MAT-7.4 | Bảng ARKit → 18 preset VRM | đủ 18 tên; mỗi preset ≥ 1 núm | MAT-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-7.4.toml`) |
| MAT-8.1 | Nhìn theo + liếc nhỏ | hội tụ ≤ 5 mm ở 1 m | MAT-5.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-8.1.toml`) |
| MAT-8.2 | Chớp tự động | seed cố định trùng bit; 4 ± 0,5 s | MAT-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-8.2.toml`) |
| MAT-8.3 | Âm vị → viseme → núm | 15 viseme; môi khép ≤ 0,5 mm | MAT-7.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-8.3.toml`) |
| MAT-8.4 | Đồng phát âm | ≥ 70 % đỉnh; 1 phút ≤ 5 ms | MAT-8.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-8.4.toml`) |
| MAT-9.1 | Vùng nếp nhăn theo núm | 8 vùng; đúng vùng ≥ 1, khác ≤ 0,1 | MAT-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-9.1.toml`) |
| MAT-9.2 | Độ nén cạnh | tương quan ≥ 0,8; ≤ 0,3 ms | MAT-9.1, MAT-7.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-9.2.toml`) |
| MAT-10.1 | Tổng kiểm miền mặt | `do_mat`: mọi số đạt ngưỡng | MAT-7.1, MAT-7.2, MAT-7.3, MAT-7.4, MAT-8.1 … (+5) | M | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-10.1.toml`) |
| MAT-99.1 | Cổng mat.toml | mỗi mục ≥ 1 cổng; `--mien mat` chạy | KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/MAT-99.1.toml`) |
| MAT-11.1 | Quyết định số phận xuong-mat-tach, xuong-mat-nep, xuong-hinh-sua | mỗi crate: có mục nối riêng, hoặc biên bản "thư viện chờ"/"bỏ" có chữ ký điều phối; KIEM-6.1 sạch | KIEM-6.1 | S | 1 | chưa; duyệt 2026-12-16 |
| MAT-11.2 | Thêm xương jaw + 2 mắt vào khung (54 → 57) | 52/52 núm ARKit đổi hình đo được (hiện ~37–40); nhìn theo máy quay thấy mống dời; không hỏng golden da | DA-6.1 | L | 1 | chưa; duyệt 2026-12-16 |
| TOC-0.1 | Interface + giả xuong-va-cham | `cargo test -p xuong-va-cham` xanh | LOI-1.1, LOI-1.8 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-0.1.toml`) |
| TOC-0.2 | Interface + giả xuong-lo-xo | test chuỗi 10 hạt xanh | TOC-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-0.2.toml`) |
| TOC-0.3 | Interface + giả xuong-toc | 30 dải tóc giả; chân < 1 mm | TOC-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-0.3.toml`) |
| TOC-1.1 | Đẩy điểm khỏi cầu | 10⁵ điểm: ngoài cầu ± 1e-6 | TOC-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-1.1.toml`) |
| TOC-1.2 | Đẩy điểm khỏi viên nang | như cầu, cả ca suy biến | TOC-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-1.2.toml`) |
| TOC-1.3 | Collider cục bộ → thế giới | lệch < 1e-6 m | TOC-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-1.3.toml`) |
| TOC-1.4 | Lưới băm + khoảng cách có dấu | dấu đúng 100 %; nhanh ≥ 20× | TOC-0.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-1.4.toml`) |
| TOC-1.5 | Suy collider từ khung | r 0,100 ± 0,002; bao ≥ 90 % đỉnh | TOC-1.2, TOC-1.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-1.5.toml`) |
| TOC-2.1 | Bước lò xo VRM (Verlet) | khớp tính tay < 1e-6 | TOC-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-2.1.toml`) |
| TOC-2.2 | Giữ độ dài đốt | lệch độ dài < 1e-5 | TOC-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-2.2.toml`) |
| TOC-2.3 | Hướng → quaternion | lệch < 1e-5 rad; xoắn 0 | TOC-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-2.3.toml`) |
| TOC-2.4 | Va chạm khớp lò xo | 600 bước: 0 hạt lọt collider | TOC-1.1, TOC-1.2, TOC-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-2.4.toml`) |
| TOC-2.5 | Đồng hồ bước cố định | 1 s = đúng 60 bước ở mọi fps | TOC-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-2.5.toml`) |
| TOC-2.6 | Ghép bước lò xo | 10⁴ bước không NaN; lặp lại bit | TOC-2.1, TOC-2.2, TOC-2.3, TOC-2.4, TOC-2.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-2.6.toml`) |
| TOC-2.7 | Đối chiếu + tốc độ lò xo | golden < 1e-4 m; < 0,2 ms/khung | TOC-2.6 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-2.7.toml`) |
| TOC-3.1 | Nạp + căn tóc vào đầu | 99,5 % đỉnh ngoài da đầu | TOC-0.3, TOC-1.4, XUAT-8.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.1.toml`) |
| TOC-3.2 | Chân tóc + độ sâu | đơn điệu; lệch < 2 % | TOC-0.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.2.toml`) |
| TOC-3.3 | Chia cụm tóc | 30 dải → 30 cụm; 50k < 200 ms | TOC-3.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.3.toml`) |
| TOC-3.4 | Dựng chuỗi xương tóc | đốt đều ± 10 %; cha trước con | TOC-3.3 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.4.toml`) |
| TOC-3.5 | Da tóc | tổng 1 ± 1e-5; ≤ 3 xương/đỉnh | TOC-3.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.5.toml`) |
| TOC-3.6 | Collider + tham số tóc | 6 tư thế: 0 đỉnh xuyên > 3 mm | TOC-1.5, TOC-2.6, TOC-3.5, DA-3.13 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.6.toml`) |
| TOC-3.7 | Tóc → kiểu lò xo lõi (VRM 1.0) | mọi joint/collider trỏ đúng xương | TOC-3.6, LOI-1.8 | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.7.toml`) |
| TOC-3.8 | Tóc đầu–cuối | dựng < 2 s; < 0,3 ms/khung | TOC-3.1, TOC-3.2, TOC-3.3, TOC-3.4, TOC-3.5 … (+2) | M | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-3.8.toml`) |
| TOC-99.1 | Cổng toc.toml + vai.toml | mỗi mục ≥ 1 cổng; 2 miền chạy | KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/TOC-99.1.toml`) |
| VAI-0.1 | Interface + giả xuong-pbd | `cargo test -p xuong-pbd` xanh | TOC-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-0.1.toml`) |
| VAI-0.2 | Interface + giả xuong-vai + lớp đồ | kho giả liệt kê 2 bộ | TOC-0.3, VAI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-0.2.toml`) |
| VAI-1.1 | Dựng ràng buộc vải | 1240 cạnh, 1160 cặp uốn | VAI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.1.toml`) |
| VAI-1.2 | Tích phân vải | rơi tự do < 1e-6 m | VAI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.2.toml`) |
| VAI-1.3 | Ràng buộc kéo | nghiệm XPBD < 1e-6 | VAI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.3.toml`) |
| VAI-1.4 | Ràng buộc uốn | về phẳng < 1°; không NaN | VAI-0.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.4.toml`) |
| VAI-1.5 | Ghim | ghim cứng lệch 0 | VAI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.5.toml`) |
| VAI-1.6 | Va chạm vải | 600 bước: 0 đỉnh lọt | TOC-1.1, TOC-1.2, VAI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.6.toml`) |
| VAI-1.7 | Số đo vải | giãn/năng lượng đúng < 1e-9 | VAI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.7.toml`) |
| VAI-1.8 | Ghép bước XPBD | giãn max < 3 %; lặp lại bit | VAI-1.1, VAI-1.2, VAI-1.3, VAI-1.4, VAI-1.5 … (+2) | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.8.toml`) |
| VAI-1.9 | Tốc độ vải | 5k đỉnh < 4 ms/khung | VAI-1.8 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-1.9.toml`) |
| VAI-2.1 | Nạp kho quần áo | 27 bộ; số mảnh khớp 100 % | VAI-0.2, XUAT-8.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-2.1.toml`) |
| VAI-2.2 | Phân loại mảnh | khớp bảng tay ≥ 90 % | VAI-2.1, TOC-1.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-2.2.toml`) |
| VAI-2.3 | Vừa dáng người | ≥ 22/27 bộ xuyên ≤ 2 mm | VAI-2.2, NGUON-7.2 | L | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-2.3.toml`) |
| VAI-2.4 | Chuyển trọng số thân → áo | tổng 1 ± 1e-5; 95 % giữ khoảng | VAI-0.2, TOC-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-2.4.toml`) |
| VAI-2.5 | Áo bám thanh trượt thân | đổi < 1 mm; 0 xuyên > 1 mm | VAI-0.2, TOC-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-2.5.toml`) |
| VAI-2.6 | Ẩn thân bị áo che | da lộ < 0,05 % điểm ảnh | VAI-2.4 | M | — | bỏ (kiểm: `xuong/kiem/bien_ban/VAI-2.6.toml`) |
| VAI-2.7 | Đẩy áo ra ngoài thân | 0 đỉnh xuyên phần hiện | VAI-2.4, TOC-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-2.7.toml`) |
| VAI-2.8 | Đo xuyên | đếm đúng; lệch < 0,01 mm | TOC-1.4, VAI-0.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-2.8.toml`) |
| VAI-3.1 | Ghim váy vào thân | đỉnh ghim lệch 0 | VAI-2.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-3.1.toml`) |
| VAI-3.2 | Lưới proxy mô phỏng | ≤ 5k đỉnh; lệch < 1 mm | VAI-2.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-3.2.toml`) |
| VAI-3.3 | Mô phỏng mảnh rộng | đi 10 s: 0 xuyên > 1 mm | VAI-1.8, VAI-3.1, VAI-3.2, TOC-1.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-3.3.toml`) |
| VAI-3.4 | Váy → chuỗi lò xo VRM | 12–16 chuỗi; xuyên đùi ≤ 5 mm | VAI-3.3, TOC-3.4, TOC-3.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/VAI-3.4.toml`) |
| VAI-3.5 | 3 bộ thật đầu–cuối | bảng xuyên/giãn/ms ghi đủ | VAI-2.1, VAI-2.2, VAI-2.3, VAI-2.4, VAI-2.5 … (+7) | M | — | bỏ (kiểm: `xuong/kiem/bien_ban/VAI-3.5.toml`) |
| VAI-3.6 | Đo toàn kho 27 bộ | ≥ 22 bộ đạt cả 6 tư thế | VAI-3.5 | M | — | bỏ (kiểm: `xuong/kiem/bien_ban/VAI-3.6.toml`) |
| VAI-4.1 | Nối mat_na_an (ẩn thân dưới áo) vào app | mặc bo_cong_so: điểm ảnh da lộ xuyên áo < 0,05 % ở 6 tư thế chuẩn (anh_da_lo.rs); tắt áo thì thân nguyên vẹn; hoàn tác được | — | M | 0 | chưa; duyệt 2026-12-16; làm sau ao_xong.txt |
| VAI-4.2 | Kho đồ GUI đọc từ thư mục (nap_kho.rs) thay hằng BO 2 bộ | bảng Chọn đồ liệt kê mọi bộ đạt chuẩn trong quan_ao/_ket_qua.json; bộ hỏng bị lọc kèm lý do trong bảng Báo lỗi | — | M | 0 | chưa; duyệt 2026-12-16; làm sau ao_xong.txt |
| XEM-0.1 | Đọc GLB → NhanVat (crate cũ) | `--test doc` qua | — | M | — | xong; kiểm độc lập ĐÚNG; còn 2 lỗi vừa doc/luoi.rs, doc/hoat.rs (đã giao XEM) (kiểm: `ke_hoach/bao_cao/kiem_xuong_xem.md`) |
| XEM-0.2 | Gắn da CPU (crate cũ) | `--test da` qua; ≈ 0,9 ms | — | M | — | xong; kiểm ĐÚNG cả >8 xương/đỉnh + pháp tuyến; 0,82–0,92 ms (kiểm: `ke_hoach/bao_cao/kiem_xuong_xem.md`) |
| XEM-0.3 | Cửa sổ, máy quay, chụp (crate cũ) | test máy quay + BMP qua | — | L | — | xong; kiểm ĐÚNG: chạy thật 60,7 khung/s, ảnh chụp đúng (kiểm: `ke_hoach/bao_cao/kiem_xuong_xem.md`) |
| XEM-1.0 | Khung xuong-ve + xuong-doc-glb | `cargo check` 0 lỗi; gia chạy | LOI-1.1, LOI-0.1 | S | — | xong; tên xuong-doc-glb lệch quyết định (dùng xuong-glb) (kiểm: `xuong/kiem/bien_ban/XEM-1.0.toml`) |
| XEM-1.1 | Chụp tất định + biến môi trường | chụp 2 lần lệch 0,00 % | — | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-1.1.toml`) |
| XEM-1.2 | ~~Chuyển gắn da~~ gộp vào DA-1.2 | — | — | M | — | bỏ |
| XEM-1.3 | ~~Chuyển đọc GLB~~ chuyển → XUAT-8.1 (xuong-glb) | — | — | M | — | bỏ |
| XUAT-8.1 | Chuyển đọc GLB sang xuong-doc-glb | test cũ qua; trùng bản cũ | XEM-1.0 | M | — | xong; tên xuong-doc-glb lệch quyết định (đọc GLB thuộc xuong-glb) (kiểm: `xuong/kiem/bien_ban/XUAT-8.1.toml`) |
| XEM-1.4 | Chuyển bộ vẽ sang xuong-ve | 4 ảnh chụp lại lệch ≤ 0,1 % | XEM-1.0 | L | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-1.4.toml`) |
| XEM-2.1 | Vẽ ngoài màn hình | 2 lần lệch 0 %; vs cửa sổ ≤ 0,1 % | XEM-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-2.1.toml`) |
| XEM-2.2 | ~~so ảnh + PNG~~ gộp vào KIEM-1.5 | — | — | S | — | bỏ |
| XEM-2.3 | Kho ảnh + mipmap | 4096² ≤ 150 ms; mip ± 1/255 | XEM-1.4, KIEM-1.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-2.3.toml`) |
| XEM-3.1 | ~~Đọc UV, ảnh, vật liệu~~ chuyển → XUAT-8.2 | — | — | M | — | bỏ |
| XUAT-8.2 | Đọc UV, ảnh, vật liệu GLB | đọc đúng 100 % | XUAT-8.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-8.2.toml`) |
| XEM-3.2 | Tiếp tuyến theo UV | ⟂ < 1e-4; 95 % đỉnh ≤ 5° | XEM-1.0 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-3.2.toml`) |
| XEM-3.3 | Shader da | ảnh chuẩn ≤ 0,5 %; R > G > B ≥ 90 % | XEM-2.1, XEM-2.3, XEM-3.2 | L | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-3.3.toml`) |
| XEM-4.1 | Đèn + ánh trời + tông màu | xám 18 % ra 118 ± 3 | XEM-2.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-4.1.toml`) |
| XEM-4.2 | Bóng đổ | tối hơn ≥ 40 %; ≤ 1,5 ms | XEM-4.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-4.2.toml`) |
| XEM-4.3 | Nền + sàn + bóng tiếp xúc | ảnh chuẩn ≤ 0,5 % | XEM-4.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-4.3.toml`) |
| XEM-5.1 | (tuỳ) Tóc sợi | 100k sợi ≥ 60 khung/giây | XEM-4.1 | L | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-5.1.toml`) |
| XEM-5.2 | Tóc thẻ | ảnh chuẩn ≤ 1 %; xoay không nhấp nháy | XEM-4.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-5.2.toml`) |
| XEM-5.3 | Vải hai mặt + sheen | ảnh chuẩn ≤ 0,5 %; mặt trong sáng | XEM-4.1, XEM-3.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-5.3.toml`) |
| XEM-5.4 | Mắt khúc xạ | ảnh chuẩn ≤ 0,5 %; mống dời ≥ 2 px | XEM-4.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-5.4.toml`) |
| XEM-6.1 | Tia chuột, chọn đoạn, tia–tam giác | chọn đúng 100/100 | XEM-1.0 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-6.1.toml`) |
| XEM-6.2 | Gizmo xoay | kéo 90° → 90 ± 0,5° | XEM-6.1, XEM-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-6.2.toml`) |
| XEM-7.1 | Chụp PNG lớn | 4K ≤ 1 s; trùng ve_ngoai | XEM-2.1, KIEM-1.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-7.1.toml`) |
| XEM-7.2 | Quay dãy ảnh | 2 s × 30 = đúng 60 tệp | XEM-7.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-7.2.toml`) |
| XEM-7.3 | Ghép video bằng ffmpeg ngoài | 60 khung; thiếu ffmpeg báo rõ | XEM-7.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-7.3.toml`) |
| XEM-8.1 | Bộ đo khung/giây | đủ 4 số; 2 lần lệch ≤ 10 % | XEM-1.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-8.1.toml`) |
| XEM-8.2 | ~~Gắn da đa luồng~~ chuyển DA-1.9 | — | — | M | — | bỏ |
| XEM-8.3 | Gắn da trên GPU | lệch LBS lõi ≤ 1e-5 m; 1M ≤ 1,5 ms | DA-1.2, XEM-1.4 | L | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-8.3.toml`) |
| XEM-8.4 | Chỉ ghi phần đỉnh đổi lên GPU | núm mặt ghi ≤ 15 %; ≥ 60 khung/giây | XEM-1.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-8.4.toml`) |
| XEM-99.1 | Cổng xem.toml + gd.toml | mỗi mục ≥ 1 cổng; 2 miền chạy | KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XEM-99.1.toml`) |
| GD-0.1 | Bảng egui 5 mục (crate cũ) | `--test bang` qua | — | M | — | xong; kiểm ĐÚNG; nhẹ: bảng rộng ≈ 518 điểm (kiểm: `ke_hoach/bao_cao/kiem_xuong_xem.md`) |
| GD-0.2 | Nạp lại nóng (crate cũ) | `--test ung_dung` qua | — | M | — | xong; kiểm ĐÚNG (phía CPU); file hỏng giữ bản cũ (kiểm: `ke_hoach/bao_cao/kiem_xuong_xem.md`) |
| GD-1.0 | Khung xuong-bang + xuong-app | `cargo check`; ví dụ bảng mở được | LOI-1.1, LOI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-1.0.toml`) |
| GD-1.1 | Dự án + lệnh đảo ngược | 10 000 lệnh: áp + đảo = ban đầu | GD-1.0 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-1.1.toml`) |
| GD-1.2 | Hoàn tác / làm lại | N bước hoàn tác đúng; kéo = 1 bước | GD-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-1.2.toml`) |
| GD-2.1 | Đồ thị tầng + cờ bẩn | đổi núm mặt chỉ tính tầng Mặt | GD-1.0 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-2.1.toml`) |
| GD-2.2 | Luồng nền, huỷ theo thế hệ | khung UI ≤ 20 ms p99 | GD-2.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-2.2.toml`) |
| GD-2.3 | Đo trễ thao tác → hình | mặt ≤ 33 ms; thân ≤ 50 ms | GD-2.2, GD-7.1, GD-7.3, GD-7.4 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-2.3.toml`) |
| GD-3.1 | 4 bảng cũ phát lệnh | test cũ qua theo Lenh | GD-1.0 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-3.1.toml`) |
| GD-3.2 | Bảng tạo thân | kéo thanh phát đúng chuỗi lệnh; ≤ 2 ms | GD-1.0 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-3.2.toml`) |
| GD-3.3 | Bảng mặt 52 núm | lọc "jaw" đúng | GD-1.0 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-3.3.toml`) |
| GD-3.4 | Chọn tóc + chọn đồ | bấm ô 3 → đúng id; báo xung đột | GD-1.0 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-3.4.toml`) |
| GD-3.5 | Bảng chuyển động + dòng thời gian | kéo 50 % → đúng giây ± 1 khung | GD-1.0 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-3.5.toml`) |
| GD-3.6 | Bố cục chung + bảng lỗi | không panic; vùng 3D ≥ 50 % | GD-3.1, GD-3.2, GD-3.3, GD-3.4, GD-3.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-3.6.toml`) |
| GD-4.1 | Lưu/mở dự án .xuong.json | lưu → mở bằng nhau; tệp hỏng báo rõ | GD-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-4.1.toml`) |
| GD-4.2 | Nâng phiên bản + tự lưu | bản 1 mở được ở bản 2; 60 ± 1 s | GD-4.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-4.2.toml`) |
| GD-5.1 | Thư viện mẫu | quét 100 mẫu ≤ 50 ms | GD-4.1, XEM-2.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-5.1.toml`) |
| GD-6.1 | Không sập khi tầng lỗi | 100 panic: app vẫn chạy | GD-2.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/GD-6.1.toml`) |
| GD-7.1 | Ghép thân + khung + cảnh | mở người mặc định ≤ 3 s; ảnh ≤ 0,5 % | GD-2.1, XEM-3.3, NGUON-3.4, NGUON-4.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-7.1.toml`) |
| GD-7.2 | Chọn xương bằng chuột + gizmo | chọn đúng 20/20; kéo = 1 bước | XEM-6.2, GD-1.2, XUAT-8.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-7.2.toml`) |
| GD-7.3 | Ghép tầng da | khuỷu 120° ảnh ≤ 0,5 %; UI ≤ 20 ms | GD-7.1, DA-1.6, DA-2.7 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-7.3.toml`) |
| GD-7.4 | Ghép tầng mặt | 52 núm trong bảng; kéo ≤ 33 ms | GD-7.1, GD-3.3, MAT-7.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-7.4.toml`) |
| GD-7.5 | Ghép tóc + vải | đổi tóc ≤ 100 ms; áo 0 xuyên | GD-7.1, GD-3.4, TOC-3.8, VAI-3.5 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-7.5.toml`) |
| GD-7.6 | Ghép động tác + nút xuất | clip đúng ≤ 1e-6; VRM 0 lỗi | GD-7.1, GD-3.5, DONG-4.5, DONG-5.5, XUAT-3.8 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-7.6.toml`) |
| GD-8.1 | Kịch bản tổng không cửa sổ | kết quả đúng; ảnh ≤ 0,5 %; ≤ 20 s | GD-7.1, GD-7.5, GD-4.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-8.1.toml`) |
| GD-9.1 | Lệnh CLI xuat + kiem | người giả → GLB đọc được | XUAT-2.12, KIEM-1.9 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-9.1.toml`) |
| GD-9.2 | Plugin khung_rs.nguoi + luồng cũ | luồng ra GLB; VRM 0 lỗi | GD-9.1, NGUON-4.5, XUAT-2.11 | M | — | xong (kiểm: `xuong/kiem/bien_ban/GD-9.2.toml`) |
| GD-10.1 | Bộ mẫu đi kèm: ≥ 10 preset thân + ≥ 6 preset mặt, có ảnh nhỏ; thư viện bật mặc định | mở app sạch thấy thư viện (bỏ bắt buộc --thu-vien); áp mẫu = 1 bước hoàn tác; ảnh nhỏ đúng mẫu | — | M | 0 | chưa; duyệt 2026-12-16 |
| GD-10.2 | Randomize: nút + seed + cường độ + phạm vi, 2 chế độ (ghi đè / tương đối) | cùng seed ra cùng người (trùng bit); 1 bước hoàn tác; thanh kẹp đúng min/max; không đụng tuổi/đầu trừ khi chọn | — | S | 0 | chưa; duyệt 2026-12-16 |
| GD-11.1 | KHẢO SÁT PHẠM VI công cụ soạn nhân vật trong app (kiểu cmedit của CharMorph) | báo cáo ngắn liệt kê MỌI phương pháp cmedit (tính trọng số, đối xứng hoá, xuất morph, ...) với cỡ + phụ thuộc từng cái; đề xuất cách tách mục con; câu hỏi chuyển vào CAU_HOI.md; KHÔNG ghi mục con vào muc.txt cho đến khi người dùng trả lời | — | S | 0 | chưa; duyệt 2026-12-17 (Bậc 4, đợt 2); người dùng chọn: có giao diện TRONG app (không chỉ script Python); đừng tách sẵn ~14 mục |
| XUAT-1.1 | Khung crate xuong-glb | crate gltf đọc GLB giả Ok | LOI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-1.1.toml`) |
| XUAT-1.2 | Bộ đệm accessor | căn 4 byte; NaN → lỗi | XUAT-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-1.2.toml`) |
| XUAT-1.3 | Đóng gói GLB | độ dài đúng; gltf đọc 3 tệp | XUAT-1.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-1.3.toml`) |
| XUAT-1.4 | Tách GLB → JSON + BIN | 3 GLB Python tách đúng | XUAT-1.1, KIEM-2.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-1.4.toml`) |
| XUAT-1.5 | Accessor thưa (sparse) | 1000 mảng khứ hồi tuyệt đối | XUAT-1.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-1.5.toml`) |
| XUAT-1.6 | ~~PNG tự viết~~ gộp vào KIEM-1.5 | — | — | S | — | bỏ |
| XUAT-2.1 | Khung crate xuong-xuat + giả | test qua với bộ xuất giả | LOI-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.1.toml`) |
| XUAT-2.2 | Cây nút xương | 8 ca giống Python; TRS ≤ 1e-6 | XUAT-2.1, KIEM-2.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.2.toml`) |
| XUAT-2.3 | Skin + ma trận gắn ngược | IBM ≤ 1e-6 | XUAT-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.3.toml`) |
| XUAT-2.4 | Đóng gói da K xương/đỉnh | chỉ số 100 %; Σw = 1 ± 1e-5 | XUAT-2.1, KIEM-2.2, LOI-1.4 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.4.toml`) |
| XUAT-2.5 | Pháp tuyến | golden ≤ 1e-6; độ dài 1 ± 1e-5 | XUAT-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.5.toml`) |
| XUAT-2.6 | Lưới nhiều phần chung skin | gltf đọc đủ 3 phần | XUAT-2.4, XUAT-2.5, XUAT-1.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.6.toml`) |
| XUAT-2.7 | Nút gạt thưa | dựng lại ≤ 1e-7 m; cỡ ≤ 1,1× | XUAT-1.5, XUAT-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.7.toml`) |
| XUAT-2.8 | Hoạt ảnh | giá trị ≤ 1e-6; cùng bán cầu | XUAT-2.1, KIEM-2.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.8.toml`) |
| XUAT-2.9 | Vật liệu + ảnh | ảnh đọc ra đúng từng byte | XUAT-2.1, KIEM-1.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.9.toml`) |
| XUAT-2.10 | Khứ hồi đọc lại + gắn da | lưới golden ≤ 0,01 mm mọi khung | XUAT-8.1, KIEM-2.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.10.toml`) |
| XUAT-2.11 | Bộ xuất "glb" | khứ hồi ≤ 0,05 mm; ≤ 300 ms | XUAT-2.2, XUAT-2.3, XUAT-2.4, XUAT-2.5, XUAT-2.6 … (+4) | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.11.toml`) |
| XUAT-2.12 | Kho bộ xuất theo tên | tra đúng; trùng tên → lỗi | XUAT-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.12.toml`) |
| XUAT-2.13 | Đổi tên xương VRM ↔ Unity | 55 tên; khứ hồi đồng nhất | XUAT-2.1, LOI-1.8 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-2.13.toml`) |
| XUAT-3.1 | Khung crate xuong-vrm | test qua khung giả 55 xương | XUAT-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.1.toml`) |
| XUAT-3.2 | Humanoid VRM | trùng golden; thiếu → lỗi nêu tên | XUAT-3.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.2.toml`) |
| XUAT-3.3 | Meta VRM | kiem-vrm nhóm meta 0 lỗi | XUAT-3.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.3.toml`) |
| XUAT-3.4 | Biểu cảm VRM | 18 preset + 52 ARKit; 0 lỗi | XUAT-3.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.4.toml`) |
| XUAT-3.5 | Spring bone VRM 1.0 | số chuỗi/collider đúng; 0 lỗi | XUAT-3.1, LOI-1.8 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.5.toml`) |
| XUAT-3.6 | lookAt + firstPerson | kiem-vrm 0 lỗi | XUAT-3.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.6.toml`) |
| XUAT-3.7 | Dựng lại tư thế chữ T | tay ngang ≤ 3°; khứ hồi ≤ 0,05 mm | XUAT-3.1 | L | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.7.toml`) |
| XUAT-3.8 | Bộ xuất "vrm" | kiem-vrm 0 lỗi; ≤ 400 ms | XUAT-3.2, XUAT-3.3, XUAT-3.4, XUAT-3.5, XUAT-3.6 … (+3) | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-3.8.toml`) |
| XUAT-4.1 | Khung kiem-vrm + 7 mẫu tay | 6 mẫu hỏng đúng mã; 1 đúng 0 lỗi | LOI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-4.1.toml`) |
| XUAT-4.2 | Quy tắc glTF lõi | bắt đúng lỗi accessor/trọng số/cây | XUAT-4.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-4.2.toml`) |
| XUAT-4.3 | Quy tắc humanoid | 15 bắt buộc; cây đúng đặc tả | XUAT-4.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-4.3.toml`) |
| XUAT-4.4 | Quy tắc meta + biểu cảm | bắt đúng trường thiếu | XUAT-4.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-4.4.toml`) |
| XUAT-4.5 | Quy tắc lò xo | bắt đúng chỉ số sai | XUAT-4.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-4.5.toml`) |
| XUAT-4.6 | Bin kiem-vrm | 7 mẫu đúng; ≤ 0,5 s; --json | XUAT-4.2, XUAT-4.3, XUAT-4.4, XUAT-4.5 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-4.6.toml`) |
| XUAT-5.1 | Khung crate xuong-xuat-web | test qua với đầu giả | XUAT-2.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-5.1.toml`) |
| XUAT-5.2 | Nướng xương mặt → nút gạt | ≤ 0,1 mm; tổ hợp ≤ 1 mm | XUAT-5.1, LOI-1.8 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-5.2.toml`) |
| XUAT-5.3 | Gỡ xương mặt | nghỉ lệch 0; trọng số dồn đúng | XUAT-5.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-5.3.toml`) |
| XUAT-5.4 | Rút khoá + thu ảnh | lệch ≤ 0,5 mm; ảnh ≤ 2048 | XUAT-5.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-5.4.toml`) |
| XUAT-5.5 | Bộ xuất "web" | ≤ 6/15 MB; viewer 0 lỗi console | XUAT-5.2, XUAT-5.3, XUAT-5.4, XUAT-2.11 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-5.5.toml`) |
| XUAT-6.1 | Ghi chú Blender/Unity/Unreal | ≤ 10 bước mỗi động cơ | XUAT-2.11, XUAT-3.8 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-6.1.toml`) |
| XUAT-6.2 | Kiểm nhập bằng Blender | cao lệch ≤ 1 mm; số xương khớp | XUAT-2.11 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-6.2.toml`) |
| XUAT-7.1 | Vai trò CLI cũ (tài liệu) | GD xác nhận bảng vai trò | — | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-7.1.toml`) |
| XUAT-7.2 | Gói phát hành Windows | zip ≤ 60 MB; chạy ở máy sạch | XUAT-2.11, XUAT-3.8, XUAT-5.5, GD-8.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-7.2.toml`) |
| XUAT-7.3 | Hướng dẫn dùng | ≤ 200 dòng; làm được 5 việc | XUAT-7.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-7.3.toml`) |
| XUAT-7.4 | Đề xuất dọn file (không xoá) | mọi dòng ghi "cần cho phép" | XUAT-7.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/XUAT-7.4.toml`) |
| XUAT-9.1 | springBone TÓC vào VRM xuất từ app (xuat_lo_xo.rs → ThemVrm.lo_xo) | số chuỗi/khớp đúng bằng xuat_lo_xo sinh; kiem-vrm 0 lỗi; three-vrm trong ngoai/: quay 60 khung, đỉnh tóc dịch > 0 | — | M | 0 | chưa; duyệt 2026-12-16 |
| XUAT-9.2 | springBone VÁY vào VRM khi bộ đồ có mảnh rộng (vay_lo_xo.rs) | như XUAT-9.1 cho váy; đồ không váy thì VRM không có chuỗi thừa | XUAT-9.1 | S | 1 | chưa; duyệt 2026-12-16 |
| XUAT-9.3 | Điền nguoi_dau (firstPerson) + meta tác giả/giấy phép từ ô nhập trong app | kiem-vrm nhóm meta/firstPerson 0 lỗi; chuỗi `CHO_NGUOI_DUNG` không còn trong file xuất | — | S | 0 | chưa; duyệt 2026-12-16 |
| XUAT-9.4 | Xuất/nhập preset thân .yaml (định dạng riêng; KHÔNG nhập json MB-Lab vì dữ liệu AGPL) | khứ hồi xuất→nhập trùng bit mọi thanh + ngoại hình; file hỏng báo rõ | GD-10.1 | S | 1 | chưa; duyệt 2026-12-16 |
| XUAT-9.5 | Finalize: bake morph + corrective-smooth thành lưới cuối khi xuất | lưới xuất = lưới app hiện thời ≤ 0,05 mm; vùng khuỷu/gối/vai mượt hơn bản không finalize (độ gấp nhị diện giảm, ghi số); tắt được; kiem-vrm 0 lỗi; ≤ 400 ms | XUAT-3.8 | M | 0 | chưa; duyệt 2026-12-17 (Bậc 4, đợt 2); có ích ngay với 1 nhân vật |
| KIEM-1.1 | ~~xuong-npz~~ gộp vào NGUON-1.1/1.2 | — | — | S | — | bỏ |
| KIEM-1.2 | Khung crate xuong-kiem | `cargo test -p xuong-kiem` qua | LOI-0.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.2.toml`) |
| KIEM-1.3 | ~~so mảng~~ gộp vào LOI-3.1 | — | — | S | — | bỏ |
| KIEM-1.4 | Báo đáp án cũ (sha256) | sửa 1 byte nguồn → báo đúng ca | KIEM-1.2, LOI-3.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.4.toml`) |
| KIEM-1.5 | Crate xuong-anh: PNG, so ảnh | 1 px lệch → 1/(W·H); PNG khứ hồi | LOI-1.1, LOI-0.1 | M | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.5.toml`) |
| KIEM-1.6 | Chụp ảnh qua xuong-xem | 2 lần ≤ 0,1 %; ≤ 10 s/ảnh | KIEM-1.5, XEM-1.1 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.6.toml`) |
| KIEM-1.7 | Đo hiệu năng | trung vị/p90; trượt khi > 1,2× mốc | KIEM-1.2 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.7.toml`) |
| KIEM-1.8 | Kiểm cỡ tệp/hàm + luật module | 6 tệp giả báo đúng; quét ≤ 2 s | KIEM-1.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.8.toml`) |
| KIEM-1.9 | Chạy cổng + in bảng | 4 cổng giả: 3 đạt 1 trượt | KIEM-1.2 | M | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.9.toml`) |
| KIEM-1.10 | Biên bản + bin xuong-kiem | liệt kê đúng xong/đang/chưa | KIEM-1.4, KIEM-1.5, KIEM-1.6, KIEM-1.7, KIEM-1.8, KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-1.10.toml`) |
| KIEM-2.1 | ~~golden chung~~ gộp vào LOI-3.2 | — | — | S | — | bỏ |
| KIEM-2.2 | golden của XUẤT (Python) | 8 ca + người thật; ≤ 200 MB | LOI-3.2, GHEP-0.3 | M | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-2.2.toml`) |
| KIEM-3.1 | Ảnh chuẩn 4 ca × 3 góc | người dùng duyệt; ≤ 0,5 % | KIEM-1.6, XUAT-2.11 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-3.1.toml`) |
| KIEM-3.2 | Mốc hiệu năng xuất | ghi mốc glb/vrm/web | KIEM-1.7, XUAT-2.11 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-3.2.toml`) |
| KIEM-4.1 | Cổng xuat.toml + kiem.toml | mọi mục có cổng; ≤ 10 phút | KIEM-1.9 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-4.1.toml`) |
| KIEM-4.2 | Cổng toàn dự án | 11 miền ≤ 15 phút; mục xong 100 % đạt | KIEM-4.1, LOI-99.1, DA-99.1, DONG-99.1, MAT-99.1 … (+13) | S | — | bỏ (kiểm: `xuong/kiem/bien_ban/KIEM-4.2.toml`) |
| KIEM-5.1 | Quy trình tác giả + kiểm | QUY_TRINH.md + 1 biên bản thử | KIEM-1.10 | S | — | xong (kiểm: `xuong/kiem/bien_ban/KIEM-5.1.toml`) |
| KIEM-6.1 | Cổng "không mồ côi": quét crate không crate/bin nào phụ thuộc | mỗi crate có đường gọi từ xuong-app/xuong-cli hoặc dòng `thu_vien_cho = "lý do"` trong biên bản; cổng in danh sách, hiện phải nêu đúng 4 crate đã biết | — | S | 0 | chưa; duyệt 2026-12-16 |
| KIEM-6.2 | Luật mục tính năng: tiêu chuẩn pass NHÌN THẤY trong app | mục "tính năng người dùng" có kịch bản `XUONG_KICH_BAN` + ảnh chuẩn, không chỉ cargo test; ghi vào QUY_TRINH.md; 1 mục mẫu chạy thử | — | S | 0 | chưa; duyệt 2026-12-16 |

## 6. Ghi chú ngoài bảng (việc không có ID riêng)

Phần Python (`D:\single-person-v4\bo_xuong`) làm đáp án; không có ID riêng trong bảng trên.

| việc (Python) | trạng thái | bằng chứng | liên quan |
|---|---|---|---|
| Đi bộ có đáp gót – lăn – đẩy mũi (`_dong_chan.py`, `_dong_di.py`) | xong | kiểm độc lập đạt (handoff `d-single-person-v4-xuong.md`, phiên điều phối xác nhận) | DONG-0.1 golden, DONG-3.1 (bản Rust). Gối chân trụ còn gập 22–38°, CHƯA kiểm → DONG-3.4 |
| Sửa trục gập khuỷu + nhịp xương đòn (`_dong_*.py`) | trượt (đang sửa) | kiểm độc lập xong (`bao_cao/kiem_truc_khuyu.md`): đi bộ ĐẠT; giơ tay 150° và trục dự phòng CHƯA đạt, đang sửa | DONG-0.1, DONG-1.2, DONG-1.3 |
| Viết lại xương phụ: luật vòng × múi, 174 xương (`phu.py`, `_phu_*.py`; mới `_phu_vong.py`, `_phu_can.py`, `_phu_tu_the.py`, `_phu_do.py`; tác giả báo pytest 153 qua) | xong (chờ kiểm) | tác giả báo xong; kiểm độc lập vừa giao subchat Da | GHEP-0.3 (md5 `_phu_*` phải chốt lại), DA-0.2 golden, DA-2.7 (tiêu chuẩn còn ghi 110 xương) |

Quyết định người dùng: chấp nhận crate `zip` 9.9 và các crate nó kéo theo.

Còn mở từ biên bản kiểm `xuong-xem` (`bao_cao/kiem_xuong_xem.md`), đã giao miền XEM:
- Vừa: `src/doc/luoi.rs:37-40` lưới không skin nhưng là con của xương thì đứng yên (mắt, răng, phụ kiện).
- Vừa: `src/doc/hoat.rs:87` số khung không có trần → file hỏng có thể làm hết RAM/abort thay vì trả Err.
- Nhẹ: accessor thưa không kiểm; nút gạt không tên bị gộp `hinh_k`; bảng rộng ≈ 518 điểm; `tests/kiem_doc_lap.rs` 367 dòng > trần 300.
