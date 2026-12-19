# Danh sách CODE bỏ được: miền Xem + Giao diện (2026-12-14)

Chỉ đọc, không chạy cargo, không sửa/xoá file nào khác. Phạm vi: `crates/xuong-ve`, `xuong-bang`, `xuong-app`, `xuong-anh`, `xuong-xem` (crate cũ). File rác (`.log`, `.bak`, ảnh, thư mục kiểm) đã nằm trong `ke_hoach/bao_cao/xem_gd_de_xuat_xoa.md`, không lặp lại ở đây.

Phương pháp: đếm số lần mỗi định danh xuất hiện trong toàn `crates/` (kể cả tests/examples của crate khác); tìm `mod`/`#[path]` để xác định file có được biên dịch không; so md5 và độ trùng định danh giữa các file. Đây KHÔNG phải kết quả của trình biên dịch. Cần `cargo check` / `cargo test` để xác nhận lại (chưa chạy theo yêu cầu).

## 1. Hàm/hằng/kiểu không ai gọi

| Đường dẫn (file:dòng) | Số dòng | Bằng chứng không ai dùng | Rủi ro nếu bỏ | Ghi chú |
|---|---|---|---|---|
| `crates/xuong-ve/src/gizmo_keo.rs:218-221` (`pub fn huy`) | 4 | Tên `huy` chỉ xuất hiện 1 lần trong `crates/`; `grep "\.huy()"` = 0 | thấp | Chưa chắc: doc ghi "Huỷ kéo (Esc)". Nếu người dùng muốn Esc huỷ kéo thì đây là chỗ cần nối, không nên bỏ. Cần người dùng quyết. |
| `crates/xuong-app/src/thu_vien_anh.rs:16-17` (`pub const CO_ANH_NHO`) | 2 | `grep CO_ANH_NHO crates/` chỉ có 1 dòng (định nghĩa) | thấp | Hằng công khai của lib xuong-app. Chưa kiểm ngoài `crates/` (không có crate nào khác ngoài đó). |

Không tìm thấy hàm/kiểu chết nào khác. Các hàm `fn` riêng tư còn lại chỉ có 1 định nghĩa đều là `#[test]` (chạy bởi harness), không phải code chết.

## 2. `#[allow(dead_code)]`

Có 10 file dùng `#![allow(dead_code)]` trong 5 crate: `xuong-ve/tests/{ghi_cho_duyet,kiem_chung,kiem_dot7_anh,so_chuan}`, `xuong-bang/tests/chung`, `xuong-app/tests/{gd_7_chung,kiem_gd7_chung,tac_gia_nut}`, `xuong-xem/tests/{glb_tu_dung,ngau}`.

Kết quả: không có hàm nào bị che mà thực sự chết. Ba hàm nghi ngờ trong `kiem_dot7_anh.rs` (`bon_anh_hien_tai_va_hieu`, `tat_bat_tung_yeu_to`, `bon_anh_voi_vat_lieu_that`) đều có `#[test]`, nên chạy thật. Không có mục nào để bỏ ở nhóm này.

## 3. File mồ côi, file hậu tố rác

- Quét `mod` đơn thuần báo 15 file `src/` không được khai báo. Kiểm tra lại thì cả 15 đều được nạp bằng `#[path = "..."]` (ví dụ `xuong-ve/src/gizmo.rs:149-154`, `kho_luoi.rs:163-171`, `gia.rs:11,122`, `xuong-xem/src/ung_dung.rs:12`). Vậy KHÔNG có file mồ côi thật. Kết luận này sửa lại kết quả quét thô ban đầu.
- Hậu tố `_cu`, `_tam`, `.bak`, `.truoc_*`, `.orig`: không có file rác nào trong 5 crate. Các tên có "cu"/"bo" (`bang_cu.rs`, `bo_cuc.rs`, `quay_cua_so.rs`, `so_cu.rs`) đều đang dùng (xem mục 4).
- `crates/xuong-xem/src/main.rs.cho` (15 dòng): đã nêu trong file `xem_gd_de_xuat_xoa.md` (#21, "nên hỏi"). Không lặp lại.

## 4. Bản lặp code và test

| Đường dẫn (file:dòng) | Số dòng | Bằng chứng | Rủi ro nếu bỏ | Ghi chú |
|---|---|---|---|---|
| `crates/xuong-xem/src/ve/duong.rs` | 103 | md5 TRÙNG byte với `crates/xuong-ve/src/duong.rs` | cao | `xuong-xem` vẫn là crate đang dùng (exe, gói `phat_hanh/`). Muốn bỏ thì phải để xem dùng bản của xuong-ve, mà điều này có thể tạo vòng phụ thuộc (xuong-ve dev-dep xuong-xem). Chưa chắc khả thi, cần kiểm. |
| `crates/xuong-xem/src/ve/may_quay_thu.rs` | 95 | md5 TRÙNG byte với `crates/xuong-ve/src/may_quay_thu.rs` | vừa | Chỉ là unit test (`#[cfg(test)]` tại `xem/src/ve/may_quay.rs:152-154`). Bỏ thì cổng `cargo test -p xuong-xem --lib` mất các ca này. |
| `crates/xuong-xem/src/ve/dong_ho.rs` | 112 | độ trùng định danh 99% với `xuong-ve/src/dong_ho.rs` (111 dòng) | cao | Gần trùng, chưa diff từng dòng. Chỉ là ứng viên gộp, chưa chắc là cùng hành vi. |
| `crates/xuong-xem/src/ve/giao_dien.rs` | 110 | 92% với `xuong-ve/src/giao_dien.rs` (113 dòng) | cao | như trên |
| `crates/xuong-xem/src/ve/tat_dinh.rs` | 140 | 94% với `xuong-ve/src/tat_dinh.rs` (143 dòng) | cao | như trên |
| `crates/xuong-xem/src/ve/may_quay.rs` | 154 | 94% với `xuong-ve/src/may_quay.rs` (149 dòng) | cao | Chứa cả `mod thu` test; gộp phải giữ test. |
| `crates/xuong-xem/src/ve/chup.rs`, `cua_so.rs` | 142, 149 | 74%, 68% với bản xuong-ve | — | Không đếm vào tổng vì độ giống thấp, chưa chắc |
| `crates/xuong-xem/src/bang/phong.rs` | 54 | 84% với `xuong-bang/src/phong.rs` (61 dòng) | thấp–vừa | Cả thư mục `xem/src/bang/` (608 dòng) là bảng cũ, vẫn được `xem/src/ung_dung.rs:121,149,170` gọi. Khác về kiến trúc với `xuong-bang` mới, không phải bản sao. Bỏ = phải đổi exe sang xuong-app. |
| `crates/xuong-xem/tests/tat_dinh.rs` | 117 | 96% với `crates/xuong-ve/tests/tat_dinh.rs` (116 dòng) | vừa | Khác nhau: import (`xuong_xem` / `xuong_ve`) và 1 assert `phan_tich_goc("Can_Mat")` chỉ có ở bản xem. Nếu bỏ bản xem, cần giữ assert đó (chuyển sang bản xuong-ve). |
| `crates/xuong-xem/examples/thu_ve.rs` và `crates/xuong-ve/examples/thu_ve.rs` | 76, 12 | 15%, khác hẳn | — | KHÔNG trùng. Ví dụ `xuong-ve` đổi tên thành `thu_canh` trong Cargo.toml để khỏi đè exe. Giữ. |
| `crates/xuong-ve/examples/so_cu.rs` | 88 | Chỉ file này dùng `xuong_xem` (dev-dependency `xuong-ve/Cargo.toml`) | vừa | Bỏ được nếu bỏ dev-dep xuong-xem. Nhưng cổng XEM-1.1 và 1.4 (`cargo check --examples`) và ảnh chuẩn đối chiếu phụ thuộc vào nó. |
| `crates/xuong-bang/tests/bang_cu.rs` | 149 | Không thấy trùng: theo đầu file, đây là bản viết lại test bảng cũ (GD-3.1, từ `xuong-xem/tests/bang.rs`, `bang_rong.rs`) bằng `Lenh`. Chưa đo trực tiếp độ giống với `xuong-xem/tests/bang.rs` | — | Giữ. Đề bài đoán là trùng, kiểm lại thì không thấy trùng nội dung. |
| `crates/xuong-bang/tests/bang_rong.rs` (35) và `crates/xuong-xem/tests/bang_rong.rs` (62) | 35, 62 | 28% | — | Không đủ trùng để bỏ. |

Kiểm toàn bộ `tests/` và `examples/` của 5 crate: không có file nào trùng md5 sau khi bỏ khoảng trắng (mục E của quét). Phần "trùng nội dung" chỉ ở mức gần như đã nêu trên.

## 5. Tổng hợp dòng "bỏ được" (dòng `.rs`)

| Mức rủi ro | Dòng | Thành phần | Điều kiện |
|---|---|---|---|
| Thấp | 6 | `gizmo_keo.rs` huy (4) + `thu_vien_anh.rs` CO_ANH_NHO (2) | Người dùng đồng ý. Huy: chốt xem có muốn Esc huỷ kéo không |
| Vừa | 212 | `xem/tests/tat_dinh.rs` (117) + `xem/src/ve/may_quay_thu.rs` (95) | Chuyển assert `Can_Mat` sang bản xuong-ve; cổng `--lib` của xem đổi số ca |
| Vừa (phụ) | 88 | `xuong-ve/examples/so_cu.rs` | Chỉ khi bỏ dev-dep xuong-xem, và cổng XEM-1.1/1.4 đã có ảnh chuẩn thay |
| Cao | 619 | `xem/src/ve/{duong 103, dong_ho 112, giao_dien 110, tat_dinh 140, may_quay 154}` | Chỉ là GỘP, không phải xoá. Cần kiểm diff từng dòng và exe xem |
| Cao | 608 | `xem/src/bang/` (cả thư mục) | Khi exe xuong-xem được thay bằng xuong-app (việc hỏi người dùng) |
| Cao (cuối dự án) | 7 784 | Cả crate `xuong-xem` (src 3723 + tests 3984 + examples 77) | Gỡ crate cũ. Phụ thuộc exe `target/release/xuong-xem.exe`, gói `phat_hanh/`, cổng XEM-0.1 đến 0.5, `xuong-app/Cargo.toml:7-8` (bin tạm). Ghi là "hỏi người dùng". Số này bao gồm các dòng cao ở trên, không cộng thêm |

Tổng thực tế có thể bỏ theo từng bước: thấp 6 dòng; vừa 212 (+88 có điều kiện); cao 619 + 608 (gộp/thay exe). Chưa tính `xem/src/doc/` (773 dòng) vì chưa đối chiếu được với `xuong-da`/`xuong-glb` (chưa chắc).

## 6. Số dòng `.rs` hiện tại (đếm bằng `find ... -name '*.rs' | xargs cat | wc -l`, có timeout)

| Crate | Dòng `.rs` |
|---|---|
| xuong-ve | 17 648 |
| xuong-bang | 6 425 |
| xuong-app | 15 845 |
| xuong-anh | 1 126 |
| xuong-xem | 7 718 |

## 5 mục lớn nhất (theo dòng bỏ được)

1. Cả crate `xuong-xem` (7 784 dòng): rủi ro CAO, phải hỏi người dùng khi gỡ.
2. `xem/src/bang/` (608 dòng): rủi ro CAO, phụ thuộc exe.
3. Nhóm `xem/src/ve/` gần trùng `xuong-ve` (619 dòng): rủi ro CAO, chỉ gộp được sau khi diff.
4. `xem/tests/tat_dinh.rs` (117 dòng): rủi ro VỪA, trùng 96%.
5. `xem/src/ve/may_quay_thu.rs` (95 dòng): rủi ro VỪA, trùng byte, chỉ là unit test.

Chưa chắc: (a) kiểm "không ai dùng" dựa trên đếm định danh, có thể bỏ sót ca trùng tên; (b) pub item chỉ được test trong cùng crate dùng chưa tách riêng; (c) mức trùng gần (dong_ho, giao_dien, tat_dinh, may_quay) chưa diff từng dòng.

Bước tiếp theo đề xuất (chưa làm): chạy `cargo check -p xuong-ve -p xuong-bang -p xuong-app -p xuong-xem --all-targets` và đọc cảnh báo `dead_code`, rồi diff 5 cặp gần trùng trước khi quyết định gộp.
