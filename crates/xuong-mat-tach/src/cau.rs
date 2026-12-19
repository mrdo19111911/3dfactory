//! Hình học nhỏ cho xương riêng (MAT-3.3): khớp cầu bình phương tối thiểu có cắt ngoại lai (giác mạc lồi ra
//! khỏi cầu mắt), và biểu diễn một điểm thành TỔ HỢP AFFINE của đỉnh (Σw = 1, tái tạo đúng điểm) để khớp đi theo
//! dáng: mọi phép đồng dạng/affine trên các đỉnh đó mang điểm theo đúng.

use crate::kieu::{KhopDinh, LoiMat, Vec3};
use glam::{DMat4, DVec3, DVec4};

/// Khớp cầu đại số (Kåsa): |p|² = 2c·p + d. Trả (tâm, bán kính) hoặc None nếu suy biến (< 4 điểm, đồng phẳng).
fn kasa(p: &[DVec3]) -> Option<(DVec3, f64)> {
    if p.len() < 4 {
        return None;
    }
    let o = p.iter().sum::<DVec3>() / p.len() as f64;
    let mut a = DMat4::ZERO;
    let mut b = DVec4::ZERO;
    for &x in p {
        let x = x - o;
        let h = DVec4::new(2.0 * x.x, 2.0 * x.y, 2.0 * x.z, 1.0);
        a += DMat4::from_cols(h * h.x, h * h.y, h * h.z, h * h.w);
        b += h * x.length_squared();
    }
    if a.determinant().abs() < 1e-30 {
        return None;
    }
    let s = a.inverse() * b;
    let c = s.truncate();
    let r2 = s.w + c.length_squared();
    (r2 > 0.0).then(|| (c + o, r2.sqrt()))
}

/// Khớp cầu cho tập đỉnh: khớp tất cả, rồi 4 lần bỏ điểm có |phần dư − trung vị| > 3 × MAD (giác mạc, mép
/// mở) và khớp lại. Trả (tâm, bán kính, số điểm giữ).
pub fn khop_cau(dinh: &[Vec3], chi_so: &[u32]) -> Result<(Vec3, f32, usize), LoiMat> {
    let p: Vec<DVec3> = chi_so.iter().map(|&i| dinh[i as usize].as_dvec3()).collect();
    let loi = || LoiMat::Khac(format!("khớp cầu suy biến ({} đỉnh)", p.len()));
    let (mut c, mut r) = kasa(&p).ok_or_else(loi)?;
    let mut giu = p.clone();
    for _ in 0..4 {
        let du: Vec<f64> = p.iter().map(|x| x.distance(c) - r).collect();
        let tv = trung_vi(du.clone());
        let mad = trung_vi(du.iter().map(|x| (x - tv).abs()).collect()).max(1e-12);
        giu = p.iter().zip(&du).filter(|(_, &e)| (e - tv).abs() <= 3.0 * mad).map(|(x, _)| *x).collect();
        match kasa(&giu) {
            Some((c2, r2)) => (c, r) = (c2, r2),
            None => break,
        }
    }
    Ok((c.as_vec3(), r as f32, giu.len()))
}

fn trung_vi(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    if v.is_empty() {
        0.0
    } else {
        v[v.len() / 2]
    }
}

/// Tổ hợp affine của `chi_so` (Σw = 1) gần đều nhất mà Σ w·p = `diem` (chuẩn nhỏ nhất của w − đều):
/// w = u + Aᵀ(AAᵀ)⁻¹(b − Au), A = [p; 1]. Tập đỉnh suy biến (đồng phẳng) → trung bình + lệch hằng.
pub fn to_hop_affine(dinh: &[Vec3], chi_so: &[u32], diem: Vec3) -> KhopDinh {
    // Toạ độ trừ trọng tâm (điều kiện số tốt hơn; Σw = 1 nên kết quả như dùng toạ độ gốc).
    let n = chi_so.len().max(1) as f64;
    let tb = chi_so.iter().map(|&i| dinh[i as usize].as_dvec3()).sum::<DVec3>() / n;
    let h = |i: u32| (dinh[i as usize].as_dvec3() - tb).extend(1.0);
    let mut m = DMat4::ZERO;
    for &i in chi_so {
        let x = h(i);
        m += DMat4::from_cols(x * x.x, x * x.y, x * x.z, x * x.w);
    }
    if m.determinant().abs() < 1e-30 || chi_so.is_empty() {
        let w = vec![1.0 / n as f32; chi_so.len()];
        return KhopDinh { chi_so: chi_so.to_vec(), trong_so: w, lech: diem - tb.as_vec3() };
    }
    let lam = m.inverse() * (diem.as_dvec3() - tb).extend(0.0);
    let w = chi_so.iter().map(|&i| (1.0 / n + h(i).dot(lam)) as f32).collect();
    KhopDinh { chi_so: chi_so.to_vec(), trong_so: w, lech: Vec3::ZERO }
}

#[cfg(test)]
mod thu {
    use super::*;

    fn cau(tam: Vec3, r: f32) -> Vec<Vec3> {
        (0..200).map(|k| {
            let (t, f) = (k as f32 * 2.399_963, (k as f32 + 0.5) / 200.0);
            let z = 1.0 - 2.0 * f;
            let s = (1.0 - z * z).sqrt();
            tam + Vec3::new(s * t.cos(), s * t.sin(), z) * r
        }).collect()
    }

    #[test]
    fn cau_co_loi_ra() {
        let c = Vec3::new(0.03, 1.6, 0.05);
        let mut d = cau(c, 0.012);
        // "Giác mạc": 15 điểm phía +z lồi thêm 0,8 mm.
        for p in d.iter_mut().filter(|p| p.z - c.z > 0.0115).take(15) {
            *p += (*p - c).normalize() * 0.0008;
        }
        let cs: Vec<u32> = (0..d.len() as u32).collect();
        let (t, r, _) = khop_cau(&d, &cs).unwrap();
        assert!(t.distance(c) < 2e-5, "{}", t.distance(c));
        assert!((r - 0.012).abs() < 2e-5);
        let k = to_hop_affine(&d, &cs, t);
        assert!(k.vi_tri(&d).distance(t) < 1e-6);
        assert!((k.trong_so.iter().sum::<f32>() - 1.0).abs() < 1e-4);
        assert!(khop_cau(&d, &cs[..3]).is_err());
    }
}
