//! Khép giữ độ lệch cặp (MAT-6.2): kéo mỗi cặp (trên, dưới) về đúng độ lệch đích `lech[k]` (trên − dưới), bờ trên
//! đi `ty_le_tren` quãng thiếu, bờ dưới phần còn lại; rồi lan ra vùng quanh bờ bằng nội suy điều hoà (Gauss–Seidel
//! trên kề đỉnh; đỉnh cặp = giá trị cặp, ngoài bán kính trắc địa `ban_kinh_lan` = 0) — cùng cách MAT-2.4
//! (`xuong_mat_hinh::khep_lan`) nhưng đích từng cặp là một véc-tơ lệch thay cho một khe chung (mí L3 khép chồng).
//! Có `tam_xoay` (tâm nhãn cầu): giá trị là véc-tơ quay quanh tâm (mí trượt trên mặt cầu, giữ khoảng cách tới tâm
//! → không lún vào nhãn cầu); không có: tịnh tiến. Cặp đã đúng lệch thì giá trị 0 → không đụng gì.

use crate::kieu::{LoiMat, Vec3};
use glam::Quat;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_hinh::trac_dia::khoang_cach;

/// Tham số khép giữ lệch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhLech {
    pub ty_le_tren: f32,
    pub ban_kinh_lan: f32,
    pub tam_xoay: Option<Vec3>,
    pub so_vong: usize,
}

/// Giá trị trường của đỉnh đang ở `p` cần tới `dich`: quay (véc-tơ trục × góc quanh `c`) hoặc tịnh tiến.
fn gia_tri(p: Vec3, dich: Vec3, c: Option<Vec3>) -> Vec3 {
    match c {
        None => dich - p,
        Some(c) => {
            let (a, b) = (p - c, dich - c);
            a.cross(b).try_normalize().map_or(Vec3::ZERO, |t| t * a.angle_between(b))
        }
    }
}

/// Khép `dinh` theo các cặp (`tren[k]`, `duoi[k]`, đích lệch `lech[k]`); trả lưới mới. Lỗi: độ dài lệch / chỉ số
/// ngoài lưới / tham số không hữu hạn.
pub fn khep_giu_lech(dinh: &[Vec3], ke: &Ke, tren: &[u32], duoi: &[u32], lech: &[Vec3], ch: &CauHinhLech) -> Result<Vec<Vec3>, LoiMat> {
    let n = dinh.len();
    if ke.so_dinh() != n || tren.len() != duoi.len() || lech.len() != tren.len() {
        return Err(LoiMat::KichThuoc { vat: "ke / cặp / lệch".into(), can: n, co: ke.so_dinh() });
    }
    if tren.iter().chain(duoi).any(|&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "chỉ số cặp".into(), can: n, co: n + 1 });
    }
    let ty = ch.ty_le_tren.clamp(0.0, 1.0);
    if !ch.ban_kinh_lan.is_finite() || !ty.is_finite() || ch.tam_xoay.is_some_and(|c| !c.is_finite()) || !lech.iter().all(|v| v.is_finite()) {
        return Err(LoiMat::Khac("khép giữ lệch: tham số không hữu hạn".into()));
    }
    let (mut gt, mut dem) = (vec![Vec3::ZERO; n], vec![0u32; n]);
    for ((&a, &b), &l) in tren.iter().zip(duoi).zip(lech) {
        let (pa, pb) = (dinh[a as usize], dinh[b as usize]);
        let thieu = (pb + l) - pa;
        gt[a as usize] += gia_tri(pa, pa + thieu * ty, ch.tam_xoay);
        gt[b as usize] += gia_tri(pb, pb - thieu * (1.0 - ty), ch.tam_xoay);
        dem[a as usize] += 1;
        dem[b as usize] += 1;
    }
    gt.iter_mut().zip(&dem).filter(|(_, &c)| c > 1).for_each(|(g, &c)| *g /= c as f32);
    let nguon: Vec<u32> = tren.iter().chain(duoi).copied().collect();
    let kc = khoang_cach(dinh, ke, &nguon, ch.ban_kinh_lan);
    let tu_do: Vec<usize> = (0..n).filter(|&i| dem[i] == 0 && kc[i] < ch.ban_kinh_lan).collect();
    let thang = gt.iter().map(|v| v.length()).fold(0.0f32, f32::max);
    for _ in 0..ch.so_vong {
        let mut doi = 0f32;
        for &i in &tu_do {
            let hang = ke.hang(i);
            if hang.is_empty() {
                continue;
            }
            let moi = hang.iter().map(|&j| gt[j as usize]).sum::<Vec3>() / hang.len() as f32;
            doi = doi.max(moi.distance(gt[i]));
            gt[i] = moi;
        }
        if doi <= thang * 1e-7 {
            break;
        }
    }
    Ok(dinh.iter().zip(&gt).map(|(&p, &g)| match (g == Vec3::ZERO, ch.tam_xoay) {
        (true, _) => p,
        (false, Some(c)) => c + Quat::from_scaled_axis(g) * (p - c),
        (false, None) => p + g,
    }).collect())
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat_hinh::gia::mang_phang;

    #[test]
    fn keo_ve_dung_lech_va_lan_giam_dan() {
        let (d, t) = mang_phang(21, 0.001);
        let ke = Ke::tu_tam(&t, d.len());
        // Cặp (giữa hàng 15) ↔ (giữa hàng 5), muốn trên − dưới = (0, 0,5 mm, 0) thay vì 10 mm.
        let (a, b) = ((15 * 21 + 10) as u32, (5 * 21 + 10) as u32);
        let l = Vec3::new(0.0, 0.0005, 0.0);
        let ch = CauHinhLech { ty_le_tren: 0.8, ban_kinh_lan: 0.004, tam_xoay: None, so_vong: 400 };
        let r = khep_giu_lech(&d, &ke, &[a], &[b], &[l], &ch).unwrap();
        assert!((r[a as usize] - r[b as usize]).distance(l) < 1e-6);
        let di = |i: usize| r[i].distance(d[i]);
        assert!(di(a as usize) > di(14 * 21 + 10) && di(14 * 21 + 10) > di(12 * 21 + 10));
        assert_eq!(di(0), 0.0, "ngoài bán kính lan đứng yên");
        // Đã đúng lệch → không đụng.
        let l0 = d[a as usize] - d[b as usize];
        assert_eq!(khep_giu_lech(&d, &ke, &[a], &[b], &[l0], &ch).unwrap(), d);
        assert!(khep_giu_lech(&d, &ke, &[a], &[], &[l], &ch).is_err());
        assert!(khep_giu_lech(&d, &ke, &[d.len() as u32], &[b], &[l], &ch).is_err());
    }
}
