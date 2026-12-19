//! "Chồng theo mắt + chiếu xuyên tâm" (G-9, f = R ∘ M'). Bước M' = T(0, Δy, 0)·M làm ở `can_dau_mau`; ở đây chỉ bước R.
//! 1. `dung` (MỘT lần cho cặp đầu mẫu đã đặt / da nhân vật): lưới kinh–vĩ quanh tâm O (trục cực +y, bước `buoc_do`). Mỗi nút hướng ĥ:
//!    r_A, r_B = bán kính mặt NGOÀI CÙNG của đầu mẫu / da dọc tia O + t·ĥ (dò tia bằng trường khoảng cách, đi từ `r_xa` vào trong).
//!    δ = r_B − r_A, hợp lệ khi cả hai trúng và |δ| ≤ `kep`, và hướng không chĩa xuống thân (−ĥ.y < y_tat.1).
//!    Trơn trên mặt cầu (`tron_cau`, Gauss σ góc, trọng số sin θ) ⇒ r̄_A, tin cậy c; δ̄ = trơn σ của các tia lệch ≤ `loc` so với trơn rộng σ_thô (bỏ vành tai).
//! 2. `ap`: ĥ = (x − O)/|x − O|, tra song tuyến tính (r̄_A, δ̄, c); h = |x − O| − r̄_A; w = trơn(h: gan → xa)·trơn(−ĥ.y: y_tat)·c·min(1, r/r̄_A);
//!    x' = x + w·δ̄·ĥ (ngoài da mẫu: cộng dọc tia, giữ độ dày tóc; trong: co giãn xuyên tâm). Độ dời đúng 0 ⇒ không cộng.
//! Đầu mẫu ≡ da (cùng trường) ⇒ r_A = r_B từng bit ⇒ δ̄ = 0 ⇒ tóc trùng từng bit.
//! Chia luồng (`std::thread::scope`): mỗi nút tính độc lập, thứ tự cộng trong một nút cố định ⇒ trùng từng bit với một luồng.
use crate::day_mat::DoMat;
use crate::khop_tai::{DoTai, KhopTai};
use crate::kieu::{TruongKc, Vec3};
use std::f32::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};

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
        ThamSoXt { buoc_do: 3.0, sigma_do: 8.0, gan: 0.040, xa: 0.080, kep: 0.025, y_tat: (0.60, 0.85), r_xa: 0.25, sigma_tho_do: 12.0, loc: 0.005 }
    }
}

/// Số đo một lượt áp (m).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoXt {
    pub so_dinh: usize,
    pub trung_vi: f32,
    pub lon_nhat: f32,
    /// Số đo `day_mat` (G-10), điền ở `can_dau_mau::dat_xuyen_tam`; `ap` để mặc định.
    pub mat: DoMat,
    /// Số đo khớp tai (G-11), điền ở `dat_xuyen_tam` khi bảng có `tai`.
    pub tai: DoTai,
}

/// Trường dời đi một khoảng cố định: kc(p) = trường gốc tại p − dời.
pub struct Doi<'a>(pub &'a dyn TruongKc, pub Vec3);

impl TruongKc for Doi<'_> {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        self.0.kc(p - self.1)
    }
}

/// Trường khoảng cách kèm khả năng hỏi từ nhiều luồng (`Nhieu`) hay không (`Mot`).
#[derive(Clone, Copy)]
pub enum KcLuong<'a> {
    Mot(&'a dyn TruongKc),
    Nhieu(&'a (dyn TruongKc + Sync)),
}

impl<'a> KcLuong<'a> {
    /// `Nhieu` nếu trường tự báo `song_song()`, không thì `Mot`.
    pub fn tu(k: &'a dyn TruongKc) -> Self {
        k.song_song().map_or(KcLuong::Mot(k), KcLuong::Nhieu)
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
    /// Khớp tai G-11 của cùng cặp (None = không khớp); `dung_n` để None, `trung_bit` không xét.
    pub tai: Option<KhopTai>,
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

const KHOI: usize = 64;

/// `(0..n).map(f)` chia `nl` luồng theo khối 64 nút (lấy khối bằng bộ đếm), ghép lại theo thứ tự khối ⇒ kết quả không phụ thuộc `nl`.
fn song<T: Send>(nl: usize, n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if nl <= 1 || n <= KHOI { return (0..n).map(f).collect() }
    let (tiep, f) = (AtomicUsize::new(0), &f);
    let mut phan: Vec<(usize, Vec<T>)> = std::thread::scope(|s| {
        let viec: Vec<_> = (0..nl).map(|_| s.spawn(|| {
            let mut v = Vec::new();
            loop {
                let k = tiep.fetch_add(1, Ordering::Relaxed);
                if k * KHOI >= n { break v }
                v.push((k, (k * KHOI..((k + 1) * KHOI).min(n)).map(f).collect::<Vec<T>>()));
            }
        })).collect();
        viec.into_iter().flat_map(|h| h.join().expect("luồng xuyên tâm")).collect()
    });
    phan.sort_by_key(|p| p.0);
    phan.into_iter().flat_map(|p| p.1).collect()
}

/// Các cột `l` (tăng dần, nửa mở, tối đa 2 đoạn) của hàng có (sin, cos) vĩ độ `hk` có thể nằm trong chỏm `cos góc ≥ cat` quanh nút ở cột `j`, hàng `hi`.
fn cot(m: usize, j: usize, buoc: f32, cat: f32, hi: (f32, f32), hk: (f32, f32)) -> [std::ops::Range<usize>; 2] {
    let tat = [0..m, 0..0];
    let sj = hi.0 * hk.0;
    if sj < 1e-3 { return tat }
    let t = (cat - hi.1 * hk.1) / sj - 1e-3;
    if t <= -1.0 { return tat }
    if t > 1.0 { return [0..0, 0..0] }
    let hc = (t.acos() / buoc).floor() as isize + 1;
    if 2 * hc + 1 >= m as isize { return tat }
    let (lo, hi) = (j as isize - hc, j as isize + hc);
    let mm = m as isize;
    let r = |a: isize, b: isize| a as usize..b as usize;
    if lo < 0 { [r(0, hi + 1), r(lo + mm, mm)] } else if hi >= mm { [r(0, hi - mm + 1), r(lo, mm)] } else { [r(lo, hi + 1), 0..0] }
}

/// Trung bình Gauss trên mặt cầu (σ rad, trọng số góc khối sin θ) của các nút có giá trị, cho NHIỀU mảng `vs` trong MỘT lần
/// quét (trọng số G tính một lần, cộng dồn riêng từng mảng đúng thứ tự như quét riêng ⇒ trùng từng bit):
/// mỗi mảng ra (trung bình, Σ G·có / Σ G).
fn tron_cau(hg: &[Vec3], n: usize, buoc: f32, sig: f32, vs: &[&[Option<f32>]], nl: usize) -> Vec<Vec<(f32, f32)>> {
    let m = 2 * n;
    let (cat, k_hang) = ((3.0 * sig).cos(), (3.0 * sig / buoc).ceil() as isize);
    let dt: Vec<f32> = (0..=n).map(|i| (i as f32 * buoc).sin().max(buoc * 0.25)).collect();
    let (sn, cs): (Vec<f32>, Vec<f32>) = (0..=n).map(|i| (i as f32 * buoc).sin_cos()).unzip();
    let nut = song(nl, hg.len(), |q| {
        let (i, j, h) = (q / m, q % m, hg[q]);
        let (mut sg, mut sv, mut sd) = (0.0f32, [0.0f32; 2], [0.0f32; 2]);
        for k in (i as isize - k_hang).max(0)..=(i as isize + k_hang).min(n as isize) {
            let k = k as usize;
            // Chỉ duyệt các cột có thể nằm trong chỏm c ≥ cat (cận có lề 1e-3 + 1 cột; thứ tự l tăng dần như cũ ⇒ cùng tập số hạng, cùng thứ tự cộng).
            for l in cot(m, j, buoc, cat, (sn[i], cs[i]), (sn[k], cs[k])).into_iter().flatten() {
                let c = h.dot(hg[k * m + l]);
                if c < cat { continue }
                let g = ((c - 1.0) / (sig * sig)).exp() * dt[k];
                sg += g;
                for (j, v) in vs.iter().enumerate() {
                    if let Some(d) = v[k * m + l] {
                        (sv[j], sd[j]) = (sv[j] + g, sd[j] + g * d);
                    }
                }
            }
        }
        (0..vs.len()).map(|j| (if sv[j] > 0.0 { sd[j] / sv[j] } else { 0.0 }, if sg > 0.0 { sv[j] / sg } else { 0.0 })).collect::<Vec<_>>()
    });
    (0..vs.len()).map(|j| nut.iter().map(|x| x[j]).collect()).collect()
}

/// Bán kính tia của `k` ở các nút có `co[q]`; nút khác = None.
fn tia_luoi(k: KcLuong, nl: usize, hg: &[Vec3], co: &[bool], tam: Vec3, r_xa: f32) -> Vec<Option<f32>> {
    let f = |k: &dyn TruongKc, q: usize| if co[q] { tia(k, tam, hg[q], r_xa) } else { None };
    match k {
        KcLuong::Mot(k) => (0..hg.len()).map(|q| f(k, q)).collect(),
        KcLuong::Nhieu(k) => song(nl, hg.len(), |q| f(k, q)),
    }
}

/// Số luồng tự chọn: số lõi, trần 8.
fn so_luong_tu_chon() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get()).min(8)
}

impl BangXuyenTam {
    /// Dựng bảng; mỗi trường chia luồng nếu tự báo `song_song()`, phần làm trơn luôn chia luồng (số lõi, trần 8).
    pub fn dung(mau: &dyn TruongKc, da: &dyn TruongKc, tam: Vec3, ts: &ThamSoXt) -> BangXuyenTam {
        Self::dung_n(KcLuong::tu(mau), KcLuong::tu(da), tam, ts, so_luong_tu_chon())
    }

    /// Như `dung` nhưng chọn số luồng (1 = tuần tự); kết quả trùng từng bit với mọi `so_luong`.
    pub fn dung_n(mau: KcLuong, da: KcLuong, tam: Vec3, ts: &ThamSoXt, so_luong: usize) -> BangXuyenTam {
        let nl = so_luong.max(1);
        let n = (180.0 / ts.buoc_do).round() as usize;
        let (buoc, m) = (PI / n as f32, 2 * n);
        let so = (n + 1) * m;
        let hg: Vec<Vec3> = (0..so).map(|q| huong((q / m) as f32 * buoc, (q % m) as f32 * buoc)).collect();
        let co_a: Vec<bool> = hg.iter().map(|h| -h.y < ts.y_tat.1).collect();
        let ra_tho = tia_luoi(mau, nl, &hg, &co_a, tam, ts.r_xa);
        let co_b: Vec<bool> = ra_tho.iter().map(|r| r.is_some()).collect();
        let rb = tia_luoi(da, nl, &hg, &co_b, tam, ts.r_xa);
        let tho: Vec<Option<f32>> = ra_tho.iter().zip(&rb).map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) if (b - a).abs() <= ts.kep => Some(b - a),
            _ => None,
        }).collect();
        let hop_le = (tho.iter().filter(|x| x.is_some()).count(), so);
        let tron_ = |vs: &[&[Option<f32>]], sig: f32| tron_cau(&hg, n, buoc, sig.to_radians(), vs, nl);
        // r̄_A và (δ̄ thô, c) cùng σ ⇒ một lần quét
        let mut c1 = tron_(&[&ra_tho, &tho], ts.sigma_do).into_iter();
        let ra: Vec<f32> = c1.next().unwrap().iter().map(|x| x.0).collect();
        let (de_tho, tin): (Vec<f32>, Vec<f32>) = c1.next().unwrap().into_iter().unzip();
        // Lượt bền: bỏ tia lệch xa trung bình rộng (vành tai, mũi: hai đầu không có chỗ tương ứng) rồi làm trơn lại.
        let de = if ts.sigma_tho_do > 0.0 {
            let rong = &tron_(&[&tho], ts.sigma_tho_do)[0];
            let trong: Vec<Option<f32>> = tho.iter().zip(rong).map(|(d, r)| d.filter(|d| (d - r.0).abs() <= ts.loc)).collect();
            tron_(&[&trong], ts.sigma_do)[0].iter().map(|x| x.0).collect()
        } else { de_tho };
        BangXuyenTam { tam, n, buoc, ra, de, tin, ts: *ts, hop_le, tai: None }
    }

    /// Hai bảng trùng từng bit (r̄_A, δ̄, c) và cùng tâm / hợp lệ.
    pub fn trung_bit(&self, o: &BangXuyenTam) -> bool {
        let bit = |a: &[f32], b: &[f32]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits());
        self.tam.to_array().map(f32::to_bits) == o.tam.to_array().map(f32::to_bits) && self.hop_le == o.hop_le
            && bit(&self.ra, &o.ra) && bit(&self.de, &o.de) && bit(&self.tin, &o.tin)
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

    /// Áp lên mọi đỉnh (tất định, theo thứ tự). Không đổi số đỉnh. Độ dời đúng 0 hoặc không hữu hạn ⇒ không cộng.
    pub fn ap(&self, dinh: &mut [Vec3]) -> DoXt {
        let mut doi = Vec::new();
        for p in dinh.iter_mut() {
            let (dv, h) = self.doi(*p);
            if dv == 0.0 || !dv.is_finite() { continue }
            *p += h * dv;
            doi.push(dv.abs());
        }
        doi.sort_by(f32::total_cmp);
        DoXt { so_dinh: doi.len(), trung_vi: doi.get(doi.len() / 2).copied().unwrap_or(0.0), lon_nhat: doi.last().copied().unwrap_or(0.0), mat: DoMat::default(), tai: DoTai::default() }
    }
}
