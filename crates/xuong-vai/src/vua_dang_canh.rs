//! Giới hạn GIÃN CẠNH của vừa dáng (VAI-2.3), kiểu PBD Jacobi: sau co/nở + đẩy, cạnh áo dài hơn `ti_max` × dài
//! gốc (áo đã co giãn theo chiều cao, trước vừa dáng) bị kéo về `ti_max` × gốc (hai đầu chia đều), xen kẽ với đẩy
//! chốt theo kc liên tục (`vua_dang_chon`) → đỉnh không vào da. Va chạm thắng cuối: nơi thân đích thật sự to hơn
//! áo, cạnh vẫn giãn (đúng hình), còn cạnh bị xé ra hai phía khe (mông, đáy chậu, dưới cằm) được kéo lại thành
//! cầu NGOÀI da. Chỉ kéo cạnh dài ra, không đẩy cạnh ngắn (áo co được). Thứ tự cố định (cạnh sắp, Jacobi ghi bộ
//! đệm) → lặp lại bit.

use crate::bam_mat_than::ThanBam;
use crate::kieu::{TruongKc, Vec3};
use crate::vua_dang_chon::kc_lien_tuc;
use crate::vua_dang_tron::KeDinh;

/// Tham số giới hạn giãn cạnh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoCanh {
    /// Tỉ số dài cạnh sau / gốc tối đa mà ràng buộc nhắm tới.
    pub ti_max: f32,
    /// Số vòng ngoài (mỗi vòng: `vong_canh` bước Jacobi cạnh rồi một lần đẩy chốt).
    pub vong: u32,
    pub vong_canh: u32,
    /// Hệ số giãn dư Jacobi (≤ 1: ổn định).
    pub he_so: f32,
}

impl Default for ThamSoCanh {
    fn default() -> Self {
        ThamSoCanh { ti_max: 1.5, vong: 4, vong_canh: 16, he_so: 0.9 }
    }
}

/// Số đo: số cạnh vượt `ti_max` trước / sau.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoDoCanh {
    pub vuot_truoc: u32,
    pub vuot_sau: u32,
}

/// Danh sách cạnh (i < j) + dài gốc, từ kề CSR.
pub fn ds_canh(goc: &[Vec3], ke: &KeDinh) -> Vec<(u32, u32, f32)> {
    let mut c = Vec::new();
    for i in 0..goc.len() {
        for &j in ke.cua(i) {
            if (j as usize) > i {
                let l0 = goc[i].distance(goc[j as usize]);
                if l0.is_finite() {
                    c.push((i as u32, j, l0));
                }
            }
        }
    }
    c
}

fn dem_vuot(dinh: &[Vec3], canh: &[(u32, u32, f32)], ti: f32) -> u32 {
    canh.iter().filter(|&&(a, b, l0)| dinh[a as usize].distance(dinh[b as usize]) > ti * l0 * 1.001 + 1e-6).count() as u32
}

/// `vong` bước Jacobi kéo cạnh dài hơn `ti` × dài gốc về `ti` × gốc (hai đầu chia đều, hệ số giãn dư `he_so`).
/// `dem` = bộ đệm (độ sửa, số cạnh) dài bằng `dinh`.
pub fn keo_canh(dinh: &mut [Vec3], canh: &[(u32, u32, f32)], ti: f32, vong: u32, he_so: f32, dem: (&mut [Vec3], &mut [u32])) {
    let (sua, so) = dem;
    for _ in 0..vong {
        sua.fill(Vec3::ZERO);
        so.fill(0);
        let mut co = false;
        for &(a, b, l0) in canh {
            let (pa, pb) = (dinh[a as usize], dinh[b as usize]);
            let v = pb - pa;
            let l = v.length();
            let lm = ti * l0;
            if !(l > lm) || !l.is_finite() {
                continue;
            }
            let d = v * (0.5 * (l - lm) / l);
            sua[a as usize] += d;
            sua[b as usize] -= d;
            so[a as usize] += 1;
            so[b as usize] += 1;
            co = true;
        }
        if !co {
            break;
        }
        for i in 0..dinh.len() {
            if so[i] > 0 {
                dinh[i] += sua[i] * (he_so / so[i] as f32);
            }
        }
    }
}

/// Giới hạn giãn cạnh + đẩy chốt (luật ở đầu tệp). `goc` = vị trí gốc (cùng chỉ số với `dinh`).
#[allow(clippy::too_many_arguments)]
pub fn gioi_han_canh(dinh: &mut [Vec3], goc: &[Vec3], ke: &KeDinh, kl: &KeDinh, tb: &ThanBam, kc: &dyn TruongKc,
                     khoang: f32, ts: &ThamSoCanh) -> SoDoCanh {
    let canh = ds_canh(goc, ke);
    let mut s = SoDoCanh { vuot_truoc: dem_vuot(dinh, &canh, ts.ti_max), ..Default::default() };
    let n = dinh.len();
    let (mut sua, mut dem) = (vec![Vec3::ZERO; n], vec![0u32; n]);
    for _ in 0..ts.vong {
        if dem_vuot(dinh, &canh, ts.ti_max) == 0 {
            break;
        }
        keo_canh(dinh, &canh, ts.ti_max, ts.vong_canh, ts.he_so, (&mut sua, &mut dem));
        // Đẩy chốt (không trơn) theo kc liên tục: đỉnh vào gần thân hơn khoang ra lại đúng khoang.
        for _ in 0..2 {
            let kcs = kc_lien_tuc(dinh, kl, tb, kc, khoang);
            let mut doi = false;
            for (i, x) in kcs.iter().enumerate() {
                if let Some((d, h)) = *x {
                    if d < khoang - 1e-6 {
                        dinh[i] += (khoang - d) * h;
                        doi = true;
                    }
                }
            }
            if !doi {
                break;
            }
        }
    }
    s.vuot_sau = dem_vuot(dinh, &canh, ts.ti_max);
    s
}
