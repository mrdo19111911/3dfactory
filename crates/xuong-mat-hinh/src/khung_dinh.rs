//! Khung tiếp tuyến–pháp tuyến từng đỉnh + đổi delta thế giới ↔ khung (MAT-2.2).
//! Pháp tuyến: trọng số diện tích (lõi). Tiếp tuyến: hướng tới láng giềng đầu tiên THEO CHỈ SỐ, chiếu lên
//! mặt tiếp xúc — chỉ dựa hình học lưới nên quay cứng cả lưới thì khung quay theo, delta trong khung giữ
//! nguyên. Láng giềng gần song song pháp tuyến bị bỏ qua để tiếp tuyến không nhạy sai số.

use crate::kieu::{Ke, KhungDinh, LoiHinh, Vec3};
use glam::DVec3;

/// Phần chiếu tối thiểu (so với độ dài cạnh) để một láng giềng được dùng làm tiếp tuyến.
const CHIEU_TOI_THIEU: f64 = 0.2;

/// Pháp tuyến đỉnh (trọng số diện tích; đỉnh lẻ → +y) — dùng hàm của lõi.
pub fn phap_tuyen(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut ra = Vec::new();
    xuong_kieu::kieu::phap_tuyen(dinh, tam, &mut ra);
    ra
}

/// Khung trực chuẩn mọi đỉnh.
pub fn khung_dinh(dinh: &[Vec3], tam: &[[u32; 3]], ke: &Ke) -> Vec<KhungDinh> {
    khung_tu_phap(dinh, &phap_tuyen(dinh, tam), ke)
}

/// Khung trực chuẩn từ pháp tuyến có sẵn (cùng độ dài `dinh`; thiếu thì dùng +y).
pub fn khung_tu_phap(dinh: &[Vec3], phap: &[Vec3], ke: &Ke) -> Vec<KhungDinh> {
    (0..dinh.len()).map(|i| khung_mot(dinh, phap.get(i).copied().unwrap_or(Vec3::Y), ke, i)).collect()
}

/// Khung của đỉnh `i` (tính f64 rồi trả f32 để giữ trực chuẩn tới ~1e-7).
fn khung_mot(dinh: &[Vec3], n: Vec3, ke: &Ke, i: usize) -> KhungDinh {
    let n = n.as_dvec3().try_normalize().unwrap_or(DVec3::Y);
    let p = dinh[i].as_dvec3();
    let hang = if i < ke.so_dinh() { ke.hang(i) } else { &[] };
    let (mut tot, mut du_phong) = (None, None::<(f64, DVec3)>);
    for &j in hang {
        let Some(q) = dinh.get(j as usize) else { continue };
        let h = q.as_dvec3() - p;
        let (dai, chieu) = (h.length(), h - n * h.dot(n));
        let lc = chieu.length();
        if dai <= 0.0 || lc <= 1e-12 * dai.max(1e-30) {
            continue;
        }
        if lc >= CHIEU_TOI_THIEU * dai {
            tot = Some(chieu / lc);
            break;
        }
        if du_phong.is_none_or(|(m, _)| lc / dai > m) {
            du_phong = Some((lc / dai, chieu / lc));
        }
    }
    let t = tot.or(du_phong.map(|x| x.1)).unwrap_or_else(|| n.any_orthonormal_vector());
    let b = n.cross(t);
    KhungDinh { t: t.as_vec3(), b: b.as_vec3(), n: n.as_vec3() }
}

/// Delta thế giới (thưa: đỉnh `chi_so[k]` có delta `delta[k]`) → toạ độ trong khung từng đỉnh.
pub fn delta_ra_khung(khung: &[KhungDinh], chi_so: &[u32], delta: &[Vec3]) -> Result<Vec<[f32; 3]>, LoiHinh> {
    kiem(khung.len(), chi_so, delta.len())?;
    Ok(chi_so.iter().zip(delta).map(|(&i, &v)| khung[i as usize].ra_khung(v)).collect())
}

/// Toạ độ trong khung (thưa) → delta thế giới.
pub fn delta_vao_the_gioi(khung: &[KhungDinh], chi_so: &[u32], delta_khung: &[[f32; 3]]) -> Result<Vec<Vec3>, LoiHinh> {
    kiem(khung.len(), chi_so, delta_khung.len())?;
    Ok(chi_so.iter().zip(delta_khung).map(|(&i, &k)| khung[i as usize].vao_the_gioi(k)).collect())
}

/// Kiểm độ dài khớp và chỉ số trong phạm vi.
fn kiem(so_khung: usize, chi_so: &[u32], so_delta: usize) -> Result<(), LoiHinh> {
    if chi_so.len() != so_delta {
        return Err(LoiHinh::KichThuoc { vat: "delta".into(), can: chi_so.len(), co: so_delta });
    }
    match chi_so.iter().max() {
        Some(&m) if m as usize >= so_khung => Err(LoiHinh::KichThuoc { vat: "khung".into(), can: m as usize + 1, co: so_khung }),
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "khung_dinh_thu.rs"]
mod thu;
