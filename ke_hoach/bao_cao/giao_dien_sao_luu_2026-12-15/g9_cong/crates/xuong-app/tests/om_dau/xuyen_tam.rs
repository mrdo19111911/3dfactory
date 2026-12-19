//! "Chồng theo mắt + chiếu xuyên tâm" (f = R ∘ M'), bản THỬ ngoài mã sản phẩm. Hàm thuần, chỉ dùng `Vec3` + `TruongKc` ⇒
//! chép nguyên được vào `crates/xuong-toc/src/` (đổi `use` thành `crate::kieu::{TruongKc, Vec3}`).
//! Bước M' = T(0, Δy, 0)·M làm ở nơi gọi (dời cả tóc lẫn trường đầu mẫu, xem `Doi`). Ở đây chỉ bước R:
//! 1. `dung` (MỘT lần cho cặp đầu mẫu đã đặt / da nhân vật): lưới kinh–vĩ quanh tâm O (trục cực +y, bước `buoc_do`). Mỗi nút hướng ĥ:
//!    r_A, r_B = bán kính mặt NGOÀI CÙNG của đầu mẫu / da dọc tia O + t·ĥ (dò tia bằng trường khoảng cách, đi từ `r_xa` vào trong).
//!    δ = r_B − r_A, hợp lệ khi cả hai trúng và |δ| ≤ `kep`, và hướng không chĩa xuống thân (−ĥ.y < y_tat.1).
//!    Trơn trên mặt cầu (`tron_cau`, Gauss σ góc, trọng số sin θ) ⇒ r̄_A, tin cậy c; δ̄ = trơn σ của các tia lệch ≤ `loc` so với trơn rộng σ_thô (bỏ vành tai).
//! 2. `ap`: ĥ = (x − O)/|x − O|, tra song tuyến tính (r̄_A, δ̄, c); h = |x − O| − r̄_A; w = trơn(h: gan → xa)·trơn(−ĥ.y: y_tat)·c·min(1, r/r̄_A);
//!    x' = x + w·δ̄·ĥ (ngoài da mẫu: cộng dọc tia, giữ độ dày tóc; trong: co giãn xuyên tâm). Độ dời đúng 0 ⇒ không cộng.
//! Đầu mẫu ≡ da (cùng trường) ⇒ r_A = r_B từng bit ⇒ δ̄ = 0 ⇒ tóc trùng từng bit.
use std::f32::consts::PI;
use xuong_va_cham::kieu::{TruongKc, Vec3};

/// Tham số (m, độ).
#[derive(Clone, Copy, Debug)]
pub struct ThamSoXt {
    pub buoc_do: f32,
    pub sigma_do: f32,
    pub gan: f32,
    pub xa: f32,
    pub kep: f32,
    /// (−ĥ.y bắt đầu tắt, −ĥ.y tắt hẳn): hướng chĩa xuống cổ / thân.
    pub y_tat: (f32, f32),
    pub r_xa: f32,
    /// σ lượt bền (độ; 0 = tắt) và ngưỡng bỏ tia lệch (m).
    pub sigma_tho_do: f32,
    pub loc: f32,
}

impl Default for ThamSoXt {
    fn default() -> Self {
        ThamSoXt { buoc_do: 2.0, sigma_do: 4.0, gan: 0.040, xa: 0.080, kep: 0.025, y_tat: (0.60, 0.85), r_xa: 0.25, sigma_tho_do: 12.0, loc: 0.005 }
    }
}

/// Số đo một lượt áp (m).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoXt {
    pub so_dinh: usize,
    pub trung_vi: f32,
    pub lon_nhat: f32,
}

/// Trường dời đi một khoảng cố định: kc(p) = trường gốc tại p − dời.
pub struct Doi<'a>(pub &'a dyn TruongKc, pub Vec3);

impl TruongKc for Doi<'_> {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        self.0.kc(p - self.1)
    }
}

pub struct BangXuyenTam {
    pub tam: Vec3,
    n: usize,
    buoc: f32,
    ra: Vec<f32>,
    de: Vec<f32>,
    tin: Vec<f32>,
    ts: ThamSoXt,
    /// Số nút hợp lệ / tổng (chẩn đoán).
    pub hop_le: (usize, usize),
}

/// 1 khi x ≤ a, 0 khi x ≥ b, giữa: bậc ba trơn. NaN ⇒ 0.
fn tron(a: f32, b: f32, x: f32) -> f32 {
    if x <= a { return 1.0 }
    if !(x < b) { return 0.0 }
    let t = (x - a) / (b - a);
    1.0 - t * t * (3.0 - 2.0 * t)
}

fn huong(th: f32, ph: f32) -> Vec3 {
    Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin())
}

/// Bán kính mặt ngoài cùng dọc tia O + t·h, đi từ t = r0 vào trong theo bước = khoảng cách (không vượt mặt). None: không trúng / không hội tụ.
pub fn tia(kc: &dyn TruongKc, o: Vec3, h: Vec3, r0: f32) -> Option<f32> {
    let mut t = r0;
    for _ in 0..300 {
        let d = kc.kc(o + h * t).0.abs();
        if !d.is_finite() { return None }
        if d < 1e-4 { return Some(t) }
        t -= d;
        if t < 0.01 { return None }
    }
    None
}

/// Trung bình Gauss trên mặt cầu (σ rad, trọng số góc khối sin θ) của các nút có giá trị: (trung bình, Σ G·có / Σ G).
fn tron_cau(hg: &[Vec3], n: usize, buoc: f32, sig: f32, v: &[Option<f32>]) -> Vec<(f32, f32)> {
    let m = 2 * n;
    let (cat, k_hang) = ((3.0 * sig).cos(), (3.0 * sig / buoc).ceil() as isize);
    let dt: Vec<f32> = (0..=n).map(|i| (i as f32 * buoc).sin().max(buoc * 0.25)).collect();
    let mut ra = vec![(0.0f32, 0.0f32); v.len()];
    for i in 0..=n {
        for j in 0..m {
            let h = hg[i * m + j];
            let (mut sg, mut sv, mut sd) = (0.0f32, 0.0f32, 0.0f32);
            for k in (i as isize - k_hang).max(0)..=(i as isize + k_hang).min(n as isize) {
                let k = k as usize;
                for l in 0..m {
                    let c = h.dot(hg[k * m + l]);
                    if c < cat { continue }
                    let g = ((c - 1.0) / (sig * sig)).exp() * dt[k];
                    sg += g;
                    if let Some(d) = v[k * m + l] {
                        (sv, sd) = (sv + g, sd + g * d);
                    }
                }
            }
            ra[i * m + j] = (if sv > 0.0 { sd / sv } else { 0.0 }, if sg > 0.0 { sv / sg } else { 0.0 });
        }
    }
    ra
}

impl BangXuyenTam {
    pub fn dung(mau: &dyn TruongKc, da: &dyn TruongKc, tam: Vec3, ts: &ThamSoXt) -> BangXuyenTam {
        let n = (180.0 / ts.buoc_do).round() as usize;
        let (buoc, m) = (PI / n as f32, 2 * n);
        let nut = |i: usize, j: usize| huong(i as f32 * buoc, j as f32 * buoc);
        let so = (n + 1) * m;
        let hg: Vec<Vec3> = (0..so).map(|q| nut(q / m, q % m)).collect();
        let mut tho: Vec<Option<f32>> = vec![None; so];
        let mut ra_tho: Vec<Option<f32>> = vec![None; so];
        for i in 0..=n {
            for j in 0..m {
                let h = nut(i, j);
                if -h.y >= ts.y_tat.1 { continue }
                let ra = tia(mau, tam, h, ts.r_xa);
                ra_tho[i * m + j] = ra;
                if let (Some(a), Some(b)) = (ra, tia(da, tam, h, ts.r_xa)) {
                    if (b - a).abs() <= ts.kep { tho[i * m + j] = Some(b - a) }
                }
            }
        }
        let hop_le = (tho.iter().filter(|x| x.is_some()).count(), so);
        let tron_ = |v: &[Option<f32>], sig: f32| tron_cau(&hg, n, buoc, sig.to_radians(), v);
        let ra: Vec<f32> = tron_(&ra_tho, ts.sigma_do).iter().map(|x| x.0).collect();
        let (de_tho, tin): (Vec<f32>, Vec<f32>) = tron_(&tho, ts.sigma_do).into_iter().unzip();
        // Lượt bền: bỏ tia lệch xa trung bình rộng (vành tai, mũi: hai đầu không có chỗ tương ứng) rồi làm trơn lại.
        let de = if ts.sigma_tho_do > 0.0 {
            let rong = tron_(&tho, ts.sigma_tho_do);
            let trong: Vec<Option<f32>> = tho.iter().zip(&rong).map(|(d, r)| d.filter(|d| (d - r.0).abs() <= ts.loc)).collect();
            tron_(&trong, ts.sigma_do).iter().map(|x| x.0).collect()
        } else { de_tho };
        BangXuyenTam { tam, n, buoc, ra, de, tin, ts: *ts, hop_le }
    }

    /// (r̄_A, δ̄, c) theo hướng đơn vị `h`, song tuyến tính trên lưới kinh–vĩ.
    pub fn tra(&self, h: Vec3) -> (f32, f32, f32) {
        let m = 2 * self.n;
        let fi = (h.y.clamp(-1.0, 1.0).acos() / self.buoc).clamp(0.0, self.n as f32);
        let i0 = (fi.floor() as usize).min(self.n - 1);
        let ti = fi - i0 as f32;
        let fj = h.z.atan2(h.x).rem_euclid(2.0 * PI) / self.buoc;
        let j0 = (fj.floor() as usize) % m;
        let tj = fj - fj.floor();
        let j1 = (j0 + 1) % m;
        let lay = |v: &[f32]| {
            let a = v[i0 * m + j0] * (1.0 - tj) + v[i0 * m + j1] * tj;
            let b = v[(i0 + 1) * m + j0] * (1.0 - tj) + v[(i0 + 1) * m + j1] * tj;
            a * (1.0 - ti) + b * ti
        };
        (lay(&self.ra), lay(&self.de), lay(&self.tin))
    }

    /// Độ dời dọc tia (m, có dấu) cho điểm `p`; 0 khi ngoài vùng.
    pub fn doi(&self, p: Vec3) -> (f32, Vec3) {
        let v = p - self.tam;
        let r = v.length();
        if !(r > 1e-6) { return (0.0, Vec3::ZERO) }
        let h = v / r;
        let g = tron(self.ts.y_tat.0, self.ts.y_tat.1, -h.y);
        if !(g > 0.0) { return (0.0, h) }
        let (ra, de, c) = self.tra(h);
        // trong da mẫu (h < 0): co giãn xuyên tâm u = δ·r/r̄_A (liên tục ở h = 0, về 0 ở tâm ⇒ Lip không nổ gần O)
        let trong = if r < ra { r / ra } else { 1.0 };
        (tron(self.ts.gan, self.ts.xa, r - ra) * g * c * de * trong, h)
    }

    /// Áp lên mọi đỉnh (tất định, theo thứ tự). Không đổi số đỉnh.
    pub fn ap(&self, dinh: &mut [Vec3]) -> DoXt {
        let mut doi = Vec::new();
        for p in dinh.iter_mut() {
            let (dv, h) = self.doi(*p);
            if dv == 0.0 || !dv.is_finite() { continue }
            *p += h * dv;
            doi.push(dv.abs());
        }
        doi.sort_by(f32::total_cmp);
        DoXt { so_dinh: doi.len(), trung_vi: doi.get(doi.len() / 2).copied().unwrap_or(0.0), lon_nhat: doi.last().copied().unwrap_or(0.0) }
    }
}
