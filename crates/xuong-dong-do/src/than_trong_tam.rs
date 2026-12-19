//! Hai thước đo cho cổng DONG-8.1 (CHỈ ĐO + IN, chưa chấm PASS/FAIL, chưa có ngưỡng được duyệt):
//! (a) giật thân: tốc độ xoay thế giới của Hips/Spine/Chest/UpperChest/Neck/Head theo °/khung và °/giây, và
//!     "giật" = đỉnh |v[f+1] − v[f]| giữa hai bước liền kề (°/khung, °/s²);
//! (b) trọng tâm (mô hình de Leva sẵn có, `trong_tam`) chiếu xuống sàn (x, z) so với BAO LỒI các điểm tì
//!     (gót/đế/đầu ngón) của chân đang chạm đất (khai trong `ra.cham`, như thước trượt): khoảng cách ra ngoài (mm), số khung
//!     ngoài. Chi tiết, định nghĩa chạm, xử lý NaN: `ngoai_de.rs`.
//! HẠN CHẾ ĐÃ BIẾT: thước trục trước–sau (z) không thấy lệch theo bề ngang (x) — đúng quyết định của điều phối cho
//! dung_nghi/tho/ngoi; số 2D (`vuot_max_mm`) thì thấy.
//! Khung mông đã tì ghế (`bo_qua`: trong đoạn khai cham_ghe → roi_ghe VÀ đáy chậu ở mặt ghế ± 5 mm — xem `ghe.rs`) và khung bay
//! (không điểm nào chạm) không chấm.

use crate::kieu::{BoKhung, ChuyenDong, DongTacRa, TenVrm, M4};
use glam::{DMat3, DQuat};
pub use crate::ngoai_de::{trong_tam_ngoai_de, trong_tam_ngoai_de_co_de, DeChan};
use xuong_dong::xoay_tg::the_gioi_d;

/// (Chỉ còn cho các example cũ; thước (b) KHÔNG dùng nữa — xem `ngoai_de.rs`: chạm = khai trong `ra.cham` + dung sai chìm.)
pub const CHAM_SAN_MM: f64 = 10.0;

/// Các xương thân được đo xoay.
pub const XUONG_THAN: [TenVrm; 6] = [TenVrm::Hips, TenVrm::Spine, TenVrm::Chest, TenVrm::UpperChest, TenVrm::Neck, TenVrm::Head];

/// Thống kê xoay của một xương.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThongKeXoay {
    /// Góc xoay lớn nhất giữa hai khung liên tiếp (°/khung) và khung bắt đầu bước đó.
    pub toc_do_khung: f64,
    pub khung_toc_do: usize,
    /// Cùng số đó đổi sang °/giây (= °/khung · fps; độc lập fps khi so giữa clip).
    pub toc_do_giay: f64,
    /// Trung vị tốc độ (°/khung) — nền của clip.
    pub trung_vi_khung: f64,
    /// Giật: max |v[f+1] − v[f]| (°/khung giữa hai bước liền kề) và khung bước đầu.
    pub giat_khung: f64,
    pub khung_giat: usize,
    /// Giật đổi sang °/s² (= °/khung · fps²).
    pub giat_giay2: f64,
}

/// Kết quả thước (a): (xương, thống kê), chỉ các xương có mặt.
pub type XoayThan = Vec<(TenVrm, ThongKeXoay)>;

/// Kết quả thước (b).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NgoaiDe {
    /// Số khung được chấm (có điểm chạm, không bị bỏ qua).
    pub so_khung_xet: usize,
    /// Số khung trọng tâm ngoài bao lồi 2D.
    pub so_khung_ngoai: usize,
    /// Khoảng ra ngoài lớn nhất (mm) và khung đó.
    pub vuot_max_mm: f64,
    pub khung_vuot: usize,
    /// Thước phụ giống người kiểm (chỉ trục dọc thân z, đoạn [điểm tì sau nhất, trước nhất]; bỏ bề ngang bàn chân,
    /// vì bao lồi của 3 điểm tì mỗi chân gần như một đoạn thẳng, hẹp hơn bàn chân thật): số khung ngoài và vượt max (mm).
    pub so_khung_ngoai_z: usize,
    pub vuot_z_max_mm: f64,
    /// Số khung bay (không điểm nào chạm đất) — không chấm.
    pub so_khung_bay: usize,
    /// Số khung bỏ qua do tì ghế.
    pub so_khung_bo_qua: usize,
}

/// Giật thân quy về 30 fps (°/khung@30): giật là đại lượng bậc hai theo thời gian ⇒ °/s² × (1/30)² = °/s² / 900.
/// Max trên mọi xương thân; không xương nào → 0; có xương NaN → NaN (clip hỏng không PASS).
pub fn giat_than_quy_30(x: &XoayThan) -> f64 {
    x.iter().map(|(_, s)| s.giat_giay2 / (FPS_QUY * FPS_QUY)).fold(0.0, |a, b| if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) })
}

/// fps chuẩn để quy đổi giật.
pub const FPS_QUY: f64 = 30.0;

/// Góc (độ) giữa hai hướng (quaternion đơn vị), ổn định số với góc nhỏ.
pub fn goc_giua_do(a: DQuat, b: DQuat) -> f64 {
    let d = a.conjugate() * b;
    2.0 * d.xyz().length().atan2(d.w.abs()).to_degrees()
}

/// LÕI (a): thống kê từ dãy hướng thế giới `q` (mỗi khung một hướng), `lap` = nối vòng khung cuối → đầu.
pub fn thong_ke_xoay(q: &[DQuat], fps: f64, lap: bool) -> ThongKeXoay {
    let n = q.len();
    let so_buoc = if lap { n } else { n.saturating_sub(1) };
    if so_buoc == 0 {
        return ThongKeXoay::default();
    }
    let v: Vec<f64> = (0..so_buoc).map(|f| goc_giua_do(q[f], q[(f + 1) % n])).collect();
    let (mut tk, mut kg) = ((0.0, 0), (0.0, 0));
    for (f, &x) in v.iter().enumerate() {
        if x > tk.0 {
            tk = (x, f);
        }
        let nx = if f + 1 < so_buoc { v[f + 1] } else if lap { v[0] } else { continue };
        if (nx - x).abs() > kg.0 {
            kg = ((nx - x).abs(), f);
        }
    }
    let mut s = v.clone();
    s.sort_by(|a, b| a.total_cmp(b));
    // Clip hỏng (NaN) không được đọc thành "trơn": giật = NaN để cổng không PASS.
    if v.iter().any(|x| x.is_nan()) {
        kg.0 = f64::NAN;
    }
    ThongKeXoay {
        toc_do_khung: tk.0,
        khung_toc_do: tk.1,
        toc_do_giay: tk.0 * fps,
        trung_vi_khung: s[s.len() / 2],
        giat_khung: kg.0,
        khung_giat: kg.1,
        giat_giay2: kg.0 * fps * fps,
    }
}

fn huong(w: &M4) -> DQuat {
    DQuat::from_mat3(&DMat3::from_mat4(*w)).normalize()
}

/// Thước (a) trên FK đã tính `tg[f]`; `den` = chỉ xét các bước f → f+1 với f < den (None = cả clip).
pub fn xoay_than(k: &BoKhung, cd: &ChuyenDong, tg: &[Vec<M4>], den: Option<usize>) -> XoayThan {
    let n = den.map_or(cd.so_khung, |d| (d + 1).min(cd.so_khung));
    XUONG_THAN
        .iter()
        .filter_map(|&t| {
            let i = k.vrm_xuong(t)?;
            let q: Vec<DQuat> = (0..n).map(|f| huong(&tg[f][i])).collect();
            Some((t, thong_ke_xoay(&q, cd.fps as f64, cd.lap && den.is_none())))
        })
        .collect()
}

fn cheo(o: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// Bao lồi 2D (monotone chain), ngược chiều kim đồng hồ; 1–2 điểm trả nguyên (đã khử trùng).
pub fn bao_loi(pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut p = pts.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let mut h: Vec<[f64; 2]> = Vec::with_capacity(2 * p.len());
    for pass in 0..2 {
        let bat_dau = h.len();
        let it: Box<dyn Iterator<Item = &[f64; 2]>> = if pass == 0 { Box::new(p.iter()) } else { Box::new(p.iter().rev().skip(1)) };
        for &x in it {
            while h.len() >= (if pass == 0 { 2 } else { bat_dau + 1 }) && cheo(h[h.len() - 2], h[h.len() - 1], x) <= 0.0 {
                h.pop();
            }
            h.push(x);
        }
    }
    h.pop();
    h
}

fn khoang_cach_doan(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (d, ap) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 0.0 { ((ap[0] * d[0] + ap[1] * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    ((ap[0] - t * d[0]).powi(2) + (ap[1] - t * d[1]).powi(2)).sqrt()
}

/// LÕI (b): khoảng cách (cùng đơn vị với đầu vào) từ `p` ra NGOÀI bao lồi của `pts`; trong/trên biên = 0; rỗng = +∞.
pub fn ngoai_bao_loi(pts: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let h = bao_loi(pts);
    match h.len() {
        0 => f64::INFINITY,
        1 | 2 => khoang_cach_doan(p, h[0], h[h.len() - 1]),
        n => {
            if (0..n).all(|i| cheo(h[i], h[(i + 1) % n], p) >= 0.0) {
                0.0
            } else {
                (0..n).map(|i| khoang_cach_doan(p, h[i], h[(i + 1) % n])).fold(f64::INFINITY, f64::min)
            }
        }
    }
}


pub use crate::ghe::bo_qua_ghe;

/// Cả hai thước từ một clip (FK f64 `the_gioi_d` tính một lần). `den`: chỉ xét khung ≤ den (None = cả clip) cho cả hai thước.
pub fn do_than_trong_tam(k: &BoKhung, ra: &DongTacRa, den: Option<usize>) -> (XoayThan, NgoaiDe) {
    do_than_trong_tam_co_de(k, ra, den, None)
}

/// Như `do_than_trong_tam`, có thêm đế thật tuỳ chọn (None = trùng bit hành vi cũ).
pub fn do_than_trong_tam_co_de(k: &BoKhung, ra: &DongTacRa, den: Option<usize>, de: Option<&DeChan>) -> (XoayThan, NgoaiDe) {
    let tg: Vec<Vec<M4>> = (0..ra.cd.so_khung).map(|f| the_gioi_d(k, &ra.cd, f)).collect();
    let mut bo = crate::ghe::bo_qua_ghe_tg(k, ra, &tg);
    if let Some(d) = den {
        bo.push((d + 1, usize::MAX));
    }
    (xoay_than(k, &ra.cd, &tg, den), trong_tam_ngoai_de_co_de(k, ra, &tg, &bo, de))
}
