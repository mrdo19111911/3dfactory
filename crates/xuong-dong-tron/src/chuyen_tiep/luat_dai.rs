//! Luật độ dài chuyển tiếp tối thiểu (tách từ `chuyen_tiep`): hằng số + gia tốc đỉnh + thời gian cần.

use super::quan_tinh::{dung_quan_tinh, log_q, DoLech, Mau};
use super::ChuanBi;
use crate::noi_suy::thoi_luong;

/// Hệ số c, k_v và trần (giây) của luật dai tối thiểu (xem `dai_toi_thieu`). 4 (hệ số x₀) = đỉnh bang-bang; c, k_v
/// KHỚP THỰC NGHIỆM trên golden đi P1/P2/P3 + nghỉ (30 fps): k_v = 1 (k_v = 2 nâng đi→đi); c chỉ hợp trong khoảng
/// hẹp (0,331; 0,349) — đi P1→P2 ≤ 0,1 s cần c ≥ 0,331, đi P1→nghỉ ≥ 0,2 s cần c ≤ 0,349 — lấy giữa 0,34.
pub const HE_SO_DAI: f64 = 0.34;
pub const HE_SO_VAN_TOC: f64 = 1.0;
pub const TRAN_DAI: f64 = 1.0;
/// Đoạn chi chuẩn (m): gia tốc góc → thang gia tốc khớp cho kênh tịnh tiến (dời cả cây con; hông riêng chỉ ~3 m/s²).
pub const DOAN_CHUAN: f64 = 0.4;

/// Bước sai phân (giây) CỐ ĐỊNH của `dai_toi_thieu`: luật theo giây, không theo fps dựng (clip `doi_fps` gãy khúc không phồng A).
pub const BUOC_DO: f64 = 1.0 / 30.0;

/// Gia tốc đỉnh của clip lấy mẫu mỗi `BUOC_DO` giây: (góc cục bộ rad/s², tịnh tiến m/s²); lặp → qua mối.
fn gia_toc_dinh(m: &Mau) -> (f64, f64) {
    let (h, n) = (BUOC_DO, (thoi_luong(m.cd) / BUOC_DO).round() as isize);
    let (dau, cuoi) = if m.cd.lap { (0, n) } else { (1, n) };
    let mut g = (0.0f64, 0.0f64);
    for k in dau..cuoi {
        let v = [-1, 0, 1].map(|d| m.vt((k + d) as f64 * h));
        for x in 0..m.cd.so_xuong {
            let (q, t) = (v.map(|v| m.q(&v, x)), v.map(|v| m.t(&v, x)));
            g.0 = g.0.max((log_q(q[2] * q[1].inverse()) - log_q(q[1] * q[0].inverse())).length() / (h * h));
            g.1 = g.1.max((t[2] - t[1] * 2.0 + t[0]).length() / (h * h));
        }
    }
    g
}

/// T nhỏ nhất để đỉnh gia tốc độ lệch dự kiến 4|x₀|/T² + k_v|v₀|/T ≤ c·A: T = (k_v·v + √(k_v²v² + 16·cA·x)) / (2cA).
fn thoi_gian_can(d: &DoLech, a_max: f64) -> f64 {
    let (x, v) = (d.x0.length(), d.v0.length());
    if x + v <= 1e-9 {
        return 0.0;
    }
    if !(a_max > 1e-9) {
        return TRAN_DAI;
    }
    let ca = HE_SO_DAI * a_max;
    (HE_SO_VAN_TOC * v + (HE_SO_VAN_TOC * HE_SO_VAN_TOC * v * v + 16.0 * ca * x).sqrt()) / (2.0 * ca)
}

pub(super) fn dai_toi_thieu_cb(c: &ChuanBi) -> f64 {
    let qt = dung_quan_tinh(&c.ma, &c.mb, c.tai, BUOC_DO, c.nb_b, c.dich_goc, &[]);
    let (ga, gb) = (gia_toc_dinh(&c.ma), gia_toc_dinh(&c.mb));
    let ar = ga.0.max(gb.0);
    let at = ga.1.max(gb.1).max(ar * DOAN_CHUAN);
    let xoay = qt.xoay.iter().map(|d| thoi_gian_can(d, ar));
    xoay.chain(qt.tinh_tien.iter().map(|d| thoi_gian_can(d, at))).fold(0.0, f64::max).min(TRAN_DAI)
}
