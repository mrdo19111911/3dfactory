//! Thước đo "giãn VƯỢT THÂN" (VAI-3.6): giãn cạnh áo chia cho giãn của chính da thân tại cùng chỗ, cùng hướng.
//! vượt = (dài cạnh áo sau ÷ trước) ÷ (tỉ số giãn da thân dọc hướng cạnh) − 1. "Cùng chỗ" = tam giác thân gần
//! nhất với trung điểm cạnh áo ở dáng NGHỈ (cây hộp `OThan`, O(log n)); giãn da = |F·s|/|s| với F là gradient biến
//! dạng 2D của tam giác đó (nghỉ → tư thế) và s = hình chiếu hướng cạnh áo (lúc nghỉ) lên mặt tam giác — không
//! lấy trung bình vùng. Thuần hàm; áo dán sát thân và biến dạng y hệt thân → vượt ≈ 0.

use crate::kieu::Vec3;
use crate::mat_tam::{dung_mat, MatTam};
use crate::o_than::OThan;

/// Tham số thước.
#[derive(Clone, Copy, Debug)]
pub struct ThamSoVuot {
    /// Bỏ cạnh áo có độ dài nghỉ < ngưỡng này (m); 0 = giữ hết.
    pub l0_toi_thieu: f32,
    /// Bán kính tìm tam giác thân gần nhất (m).
    pub ban_kinh: f32,
}

impl Default for ThamSoVuot {
    fn default() -> Self {
        ThamSoVuot { l0_toi_thieu: 0.0, ban_kinh: 0.2 }
    }
}

/// Số đo một cạnh áo.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanhVuot {
    pub a: u32,
    pub b: u32,
    /// Dài nghỉ (m).
    pub l0: f32,
    /// Giãn thô của cạnh áo: l1/l0 − 1.
    pub gian_tho: f32,
    /// Giãn da thân dọc hướng cạnh: tỉ số − 1.
    pub gian_da: f32,
    /// Vượt = (1 + gian_tho) / (1 + gian_da) − 1.
    pub vuot: f32,
    /// Tam giác thân gần nhất ở dáng nghỉ.
    pub tam_than: u32,
}

/// Tổng hợp (tỉ lệ, 1.0 = 100 %).
#[derive(Clone, Copy, Debug, Default)]
pub struct TongVuot {
    pub so_canh: usize,
    pub bo_ngan: usize,
    pub khong_tim: usize,
    pub vuot_p50: f32,
    pub vuot_p90: f32,
    pub vuot_p99: f32,
    pub vuot_max: f32,
    pub tho_p99: f32,
    pub tho_max: f32,
    pub da_p99: f32,
    pub da_max: f32,
}

/// Thân ở dáng nghỉ + cây truy vấn (dựng MỘT lần, dùng cho mọi tư thế).
pub struct ThanNghi {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    cay: OThan,
    mat: Vec<MatTam>,
}

impl ThanNghi {
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> ThanNghi {
        let mut cay = OThan::moi(dinh, tam);
        let mut mat = Vec::new();
        dung_mat(dinh, tam, &mut mat);
        cay.khop(dinh, tam, &mat);
        ThanNghi { dinh: dinh.to_vec(), tam: tam.to_vec(), cay, mat }
    }

    /// Tam giác thân gần điểm `p` nhất (dáng nghỉ) trong bán kính `r`.
    pub fn gan_nhat(&self, p: Vec3, r: f32) -> Option<u32> {
        self.cay.gan_nhat(p, r, &self.dinh, &self.tam, &self.mat).map(|x| x.2)
    }
}

/// Giãn (tỉ số, 1 = không giãn) của da tam giác `t0` → `t1` dọc hướng 3D `d` (hướng ở dáng nghỉ). None khi tam giác
/// suy biến hoặc `d` gần vuông góc mặt tam giác (không có thành phần trong mặt).
pub fn ti_so_da(t0: [Vec3; 3], t1: [Vec3; 3], d: Vec3) -> Option<f32> {
    let (e0, e1) = (t0[1] - t0[0], t0[2] - t0[0]);
    let n = e0.cross(e1);
    let (l0, ln) = (e0.length(), n.length());
    if !(l0 > 0.0) || !(ln > 1e-12 * (l0 * l0).max(1e-30)) || !ln.is_finite() {
        return None;
    }
    let (x, y) = (e0 / l0, (n / ln).cross(e0 / l0));
    let hai_d = |u: Vec3| [u.dot(x), u.dot(y)];
    let p1 = hai_d(e1);
    let det = l0 * p1[1];
    if !(det.abs() > 0.0) {
        return None;
    }
    let s = hai_d(d);
    let (ls, ld) = ((s[0] * s[0] + s[1] * s[1]).sqrt(), d.length());
    if !(ls > 1e-3 * ld) {
        return None;
    }
    // Pose: toạ độ 2D của hai cạnh trong khung riêng của tam giác tư thế.
    let (f0, f1) = (t1[1] - t1[0], t1[2] - t1[0]);
    let fn_ = f0.cross(f1);
    let lf = f0.length();
    if !(lf > 0.0) || !(fn_.length() > 0.0) {
        return Some(0.0);
    }
    let (fx, fy) = (f0 / lf, fn_.normalize().cross(f0 / lf));
    let (q0, q1) = ([lf, 0.0], [f1.dot(fx), f1.dot(fy)]);
    // F = Q · P⁻¹, P = [[l0, p1x], [0, p1y]] (cột = cạnh).
    let pinv = [[p1[1] / det, -p1[0] / det], [0.0, l0 / det]];
    let f = [
        [q0[0] * pinv[0][0] + q1[0] * pinv[1][0], q0[0] * pinv[0][1] + q1[0] * pinv[1][1]],
        [q0[1] * pinv[0][0] + q1[1] * pinv[1][0], q0[1] * pinv[0][1] + q1[1] * pinv[1][1]],
    ];
    let fs = [f[0][0] * s[0] + f[0][1] * s[1], f[1][0] * s[0] + f[1][1] * s[1]];
    Some((fs[0] * fs[0] + fs[1] * fs[1]).sqrt() / ls)
}

/// Số đo từng cạnh (duy nhất) của áo. Trả (cạnh, số cạnh bỏ vì ngắn, số cạnh không tìm được tam giác thân).
pub fn do_canh(than: &ThanNghi, than_sau: &[Vec3], ao_nghi: &[Vec3], ao_sau: &[Vec3], tam_ao: &[[u32; 3]], ts: &ThamSoVuot)
    -> (Vec<CanhVuot>, usize, usize) {
    let mut ds: Vec<(u32, u32)> = tam_ao.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])))).collect();
    ds.sort_unstable();
    ds.dedup();
    let (mut kq, mut ngan, mut khong) = (Vec::with_capacity(ds.len()), 0, 0);
    for (a, b) in ds {
        let (pa, pb) = (ao_nghi[a as usize], ao_nghi[b as usize]);
        let l0 = pa.distance(pb);
        if !(l0 >= ts.l0_toi_thieu) || !(l0 > 0.0) {
            ngan += 1;
            continue;
        }
        let Some(ti) = than.gan_nhat((pa + pb) * 0.5, ts.ban_kinh) else {
            khong += 1;
            continue;
        };
        let tg = than.tam[ti as usize];
        let (t0, t1) = (tg.map(|i| than.dinh[i as usize]), tg.map(|i| than_sau[i as usize]));
        let da = ti_so_da(t0, t1, pb - pa).unwrap_or(1.0).max(1e-3);
        let tho = ao_sau[a as usize].distance(ao_sau[b as usize]) / l0;
        kq.push(CanhVuot { a, b, l0, gian_tho: tho - 1.0, gian_da: da - 1.0, vuot: tho / da - 1.0, tam_than: ti });
    }
    (kq, ngan, khong)
}

/// Phân vị `q` ∈ [0, 1] của dãy đã sắp tăng (hạng gần nhất).
pub fn phan_vi(da_sap: &[f32], q: f32) -> f32 {
    if da_sap.is_empty() {
        return 0.0;
    }
    da_sap[((da_sap.len() - 1) as f32 * q).round() as usize]
}

/// Gộp số đo cạnh thành p50/p90/p99/max (vượt, giãn thô, giãn da).
pub fn tong_hop(canh: &[CanhVuot], bo_ngan: usize, khong_tim: usize) -> TongVuot {
    tong_hop_loc(canh, bo_ngan, khong_tim, |_| true)
}

/// Như `tong_hop` nhưng chỉ tính cạnh thoả `giu` (ví dụ `|c| c.gian_tho > 0.0`: bỏ cạnh áo không dài hơn nghỉ).
pub fn tong_hop_loc(canh: &[CanhVuot], bo_ngan: usize, khong_tim: usize, giu: fn(&CanhVuot) -> bool) -> TongVuot {
    let sap = |f: fn(&CanhVuot) -> f32| {
        let mut v: Vec<f32> = canh.iter().filter(|c| giu(c)).map(f).filter(|x| x.is_finite()).collect();
        v.sort_by(f32::total_cmp);
        v
    };
    let (v, t, d) = (sap(|c| c.vuot), sap(|c| c.gian_tho), sap(|c| c.gian_da));
    TongVuot {
        so_canh: canh.iter().filter(|c| giu(c)).count(), bo_ngan, khong_tim,
        vuot_p50: phan_vi(&v, 0.5), vuot_p90: phan_vi(&v, 0.9), vuot_p99: phan_vi(&v, 0.99), vuot_max: phan_vi(&v, 1.0),
        tho_p99: phan_vi(&t, 0.99), tho_max: phan_vi(&t, 1.0), da_p99: phan_vi(&d, 0.99), da_max: phan_vi(&d, 1.0),
    }
}

/// Tiện: đo + gộp một lần.
pub fn do_vuot(than: &ThanNghi, than_sau: &[Vec3], ao_nghi: &[Vec3], ao_sau: &[Vec3], tam_ao: &[[u32; 3]], ts: &ThamSoVuot) -> TongVuot {
    let (c, n, k) = do_canh(than, than_sau, ao_nghi, ao_sau, tam_ao, ts);
    tong_hop(&c, n, k)
}
