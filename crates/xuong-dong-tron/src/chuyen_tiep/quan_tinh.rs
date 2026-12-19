//! Quán tính (inertialization) cho chuyển tiếp: độ lệch tắt dần, mẫu clip, bảng quán tính, đường cong trộn (tách từ `chuyen_tiep`).

use crate::kieu::{ChuyenDong, Q, V3};
use crate::tron::{hinh_tai, tinh_tien_tai, vi_tri, xoay_tai, ViTri};

/// Độ lệch quán tính (véc-tơ) tắt dần trong T: x(τ) = x₀·(1 − w(σ)) + v₀·T·g(σ), σ = τ/T, w = `duong_cong`,
/// g(σ) = σ(1 − σ)² (g(0) = 0, g'(0) = 1, g(1) = g'(1) = 0). Khớp vị trí + vận tốc tại mối (C¹), về 0 cùng vận tốc 0.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DoLech {
    pub(super) x0: V3,
    pub(super) v0: V3,
}

impl DoLech {
    pub(super) fn tai(&self, tau: f64, t: f64) -> V3 {
        let s = (tau / t).clamp(0.0, 1.0);
        self.x0 * (1.0 - duong_cong(s, 0.5)) + self.v0 * (t * s * (1.0 - s) * (1.0 - s))
    }
}

/// Mẫu một clip ở giây `giay` (fps của clip), có dịch chu kỳ.
pub(super) struct Mau<'a> {
    pub(super) cd: &'a ChuyenDong,
    pub(super) dich: Vec<V3>,
}

impl Mau<'_> {
    pub(super) fn vt(&self, giay: f64) -> ViTri {
        vi_tri(self.cd, giay * self.cd.fps as f64)
    }
    pub(super) fn q(&self, v: &ViTri, b: usize) -> Q {
        xoay_tai(self.cd, v, b)
    }
    pub(super) fn t(&self, v: &ViTri, b: usize) -> V3 {
        tinh_tien_tai(self.cd, v, b, self.dich[b])
    }
}

/// Véc-tơ quay (log) của q, chọn bán cầu w ≥ 0.
pub(super) fn log_q(q: Q) -> V3 {
    let q = if q.w < 0.0 { -q } else { q };
    q.to_scaled_axis()
}

/// Bảng đa thức quán tính: mỗi xương (xoay, tịnh tiến) + mỗi kênh nút gạt (thành phần x).
pub(super) struct QuanTinh {
    pub(super) xoay: Vec<DoLech>,
    pub(super) tinh_tien: Vec<DoLech>,
    pub(super) hinh: Vec<DoLech>,
}

/// Dựng bảng quán tính lúc chuyển (giây `tai` của a, giây 0 của b). Vận tốc: a sai phân trung tâm, b sai phân tiến
/// bậc 2, bước dt = 1/fps ra. Xoay: x₀ = log(a·b⁻¹), v₀ = ω_a − (a·b⁻¹)·ω_b (véc-tơ quay nhân trái).
pub(super) fn dung_quan_tinh(a: &Mau, b: &Mau, tai: f64, dt: f64, nb_b: usize, dich_goc: V3, kenh: &[Vec<Option<usize>>]) -> QuanTinh {
    let va: [ViTri; 3] = [a.vt(tai - dt), a.vt(tai), a.vt(tai + dt)];
    let vb: [ViTri; 3] = [b.vt(0.0), b.vt(dt), b.vt(2.0 * dt)];
    let van_toc = |xa: [V3; 3], xb: [V3; 3]| (xa[2] - xa[0]) / (2.0 * dt) - (xb[1] * 4.0 - xb[2] - xb[0] * 3.0) / (2.0 * dt);
    let (mut xoay, mut tinh_tien) = (Vec::with_capacity(nb_b), Vec::with_capacity(nb_b));
    for x in 0..nb_b {
        let qa = va.map(|v| a.q(&v, x));
        let qb = vb.map(|v| b.q(&v, x));
        let lech = qa[1] * qb[0].inverse();
        let ra = [log_q(qa[0] * qa[1].inverse()), V3::ZERO, log_q(qa[2] * qa[1].inverse())];
        let rb = [V3::ZERO, log_q(qb[1] * qb[0].inverse()), log_q(qb[2] * qb[0].inverse())];
        let wa = van_toc(ra, [V3::ZERO; 3]);
        let wb = van_toc([V3::ZERO; 3], rb);
        xoay.push(DoLech { x0: log_q(lech), v0: wa + lech * wb });
        let d = if x == 0 { dich_goc } else { V3::ZERO };
        let (ta, tb) = (va.map(|v| a.t(&v, x)), vb.map(|v| b.t(&v, x) + d));
        tinh_tien.push(DoLech { x0: ta[1] - tb[0], v0: van_toc(ta, tb) });
    }
    let hinh = kenh
        .iter()
        .map(|k| {
            let ha = k[0].map_or([0.0; 3], |c| va.map(|v| hinh_tai(&a.cd.hinh[c].1, &v)));
            let hb = k[1].map_or([0.0; 3], |c| vb.map(|v| hinh_tai(&b.cd.hinh[c].1, &v)));
            DoLech { x0: V3::X * (ha[1] - hb[0]), v0: van_toc(ha.map(|h| V3::X * h), hb.map(|h| V3::X * h)) }
        })
        .collect();
    QuanTinh { xoay, tinh_tien, hinh }
}

/// Đường cong 0 → 1 dạng gia tốc hình thang: tăng tốc đều trên [0, r], vận tốc đều, giảm tốc đều trên [1 − r, 1];
/// vận tốc đỉnh 1/(1 − r), |w''| = 1/(r(1 − r)). r = ½ là bang-bang (|w''| = 4, nhỏ nhất có thể; smootherstep 5,77).
/// Vận tốc liên tục, gia tốc nhảy bậc (không gai).
pub(super) fn duong_cong(s: f64, r: f64) -> f64 {
    let s = s.clamp(0.0, 1.0);
    let v = 1.0 / (1.0 - r);
    if s <= r {
        0.5 * v / r * s * s
    } else if s <= 1.0 - r {
        0.5 * v * r + v * (s - r)
    } else {
        1.0 - 0.5 * v / r * (1.0 - s) * (1.0 - s)
    }
}
