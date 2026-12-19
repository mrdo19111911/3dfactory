//! Bước "ôm theo đầu" (G-8), bản THỬ ngoài mã sản phẩm. Hàm thuần, chỉ dùng `Vec3` + `TruongKc` ⇒ chép nguyên được vào
//! `crates/xuong-toc/src/can_dau_mau.rs` (đổi `use` thành `crate::kieu::{TruongKc, Vec3}`).
//! 1. `truong_lech` (MỘT lần cho mỗi thân + ma trận): tại mỗi đỉnh da nhân vật v gần đầu mẫu, s_v = kc có dấu từ v tới ĐẦU MẪU (đã về
//!    hệ nhân vật) = da đầu mẫu nằm trong (s < 0) / ngoài (s > 0) da nhân vật bao nhiêu tại đó; tin cậy k_v = trơn(|s_v|: khop_gan → khop_xa)
//!    (|s| lớn = hai đầu không có chỗ tương ứng: cổ dưới mép cắt của đầu mẫu — `KcHop` vá lỗ thành nắp, vai, ngực).
//! 2. `nan_theo_dau`: mỗi đỉnh tóc p (ĐÃ áp ma trận): (d_d, n_d) tới da, q = p − d_d·n_d; s̄(q) = trung bình Gauss (σ) của s_v quanh q
//!    trọng số k_v, tin cậy c(q) = Σ G·k / Σ G. p' = p + w·kẹp(s̄, ±kep)·n_d, w = trơn(d_d: gan → xa)·c ⇒ p' cách da ≈ độ cao tác giả vẽ.
//! Vì sao làm trơn s trên da (đo trên 67 kiểu, `_log/dot_1812h/om_dau/`): lấy d_m(p) − d_d(p) từng đỉnh (cách A) hay s tại đúng q (cách B)
//! thì quanh TAI q nhảy giữa vành tai (s ≈ +9…16 mm: tai hai đầu khác nhau) và da đầu bên cạnh (s ≈ 0) ⇒ đỉnh kề nhau dời chênh 10 mm ⇒
//! tam giác lật 3249 → 5863 (A) / 6718 (B). Lệch hình đầu thật là trường trơn (bước 0: vài mm trên vài cm) nên lọc bỏ chi tiết < σ.
//! Đầu mẫu ≡ da ⇒ mọi s_v = 0 ⇒ |s̄| < 1 µm ⇒ không đỉnh nào bị đụng (trùng từng bit). d_d ≥ xa: không dời (đuôi tóc dài).
use std::collections::HashMap;
use xuong_va_cham::kieu::{TruongKc, Vec3};

/// Tham số (m).
#[derive(Clone, Copy, Debug)]
pub struct ThamSoNan {
    pub gan: f32,
    pub xa: f32,
    pub kep: f32,
    pub khop_gan: f32,
    pub khop_xa: f32,
    pub sigma: f32,
}

impl Default for ThamSoNan {
    fn default() -> Self {
        ThamSoNan { gan: 0.030, xa: 0.080, kep: 0.025, khop_gan: 0.004, khop_xa: 0.008, sigma: 0.020 }
    }
}

/// Số đo của một lượt nắn (m).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoNan {
    pub so_dinh: usize,
    pub trung_vi: f32,
    pub lon_nhat: f32,
    pub so_kep: usize,
}

/// Mẫu lệch trên da: (vị trí, s, k) + lưới băm ô cạnh = bán kính cắt 2,5σ.
pub struct TruongLech {
    o: f32,
    sigma: f32,
    mau: Vec<(Vec3, f32, f32)>,
    luoi: HashMap<[i32; 3], Vec<u32>>,
}

/// 1 khi x ≤ a, 0 khi x ≥ b, giữa: bậc ba trơn. NaN ⇒ 0.
fn tron(a: f32, b: f32, x: f32) -> f32 {
    if x <= a {
        return 1.0;
    }
    if !(x < b) {
        return 0.0;
    }
    let t = (x - a) / (b - a);
    1.0 - t * t * (3.0 - 2.0 * t)
}

fn o(p: Vec3, c: f32) -> [i32; 3] {
    [(p.x / c).floor() as i32, (p.y / c).floor() as i32, (p.z / c).floor() as i32]
}

/// Lấy mẫu s trên các đỉnh da `da_dinh` nằm trong hộp đầu mẫu `hop_mau` nới 2·khop_xa (ngoài đó k = 0 chắc chắn).
pub fn truong_lech(dau_mau: &dyn TruongKc, hop_mau: (Vec3, Vec3), da_dinh: &[Vec3], ts: &ThamSoNan) -> TruongLech {
    let (lo, hi) = (hop_mau.0 - Vec3::splat(2.0 * ts.khop_xa), hop_mau.1 + Vec3::splat(2.0 * ts.khop_xa));
    let c = 2.5 * ts.sigma;
    let mut tl = TruongLech { o: c, sigma: ts.sigma, mau: Vec::new(), luoi: HashMap::new() };
    for &v in da_dinh.iter().filter(|v| v.cmpge(lo).all() && v.cmple(hi).all()) {
        let s = dau_mau.kc(v).0;
        if !s.is_finite() || s.abs() >= 2.0 * ts.khop_xa {
            continue;
        }
        tl.luoi.entry(o(v, c)).or_default().push(tl.mau.len() as u32);
        tl.mau.push((v, s, tron(ts.khop_gan, ts.khop_xa, s.abs())));
    }
    tl
}

impl TruongLech {
    /// (s̄, c) tại điểm da q; không mẫu nào trong 2,5σ ⇒ (0, 0).
    pub fn tai(&self, q: Vec3) -> (f32, f32) {
        let [x, y, z] = o(q, self.o);
        let (mut so, mut mk, mut m) = (0.0f32, 0.0f32, 0.0f32);
        let h = -0.5 / (self.sigma * self.sigma);
        for i in x - 1..=x + 1 { for j in y - 1..=y + 1 { for k in z - 1..=z + 1 {
            for &n in self.luoi.get(&[i, j, k]).map_or(&[][..], |v| v) {
                let (v, s, kv) = self.mau[n as usize];
                let r2 = v.distance_squared(q);
                if r2 > self.o * self.o { continue }
                let g = (h * r2).exp();
                (so, mk, m) = (so + g * kv * s, mk + g * kv, m + g);
            }
        } } }
        if mk > 0.0 { (so / mk, mk / m) } else { (0.0, 0.0) }
    }
}

/// Nắn từng đỉnh theo đầu (xem đầu tệp). Không đổi số đỉnh / tam giác; tất định (duyệt theo thứ tự đỉnh).
pub fn nan_theo_dau(dinh: &mut [Vec3], tl: &TruongLech, da: &dyn TruongKc, ts: &ThamSoNan) -> DoNan {
    let mut doi = Vec::new();
    let mut so_kep = 0;
    for p in dinh.iter_mut() {
        let (dd, nd) = da.kc(*p);
        if !(dd < ts.xa) || !nd.is_finite() || nd == Vec3::ZERO {
            continue;
        }
        let (s, c) = tl.tai(*p - nd * dd);
        let w = tron(ts.gan, ts.xa, dd) * c;
        if !(s.abs() >= 1e-6) || !(w > 0.0) {
            continue;
        }
        let k = s.clamp(-ts.kep, ts.kep);
        so_kep += usize::from(k != s);
        let dv = w * k;
        *p += nd * dv;
        doi.push(dv.abs());
    }
    doi.sort_by(f32::total_cmp);
    DoNan { so_dinh: doi.len(), trung_vi: doi.get(doi.len() / 2).copied().unwrap_or(0.0), lon_nhat: doi.last().copied().unwrap_or(0.0), so_kep }
}
