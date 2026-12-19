//! VA CHẠM THEO VÙNG (VAI-3.6 vòng 4, bật bằng `ThamSoVai::phia_vung`). `va_cham_vai` đẩy từng đỉnh về mặt vật GẦN
//! NHẤT: vải nằm trong khe (khe mông, giữa hai đùi) có hai đầu một cạnh gần hai mặt khác nhau → bị đẩy về hai phía
//! (đo `chan_doan_rong`: cạnh 0,16 mm → 19,8 mm, giãn 10⁴ % khi ngồi xổm). Ở đây phía thoát quyết theo VÙNG:
//! 1. Tính (d, n) = vc.kc(x) cho MỌI đỉnh trước (Jacobi; thứ tự chỉ số).
//! 2. Hướng vùng r = n_i + Σ n_j (j kề i qua ràng buộc kéo). Đỉnh chạm có n_i·r̂ ≥ `COS_PHIA` → như `va_cham_vai`.
//! 3. Ngược lại (đỉnh bị đẩy lệch hẳn khỏi hướng của vùng quanh nó): đi dọc r̂ từ x, bước nhân đôi từ (day − d) tới
//!    `DI_MAX`, dừng ở điểm đầu tiên cách vật ≥ day → cả vùng thoát cùng một phía (ra miệng khe), không ma sát.
//!    Không tìm được → như `va_cham_vai`.
//! Tất định (mọi vòng theo thứ tự chỉ số), không cấp phát khi kích thước không đổi.
//! ĐO 2026-12-12 (3 bộ chuẩn, mảnh rộng): KHÔNG tốt hơn — squat váy `bo_cong_so` 320 → 2168 %, ngồi `vay_xanh_mu`
//! 285 → 605 %, cúi `do_chien` 65 → 101 %; khe mông `bo_cong_so` không đổi (cạnh nối hai ghim cứng). Mặc định tắt.

use crate::kieu::{RangBuocKeo, TruongKc, Vec3};
use crate::va_cham_vai::day_dn;

/// Ngưỡng đồng hướng giữa pháp tuyến đỉnh và hướng vùng.
pub const COS_PHIA: f32 = 0.5;
/// Quãng đi tối đa dọc hướng vùng (m).
pub const DI_MAX: f32 = 0.04;

/// Kề đỉnh (CSR, láng giềng theo thứ tự ràng buộc kéo) từ ràng buộc kéo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeVai {
    pub ct: Vec<u32>,
    pub ds: Vec<u32>,
}

impl KeVai {
    pub fn moi(n: usize, k: &[RangBuocKeo]) -> KeVai {
        let mut ct = vec![0u32; n + 1];
        for r in k.iter().filter(|r| (r.a as usize) < n && (r.b as usize) < n) {
            ct[r.a as usize + 1] += 1;
            ct[r.b as usize + 1] += 1;
        }
        (0..n).for_each(|i| ct[i + 1] += ct[i]);
        let (mut ghi, mut ds) = (ct.clone(), vec![0u32; ct[n] as usize]);
        for r in k.iter().filter(|r| (r.a as usize) < n && (r.b as usize) < n) {
            for (u, v) in [(r.a, r.b), (r.b, r.a)] {
                ds[ghi[u as usize] as usize] = v;
                ghi[u as usize] += 1;
            }
        }
        KeVai { ct, ds }
    }
}

/// Va chạm mọi đỉnh w > 0 theo vùng (xem đầu tệp). `nho` = bộ đệm (d, n). Trả số đỉnh trường kc hỏng.
#[allow(clippy::too_many_arguments)]
pub fn va_cham_vung(x: &mut [Vec3], x_cu: &[Vec3], w: &[f32], vc: &dyn TruongKc, day: f32, ma_sat: f32, ke: &KeVai, nho: &mut Vec<(f32, Vec3)>) -> u32 {
    let n = x.len().min(x_cu.len()).min(w.len());
    nho.clear();
    nho.extend(x[..n].iter().map(|&p| vc.kc(p)));
    let mut hong = 0;
    for i in 0..n {
        let (d, ni) = nho[i];
        if w[i] == 0.0 || (d >= day && d.is_finite()) {
            continue;
        }
        if d.is_finite() && ni.is_finite() && ke.ct.len() > n {
            let mut r = ni;
            for &j in &ke.ds[ke.ct[i] as usize..ke.ct[i + 1] as usize] {
                let nj = nho.get(j as usize).map_or(Vec3::ZERO, |x| x.1);
                if nj.is_finite() {
                    r += nj;
                }
            }
            let r = r.normalize_or_zero();
            if r != Vec3::ZERO && ni.dot(r) < COS_PHIA {
                if let Some(q) = di_theo(x[i], r, day - d, vc, day) {
                    x[i] = q;
                    continue;
                }
            }
        }
        match day_dn(x[i], x_cu[i], d, ni, vc, day, ma_sat) {
            (Some(q), _) => x[i] = q,
            (None, h) => hong += h as u32,
        }
    }
    hong
}

/// Điểm đầu tiên dọc `r` từ `p` (bước t, 2t, 4t, … ≤ `DI_MAX`) cách vật ≥ `day`.
fn di_theo(p: Vec3, r: Vec3, t0: f32, vc: &dyn TruongKc, day: f32) -> Option<Vec3> {
    let mut t = t0.max(1e-4);
    while t <= DI_MAX {
        let q = p + r * t;
        let d = vc.kc(q).0;
        if d.is_finite() && d >= day && q.is_finite() {
            return Some(q);
        }
        t *= 2.0;
    }
    None
}
