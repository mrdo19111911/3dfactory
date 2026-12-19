# Interface crate `xuong-nguon` (NGUON-2.1) + đổi trục (NGUON-5.1) — 2026-12-10

Cửa vào: `use xuong_nguon::kieu::*;`. Thân giả trả `Err(LoiNguon::ChuaLam("<module>::<hàm>"))` hoặc giá trị rỗng
(không `todo!`). Đầu mỗi file ghi: ID mục chủ, file Python đáp án, công thức, tiêu chuẩn kiểm.
Hệ trục: kiểu `Ncm*`, `BoXuongNguon`, `ThamSo`, hàm `*_py` = hệ Python (z lên, mặt −y); mọi kiểu lõi trả ra = glTF.

## Kiểm (nguyên văn, 2026-12-10)
- `cargo check -p xuong-nguon` → `Finished dev profile … EXIT 0` (chỉ còn cảnh báo manifest gốc `unused workspace dependency xuong-nguon`, không thuộc crate này).
- `cargo clippy -p xuong-nguon --all-targets -- -D warnings` → `Finished dev profile … EXIT 0`.
- `XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-nguon -- --nocapture` → `test result: ok. 7 passed; 0 failed`;
  dòng golden: `bx: dinh 5.90e-8 nghi 4.77e-8 delta 0.00e0 tinh_tien 3.26e-9 xoay 2.58e-8 fk 2.03e-7 lbs 3.67e-7`.

## Kiểu (`kieu.rs` + `kieu_ncm.rs`, `kieu_mat.rs`, `loi.rs`)
| kiểu | ghi chú |
|---|---|
| `NcmNhanVat { ten, tam: Vec<[u32;3]>, kieu_ten, nen: Vec<Vec<[f32;3]>>, kieu_mac_dinh: usize, bat: Vec<Vec<bool>>, kho, thanh, meta, xuong: Option<BoXuongNguon>, canh_bao }` + `n_dinh()` | đúng từng trường `newcharmorph/kieu.py::NhanVat` |
| `KhoMorph { ten, n_dinh, con_tro: Vec<usize>, chi_so: Vec<u32>, delta: Vec<[f32;3]> }` + `so_morph()` | |
| `BangThanh { ten, nho_nhat, lon_nhat, mac_dinh: Vec<f64>, nguon, loai: Vec<i8>, tr_con_tro: Vec<usize>, tr_thanh: Vec<u32>, tr_dau: Vec<f64> }` + `so_thanh()` | hằng `DON, DUONG, AM, TO_HOP, TAT: i8`, `NGUON_CHARMORPH` |
| `BangMeta { ten, con_tro: Vec<usize>, thanh: Vec<u32>, c0, c1: Vec<f64> }` | |
| `BoXuongNguon { ten, cha/khop_dau/khop_duoi: Vec<i32> (−1), khop_ten, k_con_tro: Vec<usize>, k_chi_so: Vec<u32>, k_trong_so: Vec<f64>, k_lech: Vec<DVec3>, d_con_tro, d_xuong, d_trong_so }` + `so_xuong()`, `n_dinh()`, `so_khop()` | `BoXuong` Python |
| `ThamSo { gia_tri, meta: BTreeMap<String,f64>, kieu: String, ti_le: f64, tinh_tien: [f64;3], tu_the: BTreeMap<String,[f64;3]> }`, Default ti_le = 1 | |
| `CatDa { k4, k8, k }`, `DauDuoi { dau, duoi, tam: Vec<DVec3> }`, `KhungNghi { nghi: Vec<DMat4>, dai: Vec<f64> }` | kết quả trung gian |
| `BaoCaoDung { thanh_da_kep: BTreeMap<String,f64>, ha_tay_do, so_xuong, so_xuong_moi_dinh: u32, so_xuong_moi_dinh_nguon, cat_k4, cat_k8, cat, vrm_thieu_bat_buoc: Vec<TenVrm>, vrm_sai_cay: Vec<String> }` | |
| `KetQuaDung { nv: NhanVat, tam_xoay: Vec<Option<Vec3>>, bao_cao }` | glTF |
| `BangTruc { loai, truc0, to_hop: Vec<Option<ToHop>>, phu: Vec<Vec<u32>> }`, `ToHop { thanh, dau, he_so }` (thanh.rs) | `dung_truc` Python |
| `MayHinh` (may.rs; `ti_le`, `tinh_tien` pub, còn lại pub(crate) + getter) | `MayNumpy` |
| `NhomTrongSo`, `KhopRigify` | `pub use` từ LÕI (`xuong_kieu::nhom_dinh`), cùng trường với bản MAT |
| `MocCoTen { ten, khop: KhopDinh }`, `NguonMat { thu_muc_cm, tep_moc }` + `NguonMat::mac_dinh(goc)` | |
| `DuLieuMat { l3: Vec<Hinh>, nhom, khop, thu_tu_tam: Vec<u32>, nhom_luoi: Vec<NhomLuoi>, ten_vat_lieu, vat_lieu_suy: bool, moc, moc_uoc, canh_bao }` | theo `vang/nguon/KHOA_MAT.md` |
| `LoiNguon { Npz, Kieu, Io, Json, DinhDang, PhienBan, ThieuKhoa, SaiCo, TenLa, CayVong, KhongCoXuong, DaCo, KhongHoTro, ChuaLam }` | Display tiếng Việt; From<LoiNpz>, From<LoiKieu>; `From<LoiNguon> for LoiKieu` |

## Chữ ký từng module
- `doc_ncm` (2.2): `DINH_DANG`, `PHIEN_BAN`, `TEP_MAC_DINH = "newcharmorph/du_lieu/antonia_e.npz"`; `tep_mac_dinh(goc:&Path)->PathBuf`; `nap(&Path)->Result<NcmNhanVat>`; `tu_npz(&mut Npz, tep:&str)`; `doc_truong(&mut Npz, tien_to:&str, tep:&str)` (golden ca gia ở `vao.gia.nv.`).
- `tham_so` (2.3): `nap(&Path)->Result<ThamSo>`; `ghi(&Path, &ThamSo, ghi_de:bool)->Result<()>`; `tu_json(&str, tep)`; `sang_json(&ThamSo)->Result<String>`.
- `doc_bo_xuong` (2.4): `nap_nhan_vat(&Path)->Result<NhanVat>`; `nap_chuyen_dong(&Path, &BoKhung)->Result<ChuyenDong>`.
- `gia` (2.5): `ncm_gia()`, `ncm_gia_rigify()`, `tham_so_gia()`.
- `thanh` (3.1): `BangTruc::moi(&BangThanh, so_morph)`; `gia_tri_cuoi(nv, v, meta, kep)->(Vec<f64>,Vec<f64>)`; `trong_so(nv, &BangTruc, vc, kieu, ms:&[u32], ra:&mut Vec<f64>)`; `trong_so_tham_so(nv, &ThamSo, kep)->Result<Vec<f64>>`.
- `may` (3.2): `MayHinh::moi(Arc<NcmNhanVat>)`; `dat_kep`, `dat_thanh(k, f64)`, `dat_meta(e, f64)`, `dat_kieu(l)->Result`, `dat_goc(b, DVec3)`, `dat_tham_so(&ThamSo)->Result`, `tham_so()`, `luoi_nghi_py()->Vec<DVec3>`, `luoi_nghi_py_ref()`, `luoi_py(tu_the, bien_doi)`; getter `nv, kep, v, meta, kieu, goc, gia_tri_cuoi, cong_meta, trong_so, bang_truc`.
- `may_trait` (3.4): `impl MayHinhNguoi for MayHinh`; `thanh_truot(&NcmNhanVat)->Vec<ThanhTruot>`; `nhom_thanh(&str)->String`.
- `khop` (3.3): `khop_tu_luoi(&BoXuongNguon, &[DVec3])->Vec<DVec3>`.
- `tu_the_ncm` (3.3): `NGUONG_GOC`; `xoay_nhieu(&[DVec3])->Vec<DMat3>`; `fk(x, c, goc)->Result<Vec<DAffine3>>`; `lbs(x, g, dinh)->Vec<DVec3>`; `dat_tu_the(x, dinh, goc)->Result<Vec<DVec3>>`.
- `khung_luat` (4.2): `TRUOC, LEN, SIN_GAP, COS_SONG_SONG, SAT`; `thu_tu_cha_truoc(&[i32])->Result<Vec<usize>>`; `dau_duoi(cha:&[Option<usize>], khop_dau:&[i32], khop_duoi:&[i32], c:&[DVec3])->DauDuoi`.
- `khung_truc` (4.3): `khung_tu_dau_duoi_d(dau, duoi, truc_phu)->Result<DMat4>`; `dung_nghi(cha, dau, duoi)->Result<KhungNghi>`.
- `ten_vrm` (4.1): `CHUOI_THAN`; `anh_xa<S: AsRef<str>>(&[S])->Vec<(TenVrm, usize)>`; `thieu_bat_buoc`, `thieu_tuy_chon(&[(TenVrm,usize)])->Vec<TenVrm>`; `sai_cay(cha, ax)->Vec<String>`.
- `da_csr` (4.4): `da_tu_csr(con_tro:&[usize], xuong:&[u32], trong_so:&[f64], k, doi_chi_so:Option<&[usize]>)->Result<(Da, CatDa)>`.
- `dung` (4.5): `KHOA_TAM`; `tu_newcharmorph(&NcmNhanVat, &ThamSo, &TuyChonDung)->Result<KetQuaDung>`.
- `tu_the_doi` (4.6): `sang_chuyen_dong(&KetQuaDung, &BTreeMap<String,[f64;3]>)->Result<ChuyenDong>`.
- `doi_truc` (5.1, XONG): `C: DMat3`, `c4()`; f64: `diem_d, huong_d, ma_tran_d, quat_d` + `_nguoc_d`; f32: `diem, huong, ma_tran, quat` + `_nguoc`; `diem_ep(DVec3)->Vec3`, `nhieu_diem(&[DVec3], &mut Vec<Vec3>)`; `nhan_vat(&NhanVat)->NhanVat`, `nhan_vat_nguoc`; `chuyen_dong(&ChuyenDong, &BoKhung)->ChuyenDong`, `chuyen_dong_nguoc`.
- `hinh_tu_thanh` (5.2): `hinh(&NcmNhanVat, &[&str])->Result<Vec<Hinh>>`.
- `doc_mat` (7.1): `GOC_MAT`, `GOC_KHOP_THEM`, `TIEN_TO`, `NGUONG_RANG_LUOI`; `goc_ten(&str)->&str`; `la_nhom_mat(&str)->bool`; `nap(&NguonMat, &NcmNhanVat)->Result<DuLieuMat>`.
- `moc_than` (7.2): `TEN_MOC_THAN: [&str; 13]`; `moc_than(&NcmNhanVat)->Result<Vec<MocCoTen>>`.

## Khác §3 và lý do
1. `MayHinh::moi(Arc<NcmNhanVat>)` thay `&NcmNhanVat`: máy cần sở hữu dữ liệu (23–38 MB) để cài `MayHinhNguoi` ('static), và `dung` dùng chung không sao chép. `dat_thanh` nhận f64 (trait nhận f32).
2. `doi_truc`: tên f32 không hậu tố (đúng §3), thêm bản f64 `_d`, chiều ngược `_nguoc`; `chuyen_dong` cần thêm `&BoKhung` (biết xương gốc).
3. `ThamSo` dùng `BTreeMap` (Python dict giữ thứ tự chèn): giá trị khứ hồi bằng, thứ tự khoá JSON có thể khác.
4. Thêm module ngoài §2: `kieu_ncm.rs`, `kieu_mat.rs`, `loi.rs` (giữ `kieu.rs` < 200 dòng, chỉ `pub use` + kiểu nhỏ), `doi_truc_thu.rs`, `doi_truc_vang.rs` (test).
5. `doc_mat::nap` nhận `NguonMat` (L3/93 nhóm từ CharMorph gốc, mốc từ `thu_vien_net/…/mau.npz`) + `nv` (khớp từ antonia_e), theo `KHOA_MAT.md`; vật liệu là bản SUY (`vat_lieu_suy`), có thêm `moc_uoc` (8 mốc ước lượng).
6. Nguồn mặc định = `antonia_e.npz` (golden dung/khung/mat); `antonia_d.npz` chỉ cho golden trong_so/luoi_nghi/tu_the.
7. `Cargo.toml`: thêm `[dev-dependencies] xuong-vang` (nội bộ, cho NGUON-6.3). Không đổi `xuong/Cargo.toml` gốc.

## Gửi LÕI / điều phối
- Không có yêu cầu bắt buộc. `NhomTrongSo`/`KhopRigify` đã dùng bản lõi (trùng trường).
- Gợi ý: hàm f64 `khung_tu_dau_duoi` hiện tự viết ở `khung_truc::khung_tu_dau_duoi_d` (lõi chỉ có f32).
- Sau khung này, chủ các mục NGUON-2.2…7.2 chỉ viết thân trong file của mình; thêm module/phụ thuộc phải qua chủ NGUON-2.1.
