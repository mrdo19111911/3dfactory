//! Bản VÉT CẠN tham chiếu của `KcLuoi::kc` (TOC-1.4) — chỉ để test so đúng từng bit và đo tốc độ.

use crate::kieu::{Vec3, KC_XA};
use crate::tam_giac::{dac_trung, dau_kc, diem_gan_tam_giac, goc_tai, khoa_canh, phap_tuyen_mat, DacTrung};

/// Duyệt mọi tam giác; hoà khoảng cách → tam giác đứng trước. Pseudo-normal chỉ tính cho đặc trưng được
/// chọn, bằng cách quét lại các tam giác (cùng thứ tự cộng với `KcLuoi::moi`).
pub fn kc_vet_can(dinh: &[Vec3], tam: &[[u32; 3]], p: Vec3) -> (f32, Vec3) {
    let mut tot: Option<(f32, u32, Vec3, Vec3)> = None;
    for (ti, t) in tam.iter().enumerate() {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        let (q, w) = diem_gan_tam_giac(p, a, b, c);
        let d2 = (p - q).length_squared();
        if tot.map_or(true, |(t2, ..)| d2 < t2) {
            tot = Some((d2, ti as u32, q, w));
        }
    }
    let Some((_, ti, q, w)) = tot else { return (KC_XA, Vec3::Y) };
    let t = tam[ti as usize];
    let mat = |t: &[u32; 3]| { let [a, b, c] = t.map(|i| dinh[i as usize]); phap_tuyen_mat(a, b, c) };
    let mut pn = Vec3::ZERO;
    match dac_trung(w) {
        DacTrung::Mat => pn = mat(&t),
        DacTrung::Dinh(k) => {
            for s in tam {
                for j in 0..3 {
                    if s[j] == t[k] {
                        pn += goc_tai(dinh, s, j) * mat(s);
                    }
                }
            }
        }
        DacTrung::Canh(k) => {
            let khoa = khoa_canh(t[k], t[(k + 1) % 3]);
            for s in tam {
                for j in 0..3 {
                    if khoa_canh(s[j], s[(j + 1) % 3]) == khoa {
                        pn += mat(s);
                    }
                }
            }
        }
    }
    dau_kc(p, q, pn)
}
