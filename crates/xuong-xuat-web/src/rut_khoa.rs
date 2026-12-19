//! XUAT-5.4 (phần 1) — rút khoá hoạt ảnh: bỏ khoá nằm trên nội suy tuyến tính (tịnh tiến, weights) hoặc
//! slerp (xoay) của hai khoá giữ lại kề nó, trong sai số.
//! Pass (07 mục 5): bỏ khoá nằm trên nội suy (≤ 0,1° và ≤ 0,1 mm); lệch lưới mọi khung ≤ 0,5 mm.
//!
//! Thuật toán: Douglas–Peucker theo THỜI GIAN (lặp bằng ngăn xếp, không đệ quy): với đoạn (a, b) đang giữ,
//! tìm khung k ∈ (a, b) có sai số nội suy lớn nhất; nếu > ngưỡng thì giữ k và tách đoạn. Khi dừng, MỌI khung
//! bị bỏ đều lệch ≤ ngưỡng so với nội suy của hai khoá giữ kề nó (đúng thứ trình duyệt dựng lại) — bảo đảm
//! chặt trên mọi khung gốc. Độ phức tạp trung bình O(n log n), ít khoá hơn quét tham lam một lượt.
//!
//! Quy ước chung của các hàm `rut_*`: `thoi_gian` tăng ngặt, cùng độ dài với giá trị; trả CHỈ SỐ khoá giữ
//! (tăng dần, luôn gồm khoá đầu và khoá cuối; 0 hoặc 1 khoá → giữ hết). Độ dài lệch → `DauVaoSai`.

#[path = "rut_hop.rs"]
pub mod rut_hop;

use crate::kieu::{HoatAnhRut, HoatAnhXuat, KenhHinhRut, KenhRut, LoiXuat, TuyChonWeb};
use glam::{DQuat, DVec3};
use xuong_kieu::kieu::{Quat, Vec3};

/// Sai số tuyệt đối của kênh weights (nút gạt, không đơn vị).
pub const SAI_SO_HINH: f32 = 1e-3;

fn sai(m: String) -> LoiXuat {
    LoiXuat::DauVaoSai(m)
}

/// Kiểm trục thời gian (hữu hạn, tăng ngặt), độ dài giá trị, ngưỡng.
fn kiem(thoi_gian: &[f32], so_gia_tri: usize, nguong: f32) -> Result<(), LoiXuat> {
    if thoi_gian.len() != so_gia_tri {
        return Err(sai(format!("{} mốc thời gian nhưng {so_gia_tri} giá trị", thoi_gian.len())));
    }
    if !nguong.is_finite() || nguong < 0.0 {
        return Err(sai(format!("sai số rút khoá {nguong}: cần hữu hạn và ≥ 0")));
    }
    if thoi_gian.iter().any(|t| !t.is_finite()) || thoi_gian.windows(2).any(|c| c[1] <= c[0]) {
        return Err(sai("thời gian phải hữu hạn và tăng ngặt".into()));
    }
    Ok(())
}

/// Douglas–Peucker theo thời gian trên `n` khung; `loi(a, b, u, k)` = sai số của khung k khi nội suy giữa
/// khoá a và b ở tỉ lệ u ∈ (0,1) (tính f64). Trả chỉ số giữ (tăng dần).
fn giu_dp(thoi_gian: &[f32], nguong: f64, loi: impl Fn(usize, usize, f64, usize) -> f64) -> Vec<usize> {
    let n = thoi_gian.len();
    if n <= 2 {
        return (0..n).collect();
    }
    let mut giu = vec![false; n];
    (giu[0], giu[n - 1]) = (true, true);
    let mut ngan_xep = vec![(0usize, n - 1)];
    while let Some((a, b)) = ngan_xep.pop() {
        if b <= a + 1 {
            continue;
        }
        let (ta, tb) = (thoi_gian[a] as f64, thoi_gian[b] as f64);
        let (mut lon, mut vi_tri) = (-1.0f64, a);
        for k in a + 1..b {
            let u = (thoi_gian[k] as f64 - ta) / (tb - ta);
            let e = loi(a, b, u, k);
            if e > lon {
                (lon, vi_tri) = (e, k);
            }
        }
        if lon > nguong {
            giu[vi_tri] = true;
            ngan_xep.push((a, vi_tri));
            ngan_xep.push((vi_tri, b));
        }
    }
    (0..n).filter(|&i| giu[i]).collect()
}

/// Góc (độ) giữa hai quaternion đơn vị coi q ≡ −q: 2·atan2(|xyz|, |w|) của q₁⁻¹·q₂ (chính xác cả khi rất nhỏ).
pub fn goc_do(a: DQuat, b: DQuat) -> f64 {
    let r = a.conjugate() * b;
    2.0 * DVec3::new(r.x, r.y, r.z).length().atan2(r.w.abs()).to_degrees()
}

/// Rút khoá tịnh tiến; `sai_so_m` = sai số mét (vd 1e-4 = 0,1 mm).
pub fn rut_vec3(thoi_gian: &[f32], gia_tri: &[Vec3], sai_so_m: f32) -> Result<Vec<usize>, LoiXuat> {
    kiem(thoi_gian, gia_tri.len(), sai_so_m)?;
    let v: Vec<DVec3> = gia_tri.iter().map(|x| x.as_dvec3()).collect();
    Ok(giu_dp(thoi_gian, sai_so_m as f64, |a, b, u, k| v[a].lerp(v[b], u).distance(v[k])))
}

/// Rút khoá xoay (so bằng góc giữa quaternion slerp và khoá, coi q ≡ −q); `sai_so_goc_do` = độ.
pub fn rut_quat(thoi_gian: &[f32], gia_tri: &[Quat], sai_so_goc_do: f32) -> Result<Vec<usize>, LoiXuat> {
    kiem(thoi_gian, gia_tri.len(), sai_so_goc_do)?;
    let q: Vec<DQuat> = gia_tri.iter().map(|x| x.as_dquat().normalize()).collect();
    Ok(giu_dp(thoi_gian, sai_so_goc_do as f64, |a, b, u, k| goc_do(q[a].slerp(q[b], u), q[k])))
}

/// Rút khoá nhiều kênh vô hướng dùng CHUNG khoá (weights): `gia_tri` = khoá × `so_kenh` (phẳng theo khoá);
/// một khoá bị bỏ chỉ khi mọi kênh đều nằm trên nội suy trong `sai_so`.
pub fn rut_vo_huong(thoi_gian: &[f32], gia_tri: &[f32], so_kenh: usize, sai_so: f32) -> Result<Vec<usize>, LoiXuat> {
    kiem(thoi_gian, thoi_gian.len(), sai_so)?;
    if gia_tri.len() != thoi_gian.len() * so_kenh {
        return Err(sai(format!("{} giá trị ≠ {} khoá × {so_kenh} kênh", gia_tri.len(), thoi_gian.len())));
    }
    Ok(giu_dp(thoi_gian, sai_so as f64, |a, b, u, k| {
        let h = |f: usize, c: usize| gia_tri[f * so_kenh + c] as f64;
        (0..so_kenh).map(|c| ((1.0 - u) * h(a, c) + u * h(b, c) - h(k, c)).abs()).fold(0.0, f64::max)
    }))
}

/// Rút cả một hoạt ảnh: xoay theo `tc.sai_so_goc_do`, tịnh tiến theo `tc.sai_so_mm`, weights theo
/// `SAI_SO_HINH`; ghi số khoá trước/sau vào `HoatAnhRut`.
pub fn rut_hoat_anh(ha: &HoatAnhXuat, tc: &TuyChonWeb) -> Result<HoatAnhRut, LoiXuat> {
    let tg = &ha.thoi_gian;
    let chon = |idx: &[usize]| idx.iter().map(|&i| tg[i]).collect::<Vec<f32>>();
    let mut ra = HoatAnhRut { ten: ha.ten.clone(), ..Default::default() };
    for (nut, q) in &ha.xoay {
        let idx = rut_quat(tg, q, tc.sai_so_goc_do)?;
        let gia_tri = idx.iter().map(|&i| q[i]).collect();
        ra.xoay.push(KenhRut { nut: *nut, thoi_gian: chon(&idx), gia_tri });
        (ra.so_khoa_truoc, ra.so_khoa_sau) = (ra.so_khoa_truoc + q.len() as u64, ra.so_khoa_sau + idx.len() as u64);
    }
    for (nut, t) in &ha.tinh_tien {
        let idx = rut_vec3(tg, t, tc.sai_so_mm * 1e-3)?;
        let gia_tri = idx.iter().map(|&i| t[i]).collect();
        ra.tinh_tien.push(KenhRut { nut: *nut, thoi_gian: chon(&idx), gia_tri });
        (ra.so_khoa_truoc, ra.so_khoa_sau) = (ra.so_khoa_truoc + t.len() as u64, ra.so_khoa_sau + idx.len() as u64);
    }
    if let Some(w) = &ha.hinh {
        let f = tg.len();
        if f == 0 || w.is_empty() || w.len() % f != 0 {
            return Err(sai(format!("hoạt ảnh '{}': kênh weights {} giá trị không chia hết {f} khung", ha.ten, w.len())));
        }
        let h = w.len() / f;
        let idx = rut_vo_huong(tg, w, h, SAI_SO_HINH)?;
        let gia_tri = idx.iter().flat_map(|&i| w[i * h..(i + 1) * h].iter().copied()).collect();
        ra.hinh = Some(KenhHinhRut { thoi_gian: chon(&idx), gia_tri });
        (ra.so_khoa_truoc, ra.so_khoa_sau) = (ra.so_khoa_truoc + f as u64, ra.so_khoa_sau + idx.len() as u64);
    }
    Ok(ra)
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::{hoat_anh_gia, KHOA_GIU_TINH_TIEN_CO, KHOA_GIU_XOAY_DAU};

    #[test]
    fn giu_dung_khoa_tren_du_lieu_gia() {
        let ha = hoat_anh_gia();
        let (_, q) = &ha.xoay[1];
        assert_eq!(rut_quat(&ha.thoi_gian, q, 0.1).unwrap(), KHOA_GIU_XOAY_DAU);
        let (_, t) = &ha.tinh_tien[0];
        assert_eq!(rut_vec3(&ha.thoi_gian, t, 1e-4).unwrap(), KHOA_GIU_TINH_TIEN_CO);
        assert_eq!(rut_vo_huong(&ha.thoi_gian, &[], 0, SAI_SO_HINH).unwrap(), vec![0, ha.thoi_gian.len() - 1]);
    }
}
