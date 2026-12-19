//! Nhận ra đỉnh nằm TRONG LÒNG KHE da (khe môi khi ngậm, nếp gập sâu): luật hình học chung, không theo tên.
//!
//! Đỉnh v (pháp tuyến n, trung bình theo diện tích các tam giác quanh v) ở trong lòng khe nếu tia từ v theo
//! +n HOẶC −n gặp một tam giác da KHÔNG chứa v trong khoảng `D_KHE`, và tam giác đó quay mặt NGƯỢC v (pháp
//! tuyến hai bên ngược nhau: n · n_k < `COS_DOI_DIEN`). +n bắt khe hở (hai mép da nhìn vào nhau cách < D_KHE);
//! −n bắt khe "chồng" (hai mép môi ép nhau lấn qua nhau vài phần mười mm, mép kia nằm sau mặt v). Mặt da
//! thường (cong lồi, lõm nhẹ) không có mặt đối diện gần như vậy; tấm da mỏng hơn D_KHE (không có trên mặt)
//! cũng sẽ bị coi là khe. Đường trên da (`bang_duong::dung_duong_mat`) dựng trên `tam_ho`: bỏ mọi tam giác có
//! đỉnh trong lòng khe, nên đường không thể chui xuống đáy khe môi rồi quay lên (lỗi MAT-4.3 vòng 1).

use crate::kieu::Vec3;
use std::collections::HashMap;

/// Khoảng cách tối đa (mét) tới mặt da đối diện để coi là trong lòng khe.
pub const D_KHE: f32 = 5.0e-4;
/// Hai mặt "đối diện" khi tích vô hướng pháp tuyến nhỏ hơn mức này.
pub const COS_DOI_DIEN: f32 = -0.5;

/// Pháp tuyến đỉnh (trung bình theo diện tích, đã chuẩn hoá; đỉnh không thuộc tam giác nào = 0).
pub fn phap_tuyen_dinh(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; dinh.len()];
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let f = (b - a).cross(c - a);
        t.iter().for_each(|&i| n[i as usize] += f);
    }
    n.iter().map(|v| v.normalize_or_zero()).collect()
}

/// Tia o + s·d (s ∈ (0, gh]) cắt tam giác (a, b, c)? Trả s (Möller–Trumbore).
fn tia_cat(o: Vec3, d: Vec3, gh: f32, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-20 {
        return None;
    }
    let s0 = o - a;
    let u = s0.dot(p) / det;
    let q = s0.cross(e1);
    let v = d.dot(q) / det;
    let s = e2.dot(q) / det;
    ((0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && s > 0.0 && s <= gh).then_some(s)
}

/// Cạnh ô băm tam giác (mét): lớn hơn nhiều D_KHE để tam giác to (thân) không chiếm quá nhiều ô.
const O_BAM: f32 = 4.0e-3;

fn o_cua(p: Vec3) -> [i64; 3] {
    [p.x, p.y, p.z].map(|v| (v / O_BAM).floor() as i64)
}

/// Mặt nạ đỉnh trong lòng khe (độ dài = số đỉnh). Đỉnh không thuộc tam giác nào = false.
/// Tam giác có chỉ số đỉnh ngoài `dinh` bị bỏ qua (không panic).
pub fn dinh_trong_khe(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<bool> {
    let tam: Vec<[u32; 3]> = tam.iter().copied().filter(|t| t.iter().all(|&i| (i as usize) < dinh.len())).collect();
    let tam = &tam[..];
    let mut bang: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
    for (k, t) in tam.iter().enumerate() {
        let p = t.map(|i| dinh[i as usize]);
        let (lo, hi) = (o_cua(p[0].min(p[1]).min(p[2])), o_cua(p[0].max(p[1]).max(p[2])));
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    bang.entry([x, y, z]).or_default().push(k as u32);
                }
            }
        }
    }
    let n = phap_tuyen_dinh(dinh, tam);
    let n_tam: Vec<Vec3> = tam.iter().map(|t| phap_tuyen_dinh_tam(dinh, t)).collect();
    let dk = Vec3::splat(D_KHE);
    (0..dinh.len())
        .map(|v| {
            let (p, nv) = (dinh[v], n[v]);
            let (lo, hi) = (o_cua(p - dk), o_cua(p + dk));
            let doi_dien = |k: u32| {
                let t = tam[k as usize];
                !t.contains(&(v as u32))
                    && nv.dot(n_tam[k as usize]) < COS_DOI_DIEN
                    && [nv, -nv].iter().any(|&d| tia_cat(p, d, D_KHE, t.map(|i| dinh[i as usize])).is_some())
            };
            nv != Vec3::ZERO
                && (lo[0]..=hi[0]).any(|x| {
                    (lo[1]..=hi[1]).any(|y| (lo[2]..=hi[2]).any(|z| bang.get(&[x, y, z]).is_some_and(|ds| ds.iter().any(|&k| doi_dien(k)))))
                })
        })
        .collect()
}

/// Tam giác "hở": không đỉnh nào trong lòng khe (`kh` = `dinh_trong_khe`).
pub fn tam_ho(tam: &[[u32; 3]], kh: &[bool]) -> Vec<[u32; 3]> {
    tam.iter().copied().filter(|t| t.iter().all(|&i| !kh.get(i as usize).copied().unwrap_or(true))).collect()
}

/// Pháp tuyến đơn vị của một tam giác (suy biến = 0).
fn phap_tuyen_dinh_tam(dinh: &[Vec3], t: &[u32; 3]) -> Vec3 {
    let [a, b, c] = t.map(|i| dinh[i as usize]);
    (b - a).cross(c - a).normalize_or_zero()
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_mat_hinh::gia::mang_phang;

    #[test]
    fn khe_ep_va_khe_ho() {
        // Tấm A (z = 0, pháp tuyến +z) + tấm B quay mặt xuống (−z), phủ nửa x < 4 mm của A: B ở TRÊN A 0,3 mm
        // (khe hở, hai mặt nhìn nhau) hoặc lấn DƯỚI mặt A 0,2 mm (khe chồng như hai môi ép nhau).
        let (a, ta) = mang_phang(9, 0.001);
        for kc in [3.0e-4f32, -2.0e-4] {
            let (mut dinh, mut tam) = (a.clone(), ta.clone());
            let n = dinh.len() as u32;
            dinh.extend(a.iter().map(|p| Vec3::new(p.x * 0.5, p.y, kc)));
            tam.extend(ta.iter().map(|t| [t[0] + n, t[2] + n, t[1] + n]));
            let kh = dinh_trong_khe(&dinh, &tam);
            let x_tam = |i: usize| dinh[i].x;
            // Đỉnh A dưới tấm B (x < 4 mm, trừ mép) là khe; đỉnh A x > 5 mm không phải khe.
            assert!((0..n as usize).filter(|&i| x_tam(i) < 3.5e-3 && x_tam(i) > 0.5e-3).all(|i| kh[i]), "kc {kc}");
            assert!((0..n as usize).filter(|&i| x_tam(i) > 5.0e-3).all(|i| !kh[i]), "kc {kc}");
            assert!(tam_ho(&tam, &kh).len() < tam.len());
        }
        // Một tấm phẳng: không đỉnh nào trong khe; tam giác lỗi chỉ số bị bỏ qua.
        let mut t2 = ta.clone();
        t2.push([0, 1, 9999]);
        assert!(dinh_trong_khe(&a, &t2).iter().all(|&b| !b));
    }
}
