//! Bóng trong thân (medial ball) cho TOC-1.5: thuật toán "co bóng" (shrinking ball, Ma–Bae–Choi–Lee 2012).
//!
//! Từ đỉnh da `v` với pháp tuyến ra ngoài `n`: bóng tiếp xúc da tại `v`, tâm `v − n·ρ`; nếu điểm da gần tâm
//! nhất `q` nằm trong bóng thì co ρ về bóng đi qua `v` và `q` (ρ = |v−q|² / 2n·(v−q)), lặp tới khi bóng rỗng.
//! Bán kính trả về = khoảng cách THẬT từ tâm tới lưới (`−kc`), nên bóng luôn nằm trong thân (lưới kín).
//! Hợp các bóng cho CẬN DƯỚI độ sâu: sâu(p) ≥ max_j (r_j − |p − c_j|) (mỗi bóng rỗng) — rẻ hơn hỏi lưới.

use crate::kc_hop::KcHop;
use crate::kieu::{TruongKc, Vec3};

/// Một bóng trong thân (hệ thế giới): tâm, bán kính (= khoảng cách tâm → da).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bong {
    pub tam: Vec3,
    pub r: f32,
}

/// Pháp tuyến đỉnh = tổng pháp tuyến diện tích các mặt kề, chuẩn hoá (đỉnh không có mặt → 0).
pub(crate) fn phap_tuyen_dinh(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<Vec3> {
    let mut pt = vec![Vec3::ZERO; dinh.len()];
    for t in tam {
        let [a, b, c] = t.map(|i| dinh.get(i as usize).copied().unwrap_or(Vec3::ZERO));
        let f = (b - a).cross(c - a);
        if f.is_finite() {
            for &i in t {
                if let Some(x) = pt.get_mut(i as usize) {
                    *x += f;
                }
            }
        }
    }
    pt.into_iter().map(|v| v.normalize_or_zero()).collect()
}

/// Bán kính khởi đầu của phép co bóng (m) — lớn hơn nửa bề dày mọi phần thân người.
const R_DAU: f32 = 0.3;
/// Bóng nhỏ hơn mức này bị bỏ (m).
const R_NHO: f32 = 0.002;

/// Co bóng tại đỉnh `v`, pháp tuyến `n`. None khi tâm ra ngoài lưới, bóng quá nhỏ hoặc số học hỏng.
pub(crate) fn co_bong(kc: &KcHop, v: Vec3, n: Vec3) -> Option<Bong> {
    if n == Vec3::ZERO || !v.is_finite() {
        return None;
    }
    let mut r = R_DAU;
    for _ in 0..24 {
        let c = v - n * r;
        let q = kc.diem_gan(c);
        // Bóng (gần) rỗng: dung sai 2 % chỉ ảnh hưởng chỗ đặt tâm; bán kính lấy lại chính xác bên dưới.
        if (c - q).length() >= 0.98 * r {
            break;
        }
        let w = v - q;
        let mau = 2.0 * n.dot(w);
        if !(mau > 1e-12) {
            break;
        }
        let r_moi = w.length_squared() / mau;
        if !(r_moi < r) {
            break;
        }
        r = r_moi;
        if r < R_NHO {
            return None;
        }
    }
    let tam = v - n * r;
    let (d, _) = kc.kc(tam);
    (d.is_finite() && -d >= R_NHO).then_some(Bong { tam, r: -d })
}

/// Bóng của tối đa `so_mau` đỉnh trong `ids` (lấy cách đều theo thứ tự chỉ số → xác định, bất biến xoay).
pub(crate) fn bong_cua(kc: &KcHop, dinh: &[Vec3], pt: &[Vec3], ids: &[u32], so_mau: usize) -> Vec<Bong> {
    let buoc = ids.len().div_ceil(so_mau.max(1)).max(1);
    ids.iter()
        .step_by(buoc)
        .filter_map(|&i| co_bong(kc, *dinh.get(i as usize)?, *pt.get(i as usize)?))
        .collect()
}

/// Lồi lớn nhất (kc có dấu, m) của mặt viên nang a–b bán kính r (a = b → cầu) ra ngoài lưới, đo ở 24 hướng
/// × (11 điểm thân + 2 × 7 vòng chỏm). Dùng để KIỂM HẬU NGHIỆM: chặn Lipschitz chỉ đúng khi dấu của `kc`
/// liền mạch, còn lưới thật có khối kín nằm trong thân (nhãn cầu, răng) làm dấu lật ở sau chúng.
pub(crate) fn loi_mat(kc: &KcHop, a: Vec3, b: Vec3, r: f32) -> f32 {
    let u = (b - a).try_normalize().unwrap_or(Vec3::Y);
    let (e1, e2) = u.any_orthonormal_pair();
    let mut m = f32::NEG_INFINITY;
    for j in 0..24 {
        let g = std::f32::consts::TAU * j as f32 / 24.0;
        let n = e1 * g.cos() + e2 * g.sin();
        let than = (0..=10).map(|i| a.lerp(b, i as f32 / 10.0) + n * r);
        let chom = (0..7).flat_map(|k| {
            let phi = std::f32::consts::FRAC_PI_2 * (k + 1) as f32 / 7.0;
            [b + (n * phi.cos() + u * phi.sin()) * r, a + (n * phi.cos() - u * phi.sin()) * r]
        });
        for p in than.chain(chom) {
            let d = kc.kc(p).0;
            // NaN không bị `max` nuốt: coi như lồi vô hạn → hình bị loại.
            m = if d.is_nan() { f32::INFINITY } else { m.max(d) };
        }
    }
    m
}

/// Cận dưới độ sâu trong thân tại `p` theo hợp các bóng (âm vô cùng khi không có bóng).
#[inline]
pub(crate) fn sau_duoi(bong: &[Bong], p: Vec3) -> f32 {
    bong.iter().fold(f32::NEG_INFINITY, |m, b| m.max(b.r - (p - b.tam).length()))
}

/// Chọn đại diện rải đều không gian: lấy mẫu điểm xa nhất (farthest point sampling) trên tâm bóng, bắt đầu
/// từ bóng lớn nhất (hoà → chỉ số nhỏ); dừng ở `toi_da` hoặc khi mọi tâm đã cách đại diện < 5 mm.
pub(crate) fn dai_dien(bong: &[Bong], toi_da: usize) -> Vec<Bong> {
    let Some(dau) = (0..bong.len()).reduce(|t, i| if bong[i].r > bong[t].r { i } else { t }) else { return Vec::new() };
    let mut ra = vec![bong[dau]];
    let mut xa: Vec<f32> = bong.iter().map(|b| (b.tam - bong[dau].tam).length()).collect();
    while ra.len() < toi_da {
        let k = (0..xa.len()).reduce(|t, i| if xa[i] > xa[t] { i } else { t }).unwrap_or(dau);
        if !(xa[k] >= 0.005) {
            break;
        }
        ra.push(bong[k]);
        for (x, b) in xa.iter_mut().zip(bong) {
            *x = x.min((b.tam - bong[k].tam).length());
        }
    }
    ra
}
