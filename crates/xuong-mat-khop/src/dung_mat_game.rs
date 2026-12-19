//! Dựng `MatGame` (52 núm) từ nguồn nhân vật — một hàm công khai cho miền Xem.
//!
//! Lõi `dung_tu_vao` = đường test MAT-7.2 (`tests/nuong_that`): gỡ cặp môi cài (`chuan_bi_luoi`) → xương + trọng số +
//! khớp L3 (`mat_ca::CaMat`) → 8 vùng + nguồn L3 (`dung_ra`) → hình sửa phối hợp (`mat_phoi::sinh_phoi`) → `BoTron` →
//! `nuong`. Trên golden lõi trùng đường test (`tests/mat_game_that.rs`).
//! `dung_mat_game` chỉ chuyển `NhanVat` + `DuLieuMat` sang `VaoMatGoc`. CHƯA CÓ ĐÁP ÁN: mảnh từng đỉnh SUY từ nhóm
//! lưới (vật liệu `vat_lieu_suy` của NGUON; đỉnh thuộc tam giác mảnh khác da lấy mảnh đó).

use crate::mat_ca::{dung_ra, vung9, CaMat, VaoMatGoc};
use crate::mat_phoi::sinh_phoi;
use crate::MatGhep;
use xuong_kieu::kieu::{LoaiBe, NhanVat, NhomLuoi, Vec3};
use xuong_mat::kieu::{KhopRigify, LoiMat, NhomTrongSo};
use xuong_mat::nuong::nuong;
use xuong_mat::{BoTron, HeSua, MatGame};
use xuong_mat_vung::dung_mat::chuan_bi_luoi;
use xuong_mat_xuong::bang_duong::moc_tu_khop;
use xuong_nguon::kieu::DuLieuMat;

/// Lõi: `VaoMatGoc` → (`MatGame`, lưới nghỉ ĐÃ gỡ cặp môi cài = `nen` mà 52 hình/xương của `MatGame` dựa vào,
/// vd `chay_game(g, nen, …)`; khác `v.dinh` chỉ ở môi).
pub fn dung_tu_vao(v: &VaoMatGoc) -> Result<(MatGame, Vec<Vec3>), LoiMat> {
    let n = v.dinh.len();
    if v.manh.len() != n {
        return Err(LoiMat::KichThuoc { vat: "mảnh từng đỉnh".into(), can: n, co: v.manh.len() });
    }
    if v.tam.iter().flatten().any(|&i| i as usize >= n) {
        return Err(LoiMat::ThieuDuLieu("tam giác trỏ ngoài số đỉnh".into()));
    }
    let loc = |m: &[u32]| v.tam.iter().filter(|t| t.iter().all(|&i| m.contains(&v.manh[i as usize]))).copied().collect::<Vec<_>>();
    // Như `nap_moi::nap` (gỡ trên lưới da, vật cản = răng + lưỡi) rồi `nap_phoi::nap` (thêm nhóm mắt/răng/lưỡi).
    let (mut chan, luoi) = (loc(&[5, 6]), loc(&[7]));
    chan.extend(luoi.iter().copied());
    let nv0 = NhanVat { ten: "mat".into(), dinh: v.dinh.to_vec(), tam: loc(&[0]), ..Default::default() };
    let ln = chuan_bi_luoi(&nv0, v.khop, &chan)?;
    let mut nv = ln.nv;
    let so_da = nv.tam.len();
    let mut nhom = vec![NhomLuoi { tam: 0..so_da as u32, vat_lieu: 0, loai: LoaiBe::Da }];
    for (ds, vl, loai) in [(loc(&[1, 2, 3, 4]), 1, LoaiBe::Mat), (loc(&[5, 6]), 2, LoaiBe::Rang), (luoi, 3, LoaiBe::Luoi)] {
        let a = nv.tam.len() as u32;
        nv.tam.extend(ds);
        nhom.push(NhomLuoi { tam: a..nv.tam.len() as u32, vat_lieu: vl, loai });
    }
    nv.nhom = nhom;
    let mut ca = CaMat::dung(v)?;
    ca.khop_l3(v.dinh)?;
    let mr = dung_ra(&ca, v.dinh, &nv, &ln.go.delta, v.nhom, v.khop)?;
    let vung = vung9();
    let phoi = sinh_phoi(&MatGhep { vung: &vung, ra: &mr.ra, nen: &nv.dinh }, &nv.tam[..so_da], &[loc(&[1]), loc(&[2])])?;
    let mut bo = BoTron::moi(&vung, &mr.ra, &nv.dinh)?;
    bo.them_sua(&phoi, HeSua::TheGioi)?;
    Ok((nuong(&mut bo)?, nv.dinh))
}

/// `MatGame` cho nhân vật `nv` (lưới nghỉ = `nv.dinh`, da thân `nv.da` trên `nv.khung`) với dữ liệu mặt `du` của NGUON;
/// kèm lưới nghỉ đã gỡ cặp môi cài (như `dung_tu_vao`).
pub fn dung_mat_game(nv: &NhanVat, du: &DuLieuMat) -> Result<(MatGame, Vec<Vec3>), LoiMat> {
    let n = nv.dinh.len();
    if du.nhom_luoi.len() != 8 || du.thu_tu_tam.len() != nv.tam.len() {
        return Err(LoiMat::ThieuDuLieu("nhóm lưới 8 mảnh / thứ tự tam giác của dữ liệu mặt không khớp lưới".into()));
    }
    // SUY (chưa có đáp án): nhóm g của `nhom_luoi` = mảnh g; nhóm sau ghi đè (đỉnh biên da–răng/lưỡi nhận mảnh khác da).
    let mut manh = vec![0u32; n];
    for (g, nl) in du.nhom_luoi.iter().enumerate() {
        for k in nl.tam.clone() {
            let t = du.thu_tu_tam.get(k as usize).and_then(|&j| nv.tam.get(j as usize));
            let t = t.ok_or_else(|| LoiMat::ThieuDuLieu("nhóm lưới trỏ ngoài tam giác".into()))?;
            for &i in t.iter().filter(|&&i| (i as usize) < n) {
                manh[i as usize] = g as u32;
            }
        }
    }
    let la_da: Vec<bool> = manh.iter().map(|&m| m == 0).collect();
    // Kiểu lõi → kiểu tạm của MẶT (như `xuong-app` `mat_nguon::boc`).
    let g = &du.nhom;
    let nhom = NhomTrongSo { ten: g.ten.clone(), con_tro: g.con_tro.clone(), dinh: g.dinh.clone(), trong_so: g.trong_so.clone() };
    let khop = KhopRigify { ten: du.khop.ten.clone(), khop: du.khop.khop.clone() };
    let mut moc = Vec::new();
    for m in du.moc.iter().chain(&du.moc_uoc) {
        let i = m.khop.chi_so.first().ok_or_else(|| LoiMat::ThieuDuLieu(format!("mốc {} rỗng", m.ten)))?;
        moc.push((m.ten.clone(), *i));
    }
    moc.extend(moc_tu_khop(&nv.dinh, &khop, Some(&la_da))?);
    let da_than = nv.da.as_ref().ok_or_else(|| LoiMat::ThieuDuLieu("da thân (nv.da)".into()))?;
    let ten_than: Vec<String> = nv.khung.xuong.iter().map(|x| x.ten.clone()).collect();
    let v = VaoMatGoc { dinh: &nv.dinh, tam: &nv.tam, manh: &manh, khop: &khop, nhom: &nhom, l3: &du.l3, moc: &moc, da_than, ten_than: &ten_than };
    dung_tu_vao(&v)
}
