//! Đo chung cho test TOC-1.5 (`suy_luoi`, `suy_than_that`): bao (đỉnh của xương nằm trong r + 5 mm của
//! HỢP các hình nhóm xương) và lồi (điểm mẫu trên mặt hình xa nhất ra ngoài lưới thân, mm).

use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::*;
use xuong_va_cham::suy_khung::dinh_cua_xuong;
use xuong_va_cham::suy_luoi::do_bao_nhom;
use xuong_va_cham::the_gioi::ra_the_gioi;

/// Điểm mẫu trên mặt một hình (thế giới): 48 hướng × (21 điểm thân + 2 × 13 điểm chỏm).
pub fn mau_mat(h: &HinhVaCham) -> Vec<Vec3> {
    let (a, b, r) = match h {
        HinhVaCham::Cau(c) => (c.tam, c.tam, c.r),
        HinhVaCham::VienNang(v) => (v.a, v.b, v.r),
    };
    let u = (b - a).try_normalize().unwrap_or(Vec3::Y);
    let (e1, e2) = u.any_orthonormal_pair();
    let mut ra = Vec::new();
    for j in 0..48 {
        let g = std::f32::consts::TAU * j as f32 / 48.0;
        let n = e1 * g.cos() + e2 * g.sin();
        for i in 0..=20 {
            ra.push(a.lerp(b, i as f32 / 20.0) + n * r);
        }
        for k in 0..=12 {
            let phi = std::f32::consts::FRAC_PI_2 * k as f32 / 12.0;
            ra.push(b + (n * phi.cos() + u * phi.sin()) * r);
            ra.push(a + (n * phi.cos() - u * phi.sin()) * r);
        }
    }
    ra
}

/// Lồi lớn nhất (m) của mặt hình ra ngoài lưới (kc có dấu, dương = ngoài da).
pub fn do_loi<T: TruongKc>(h: &HinhVaCham, kc: &T) -> f32 {
    mau_mat(h).into_iter().map(|p| kc.kc(p).0).fold(f32::MIN, f32::max)
}

/// Một dòng đo: (tên xương, số hình, bao, lồi max m theo `KcHop`, lồi max m theo `KcLuoi` cả lưới).
pub type Dong = (String, usize, f32, f32, f32);

/// Đo mọi nhóm của `bo` (hệ xương) ở tư thế `mt` trên lưới `dinh`/`tam`, in bảng.
pub fn do_bo(bo: &BoVaCham, khung: &BoKhung, mt: &[Mat4], dinh: &[Vec3], tam: &[[u32; 3]], da: &Da) -> Vec<Dong> {
    let tg = ra_the_gioi(bo, mt);
    let kc = KcHop::moi(dinh, tam, 1e-6);
    let kc1 = KcLuoi::moi(dinh, tam);
    let mut ra = Vec::new();
    for (ten, chi_so) in &bo.nhom {
        let Some(xi) = khung.vi_tri(ten) else { continue };
        let ids = dinh_cua_xuong(da, xi as u32, 0.5);
        let bao = do_bao_nhom(&tg, chi_so, dinh, &ids, 0.005);
        let loi = chi_so.iter().map(|&k| do_loi(&tg.hinh[k as usize], &kc)).fold(f32::MIN, f32::max);
        let loi1 = chi_so.iter().map(|&k| do_loi(&tg.hinh[k as usize], &kc1)).fold(f32::MIN, f32::max);
        println!("  {ten:<14} {:>2} hình {:>5} đỉnh  bao {:>5.1} %  lồi {:>5.2} mm (KcLuoi cả lưới {:>6.2})", chi_so.len(), ids.len(), bao * 100.0, loi * 1e3, loi1 * 1e3);
        ra.push((ten.clone(), chi_so.len(), bao, loi, loi1));
    }
    ra
}
