//! Giản lược proxy bằng GỘP CẠNH NGẮN NHẤT TRƯỚC (VAI-3.2; thay gộp ô cũ vốn cho tam giác méo, giãn vải 9–11 %).
//! Hàng đợi ưu tiên theo độ dài cạnh (hoà → chỉ số) → xác định từng bit. Mỗi lần gộp phải qua:
//! điều kiện kề (link condition: giữ topology — không lấp lỗ, không dính mảnh), luật biên (đỉnh biên chỉ gộp
//! dọc cạnh biên; góc không bao giờ di chuyển), không lật/gập tam giác (pháp tuyến mới · cũ > `COS_LAT`),
//! cạnh mới ≤ l_max và chất lượng tam giác mới ≥ q_min. Kẹt trước khi đủ ít đỉnh → nới (l_max, q_min) theo bậc.
//! Vị trí: giữa cạnh (trong), đỉnh biên/góc giữ chỗ. O(n log n).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::kieu::Vec3;

/// Pháp tuyến tam giác sau gộp phải lệch < ~72° so với trước.
const COS_LAT: f32 = 0.3;
/// Bậc nới: (l_max / cạnh đích, q_min). q = 4√3·diện tích / Σ cạnh² (1 = đều).
/// Tam giác có q dưới mức này sau giản lược thì dọn thêm; số lượt dọn.
const Q_MEO: f32 = 0.25;
const VONG_MEO: usize = 8;
const BAC: [(f32, f32); 6] = [(1.35, 0.4), (1.6, 0.3), (2.0, 0.2), (3.0, 0.1), (6.0, 0.02), (f32::INFINITY, 0.0)];

/// Chất lượng tam giác q ∈ [0, 1].
pub fn chat_luong_q(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let s = (b - a).length_squared() + (c - b).length_squared() + (a - c).length_squared();
    if s > 0.0 { 4.0 * 3f32.sqrt() * 0.5 * (b - a).cross(c - a).length() / s } else { 0.0 }
}

struct Gop {
    p: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    vt: Vec<Vec<u32>>,
    song_tam: Vec<bool>,
    bien: Vec<bool>,
    goc: Vec<bool>,
    /// Pháp tuyến đỉnh của lưới GỐC (đỉnh sống sót giữ của nó) — chặn gập tích luỹ qua nhiều lần gộp.
    n0: Vec<Vec3>,
    /// Gộp chính: cấm mọi tam giác ngược pháp tuyến gốc; dọn méo: chỉ cấm làm gập tam giác đang thuận.
    nghiem: bool,
    so_song: usize,
    dong: BinaryHeap<Reverse<(u32, u32, u32)>>,
    nh: (Vec<u32>, Vec<u32>, Vec<u32>, Vec<[u32; 3]>),
}

/// Giản lược về ≤ `toi_da` đỉnh. `goc` = đỉnh cố định. Trả (đỉnh, tam giác, cờ góc) đã đánh lại chỉ số (đỉnh
/// không còn tam giác bị bỏ). Lỗi nếu nới hết bậc vẫn còn > toi_da đỉnh.
pub fn gian_canh(p: Vec<Vec3>, tam: Vec<[u32; 3]>, goc: Vec<bool>, toi_da: usize, canh_dich: f32) -> Result<(Vec<Vec3>, Vec<[u32; 3]>, Vec<bool>), String> {
    let n = p.len();
    let mut vt = vec![Vec::new(); n];
    tam.iter().enumerate().for_each(|(ti, t)| t.iter().for_each(|&i| vt[i as usize].push(ti as u32)));
    let mut bien = vec![false; n];
    for (t, k3) in tam.iter().zip(crate::ke_tam::ke_canh(&tam)) {
        (0..3).filter(|&k| k3[k] == u32::MAX).for_each(|k| (bien[t[k] as usize], bien[t[(k + 1) % 3] as usize]) = (true, true));
    }
    let so_song = vt.iter().filter(|v| !v.is_empty()).count();
    let song_tam = vec![true; tam.len()];
    let mut n0 = Vec::new();
    xuong_kieu::lbs::phap_tuyen(&p, &tam, &mut n0);
    let mut g = Gop { p, tam, vt, song_tam, bien, goc, n0, nghiem: true, so_song, dong: BinaryHeap::new(), nh: Default::default() };
    // Bậc nới thường; còn kẹt → nới cuối CÓ KIỂM SOÁT (chỉ khi cần): thả góc biên, rồi bỏ luật "không ngược
    // pháp tuyến gốc" (vẫn cấm lật tam giác đang thuận, `nghiem = false`).
    for (buoc, &(lm, qm)) in BAC.iter().chain([BAC[BAC.len() - 1]; 2].iter()).enumerate() {
        if g.so_song <= toi_da {
            break;
        }
        if buoc == BAC.len() {
            g.goc.iter_mut().for_each(|x| *x = false);
        } else if buoc == BAC.len() + 1 {
            g.nghiem = false;
        }
        g.dong.clear();
        for v in 0..n as u32 {
            g.day_canh(v, true);
        }
        while g.so_song > toi_da {
            let Some(Reverse((l, a, b))) = g.dong.pop() else { break };
            if g.vt[a as usize].is_empty() || g.vt[b as usize].is_empty() || (g.p[a as usize] - g.p[b as usize]).length().to_bits() != l {
                continue;
            }
            g.thu_gop(a, b, lm * canh_dich, qm);
        }
    }
    if g.so_song > toi_da {
        return Err(format!("giản lược kẹt ở {} đỉnh > {toi_da} (lưới quá nhiều mảnh/biên rời)", g.so_song));
    }
    g.don_tam_meo();
    Ok(g.thu_gon())
}

impl Gop {
    /// Dọn tam giác méo còn sót (q < `Q_MEO`: quạt nắp, tai ở mép): thử gộp từng cạnh của nó, ngắn trước; mới
    /// phải không tệ hơn tam giác méo đó (luật q của `thu_gop`). Chỉ làm GIẢM số đỉnh. `VONG_MEO` lượt.
    fn don_tam_meo(&mut self) {
        self.nghiem = false;
        for _ in 0..VONG_MEO {
            let mut co = false;
            for t in 0..self.tam.len() {
                let x = self.tam[t].map(|i| self.p[i as usize]);
                // Gập: pháp tuyến ngược chiều pháp tuyến đỉnh (của lưới lúc vào) ở ≥ 2 đỉnh — coi như méo.
                let nt = (x[1] - x[0]).cross(x[2] - x[0]);
                let gap = self.tam[t].iter().filter(|&&i| nt.dot(self.n0[i as usize]) < 0.0).count() >= 2;
                if !self.song_tam[t] || (chat_luong_q(x[0], x[1], x[2]) >= Q_MEO && !gap) {
                    continue;
                }
                let mut c = [0, 1, 2].map(|k| ((x[(k + 1) % 3] - x[k]).length(), k));
                c.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                let v = self.tam[t];
                co |= c.iter().any(|&(_, k)| self.song_tam[t] && self.thu_gop(v[k], v[(k + 1) % 3], f32::INFINITY, Q_MEO));
            }
            if !co {
                break;
            }
        }
    }

    /// Đẩy mọi cạnh của đỉnh v vào hàng đợi (`chi_lon`: chỉ láng giềng chỉ số lớn hơn — lúc nạp đầu, mỗi
    /// cạnh một lần).
    fn day_canh(&mut self, v: u32, chi_lon: bool) {
        let mut ds = std::mem::take(&mut self.nh.0);
        self.lang_gieng(v, &mut ds);
        for &u in ds.iter().filter(|&&u| !chi_lon || u > v) {
            let l = (self.p[v as usize] - self.p[u as usize]).length().to_bits();
            self.dong.push(Reverse((l, v.min(u), v.max(u))));
        }
        self.nh.0 = ds;
    }

    fn lang_gieng(&self, v: u32, ra: &mut Vec<u32>) {
        ra.clear();
        self.vt[v as usize].iter().for_each(|&t| ra.extend(self.tam[t as usize].iter().filter(|&&x| x != v)));
        ra.sort_unstable();
        ra.dedup();
    }

    fn thu_gop(&mut self, a: u32, b: u32, l_max: f32, q_min: f32) -> bool {
        let (ua, ub) = (a as usize, b as usize);
        let (mut chung_a, mut sc) = ([u32::MAX; 2], 0usize);
        for &t in &self.vt[ua] {
            if self.tam[t as usize].contains(&b) {
                if sc == 2 {
                    return false;
                }
                chung_a[sc] = t;
                sc += 1;
            }
        }
        if sc == 0 {
            return false;
        }
        let chung = &chung_a[..sc];
        let canh_bien = chung.len() == 1;
        if (self.bien[ua] && self.bien[ub] && !canh_bien) || (self.goc[ua] && self.goc[ub]) {
            return false;
        }
        let giu_a = self.goc[ua] || (self.bien[ua] && !self.bien[ub]);
        let giu_b = self.goc[ub] || (self.bien[ub] && !self.bien[ua]);
        let (s, r, dich) = if giu_a {
            (a, b, self.p[ua])
        } else if giu_b {
            (b, a, self.p[ub])
        } else {
            (a.min(b), a.max(b), (self.p[ua] + self.p[ub]) * 0.5)
        };
        // Điều kiện kề + không để đỉnh đối diện mồ côi + còn tam giác sau gộp.
        let (mut na, mut nb) = (std::mem::take(&mut self.nh.1), std::mem::take(&mut self.nh.2));
        self.lang_gieng(a, &mut na);
        self.lang_gieng(b, &mut nb);
        let so_chung = na.iter().filter(|x| nb.binary_search(x).is_ok()).count();
        // Điều kiện kề phần cạnh (đỉnh ảo nối mọi đỉnh biên): láng giềng chung x mà a–x và b–x đều là cạnh biên
        // → gộp sẽ bóp biên thành cạnh kép.
        let la_bien = |v: u32, x: u32| self.vt[v as usize].iter().filter(|&&t| self.tam[t as usize].contains(&x)).count() == 1;
        let bop = na.iter().any(|&x| nb.binary_search(&x).is_ok() && la_bien(a, x) && la_bien(b, x));
        (self.nh.1, self.nh.2) = (na, nb);
        let doi = chung_a.map(|t| if t == u32::MAX { u32::MAX } else { *self.tam[t as usize].iter().find(|&&x| x != a && x != b).unwrap() });
        let doi = &doi[..sc];
        let con_lai = self.vt[ua].len() + self.vt[ub].len() - 2 * chung.len();
        if bop || so_chung != chung.len() || con_lai == 0 || doi.iter().any(|&c| self.vt[c as usize].len() < 2) {
            return false;
        }
        // Tam giác còn lại không được trùng bộ ba (khối tứ diện / gối: điều kiện kề phần cạnh trong).
        let mut bo = std::mem::take(&mut self.nh.3);
        bo.clear();
        bo.extend(self.vt[ua].iter().chain(&self.vt[ub]).filter(|t| !chung.contains(t)).map(|&t| {
            let mut x = self.tam[t as usize].map(|i| if i == r { s } else { i });
            x.sort_unstable();
            x
        }));
        bo.sort_unstable();
        let trung = bo.windows(2).any(|w| w[0] == w[1]);
        self.nh.3 = bo;
        if trung {
            return false;
        }
        // Chất lượng tối thiểu: q_min, hoặc tệ nhất hiện có quanh a, b nếu đã tệ hơn (cho phép dọn quạt méo).
        let q_cu = self.vt[ua].iter().chain(&self.vt[ub]).map(|&t| { let x = self.tam[t as usize].map(|i| self.p[i as usize]); chat_luong_q(x[0], x[1], x[2]) }).fold(1.0f32, f32::min);
        let q_min = q_min.min(q_cu);
        if !self.hinh_hop_le((a, b), (s, r), dich, chung, l_max, q_min) {
            return false;
        }
        self.ap_gop((s, r), dich, chung, doi);
        true
    }

    /// Hình học của mọi tam giác còn lại quanh a, b sau khi gộp (a, b → s tại `dich`; r bị bỏ): không lật/gập,
    /// cạnh mới ≤ l_max (hoặc không dài hơn cũ), chất lượng ≥ q_min.
    fn hinh_hop_le(&self, (a, b): (u32, u32), (s, r): (u32, u32), dich: Vec3, chung: &[u32], l_max: f32, q_min: f32) -> bool {
        let (ua, ub) = (a as usize, b as usize);
        for &t in self.vt[ua].iter().chain(&self.vt[ub]) {
            if chung.contains(&t) {
                continue;
            }
            let cu = self.tam[t as usize].map(|i| self.p[i as usize]);
            let moi = self.tam[t as usize].map(|i| if i == a || i == b { dich } else { self.p[i as usize] });
            let (nc, nm) = ((cu[1] - cu[0]).cross(cu[2] - cu[0]), (moi[1] - moi[0]).cross(moi[2] - moi[0]));
            let lon = (0..3).map(|k| (moi[(k + 1) % 3] - moi[k]).length()).fold(0.0f32, f32::max);
            let lon_cu = (0..3).map(|k| (cu[(k + 1) % 3] - cu[k]).length()).fold(0.0f32, f32::max);
            let nmu = nm.normalize_or_zero();
            // Gập so với mặt gốc: tam giác đang thuận chiều pháp tuyến gốc mà sau gộp ngược chiều.
            let goc_n = self.tam[t as usize].iter().fold(Vec3::ZERO, |a, &i| a + self.n0[if i == r { s } else { i } as usize]);
            let gap = nmu.dot(goc_n) <= 0.0 && (self.nghiem || nc.dot(goc_n) > 0.0);
            let lat = gap || (nc.length_squared() > 0.0 && nmu.dot(nc.normalize()) <= COS_LAT);
            if lat || (lon > l_max && lon > lon_cu) || chat_luong_q(moi[0], moi[1], moi[2]) < q_min {
                return false;
            }
        }
        true
    }

    /// Áp dụng gộp r vào s tại `dich`: bỏ các tam giác `chung` (đỉnh đối `doi`), chuyển tam giác của r sang s.
    fn ap_gop(&mut self, (s, r): (u32, u32), dich: Vec3, chung: &[u32], doi: &[u32]) {
        for (&t, &c) in chung.iter().zip(doi) {
            self.song_tam[t as usize] = false;
            self.vt[c as usize].retain(|&x| x != t);
        }
        let mut vr = std::mem::take(&mut self.vt[r as usize]);
        vr.retain(|t| !chung.contains(t));
        for &t in &vr {
            self.tam[t as usize].iter_mut().filter(|x| **x == r).for_each(|x| *x = s);
        }
        let vs = &mut self.vt[s as usize];
        vs.retain(|t| !chung.contains(t));
        vs.extend(vr);
        vs.sort_unstable();
        vs.dedup();
        self.p[s as usize] = dich;
        self.bien[s as usize] |= self.bien[r as usize];
        self.goc[s as usize] |= self.goc[r as usize];
        self.so_song -= 1;
        self.day_canh(s, false);
    }

    fn thu_gon(self) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<bool>) {
        let mut moi = vec![u32::MAX; self.p.len()];
        let (mut p, mut goc) = (Vec::new(), Vec::new());
        for (i, v) in self.vt.iter().enumerate() {
            if !v.is_empty() {
                moi[i] = p.len() as u32;
                p.push(self.p[i]);
                goc.push(self.goc[i]);
            }
        }
        let tam = self.tam.iter().zip(&self.song_tam).filter(|x| *x.1).map(|x| x.0.map(|i| moi[i as usize])).collect();
        (p, tam, goc)
    }
}
