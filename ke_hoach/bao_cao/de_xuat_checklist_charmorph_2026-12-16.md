# Đề xuất bổ sung CHECKLIST — phủ nốt CharMorph (2026-12-16, CHỜ DUYỆT)

Dựa trên `doi_chieu_charmorph_2026-12-16.md`. Đây là ĐỀ XUẤT, chưa ghi vào `CHECKLIST.md`
(cột trạng thái chỉ phiên điều phối sửa). ID mới nối tiếp dãy số của từng miền để không đụng ID cũ.

## 0. Hai luật mới cho checklist (quan trọng hơn mọi mục bên dưới)

Bài học của đợt khảo sát: 324/324 "xong" nhưng 4 crate mồ côi, springBone không vào VRM, kho preset trống.
Nguyên nhân: tiêu chuẩn pass của đa số mục chỉ là `cargo test -p <crate>` — code đúng nhưng không ai dùng.

| ID | việc | tiêu chuẩn pass | cỡ |
|---|---|---|---|
| KIEM-6.1 | Cổng "không mồ côi": lệnh `xuong-kiem` quét crate không được crate/bin nào phụ thuộc | mỗi crate hoặc có đường gọi từ xuong-app/xuong-cli, hoặc có dòng `thu_vien_cho = "lý do"` trong biên bản; cổng in danh sách, hiện tại phải nêu đúng 4 crate đã biết | S |
| KIEM-6.2 | Luật mục tính năng: mọi mục mới thuộc nhóm "tính năng người dùng" phải có tiêu chuẩn pass NHÌN THẤY trong app (kịch bản `XUONG_KICH_BAN` + ảnh chuẩn), không chỉ cargo test | ghi vào QUY_TRINH.md; 1 mục mẫu chạy thử | S |

## Bậc 1 — NỐI cái đã có sẵn (code + test xong, chỉ thiếu đấu dây)

| ID | việc | tiêu chuẩn pass (rút gọn) | phụ thuộc | cỡ |
|---|---|---|---|---|
| XUAT-9.1 | springBone TÓC vào VRM xuất từ app (`xuong-toc/xuat_lo_xo.rs` → `ThemVrm.lo_xo`) | VRM xuất từ app có số chuỗi/khớp đúng bằng `xuat_lo_xo` sinh; `kiem-vrm` 0 lỗi; mở bằng three-vrm trong `ngoai/` tóc đung đưa (quay 60 khung, đỉnh tóc dịch > 0) | — | M |
| XUAT-9.2 | springBone VÁY vào VRM khi bộ đồ có mảnh rộng (`vay_lo_xo.rs`) | như trên cho váy; đồ không váy thì VRM không có chuỗi thừa | XUAT-9.1 | S |
| XUAT-9.3 | Điền `nguoi_dau` (firstPerson) + meta tác giả/giấy phép từ ô nhập trong app | kiem-vrm nhóm meta/firstPerson 0 lỗi; chuỗi placeholder `CHO_NGUOI_DUNG` không còn trong file xuất | — | S |
| VAI-4.1 | Nối `mat_na_an` (ẩn thân dưới áo) vào app | mặc `bo_cong_so`: điểm ảnh da lộ xuyên áo < 0,05 % ở 6 tư thế chuẩn (đo bằng `anh_da_lo.rs`); tắt áo thì thân nguyên vẹn; hoàn tác được | — | M |
| VAI-4.2 | Kho đồ GUI đọc từ thư mục (`nap_kho.rs`) thay hằng `BO` 2 bộ | bảng Chọn đồ liệt kê mọi bộ đạt chuẩn trong `quan_ao/_ket_qua.json` (hiện 2, sẽ tăng khi kho có thêm); bộ hỏng bị lọc kèm lý do trong bảng Báo lỗi | — | M |
| DONG-9.1 | Mở `.bvh` từ hộp Mở (nối `xuong-dong-nhap`) | nạp 1 file Mixamo + 1 file CMU: phát được, bám sàn, 0 khung vượt giới hạn; đuôi lạ vẫn báo lỗi cũ | — | M |
| DONG-9.2 | Chuyển tiếp mượt giữa 7 động tác (nối `xuong-dong-tron`) | đổi clip giữa chừng: gia tốc mối nối ≤ 1,5× hai clip (đo bằng `xuong-dong-do`); đổi lúc dừng = như cũ | — | M |
| DA-6.1 | Nướng xương phụ vào GUI (tầng Xuong, `xuong-phu::them_mac_dinh`) | công tắc trong Cài đặt, mặc định theo quyết định miền DA; bật: khuỷu/gối/vai ra đúng số bảng cổng P đã chốt (51·20·37); kéo thanh vẫn ≤ 50 ms | — | M |
| MAT-11.1 | Quyết định số phận `xuong-mat-tach`, `xuong-mat-nep`, `xuong-hinh-sua` | mỗi crate: hoặc có mục nối riêng, hoặc biên bản "thư viện chờ"/"bỏ" có chữ ký điều phối; KIEM-6.1 sạch | KIEM-6.1 | S |

## Bậc 2 — ĐỔ DỮ LIỆU vào cơ chế sẵn có (cơ chế chạy rồi, kho trống)

| ID | việc | tiêu chuẩn pass (rút gọn) | phụ thuộc | cỡ |
|---|---|---|---|---|
| GD-10.1 | Bộ mẫu đi kèm: ≥ 10 preset thân + ≥ 6 preset mặt, có ảnh nhỏ; thư viện bật mặc định (bỏ bắt buộc `--thu-vien`) | mở app sạch thấy thư viện; áp mẫu = 1 bước hoàn tác; ảnh nhỏ đúng mẫu | — | M |
| DONG-9.3 | Kho pose tĩnh ≥ 10 pose (đứng/ngồi/tư thế chụp) dạng mẫu `dong/*.json` | chọn pose → người vào đúng tư thế ± 1°, chân không xuyên sàn (hạ theo điểm thấp nhất như CharMorph `apply_pose`) | GD-10.1 | M |
| MAT-11.2 | Thêm xương jaw + 2 mắt vào khung (54 → 57) để jaw*/eyeLook* có hình thật | 52/52 núm ARKit đổi hình đo được (hiện ~37–40); nhìn theo máy quay thấy mống dời; không hỏng golden da (ngưỡng cũ) | DA-6.1 (cùng chỗ sửa khung) | L |

## Bậc 3 — Tính năng CharMorph đặc trưng, cỡ nhỏ

| ID | việc | tiêu chuẩn pass (rút gọn) | phụ thuộc | cỡ |
|---|---|---|---|---|
| GD-10.2 | Randomize: nút + seed + cường độ + phạm vi (nhóm thanh), 2 chế độ (ghi đè / tương đối hiện tại) | cùng seed ra cùng người (trùng bit); 1 bước hoàn tác; thanh bị kẹp đúng min/max; không đụng thanh tuổi/đầu trừ khi chọn | — | S |
| NGUON-8.1 | Meta-morph: soạn bảng ánh xạ age/mass/tone → thanh Antonia (dạng `morphs_meta.yaml` của CharMorph nhưng tự soạn số) + 3 thanh meta trong UI | kéo 1 meta đổi ≥ 15 thanh theo cặp hệ số; chế độ tương đối/tuyệt đối; golden mới cho máy thanh | — | M |
| XUAT-9.4 | Xuất/nhập preset thân `.yaml` (định dạng riêng, KHÔNG nhập json MB-Lab vì dữ liệu AGPL bị cấm) | khứ hồi xuất→nhập trùng bit mọi thanh + ngoại hình; file hỏng báo rõ | GD-10.1 | S |

## Bậc 4 — Việc lớn, cần người dùng quyết phạm vi trước khi ghi mục

| Chủ đề | Vì sao chưa ghi mục | Câu hỏi cho người dùng (chuyển vào CAU_HOI.md nếu duyệt) |
|---|---|---|
| Nhân vật thứ 2 (Vitruvian CC0 / Reom CC-BY; MB-Lab CẤM) | cần cả đường Python `newcharmorph/nap` lẫn UI chọn nhân vật; cỡ ≥ 1 đợt | Có muốn nhiều nhân vật không, và chọn ai trước? |
| Texture da thật (CharMorph: ảnh da + UDIM; xuong: màu thủ tục) | cần nguồn ảnh có giấy phép + sửa shader + kho vật liệu | Chấp nhận da màu thủ tục hay cần ảnh da? |
| Công cụ soạn nhân vật trong app (cmedit: tính trọng số, đối xứng hoá, xuất morph) | CharMorph coi là bộ ẩn cho dev; xuong hiện làm bằng Python ngoài | Ai là người dùng mục tiêu: chỉ mình (Python đủ) hay người ngoài (cần UI)? |
| Alt topology, combo morph 2^n, corrective-smooth kiểu Finalize | giá trị thấp khi chỉ có 1 nhân vật + xuất bake ngầm | Để "bỏ" có biên bản? |

## Không đề xuất làm (ghi để khỏi bàn lại)

- Toonify: chết sẵn trong CharMorph (module bị comment).
- Adult mode / censor kiểu CharMorph (bật tắt vật liệu `_censor`): không áp dụng — app luôn mặc đồ lót mặc định. Đính chính 2026-12-16: việc "không làm màu quầng vú / lông vùng kín" là Claude từ chối ở phiên trước, KHÔNG phải quyết định của người dùng; đã xét lại — với nhân vật người lớn đây là tính năng vật liệu bình thường của loại app này, làm được nếu người dùng muốn (xem câu hỏi "tô màu ngực").
- Updater GitHub, tải nhân vật online, di chuyển data dir: đặc thù addon Blender, không áp dụng.
- Nhập preset/pose json MB-Lab: định dạng làm được nhưng dữ liệu AGPL bị cấm → chỉ định dạng riêng.

## Đếm lại

Bậc 1: 9 mục (2 S, 6 M, 1 S) · Bậc 2: 3 mục · Bậc 3: 3 mục · Luật: 2 mục ⇒ **17 mục mới**, cộng 4 câu hỏi phạm vi.
Nếu duyệt, phiên điều phối ghi vào `CHECKLIST.md` + file miền tương ứng, mỗi mục một biên bản kiểm độc lập như cũ.
