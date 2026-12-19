//! Nguồn hình sửa "kẽ" (DA-5.2, đợt 14) — da KẼ giữa một chuỗi ngón LỆCH (gốc tách xa, khớp gốc nhiều bậc: ngón cái)
//! và bàn/chuỗi kề, khi chuỗi lệch quay so với bàn/chuỗi kề.
//!
//! Chẩn đoán (`tests/ke_cd.rs`, nắm tay, nền mặc định + `GOC_GON`): đỉnh lồi nhất của ô gốc trỏ (12,7 mm, r0 21,7 mm) là
//! da kẽ cái–trỏ (bàn ≈ 0,31–0,45, xương sửa đốt 2 cái ≈ 0,45–0,54): LBS trộn phép quay của bàn và của ngón cái dạng 39°
//! (tâm quay ở xa, gần cổ tay) nên da kẽ sát gốc trỏ bị ngón cái kéo xa gốc trỏ.
//!
//! Luật (chung, theo cấu trúc — `vung.rs`): da kẽ (có trọng số trên chuỗi lệch VÀ ngoài nó) gần gốc chuỗi kề TRƯỢT trên
//! mặt cầu quanh tâm khớp gốc chuỗi kề: nếu xa tâm hơn lúc nghỉ (r1 > r0) thì kéo về bán kính r0 dọc tia từ tâm, với độ
//! mạnh λ·f (f liên tục theo r0 và trọng số, `vung.rs`). Kích theo TƯ THẾ TƯƠNG ĐỐI: λ = smoothstep((θ − `GOC_TAT`) /
//! (`goc_day` − `GOC_TAT`)), θ = góc lớn nhất giữa phần quay của đốt 1 chuỗi lệch với bàn và với đốt 1 chuỗi kề. Lúc nghỉ
//! và ở tư thế không quay ngón (θ < `GOC_TAT`) ⇒ không đụng `ra` (trùng từng bit); r1 ≤ r0 ⇒ không dời (không đẩy ra).
//!
//! Đã thử, bỏ (số ở `SO_SANH_HINH_SUA.md` mục 9): Laplace giữ chi tiết có giữ biên (lồi trỏ 12,7 → 17,2 mm), kéo theo vị
//! trí của BÀN cứng thay vì dọc tia (lật, lồi cái tệ hơn tia).
//!
//! Cờ: `CauHinhKe`; bọc bằng `boc(trong, None, nv)` = trả nguyên `trong` (TẮT, mặc định). Không crate nào khác gọi.

pub mod vung;

use crate::kieu::{GanDa, Mat4, NhanVat, Vec3};
use glam::{DMat3, DQuat};

/// Góc tương đối (rad) dưới đó λ = 0 đúng (sai số làm tròn của tư thế không quay ngón không làm đổi bit nào).
pub const GOC_TAT: f64 = 1e-3;

/// Tham số nguồn kẽ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhKe {
    /// Trọng số (trên chuỗi lệch / ngoài nó) mà từ đó đỉnh trượt đủ; dưới đó giảm tuyến tính về 0.
    pub tau: f32,
    /// Ngưỡng lệch đốt 1 (rad) của chuỗi lệch (như `xuong_phu` dùng cho ngón cái).
    pub goc_lech: f64,
    /// Góc tương đối (rad) mà hình sửa đạt đủ.
    pub goc_day: f64,
    /// Dốc tắt dần theo r0 / dài đốt 1 chuỗi kề: đủ ở ≤ [0], 0 ở ≥ [1].
    pub truot: [f64; 2],
    /// Giữ da quanh khớp thứ hai của chuỗi lệch: hệ số 0 ở khoảng cách ≤ [0], đủ ở ≥ [1] (cùng đơn vị). [1] ≤ 0 ⇒ không giữ.
    pub giu_hai: [f64; 2],
}

impl Default for CauHinhKe {
    fn default() -> Self {
        CauHinhKe { tau: 0.1, goc_lech: 0.3, goc_day: 0.35, truot: [0.6, 1.0], giu_hai: [0.0, 0.0] }
    }
}

/// Bộ gắn da = `trong` (LBS) + hình sửa kẽ.
pub struct GanKe {
    pub trong: Box<dyn GanDa>,
    pub ch: CauHinhKe,
    pub vung: vung::Vung,
    /// Đầu xương lúc nghỉ.
    dau: Vec<Vec3>,
}

/// Phần quay của ma trận da (Gram–Schmidt cột; ma trận da khung cứng đã là phép quay — chỉ khử sai số).
fn quay(m: &Mat4) -> DQuat {
    let a = DMat3::from_mat4(m.as_dmat4());
    let x = a.x_axis.normalize_or_zero();
    let y = (a.y_axis - x * x.dot(a.y_axis)).normalize_or_zero();
    if x == glam::DVec3::ZERO || y == glam::DVec3::ZERO {
        return DQuat::IDENTITY;
    }
    DQuat::from_mat3(&DMat3::from_cols(x, y, x.cross(y))).normalize()
}

impl GanKe {
    /// Bọc `trong` cho `nv` (chuẩn bị luôn cả `trong`).
    pub fn moi(trong: Box<dyn GanDa>, ch: CauHinhKe, nv: &NhanVat) -> GanKe {
        let mut g = GanKe { trong, ch, vung: vung::Vung::default(), dau: Vec::new() };
        g.chuan_bi(nv);
        g
    }

    /// λ mỗi chuỗi lệch ở tư thế có ma trận da `m`.
    pub fn kich(&self, m: &[Mat4]) -> Vec<f32> {
        self.vung.chuoi.iter().map(|&[c, b, k]| {
            if c.max(b).max(k) as usize >= m.len() {
                return 0.0;
            }
            let qc = quay(&m[c as usize]);
            let th = qc.angle_between(quay(&m[b as usize])).max(qc.angle_between(quay(&m[k as usize])));
            let s = ((th - GOC_TAT) / (self.ch.goc_day - GOC_TAT).max(1e-9)).clamp(0.0, 1.0);
            (s * s * (3.0 - 2.0 * s)) as f32
        }).collect()
    }

    /// Cộng hình sửa vào `ra` (đã là LBS của lưới nghỉ).
    pub fn sua(&self, m: &[Mat4], ra: &mut [Vec3]) {
        let lam = self.kich(m);
        if lam.iter().all(|&l| l <= 0.0) {
            return;
        }
        for &(v, ci, r0, f) in &self.vung.truot {
            let k = self.vung.chuoi[ci as usize][2] as usize;
            let (v, l) = (v as usize, lam[ci as usize] * f);
            if l <= 0.0 || v >= ra.len() {
                continue;
            }
            let c1 = m[k].transform_point3(self.dau[k]);
            let (p, r1) = (ra[v], ra[v].distance(c1));
            if r1 > r0 {
                ra[v] = p + (c1 + (p - c1) * (r0 / r1) - p) * l;
            }
        }
    }
}

impl GanDa for GanKe {
    fn chuan_bi(&mut self, nv: &NhanVat) {
        self.trong.chuan_bi(nv);
        self.vung = vung::Vung::dung(nv, &self.ch);
        self.dau = (0..nv.khung.so_xuong()).map(|i| nv.khung.dau(i)).collect();
    }

    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        self.trong.gan(ma_tran_da, dinh_nghi, ra);
        self.sua(ma_tran_da, ra);
    }
}

/// Bọc bộ gắn `trong` bằng nguồn kẽ khi `ch` = `Some` (chuẩn bị cho `nv`); `None` (TẮT) ⇒ trả nguyên `trong`.
pub fn boc(trong: Box<dyn GanDa>, ch: Option<CauHinhKe>, nv: &NhanVat) -> Box<dyn GanDa> {
    match ch {
        Some(c) => Box::new(GanKe::moi(trong, c, nv)),
        None => trong,
    }
}
