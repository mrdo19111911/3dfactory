//! MouthClose trên vùng hàm THẬT (MAT-5.7). Hàm há bằng LBS quay quanh bản lề (`tron`): dáng hàm ở jawOpen = j là
//! H(j) = sin(jθ)·U + (1 − cos jθ)·V (cung, không phải dây), nên hình sửa kích tuyến tính (hay đường gãy qua mốc)
//! lệch khỏi dáng khép giữa các mốc ~0,03 mm — đủ để hai môi (chạm sát ở lưới nghỉ) cắt nhau.
//!
//! `sua_dong` là AFFINE theo trường hàm: D(H) = K + L(H), K = khép khe sẵn có (đối xứng hoá), L tuyến tính (khớp
//! affine bình phương nhỏ nhất + trộn theo w + đối xứng hoá). Nên D(j) − K = L(H(j)) là hàm TRƠN của j, triệt
//! tiêu ở 0; khớp nó bằng đa thức j, j², j³ (bình phương nhỏ nhất trên `MAU` mẫu D(j) thật) — sai số cỡ µm.
//! Hình sửa (4, như trước): K kích min(jawOpen / `MOC_KHEP`, 1) × Close; P_n kích jawOpen^n × Close (lặp núm
//! jawOpen n lần trong `kich`: `tron::kich_hoat` là tích). Không thêm hình, không mốc dày.

use crate::ham::{dung_ham, VungHam};
use crate::ham_kieu::ThamSoHam;
use crate::kieu::{LoiMat, NutArkit, VaoVung, Vec3};
use crate::moi_dong::sua_dong;
use crate::moi_guong::doi_xung_truong;
use crate::moi_kieu::HinhMoi;
use glam::{DMat3, DVec3};
use xuong_mat::tron::tron;

/// jawOpen mà từ đó phần khép khe sẵn có của Close đủ 1 (dưới đó tăng thẳng từ 0: Close một mình không dời gì).
pub const MOC_KHEP: f32 = 0.05;
/// Bậc đa thức của phần theo hàm.
pub const BAC: usize = 3;
/// Số mẫu jawOpen (j = k / MAU, k = 1..MAU) để khớp đa thức.
const MAU: usize = 8;

/// Delta vùng hàm thật trên `dinh` ở từng mức jawOpen `muc` (dựng vùng hàm MỘT lần, trộn qua `tron` đúng như lúc
/// chạy). None nếu vùng hàm không dựng được hoặc lệch số đỉnh.
pub fn truong_ham_muc(vao: &VaoVung, dinh: &[Vec3], muc: &[f32]) -> Option<Vec<Vec<Vec3>>> {
    let ds: Vec<(NutArkit, f32)> = muc.iter().map(|&m| (NutArkit::JawOpen, m)).collect();
    truong_ham_cac(vao, dinh, &ds)
}

/// Như `truong_ham_muc` cho từng (núm hàm, mức) bất kỳ (jawLeft/Right/Forward…), dựng vùng hàm MỘT lần.
pub fn truong_ham_cac(vao: &VaoVung, dinh: &[Vec3], ds: &[(NutArkit, f32)]) -> Option<Vec<Vec<Vec3>>> {
    let (ra, _) = dung_ham(vao, &ThamSoHam::default()).ok()?;
    if ra.da.so_dinh() != dinh.len() {
        return None;
    }
    let mut out = vec![Vec3::ZERO; dinh.len()];
    let ra = std::slice::from_ref(&ra);
    Some(
        ds.iter()
            .map(|&(n, m)| {
                let mut w = [0.0f32; 52];
                w[n.chi_so()] = m;
                tron(&[&VungHam], ra, &w, dinh, &mut out);
                out.iter().zip(dinh).map(|(a, b)| *a - *b).collect()
            })
            .collect(),
    )
}

/// Trọng số bình phương nhỏ nhất: hệ số bậc n = Σ_k g[k][n] · y_k với cơ sở (j, j², j³) tại các mẫu `j`.
fn trong_so_khop(j: &[f32]) -> Option<Vec<[f64; BAC]>> {
    let phi = |x: f32| DVec3::new(x as f64, (x * x) as f64, (x * x * x) as f64);
    let m = j.iter().fold(DMat3::ZERO, |m, &x| {
        let p = phi(x);
        m + DMat3::from_cols(p * p.x, p * p.y, p * p.z)
    });
    if m.determinant().abs() < 1e-12 {
        return None;
    }
    let nghich = m.inverse();
    Some(j.iter().map(|&x| (nghich * phi(x)).to_array()).collect())
}

/// Hình sửa Close: (số lần lặp jawOpen trong `kich`, mốc jawOpen, delta). Phần khép: (1, `MOC_KHEP`, K); phần theo
/// hàm bậc n: (n, 1, P_n). Lỗi khi không dựng được vùng hàm hoặc môi nghỉ không có mép khép.
pub fn sua_dong_moc(h: &HinhMoi, vao: &VaoVung, dinh: &[Vec3]) -> Result<Vec<(usize, f32, Vec<Vec3>)>, LoiMat> {
    let mau: Vec<f32> = (1..=MAU).map(|k| k as f32 / MAU as f32).collect();
    let ham = truong_ham_muc(vao, dinh, &mau).ok_or_else(|| LoiMat::ThieuDuLieu("vùng hàm thật (jawOpen)".into()))?;
    let mut k = h.khep.clone();
    doi_xung_truong(&mut k, &h.guong);
    let g = trong_so_khop(&mau).ok_or_else(|| LoiMat::Khac("khớp đa thức jawOpen suy biến".into()))?;
    let mut p = vec![vec![Vec3::ZERO; dinh.len()]; BAC];
    for (hm, gk) in ham.iter().zip(&g) {
        let d = sua_dong(h, dinh, hm)?;
        for (n, pn) in p.iter_mut().enumerate() {
            let c = gk[n] as f32;
            pn.iter_mut().zip(d.iter().zip(&k)).for_each(|(o, (a, b))| *o += (*a - *b) * c);
        }
    }
    let mut ra = vec![(1, MOC_KHEP, k)];
    ra.extend(p.into_iter().enumerate().map(|(n, pn)| (n + 1, 1.0, pn)));
    Ok(ra)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khop_da_thuc_dung() {
        let j: Vec<f32> = (1..=MAU).map(|k| k as f32 / MAU as f32).collect();
        let g = trong_so_khop(&j).unwrap();
        // y = 2j − j² + 0,5 j³ phải ra đúng hệ số.
        let y: Vec<f32> = j.iter().map(|&x| 2.0 * x - x * x + 0.5 * x * x * x).collect();
        let he: Vec<f64> = (0..BAC).map(|n| g.iter().zip(&y).map(|(gk, &yk)| gk[n] * yk as f64).sum()).collect();
        assert!((he[0] - 2.0).abs() < 1e-4 && (he[1] + 1.0).abs() < 1e-4 && (he[2] - 0.5).abs() < 1e-4, "{he:?}");
    }
}
