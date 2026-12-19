//! Gỡ cài trên NHÂN VẬT (`go_cai` là lõi): nhãn hai môi theo mốc khớp rigify (trắc địa tới giữa gờ trên/dưới, như
//! `moi_dung`; hai môi chỉ nối nhau ở khoé nên trắc địa tách rõ), vùng môi = hộp quanh miệng trong khung miệng,
//! gương x → −x, tham số tỉ lệ rộng miệng. Vật cản kiểm = tam giác răng + lưỡi của nhân vật (+ thêm nếu có).
//! Luật chung: không tên nhân vật, không chỉ số đỉnh cứng.

use crate::go_cai::{go_cai, GoCai, ThamSoGoCai, VaoGoCai, DUOI, NGOAI, TREN};
use crate::kieu::{LoiMat, Vec3};
use crate::moi_dung::moc_tu_khop;
use crate::moi_guong::{doi_xung_vo_huong, GH_GUONG};
use crate::moi_kieu::MocMoi;
use xuong_kieu::kieu::{LoaiBe, NhanVat};
use xuong_mat::doi_xung::cap_guong;
use xuong_mat::kieu::KhopRigify;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_hinh::trac_dia::khoang_cach;

/// Phần rộng miệng (khoảng hai khoé): khe đích (0,1 mm ở miệng 56 mm), bán kính lan (~4 mm), dời tối đa (0,7 mm),
/// độ sâu xét "nằm sau mặt" (~1 mm).
const KHE_W: f32 = 0.0018;
const LAN_W: f32 = 0.07;
const DICH_W: f32 = 0.0125;
const SAU_DO_W: f32 = 0.018;
/// Hộp vùng môi trong khung miệng: |ngang| ≤ `HOP_NGANG` × nửa rộng, |dọc| ≤ `HOP_DOC` × rộng, sau ≥ −`HOP_SAU` × rộng.
const HOP_NGANG: f32 = 1.25;
const HOP_DOC: f32 = 0.27;
const HOP_SAU: f32 = 0.45;
/// Giới hạn trắc địa khi chia trên/dưới (phần rộng miệng, như `moi_dung`).
const GH_CHIA: f32 = 1.6;
/// Bán kính lưới quanh tâm miệng dùng để chia môi (phần rộng miệng): phủ hộp vùng môi + đường vòng qua khoé.
const R_GAN: f32 = 1.1;

/// Tham số gỡ cài (mét) cho miệng rộng `rong`.
pub fn tham_so_theo_rong(rong: f32) -> ThamSoGoCai {
    ThamSoGoCai { khe: KHE_W * rong, ban_kinh_lan: LAN_W * rong, dich_toi_da: DICH_W * rong, sau_do: SAU_DO_W * rong, ..Default::default() }
}

/// Nhãn hai môi, trục lên của miệng, rộng miệng, đỉnh gương.
pub struct NhanMoi {
    pub nhan: Vec<u8>,
    pub len: Vec3,
    pub rong: f32,
    pub guong: Vec<Option<u32>>,
}

/// Đỉnh da gần `p` nhất.
fn gan(dinh: &[Vec3], da: &[bool], p: Vec3) -> Result<u32, LoiMat> {
    (0..dinh.len()).filter(|&i| da[i]).min_by(|&a, &b| dinh[a].distance_squared(p).total_cmp(&dinh[b].distance_squared(p))).map(|i| i as u32).ok_or_else(|| LoiMat::ThieuDuLieu("da môi rỗng".into()))
}

/// Nhãn hai môi trên lưới `dinh` (tam giác da `tam_da`) theo mốc `moc`.
pub fn nhan_moi(dinh: &[Vec3], tam_da: &[[u32; 3]], moc: &MocMoi) -> Result<NhanMoi, LoiMat> {
    let n = dinh.len();
    let mut da = vec![false; n];
    tam_da.iter().flatten().filter(|&&i| (i as usize) < n).for_each(|&i| da[i as usize] = true);
    let ex = (moc.khoe[0] - moc.khoe[1]).try_normalize().ok_or_else(|| LoiMat::Khac("hai khoé miệng trùng nhau".into()))?;
    let ey = (Vec3::Y - ex * ex.y).try_normalize().ok_or_else(|| LoiMat::Khac("khoé miệng thẳng đứng".into()))?;
    let (c, rong) = ((moc.khoe[0] + moc.khoe[1]) * 0.5, moc.khoe[0].distance(moc.khoe[1]));
    let ez = ex.cross(ey);
    // Chỉ xét lưới quanh miệng (< `R_GAN` × rộng): trắc địa, kề và gương đều cục bộ nên nhanh và không phụ thuộc
    // phần còn lại của đầu.
    let gan_mieng: Vec<bool> = (0..n).map(|i| da[i] && dinh[i].distance(c) < R_GAN * rong).collect();
    let tam_gan: Vec<[u32; 3]> = tam_da.iter().filter(|t| t.iter().all(|&i| (i as usize) < n && gan_mieng[i as usize])).copied().collect();
    let ke = Ke::tu_tam(&tam_gan, n);
    let ds: Vec<u32> = (0..n as u32).filter(|&i| gan_mieng[i as usize]).collect();
    let mut guong = vec![None; n];
    let con: Vec<Vec3> = ds.iter().map(|&i| dinh[i as usize]).collect();
    for (k, g) in cap_guong(&con, GH_GUONG).into_iter().enumerate() {
        guong[ds[k] as usize] = g.map(|j| ds[j as usize]);
    }
    let (gt, gd) = (gan(dinh, &gan_mieng, moc.giua_tren)?, gan(dinh, &gan_mieng, moc.giua_duoi)?);
    let (mut dt, mut dd) = (khoang_cach(dinh, &ke, &[gt], GH_CHIA * rong), khoang_cach(dinh, &ke, &[gd], GH_CHIA * rong));
    doi_xung_vo_huong(&mut dt, &guong);
    doi_xung_vo_huong(&mut dd, &guong);
    let nhan = (0..n)
        .map(|i| {
            let q = dinh[i] - c;
            let trong = da[i] && q.dot(ex).abs() <= HOP_NGANG * 0.5 * rong && q.dot(ey).abs() <= HOP_DOC * rong && q.dot(ez) >= -HOP_SAU * rong;
            if !trong { NGOAI } else if dt[i] < dd[i] { TREN } else if dd[i] < dt[i] { DUOI } else { NGOAI }
        })
        .collect();
    Ok(NhanMoi { nhan, len: ey, rong, guong })
}

/// Tam giác thuộc các nhóm loại `loai` (nhân vật không chia nhóm: mọi tam giác nếu `loai` có `Da`, không thì rỗng).
pub fn tam_theo_loai(nv: &NhanVat, loai: &[LoaiBe]) -> Vec<[u32; 3]> {
    if nv.nhom.is_empty() {
        return if loai.contains(&LoaiBe::Da) { nv.tam.clone() } else { Vec::new() };
    }
    nv.nhom.iter().filter(|g| loai.contains(&g.loai)).flat_map(|g| g.tam.clone()).filter_map(|k| nv.tam.get(k as usize).copied()).collect()
}

/// Gỡ cài trên lưới nghỉ của `nv` (chỉ đọc). Vật cản = răng + lưỡi của `nv` + `chan_them`.
pub fn go_cai_nhan_vat(nv: &NhanVat, khop: &KhopRigify, chan_them: &[[u32; 3]]) -> Result<GoCai, LoiMat> {
    let tam_da = tam_theo_loai(nv, &[LoaiBe::Da]);
    let mut chan = tam_theo_loai(nv, &[LoaiBe::Rang, LoaiBe::Luoi]);
    chan.extend_from_slice(chan_them);
    let moc = moc_tu_khop(khop, &nv.dinh)?;
    let nm = nhan_moi(&nv.dinh, &tam_da, &moc)?;
    let vao = VaoGoCai { dinh: &nv.dinh, tam: &tam_da, nhan: &nm.nhan, len: nm.len, guong: &nm.guong, chan: &chan };
    go_cai(&vao, &tham_so_theo_rong(nm.rong))
}

/// Cộng delta gỡ cài vào lưới nghỉ.
pub fn ap_go_cai(nv: &mut NhanVat, g: &GoCai) {
    nv.dinh.iter_mut().zip(&g.delta).for_each(|(p, d)| *p += *d);
}
