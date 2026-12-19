//! Hình sửa tổ hợp NHẮM × NHEO của vùng mí (MAT-5.2): khi đã nhắm hết, nheo vẫn quay mí dưới lên thêm → mí dưới
//! vượt qua mí trên (đo: gấp da 0,68 mm). Hình sửa kích bằng (blink, 1) × (squint, 1) — tích, nên chỉ có mặt
//! khi cả hai cùng bật — trả mí dưới về vị trí lúc chỉ nhắm: delta = P(nhắm) − P(nhắm + nheo).

use crate::kieu::{NutArkit, RaVung, TrongNut, Trs, Vec3};
use crate::vung_chung::hinh_sua;
use xuong_mat::kieu::HinhSua;
use xuong_mat::tron::lai_theo_bang;
use NutArkit::*;

/// Vị trí sau LBS của `ra` (chỉ xương, không hình sửa) ở trọng số `w`.
pub fn dang_xuong(ra: &RaVung, nen: &[Vec3], w: &TrongNut) -> Vec<Vec3> {
    let mut t = vec![Trs::DON_VI; ra.xuong.len()];
    lai_theo_bang(&ra.bang, w, &mut t);
    let dau: Vec<Vec3> = ra.xuong.iter().map(|x| x.dau.vi_tri(nen)).collect();
    (0..nen.len())
        .map(|i| {
            if i >= ra.da.so_dinh() {
                return nen[i];
            }
            let (xs, ws) = ra.da.hang(i);
            let p = nen[i];
            p + xs.iter().zip(ws).map(|(&b, &k)| (dau[b as usize] + t[b as usize].r * (t[b as usize].s * (p - dau[b as usize])) + t[b as usize].t - p) * k).sum::<Vec3>()
        })
        .collect()
}

/// Hai hình sửa nhắm × nheo (trái, phải); chỉ đỉnh có mặt trong `chon`.
pub fn sua_nham_nheo(ra: &RaVung, nen: &[Vec3], chon: &[bool]) -> Vec<HinhSua> {
    [(EyeBlinkLeft, EyeSquintLeft, "L"), (EyeBlinkRight, EyeSquintRight, "R")]
        .iter()
        .map(|&(b, s, ten)| {
            let mut w = [0.0f32; 52];
            w[b.chi_so()] = 1.0;
            let mot = dang_xuong(ra, nen, &w);
            w[s.chi_so()] = 1.0;
            let hai = dang_xuong(ra, nen, &w);
            let d: Vec<Vec3> = mot.iter().zip(&hai).zip(chon).map(|((a, c), &k)| if k { *a - *c } else { Vec3::ZERO }).collect();
            let mut h = hinh_sua(format!("mi.nham_nheo.{ten}"), b, &d);
            h.kich.push((s, 1.0));
            h
        })
        .collect()
}

/// GỘP hình sửa: bỏ hình rỗng; các hình cùng KÍCH (cùng bội núm, cùng mốc) cộng delta thành một — kích hoạt là tích nên
/// Σ k·δ_i = k·Σ δ_i: dáng không đổi (sai khác làm tròn f32), số hình giảm. Tên giữ của hình đầu nhóm; thứ tự theo lần
/// gặp đầu — tất định. Chỉ gộp hình tên ``mi.`` (của vùng mí).
pub fn gop_hinh(sua: Vec<HinhSua>, n: usize) -> Vec<HinhSua> {
    let khoa = |s: &HinhSua| {
        let mut k: Vec<(usize, u32)> = s.kich.iter().map(|(x, m)| (x.chi_so(), m.to_bits())).collect();
        k.sort_unstable();
        k
    };
    let mut nhom: Vec<(Vec<(usize, u32)>, HinhSua, Vec<Vec3>)> = Vec::new();
    for s in sua.into_iter().filter(|s| !s.hinh.chi_so.is_empty()) {
        let k = khoa(&s);
        let j = match nhom.iter().position(|g| g.0 == k && s.ten.starts_with("mi.") && g.1.ten.starts_with("mi.")) {
            Some(j) => j,
            None => {
                nhom.push((k, s.clone(), vec![Vec3::ZERO; n]));
                nhom.len() - 1
            }
        };
        s.hinh.chi_so.iter().zip(&s.hinh.delta_khung).for_each(|(&i, d)| nhom[j].2[i as usize] += Vec3::from(*d));
    }
    nhom.into_iter()
        .map(|(_, mut s, d)| {
            let h = hinh_sua(s.ten.clone(), s.kich[0].0, &d);
            s.hinh = h.hinh;
            s
        })
        .filter(|s| !s.hinh.chi_so.is_empty())
        .collect()
}