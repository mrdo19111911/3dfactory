//! Đẩy KHỐI CỨNG ra khỏi thân (bước 4 của `cung_theo`), không biến dạng:
//! 1. Khớp hình cứng (shape matching, kiểu va chạm vật rắn PBD): mỗi vòng, đỉnh có kc < khe lấy đích = x + n·(khe − d),
//!    đỉnh khác đích = chính nó; khớp cứng (Horn, `cung_khop::khop_trong_so`) vị trí hiện tại → đích, áp cho cả
//!    khối. Cho phép XOAY nhỏ quanh chỗ chạm nên thoát được chỗ tịnh tiến không thoát (mảnh trên đùi khi bắp chân ép).
//! 2. Còn xuyên: tịnh tiến theo pháp tuyến (hướng thoát ngắn nhất) của đỉnh sâu nhất, đúng độ sâu.
//! Giữ trạng thái TỐT NHẤT đã gặp (độ sâu lớn nhất nhỏ nhất; hoà → sớm hơn): đẩy lặp có thể dao động giữa hai mặt
//! thân kẹp. Tất định (thứ tự chỉ số, số vòng cố định).

use crate::cung_khop::khop_trong_so;
use crate::kieu::{TruongKc, Vec3};

/// Số vòng khớp hình và số vòng tịnh tiến.
pub const VONG_XOAY: usize = 32;
pub const VONG_TINH: usize = 16;

/// Báo cáo: dời lớn nhất của một đỉnh so với lúc vào (m), số vòng đã chạy tới trạng thái chọn, độ sâu lúc vào (m).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KetQuaDay {
    pub doi_max: f32,
    pub vong: u32,
    pub sau_vao: f32,
}

/// (độ vượt khe lớn nhất = max(khe − d), pháp tuyến ở đó).
fn sau_nhat(x: &[Vec3], kc: &dyn TruongKc, khe: f32) -> (f32, Vec3) {
    let (mut s, mut n0) = (0.0f32, Vec3::ZERO);
    for p in x {
        let (d, n) = kc.kc(*p);
        if d.is_finite() && khe - d > s {
            (s, n0) = (khe - d, n);
        }
    }
    (s, n0)
}

/// Đẩy DỰ PHÒNG (bản lần báo 1, luôn thoát được ở 3 bộ chuẩn): tịnh tiến theo hướng Σ nᵢ·(khe − dᵢ) đúng độ vượt
/// lớn nhất, ≤ `VONG_TINH` · 2 vòng, dừng khi hết vượt khe. Một lần cộng véc-tơ tổng mỗi vòng.
pub fn day_tong(x: &mut [Vec3], kc: &dyn TruongKc, khe: f32) -> KetQuaDay {
    let vao = x.to_vec();
    let (mut doi, mut kq) = (Vec3::ZERO, KetQuaDay::default());
    for v in 0..2 * VONG_TINH as u32 {
        let (mut huong, mut sau) = (Vec3::ZERO, 0.0f32);
        for p in x.iter() {
            let (d, n) = kc.kc(*p);
            if d.is_finite() && d < khe {
                (huong, sau) = (huong + n * (khe - d), sau.max(khe - d));
            }
        }
        if v == 0 {
            kq.sau_vao = (sau - khe).max(0.0);
        }
        let h = huong.normalize_or_zero();
        if sau <= 0.0 || h == Vec3::ZERO {
            break;
        }
        doi += h * sau;
        x.iter_mut().zip(&vao).for_each(|(p, a)| *p = *a + doi);
        kq.vong = v + 1;
    }
    kq.doi_max = doi.length();
    kq
}

/// Đẩy khối `x` (đỉnh của MỘT khối) ra khỏi thân theo trường `kc`, khe đích `khe`.
pub fn day_khoi(x: &mut Vec<Vec3>, kc: &dyn TruongKc, khe: f32) -> KetQuaDay {
    let vao = x.clone();
    let (s0, _) = sau_nhat(x, kc, khe);
    let mut kq = KetQuaDay { sau_vao: (s0 - khe).max(0.0), ..Default::default() };
    if s0 <= 0.0 {
        return kq;
    }
    let mut tot = (s0, x.clone(), 0u32);
    let mut dich = vec![Vec3::ZERO; x.len()];
    let mot = vec![1.0f64; x.len()];
    let (mut goc_tinh, mut tinh) = (Vec::new(), Vec3::ZERO);
    for v in 1..=(VONG_XOAY + VONG_TINH) as u32 {
        if v as usize <= VONG_XOAY {
            for (p, q) in x.iter().zip(dich.iter_mut()) {
                let (d, n) = kc.kc(*p);
                *q = if d.is_finite() && d < khe { *p + n * (khe - d) } else { *p };
            }
            // Khớp từ vị trí LÚC VÀO (không cộng dồn sai số làm tròn qua các vòng).
            let k = khop_trong_so(&vao, &dich, &mot);
            x.iter_mut().zip(&vao).for_each(|(p, a)| *p = k.ap(*a));
        } else {
            let (s, n) = sau_nhat(x, kc, khe);
            tinh += n * s;
            x.iter_mut().zip(&goc_tinh).for_each(|(p, a)| *p = *a + tinh);
        }
        let (s, _) = sau_nhat(x, kc, khe);
        if s < tot.0 {
            tot = (s, x.clone(), v);
        }
        if s <= 0.0 {
            break;
        }
        if v as usize == VONG_XOAY {
            // Pha tịnh tiến bắt đầu từ trạng thái tốt nhất của pha khớp hình (một lần cộng véc-tơ mỗi vòng).
            (x.clone_from(&tot.1), goc_tinh.clone_from(&tot.1));
        }
    }
    *x = tot.1;
    kq.vong = tot.2;
    kq.doi_max = x.iter().zip(&vao).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    kq
}
