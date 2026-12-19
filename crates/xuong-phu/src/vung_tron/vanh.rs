//! Thêm hai VÀNH múi cho một khớp bản lề: vành f = 0 (xoay theo `tren`) và f = 1 (xoay theo `duoi`), 4 múi mỗi vành.
//! Đỉnh của họ trên/dưới nhường phần p(x) trọng số họ cho vành cùng phía (chia 4 múi theo cos² góc quanh trục).
//! Vành có phần f bằng đúng họ nó thay nên phép xoay của da không đổi; chỉ vùng bị đẩy theo bảng K rộng ra.

use xuong_kieu::kieu::{Mat4, NhanVat};

use super::{Khop, PHIA_KHAC, PHIA_TREN};
use crate::ban_le::{doc_truc, u_doc};
use crate::kieu::BoBa;
use crate::trong_so::{self as ts, SO_MUI};

/// Phần p(x) họ nhường cho vành: 1 khi |x| ≤ h, cos² giảm tới 0 ở |x| = h_noi.
pub fn phan_vanh(x: f64, h: f64, h_noi: f64) -> f64 {
    let a = x.abs();
    if a <= h {
        return 1.0;
    }
    if h_noi <= h {
        return 0.0;
    }
    u_doc(a - h, h_noi - h).0 // cos²(π/2·(|x|−h)/(h_noi−h)): chung hồ sơ với dải vòng
}

/// Thêm 2 vành cho khớp `k` trên bộ ba `bb`: p = 1 trong |x| ≤ `h`, về 0 ở `h_noi`. Cột vành đánh số từ `dau`
/// (vành f = 0: múi 1..4, rồi f = 1). Trả (bộ ba mới, ma trận nghỉ 8 múi).
pub(super) fn them_vanh(nv: &NhanVat, bb: &BoBa, k: &Khop, h: f64, h_noi: f64, dau: usize) -> (BoBa, Vec<Mat4>) {
    let kh = &nv.khung;
    let phia = k.phia(kh.so_xuong());
    let p: Vec<f64> = doc_truc(kh, &nv.dinh, k.idu).iter().map(|&x| phan_vanh(x, h, h_noi)).collect();
    let mut nhuong = vec![[0.0f64; 2]; nv.dinh.len()];
    let mut ra = BoBa { hang: bb.hang.clone(), cot: bb.cot.clone(), gt: Vec::with_capacity(bb.gt.len()) };
    for ((&v, &c), &w) in bb.hang.iter().zip(&bb.cot).zip(&bb.gt) {
        let (v, ph) = (v as usize, phia.get(c as usize).copied().unwrap_or(PHIA_KHAC)); // cột ≥ B: vành của khớp trước
        if ph == PHIA_KHAC {
            ra.gt.push(w);
            continue;
        }
        nhuong[v][(ph - PHIA_TREN) as usize] += w * p[v]; // 0 = vành phía trên, 1 = phía dưới
        ra.gt.push(w * (1.0 - p[v]));
    }
    let m = ts::mui(kh, &nv.dinh, k.idu);
    for (v, (nh, wm)) in nhuong.iter().zip(&m.w).enumerate() {
        for (vanh, &x) in nh.iter().enumerate() {
            for (j, &a) in wm.iter().enumerate() {
                if x * a > 1e-12 {
                    ra.hang.push(v as u32);
                    ra.cot.push((dau + vanh * SO_MUI + j) as u32);
                    ra.gt.push(x * a);
                }
            }
        }
    }
    (ra, (0..2).flat_map(|_| m.nghi.iter().copied()).collect())
}
