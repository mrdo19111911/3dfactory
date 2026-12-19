//! Dữ liệu giả để thử độc lập: ống tay giả của lõi (`xuong_kieu::gia::nhan_vat_gia`, 4 xương goc → canh_tay →
//! cang_tay → ban_tay, khuỷu ở x = 0,30) + tư thế gập/vặn khuỷu + mẫu sửa "phình khuỷu" có đáp số.

use crate::kieu::*;
use xuong_kieu::kieu::{lbs_dinh, ma_tran_da, the_gioi, DQuat, DVec3, Quat, TuThe};

/// Ống giả 16 đỉnh/vòng × 41 tầng.
pub fn nv_gia() -> NhanVat {
    xuong_kieu::kieu::gia::nhan_vat_gia(16, 41)
}

/// Chỉ số xương `ten` của ống giả.
pub fn xuong(nv: &NhanVat, ten: &str) -> usize {
    nv.khung.vi_tri(ten).unwrap_or_else(|| panic!("ống giả thiếu xương {ten}"))
}

/// Ma trận da khi cẳng tay gập `gap_do` quanh Z cục bộ rồi vặn `van_do` quanh Y cục bộ (trục xương).
pub fn ma_tran_gap(nv: &NhanVat, gap_do: f64, van_do: f64) -> Vec<Mat4> {
    let mut tt: TuThe = nv.tu_the_nghi();
    let b = xuong(nv, "cang_tay");
    let q = DQuat::from_axis_angle(DVec3::Z, gap_do.to_radians()) * DQuat::from_axis_angle(DVec3::Y, van_do.to_radians());
    tt.cuc_bo[b].r = (tt.cuc_bo[b].r * Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)).normalize();
    let (mut tg, mut m) = (Vec::new(), Vec::new());
    the_gioi(&nv.khung, &tt, &mut tg);
    ma_tran_da(&nv.khung, &tg, &mut m);
    m
}

/// LBS của lưới nghỉ với ma trận `m`.
pub fn lbs_gia(nv: &NhanVat, m: &[Mat4]) -> Vec<Vec3> {
    let mut ra = Vec::with_capacity(nv.dinh.len());
    lbs_dinh(&nv.dinh, nv.da.as_ref().expect("da giả"), m, &mut ra);
    ra
}

/// Độ dời đích "phình khuỷu" ở tư thế (mét): đẩy ra xa tâm khớp `bien_do`·bướu(x nghỉ quanh 0,30, rộng 0,06).
pub fn do_doi_phinh(nv: &NhanVat, m: &[Mat4], bien_do: f32) -> (Vec<u32>, Vec<Vec3>) {
    let x = lbs_gia(nv, m);
    let b = xuong(nv, "cang_tay");
    let tam = m[b].transform_point3(nv.khung.dau(b));
    let (mut c, mut d) = (Vec::new(), Vec::new());
    for (i, p) in nv.dinh.iter().enumerate() {
        let u = (p.x - 0.30) / 0.06;
        if u.abs() < 1.0 {
            let buou = 0.5 * (1.0 + (std::f32::consts::PI * u).cos());
            c.push(i as u32);
            d.push((x[i] - tam).normalize_or_zero() * (bien_do * buou));
        }
    }
    (c, d)
}

/// Ba tư thế mẫu gập 45°/90°/135°, sửa phình 1/2/3 mm do khớp cẳng tay lái.
pub fn mau_gia(nv: &NhanVat) -> Vec<MauSua> {
    let b = xuong(nv, "cang_tay");
    [(45.0, 0.001f32), (90.0, 0.002), (135.0, 0.003)]
        .iter()
        .map(|&(g, a)| {
            let m = ma_tran_gap(nv, g, 0.0);
            let (c, d) = do_doi_phinh(nv, &m, a);
            MauSua { ten: format!("gap_{g}"), ma_tran_da: m, sua: vec![(b, c, d)] }
        })
        .collect()
}

/// Tâm RBF giả: nghỉ + `n` điểm giả ngẫu nhiên tất định trong khối [−1,5; 1,5]³ (rad).
pub fn tam_gia(n: usize) -> Vec<[f64; 3]> {
    let mut s = 12345u64;
    let mut r = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((s >> 11) as f64 / (1u64 << 53) as f64) * 3.0 - 1.5
    };
    std::iter::once([0.0; 3]).chain((0..n).map(|_| [r(), r(), r()])).collect()
}
