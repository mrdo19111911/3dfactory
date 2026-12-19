# Chặng B0 — phép thử: dời ánh sáng thành một crate (2026-12-18)

Quyết định người dùng D30: dời riêng ánh sáng thành một crate. ĐẠT nếu một thay đổi đèn có mã chỉ chạm ≤ 5 tệp trong 1 crate và ảnh trùng từng byte; không đạt thì dừng chặng B. Xong B0 thì DỪNG HỎI.
Khảo sát (agent Plan, 18/12): hiện 23 tệp / 3 crate có mã đèn; bảng chi tiết ở cuối tệp này.

## Điều agent chính chốt (báo người dùng khi dừng hỏi)
- B-1. Phương án X: `xuong-ve` phụ thuộc crate đèn (đơn giản, ít rủi ro cho yêu cầu trùng byte).
- B-2. Thay đổi mẫu để chấm: T2 "đèn rọi" (thêm `diem`, `huong`, góc nón; không đổ bóng). T1 "màu đèn trong gói" làm đối chứng. T3 "thêm một ô trên dải Góc nhìn" được đếm và báo, biết trước là KHÔNG đạt (phần giao diện ở `xuong-bang`, việc cỡ B2).
- B-3. Bằng chứng trùng byte = VĂN BẢN shader ghép xong trùng từng byte + khối số gửi GPU trùng từng bit (cùng chữ + cùng số ⇒ cùng ảnh), cộng cổng GD-8.1. Vì thế mọi đoạn WGSL dời đi phải được ghép lại ĐÚNG VỊ TRÍ CŨ.
- B-4. Danh sách shader nạp nóng từ 9 tệp (D21) thành 12 (thêm 3 đoạn của crate đèn).
- B-5. Không sửa root `Cargo.toml`: crate dùng nhau bằng `xuong-anh-sang = { path = "../xuong-anh-sang" }`.
- B-6. Không xoá tệp nào. Tệp cũ hết dùng (ví dụ `crates/xuong-app/goi_mac_dinh/anh_sang/**`) để nguyên, ghi vào mục "TỆP CŨ KHÔNG CÒN DÙNG" của báo cáo để hỏi người dùng sau.

## Crate mới `crates/xuong-anh-sang`
Phụ thuộc cho phép: `glam`, `serde`, `toml`, `xuong-goi`, và `xuong-kieu` NẾU kiểu `Den` hiện cần. CẤM: `xuong-ve`, `xuong-app`, `xuong-bang`, wgpu, egui.

```
src/lib.rs        chỉ khai mô-đun + pub use
src/den.rs        struct Den (+ Default) và mọi phần thuần CPU của xuong-ve/src/den.rs: hằng (SO_DEN_TOI_DA, SO_THUC, CO_ANH_SANG…),
                  SH9, he_so_moi_truong, do_roi_moi_truong, den_gpu, dong_goi, ghi_moi_truong; den_bong (từ bong.rs:26-41)
src/goi.rs        LOAI = "anh_sang", MA_MAC_DINH = "deu", MAC_DINH: [(&str, &str); 3] (include_str!), GoiDen, DenGoi,
                  doc(ma, noi_dung) -> Result<GoiDen, String>, thu_tu(&GoiDen) -> Option<i32>,
                  AnhSangCanh { den: Vec<Den>, moi_truong: f32 } + AnhSangCanh::tu_goi(&GoiDen)
src/den_kieu.wgsl = chung.wgsl dòng 18–33 (DenGpu, AnhSang…)          → pub const WGSL_KIEU
src/den_ham.wgsl  = chung.wgsl dòng 82–150 (anh_troi, so_den, tia_den, khuech_tan) → pub const WGSL_HAM
src/den_toc.wgsl  = toc.wgsl dòng 38–52 (den_toc)                      → pub const WGSL_TOC
goi_mac_dinh/anh_sang/{deu,mot_den,hai_den}/goi.toml   (chép từng byte từ crates/xuong-app/goi_mac_dinh/anh_sang/)
tests/goi.rs      (nội dung của crates/xuong-app/tests/goi_anh_sang.rs, đổi đường dẫn)
```
- Số dòng nêu trên là của lượt khảo sát: agent tự xác định lại ranh giới chính xác; mỗi đoạn WGSL là MỘT khoảng dòng liên tục, chép nguyên từng byte (kể cả kiểu xuống dòng).
- Phép tính giữ nguyên từng bit. `dong_goi` không còn nhận `&Nen` (kiểu của xuong-ve) mà nhận đúng các số nó cần từ `Nen` (ví dụ `troi_dat: ([f32; 3], [f32; 3])`); phần lấy số từ `Nen` ở lại xuong-ve.
- `so_trong_khoang` (`crates/xuong-app/src/goi/mod.rs:64`) nếu hàm đọc gói cần: thêm bản `pub` vào `xuong-goi` (app sẽ `pub use` lại ở lượt sau).

## Mốc (viết TRƯỚC khi dời, không được sửa hằng số sau đó)
- `crates/xuong-ve`: test băm (FNV-1a 64, tự viết, không thêm crate) văn bản WGSL ĐÃ GHÉP của từng ống vẽ có dùng `chung.wgsl` (da, vải, tóc thẻ, tóc sợi, mắt, đơn, nền… liệt kê đủ theo mã) + độ dài văn bản.
- `crates/xuong-app`: test băm bit của khối `[f32; SO_THUC]` (`dong_goi`) và `den_bong` cho 3 gói nhúng `deu`, `mot_den`, `hai_den` (đọc gói → `AnhSangCanh::tu_goi` → `dong_goi` với nền / phơi sáng mặc định của app).
- Sau khi dời: hai test này phải qua với HẰNG SỐ KHÔNG ĐỔI. Chỉ được sửa chỗ gọi hàm cho khớp chữ ký mới.

## Sau khi dời
- `xuong-ve`: `den.rs` chỉ giữ phần cần `Canh`/`Nen` (`troi_dat`, `HE_SO_TROI`, `kieu_moi`…) + `pub use xuong_anh_sang::…` để mọi đường `xuong_ve::den::…`, `xuong_ve::kieu::Den`, `xuong_ve::vat_lieu::Den` cũ vẫn dùng được; `bong.rs`, `ve_vl.rs` gọi hàm của crate mới; `chung.wgsl`, `toc.wgsl` bỏ đoạn đã dời; chỗ ghép shader chèn `WGSL_KIEU`, `WGSL_HAM`, `WGSL_TOC` đúng vị trí cũ; nạp nóng nhận thêm 3 tên tệp `den_kieu.wgsl`, `den_ham.wgsl`, `den_toc.wgsl`; các `Den { … }` viết đủ trường trong test đổi sang `..Den::default()` (để thêm trường sau này không gãy).
- `xuong-app`: `anh_sang.rs` còn `pub use xuong_anh_sang::goi::AnhSangCanh;` `goi/anh_sang.rs` chỉ giữ phần nối vào `UngDungXuong` (`den_cua`, `ap`, `chon_anh_sang`) + `pub use xuong_anh_sang::goi::*`; gói nhúng lấy từ `xuong_anh_sang::goi::MAC_DINH`; `tests/goi_anh_sang.rs` để nguyên nếu còn dịch được, không thì chỉ sửa đường dẫn.

## Chia tệp (không hai agent sửa cùng một tệp)
| Lượt | Agent | Tệp |
|---|---|---|
| 1 | M (mốc) | `crates/xuong-ve/tests/moc_b0.rs` hoặc `src/moc_b0.rs` (+1 dòng `lib.rs`), `crates/xuong-app/tests/moc_b0.rs` |
| 1 | K (crate mới) | `crates/xuong-anh-sang/**`, `crates/xuong-goi/src/**` (chỉ thêm `so_trong_khoang`) |
| 2 | V | `crates/xuong-ve/**` (trừ hằng số của mốc), được sửa `crates/xuong-anh-sang/src/*.wgsl` nếu lệch byte |
| 2 | P | `crates/xuong-app/Cargo.toml`, `src/anh_sang.rs`, `src/goi/anh_sang.rs`, `src/goi/mod.rs`, test của app chỉ khi gãy biên dịch |
| 3 | kiểm + chấm | chỉ đọc + chạy test |

## Chấm (lượt 3)
Đếm trên giấy (không sửa mã) số tệp phải chạm cho T1, T2, T3 SAU khi dời, tách "tệp nguồn" và "tệp test", nêu từng tệp. Báo trung thực kể cả khi không đạt.

## Hiện trạng trước khi dời (khảo sát)
- xuong-app: `src/anh_sang.rs` (AnhSangCanh::tu_goi), `src/goi/anh_sang.rs` (1–91 đọc gói; 93–127 nối app), `src/goi/mod.rs`, `src/goi/tham_so.rs`, `src/canh.rs`, `src/ung_dung_lenh.rs`, `src/lib.rs`.
- xuong-bang: `src/goc_nhin.rs`, `src/kieu.rs`, `src/kieu_xem.rs`, `src/gia.rs`.
- xuong-ve: `src/den.rs`, `src/bong.rs`, `src/vat_lieu.rs` (struct Den 104–115, 185–189), `src/kieu.rs`, `src/ve_vl.rs`, `src/canh_ve.rs`, `src/nen.rs`, `src/lib.rs`, `src/gia_ung_dung.rs`, `src/chung.wgsl`, `src/bong.wgsl`, `src/bong_sau.wgsl`; shader dùng đèn: `toc.wgsl`, `mat.wgsl`, `da.wgsl`, `vai.wgsl`, `toc_soi.wgsl`, `don.wgsl`, `nen.wgsl`; ghép shader: `src/shader_nong.rs`.
- Test có `Den { … }` đủ trường: `xuong-ve/src/den.rs:154`, `tests/den.rs:41,113-115,146-148`, `tests/anh_nap_muon.rs:59`, `tests/gpu_da.rs:234`, `tests/kiem_chung/mod.rs:84`.
