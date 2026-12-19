//! Phép TÌM ngón cái (vòng 3, không chấm da). Lấy mẫu ngẫu nhiên đều (LCG cố định ⇒ lặp lại được) toàn dải giới hạn, giữ 30
//! nghiệm khả thi tốt nhất theo `Tay::chi_phi`, rồi dò mẫu tinh dần (bước 8 → 0,25°). Không có nghiệm khả thi: tối đa hoá hở
//! nhỏ nhất (đầu cái phải ở lưng), `kha_thi = false`, `ghi_chu` nêu ràng buộc chặn.
use crate::tim::{gh, kep, Goc, Tay, P};

const SO_MAU: u64 = 150_000;

/// Gương tham số: tay phải = (−xoắn, gập, dạng) của tay trái (bảng: gương giữ gập/dạng, đổi dấu xoắn).
pub fn guong(p: &P) -> P {
    let mut q = *p;
    for i in [0, 3, 6] { q[i] = -q[i] }
    q
}

fn mau(k: u64) -> P {
    let mut x = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    std::array::from_fn(|i| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u = (x >> 11) as f64 / (1u64 << 53) as f64;
        gh(i).0 + (gh(i).1 - gh(i).0) * u
    })
}

/// Cực tiểu hoá `f` (∞ = không khả thi) trong hộp giới hạn: lấy mẫu + dò mẫu. None nếu không mẫu nào khả thi.
pub fn tim_cuc_tri(f: &dyn Fn(&P) -> f64) -> Option<(f64, P)> {
    let mut top: Vec<(f64, P)> = Vec::new();
    for k in 0..SO_MAU {
        let p = mau(k);
        let c = f(&p);
        if c.is_finite() {
            top.push((c, p));
            if top.len() > 300 {
                top.sort_by(|a, b| a.0.total_cmp(&b.0));
                top.truncate(30);
            }
        }
    }
    top.sort_by(|a, b| a.0.total_cmp(&b.0));
    top.truncate(30);
    let mut tot: Option<(f64, P)> = None;
    for (mut c, mut p) in top {
        for b in [8.0, 4.0, 2.0, 1.0, 0.5, 0.25] {
            loop {
                let mut moi = false;
                for i in 0..9 {
                    for sg in [-1.0, 1.0] {
                        let mut q = p;
                        q[i] += sg * b;
                        kep(&mut q);
                        let cq = f(&q);
                        if cq < c - 1e-12 { (c, p, moi) = (cq, q, true) }
                    }
                }
                if !moi { break }
            }
        }
        if tot.is_none_or(|t| c < t.0) { tot = Some((c, p)) }
    }
    tot
}

impl<'a> Tay<'a> {
    fn goc_tu(&self, p: P, kha: bool, ghi_chu: String) -> Goc {
        let c = self.cham(&p);
        Goc { p, ho: c.ho, xa: c.xa, goc: c.goc, kha_thi: kha, da: f64::NAN, ghi_chu }
    }

    /// Tối đa hoá hở nhỏ nhất khi không có nghiệm khả thi.
    fn gan_nhat(&self) -> Goc {
        let diem = |p: &P| {
            let c = self.cham(p);
            c.ho.iter().cloned().fold(f64::INFINITY, f64::min) - if c.lung { 0.0 } else { 0.05 }
        };
        let mut tot: (f64, P) = (f64::NEG_INFINITY, [0.0; 9]);
        for k in 0..3000u64 {
            let mut p = mau(k + 7);
            let (mut c, mut b) = (diem(&p), 8.0);
            while b > 0.1 {
                let mut moi = false;
                for i in 0..9 {
                    for sg in [-1.0, 1.0] {
                        let mut q = p;
                        q[i] += sg * b;
                        kep(&mut q);
                        let cq = diem(&q);
                        if cq > c + 1e-12 { (c, p, moi) = (cq, q, true) }
                    }
                }
                if !moi { b /= 2.0 }
            }
            if c > tot.0 { tot = (c, p) }
        }
        let g = format!("KHONG_CO_NGHIEM trong ràng buộc; gần nhất: {}", self.rang_buoc(&tot.1));
        self.goc_tu(tot.1, false, g)
    }

    /// Tìm góc tốt nhất cho tay này (không đối xứng).
    pub fn tim(&self) -> Goc {
        match tim_cuc_tri(&|p| self.chi_phi(p)) {
            Some((_, p)) => self.goc_tu(p, true, self.rang_buoc(&p)),
            None => self.gan_nhat(),
        }
    }
}

/// TÌM ĐỐI XỨNG: một `p` cho tay trái, tay phải = `guong(p)`; khả thi khi CẢ hai tay thoả ràng buộc cứng; chi phí = tổng hai tay.
/// Không khả thi: nghiệm gần nhất từng tay (`tim()`), không đối xứng.
pub fn tim_doi_xung(tl: &Tay, tr: &Tay) -> [Goc; 2] {
    match tim_cuc_tri(&|p| tl.chi_phi(p) + tr.chi_phi(&guong(p))) {
        Some((_, p)) => [tl.goc_tu(p, true, tl.rang_buoc(&p)), tr.goc_tu(guong(&p), true, tr.rang_buoc(&guong(&p)))],
        None => [tl.tim(), tr.tim()],
    }
}
