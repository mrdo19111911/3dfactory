//! Đường co/nở CŨ của vừa dáng (VAI-2.3), tách khỏi `vua_dang`: mảnh ôm co/nở `so_luot` lượt theo kc liên tục
//! (`vua_dang_chon`) với trường dời véc-tơ làm trơn có neo, đẩy chốt trơn, giới hạn giãn cạnh (`vua_dang_canh`);
//! mảnh Rong/Cung chỉ nở. Luật chi tiết ở đầu `vua_dang.rs`.

use crate::bam_mat_than::ThanBam;
use crate::kieu::{LoaiManh, TruongKc, Vec3};
use crate::vua_dang::ThamSoVua;
use crate::vua_dang_canh::{gioi_han_canh, ThamSoCanh};
use crate::vua_dang_chon::kc_lien_tuc;
use crate::vua_dang_tron::{canh_trung_binh, tham_so_tron, tron_co_neo, tron_vec, KeDinh};

/// Số lượt đẩy chốt trơn theo kc liên tục; bán kính trơn của độ dời đẩy (m).
const LUOT_DAY: usize = 4;
const BAN_KINH_DAY: f32 = 0.01;

/// Đường cũ trên một mảnh (đã co giãn), trước đẩy chốt chung: co/nở `so_luot` lượt; mảnh Om thêm đẩy trơn + giới
/// hạn cạnh. `goc` = vị trí gốc (dài cạnh nghỉ), `kl` = kề lan. Trả số đỉnh đã đẩy.
#[allow(clippy::too_many_arguments)]
pub fn co_no_cu(dinh: &mut [Vec3], goc: &[Vec3], loai: LoaiManh, ke: &KeDinh, kl: &KeDinh, tb: &ThanBam, kc: &dyn TruongKc, ts: &ThamSoVua) -> u32 {
    let bac_tb = if dinh.is_empty() { 0.0 } else { ke.ke.len() as f32 / dinh.len() as f32 };
    let om = loai == LoaiManh::Om;
    for _ in 0..ts.so_luot {
        let (alpha, buoc) = tham_so_tron(canh_trung_binh(dinh, ke), ts.ban_kinh_tron, bac_tb, ts.buoc_tron_max);
        if om {
            let kcs = kc_lien_tuc(dinh, kl, tb, kc, f32::INFINITY);
            mot_luot(dinh, loai, ke, &kcs, ts, alpha, buoc);
        } else {
            mot_luot_mot_chieu(dinh, ke, kc, ts, alpha, buoc);
        }
    }
    if !om {
        return 0;
    }
    let (alpha, buoc) = tham_so_tron(canh_trung_binh(dinh, ke), BAN_KINH_DAY, bac_tb, ts.buoc_tron_max);
    let so = day_lien_tuc(dinh, ke, kl, tb, kc, ts.khoang, (alpha, buoc));
    gioi_han_canh(dinh, goc, ke, kl, tb, kc, ts.khoang, &ThamSoCanh::default());
    so
}

/// Đẩy chốt TRƠN theo kc liên tục, ≤ `LUOT_DAY` lượt: đỉnh có kc < khoang muốn dời (khoang − kc)·hướng thoát, đỉnh
/// khác muốn đứng yên (neo 0); trường dời véc-tơ làm trơn có neo (bán kính `BAN_KINH_DAY`) → láng giềng đi theo,
/// không gai. Dời chỉ ra ngoài (thành phần dọc hướng thoát của chính đỉnh vi phạm không bị cắt). Trả số đỉnh đã dời.
fn day_lien_tuc(dinh: &mut [Vec3], ke: &KeDinh, kl: &KeDinh, tb: &ThanBam, kc: &dyn TruongKc, khoang: f32, tron: (f32, u32)) -> u32 {
    let n = dinh.len();
    let mut da = vec![false; n];
    for _ in 0..LUOT_DAY {
        let kcs = kc_lien_tuc(dinh, kl, tb, kc, khoang);
        let mut u0 = vec![Vec3::ZERO; n];
        let mut doi = false;
        for (i, x) in kcs.iter().enumerate() {
            if let Some((d, h)) = *x {
                if d < khoang - 1e-6 {
                    u0[i] = (khoang - d) * h;
                    doi = true;
                }
            }
        }
        if !doi {
            break;
        }
        let u = tron_vec(&u0, &vec![1.0; n], ke, tron.0, tron.1);
        for i in 0..n {
            // Đỉnh vi phạm dời ít nhất phần của chính nó dọc hướng thoát (làm trơn không làm nó đứng lại).
            let mut v = u[i];
            if let Some((d, h)) = kcs[i].filter(|x| x.0 < khoang - 1e-6) {
                let thieu = (khoang - d) - v.dot(h);
                if thieu > 0.0 {
                    v += thieu * h;
                }
            }
            if v != Vec3::ZERO && dinh[i].is_finite() && v.is_finite() {
                dinh[i] += v;
                da[i] = true;
            }
        }
    }
    da.iter().filter(|&&x| x).count() as u32
}

/// Một lượt chỉ-nở của mảnh Rong/Cung (đường cũ): s0 = max(0, khoang − d) dọc pháp tuyến điểm gần nhất, làm trơn
/// vô hướng có neo. Không bóp váy/giày vào thân nên không có cạnh bị xé hai phía do kéo vào.
fn mot_luot_mot_chieu(dinh: &mut [Vec3], ke: &KeDinh, kc: &dyn TruongKc, ts: &ThamSoVua, alpha: f32, buoc: u32) {
    let n = dinh.len();
    let (mut s0, mut w, mut pt) = (vec![0.0f32; n], vec![0.0f32; n], vec![None; n]);
    for i in 0..n {
        if !dinh[i].is_finite() {
            continue;
        }
        let (d, nn) = kc.kc(dinh[i]);
        if d.is_finite() && nn.is_finite() {
            (s0[i], w[i], pt[i]) = ((ts.khoang - d).max(0.0), 1.0, Some(nn));
        }
    }
    let s = tron_co_neo(&s0, &w, ke, alpha, buoc);
    for i in 0..n {
        if let Some(nn) = pt[i] {
            dinh[i] += s[i] * nn;
        }
    }
}

/// Một lượt co/nở (luật ở đầu file): trường dời VÉC-TƠ s0·hướng thoát làm trơn có neo (hai đỉnh kề có hướng thoát
/// ngược nhau — trục giữa của trường kc — không bị xé ra hai phía); `kcs` = kc liên tục mỗi đỉnh.
pub fn mot_luot(dinh: &mut [Vec3], loai: LoaiManh, ke: &KeDinh, kcs: &[Option<(f32, Vec3)>], ts: &ThamSoVua, alpha: f32, buoc: u32) {
    let n = dinh.len();
    let (mut u0, mut w) = (vec![Vec3::ZERO; n], vec![0.0f32; n]);
    for i in 0..n {
        let Some((d, h)) = kcs[i] else { continue };
        match loai {
            LoaiManh::Om if d <= ts.kc_om_max => (u0[i], w[i]) = ((ts.khoang - d) * h, 1.0),
            LoaiManh::Om => {}
            LoaiManh::Rong | LoaiManh::Cung => (u0[i], w[i]) = ((ts.khoang - d).max(0.0) * h, 1.0),
        }
    }
    let u = tron_vec(&u0, &w, ke, alpha, buoc);
    for i in 0..n {
        if dinh[i].is_finite() && u[i].is_finite() {
            dinh[i] += u[i];
        }
    }
}

