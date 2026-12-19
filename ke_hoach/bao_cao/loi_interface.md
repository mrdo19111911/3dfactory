# LOI — interface `xuong-kieu` (LOI-1.1 + chữ ký LOI-1.8/2.5) — 2026-12-10

Cửa vào duy nhất: `use xuong_kieu::kieu::*;` (doc comment đầu `kieu.rs` ghi hệ trục + bảng tên chuẩn).
Thứ tự ưu tiên khi lệch: `KIEN_TRUC.md` (§5, §6) > `01_loi_nguon.md` > file miền 02–07.
Phụ thuộc: `glam` (bắt buộc); `serde` tuỳ chọn qua feature `serde` (KIEN_TRUC §6; mặc định tắt).

## 1. Yêu cầu của từng miền → đáp ứng
| miền | yêu cầu | đáp ứng (file) |
|---|---|---|
| 02 DA | Khung/DaCsr/Luoi | `BoKhung`, `Da`, `NhanVat` (tên chuẩn của 01) |
| 02 DA | DaCsr `xuong: Vec<u16>`, `dau`, `w` | TỪ CHỐI: giữ `Da { con_tro, xuong: Vec<u32>, trong_so }` (KIEN_TRUC §6) |
| 02 DA | `the_gioi`, `ma_tran_da` | `dong_hoc.rs` |
| 02 DA | `truc_ban_le` dùng chung DONG | `khop_tn.rs`: `truc_ban_le_tu_nhien`, `goc_gap` (+ luật có `toi`, xem §6) |
| 02 DA | ô `bo_sung` | TỪ CHỐI: dùng `NhanVat.ghi_chu` (BTreeMap, JSON) |
| 02 DA | trait gắn da chung | `gan_da.rs`: trait `GanDa` (KIEN_TRUC §6) |
| 03 DONG | `TenVrm` 55 + `doi_ben()`, `ben()` | `ten_vrm.rs` (viết thật + test); `Ben {Trai, Phai}` ở lõi — DONG KHÔNG định nghĩa lại `Ben` |
| 03 DONG | `ten_vrm` tra 2 chiều | `BoKhung.ten_vrm: Vec<(TenVrm, usize)>`, `vrm_xuong(TenVrm)`, `vrm_cua(i)`, `vrm(&str)` |
| 03 DONG | `nghi` f64, ChuyenDong f64 | TỪ CHỐI (KIEN_TRUC §5 #6): lõi f32; `kieu` re-export `DVec3/DQuat/DMat3/DMat4` để tính f64 bên trong |
| 03 DONG | ChuyenDong meta | `ChuyenDong.meta: BTreeMap<String,String>` |
| 03 DONG | q_nhan/q_nghich/q_xoay/slerp | glam: `a*b`, `inverse()`, `q*v`; `toan::slerp_ngan` (viết thật), `q_tu_truc_goc`, `ma_tran_thanh_q` |
| 03 DONG | FK `the_gioi(k, cd)`, `chuyen_dong_nghi` | `dong_hoc::the_gioi_chuyen_dong`, `ChuyenDong::nghi` (thật) |
| 03 DONG | đọc .npz | thuộc `xuong-npz` (NGUON), không ở lõi |
| 04 MAT | `Hinh` thưa, `Da` CSR không trần | `luoi.rs` `Hinh`, `da.rs` `Da` |
| 04 MAT | `KhopDinh` + vị trí trên lưới bất kỳ | `khop_dinh.rs`: `KhopDinh { chi_so, trong_so, lech }`, `vi_tri`, `kiem`, `co_dinh` (thật) |
| 04 MAT | kề đỉnh CSR + pháp tuyến | `ke::ke_dinh(tam, n)` (thật); `NhanVat.phap: Option<Vec<Vec3>>`; `lbs::phap_tuyen` |
| 04 MAT | HoatAnh kênh hình theo tên | TỪ CHỐI (KIEN_TRUC §6): HoatAnh dùng chỉ số; ChuyenDong.hinh theo tên |
| 05 TOC | re-export glam, Xuong, Da, Hinh, TuThe, `the_gioi` | có |
| 05 TOC | `gan_da(dinh, da, mt)` | `lbs::lbs_dinh(dinh, da, ma_tran_da, ra)` |
| 05 TOC | enum tên xương VRM | `TenVrm` |
| 05 TOC | `bam_f32` | `bam.rs` (thật, FNV-1a 64 trên bit) |
| 05/07 | lò xo + va chạm | `lo_xo.rs`: `Cau, VienNang, HinhVaCham, BoVaCham, KhopLoXo, ChuoiLoXo` (đúng trường của 05). TOC giữ `TrangThaiLoXo`, `DongHo`, thuật toán |
| 06 XEM | chuyển Trs, Xuong, Da, Hinh, KenhXuong, HoatAnh, TuThe, NhanVat | có; `Xuong.nghi` nay là Mat4 thế giới (+ `BoKhung.nghich_gan`), `NhanVat.khung` thay `xuong`, HoatAnh tách khỏi NhanVat |
| 06 XEM | `LenhCam`, `Doan` | TỪ CHỐI (KIEN_TRUC §6: ở lại `xuong-ve`) |
| 06 XEM | `uv`, `NhomLuoi`, `MoTaVatLieu`, `AnhRgba8` | `NhanVat.uv`, `NhanVat.nhom`, `vat_lieu.rs` |
| 06 XEM | derive PartialEq, serde | PartialEq mọi kiểu dữ liệu; serde tuỳ chọn cho `TenVrm, Ben, LopXuong, Trs, ThanhTruot, TuyChonDung, LoaiBe` |
| 06 GD | thanh "đổi xương" | `MayHinhNguoi::thanh_doi_xuong(k) -> bool` |
| 07 XUAT | NhanVat nhiều phần (tam, uv, vật liệu) | `NhanVat.nhom: Vec<NhomLuoi>` (rỗng = 1 nhóm, `nhom_hieu_luc()`) — cộng thêm, không phá 01 |
| 07 XUAT | `HinhThua`, `VatLieu`, `Anh` | `Hinh`, `MoTaVatLieu`, `enum Anh { Ma{byte,mime}, Tho(AnhRgba8) }` |
| 07 XUAT | `cuc_bo()`, `lbs()`, `the_gioi()` | `cuc_bo_khung`/`tu_the_khung`, `lbs`, `the_gioi` |
| 07 XUAT | trait `BieuCamXuong` | `bieu_cam.rs` theo chữ ký KIEN_TRUC: `so, ten(i), xuong_mat, tu_the(i, &mut TuThe)` |
| 07 XUAT | 55 tên VRM ở lõi | `TenVrm` (thứ tự = `TEN_VRM` Python), `BAT_BUOC` 15, `cha_chuan()` |
| mọi | `nguong::TONG_TRONG_SO = 1e-5` | `nguong.rs` |
| 03 | trait `DiemDaDeChan` | HOÃN (KIEN_TRUC §5 #34) |

## 2. Quyết định tên khi mâu thuẫn
- `BoKhung` (không `Khung`), `Da` (không `DaCsr`), `NhanVat` (không `Luoi`/`NhanVatKhung`), `Hinh` (không `HinhThua`),
  `MoTaVatLieu` (không `VatLieu`, tránh trùng `xuong-ve::VatLieu`), `cha_chuan` (KIEN_TRUC; 01 không có).
- `BoKhung.ten_vrm` đổi từ `Vec<(String, usize)>` (01) sang `Vec<(TenVrm, usize)>` (KIEN_TRUC §6).
- `KhopDinh.chi_so` (KIEN_TRUC), `ChuyenDong.meta` (KIEN_TRUC), `NhomLuoi.vat_lieu: u32` (KIEN_TRUC; không Option).
- `LoaiBe { Da, Mat, Rang, Luoi, Loi, Toc, Vai, Khac }` theo KIEN_TRUC.
- Không tạo alias (`Q`, `V3`, `M3`, `Khung`…).

## 3. Danh sách công khai (qua `kieu`)
Kiểu: `Vec2 Vec3 Quat Mat3 Mat4 DVec3 DQuat DMat3 DMat4` (glam) ·
`Trs {t,r,s}` (`DON_VI`, `ma_tran`, `tu_ma_tran`, Default) · `LoiKieu` (11 biến thể, Display tiếng Việt) ·
`TenVrm` (55; `TAT_CA`, `BAT_BUOC`, `chi_so`, `tu_chi_so`, `ten`, `tu_ten`, `bat_buoc`, `ben`, `doi_ben`, `cha_chuan`) · `Ben` ·
`LopXuong` (`ten`, `tu_ten`) · `Xuong {ten, cha, nghi, dai, lop}` ·
`BoKhung {xuong, ten_vrm, nghich_gan, tra(riêng)}` (`moi`, `rong`, `dat_nghich_gan`, `dung_lai_tra`, `so_xuong`, `vi_tri`, `vrm`,
`vrm_xuong`, `vrm_cua`, `dau`, `duoi`, `nghich_gan_cua`, `con`) ·
`Da {con_tro, xuong, trong_so}` (`tu_bang_k`, `kiem`, `so_dinh`, `hang`, `nhieu_nhat`, `cat_k`, `chuan_hoa`) ·
`KhopDinh {chi_so, trong_so, lech}` (`co_dinh`, `kiem`, `vi_tri`) ·
`Hinh {ten, chi_so, delta}` · `NhanVat {ten, dinh, tam, uv, phap, nhom, khung, da, hinh, ghi_chu}` (`kiem`, `tu_the_nghi`,
`nhom_hieu_luc`, `vi_tri_hinh`) · `ChuyenDong {ten, fps, so_khung, so_xuong, xoay, tinh_tien, hinh, lap, meta}` (`nghi`, `o`, `kiem`) ·
`KenhXuong {xuong, t, r, s}` · `HoatAnh {ten, fps, so_khung, kenh, hinh}` (`dai_giay`) · `TuThe {cuc_bo, hinh}` ·
`ThanhTruot {ten, nho_nhat, lon_nhat, mac_dinh, nhom}` · `TuyChonDung {ha_tay_do, so_xuong_moi_dinh}` ·
`LoaiBe` · `NhomLuoi {tam, vat_lieu, loai}` · `CheDoAlpha {Duc, Cat(f32), Tron}` ·
`MoTaVatLieu {ten, loai, mau_goc, anh_mau, anh_phap, anh_kim_nham, kim_loai, nham, alpha, hai_mat, tan_xa, ban_kinh_tan_xa}` ·
`AnhRgba8 {rong, cao, dl, srgb}` · `Anh {Ma{byte,mime}, Tho}` · `Cau` · `VienNang` · `HinhVaCham` · `BoVaCham {hinh, nhom}` ·
`KhopLoXo {xuong, r_cham, cung, luc_trong, huong_trong, can}` · `ChuoiLoXo {khop, nhom_va_cham, tam}`.
Trait (object-safe, có test `Box<dyn …>`): `MayHinhNguoi` (thanh, gia_tri, dat_thanh, thanh_doi_xuong, tam, luoi_nghi,
dung_nhan_vat) · `GanDa` (chuan_bi, gan) · `BieuCamXuong` (so, ten, xuong_mat, tu_the).
Hàm: `bam_f32` · `ke_dinh` · `q_tu_truc_goc` · `q_thanh_truc_goc` · `goc_lech` · `slerp_ngan` · `ma_tran_thanh_q` ·
`khung_tu_dau_duoi` · `nghi_cuc_bo` · `cuc_bo_khung` · `tu_the_khung` · `the_gioi` · `ma_tran_da` ·
`the_gioi_chuyen_dong` · `cong_hinh` · `lbs_dinh` · `lbs` · `phap_tuyen` · `sang_hoat_anh` · `tu_hoat_anh` ·
`lay_mau` · `truc_ban_le_tu_nhien` · `goc_gap` · `nguong::TONG_TRONG_SO` ·
`kieu::gia::{nhan_vat_gia, chuyen_dong_gia, MayNguoiGia (moi)}`.

## 4. Trạng thái thân hàm
Mọi thân hàm đã viết thật + test (LOI-1.2…2.5 đạt, xem `kiem/bien_ban/`); không còn `todo!`/`unimplemented!` trong crate.

## 5. Ghi chú
- `gia.rs` ở hệ glTF: Python (x,y,z) → (x,z,−y); ống dọc +x, tâm y = 1,2; `truc_phu` glTF = +z (= (0,−1,0) Python).
- `khung_tu_dau_duoi`: trục dự phòng glTF = +X nếu |Y.x| < 0,9, ngược lại +Y (= (0,0,1) Python sau đổi trục).
- `BoKhung::moi` từ chối TenVrm trùng; sửa thẳng `xuong` thì gọi `dung_lai_tra()` (`vi_tri` tự rơi về tìm tuần tự nếu lệch).
- `antonia_d.npz` thật có **41 khoá** (kế hoạch 01 ghi 43) — NGUON-1.2 so theo 41.
- Cargo gốc: `zip 9.9.0` `default-features=false, features=["deflate-flate2"]` + `flate2` workspace (`rust_backend`).
  zip 9.9 không bật backend cho flate2 → `xuong-npz/Cargo.toml` PHẢI thêm `flate2.workspace = true`, không thì mọi crate
  dùng xuong-npz (nguon, vang) báo "No compression backend selected".

## 6. Bổ sung đợt 1 (2026-12-10, chỉ CỘNG THÊM; trả lời miền: `yeu_cau/loi_tra_loi.md`)
- `khop_tn`: `truc_ban_le_toi(k, i, toi: Option<Vec3>) -> (Vec3, f32)` (luật mới của `_dong_khop.truc_ban_le`, theo
  `bao_cao/sua_vai_truc.md`; `None` = luật cũ), `goc_quay_toi(k, i, truc, goc_tuyet_doi) -> f32` (`quay_toi_goc`),
  `goc_gap_theo(k, the_gioi, i, truc_nghi) -> f32`, hằng `GOC_DU_PHONG_DO`, `GAP_TIN_DO`. `truc_ban_le_tu_nhien`, `goc_gap`
  giữ nguyên hành vi (gọi sang hàm mới).
- `lbs`: `struct BoNhoLbs { the_gioi, ma_tran_da, dinh }` + `lbs_vao(nv, tt, &mut BoNhoLbs, ra)` (bộ nhớ của người gọi; `lbs`
  nay gọi sang nó với bộ nhớ thread-local, kết quả trùng tuyệt đối).
- `doi_hoat::lay_mau_nghi(nghi: &[Trs], so_hinh, ha, giay, ra)` (không cấp phát; `lay_mau` gọi sang nó).
- `nhom_dinh` (module mới): `NhomTrongSo { ten, con_tro, dinh, trong_so }` (`rong`, `them`, `so_nhom`, `nhom`, `nhom_thu`, `kiem`),
  `KhopRigify { ten, khop }` (`them`, `tim`, `kiem`) — yêu cầu MAT #1, #2.
- serde tuỳ chọn thêm cho `ChuyenDong`, `TuThe` (yêu cầu DONG #1).
- Doc: `Da::cat_k(0)` = không cắt (chỉ sắp ổn định + chuẩn hoá); 3 doc-test ở `kieu.rs`; `examples/vi_du.rs`; `cargo doc` 0 cảnh báo của crate.
- Test mới: `khung::thu::do_vi_tri_800` (#[ignore]), `ke::thu::vet_can_nguoi_gia`, `khop_dinh::thu::vi_tri_tren_nguoi_gia`,
  `khop_tn::thu_toi::*` (4), `lbs::thu::lbs_vao_trung_lbs`, `doi_hoat::thu::lay_mau_nghi_trung_lay_mau`, `nhom_dinh::thu::*` (3),
  `chuyen_dong::thu::co_serde` (feature serde). `tests/vang_fk.rs` tách phần dựng sang `tests/chung/mod.rs`, in "BỎ QUA" khi thiếu golden.
