//! Dò tia ngắn vào lưới áo (VAI-2.6): lưới băm đều `LuoiBam` (của xuong-va-cham) trên tam giác áo, duyệt ô dọc
//! đoạn tia bằng DDA (Amanatides–Woo) → chỉ xét tam giác trong các ô đoạn tia đi qua. Biên áo (cạnh thuộc đúng
//! 1 tam giác) để trong lưới băm thứ hai (đoạn thẳng = tam giác suy biến [a, b, b]) → hỏi "có biên trong bán
//! kính r" chỉ duyệt các ô quanh điểm. Không vét cạn O(n·m); thứ tự duyệt cố định → lặp lại bit.

use crate::ke_tam::khoa_canh;
use crate::kieu::Vec3;
use xuong_va_cham::luoi_bam::LuoiBam;

/// Dung sai toạ độ trọng tâm khi cắt tia–tam giác (tia đi đúng qua cạnh chung không lọt giữa hai tam giác).
const EPS_BARY: f32 = 1e-5;

/// Một mảnh áo đã dựng cấu trúc dò.
pub struct TiaAo<'a> {
    dinh: &'a [Vec3],
    tam: &'a [[u32; 3]],
    luoi: LuoiBam,
    /// Đầu mút các đoạn biên: đoạn k = (bien[2k], bien[2k+1]).
    bien: Vec<Vec3>,
    luoi_bien: LuoiBam,
}

/// Các cạnh biên (thuộc đúng 1 tam giác), thứ tự khoá cạnh tăng dần.
fn canh_bien(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut c: Vec<(u64, u32, u32)> =
        tam.iter().flat_map(|t| (0..3).map(move |k| (khoa_canh(t[k], t[(k + 1) % 3]), t[k], t[(k + 1) % 3]))).collect();
    c.sort_unstable();
    let mut ra = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let mut j = i + 1;
        while j < c.len() && c[j].0 == c[i].0 {
            j += 1;
        }
        if j - i == 1 && c[i].1 != c[i].2 {
            ra.push((c[i].1, c[i].2));
        }
        i = j;
    }
    ra
}

impl<'a> TiaAo<'a> {
    /// Dựng (đầu vào đã kiểm: đỉnh hữu hạn, chỉ số đúng). O(m).
    pub fn dung(dinh: &'a [Vec3], tam: &'a [[u32; 3]]) -> TiaAo<'a> {
        let luoi = LuoiBam::dung(dinh, tam, 0.0);
        let bien: Vec<Vec3> = canh_bien(tam).iter().flat_map(|&(a, b)| [dinh[a as usize], dinh[b as usize]]).collect();
        let tam_bien: Vec<[u32; 3]> = (0..bien.len() as u32 / 2).map(|k| [2 * k, 2 * k + 1, 2 * k + 1]).collect();
        let luoi_bien = LuoiBam::dung(&bien, &tam_bien, 0.0);
        TiaAo { dinh, tam, luoi, bien, luoi_bien }
    }

    /// Đoạn s → e có cắt tam giác áo nào QUAY MẶT cùng chiều đoạn (pháp tuyến áo · (e − s) > 0) mà điểm cắt
    /// cách biên áo ≥ `le`? Duyệt ô bằng DDA, dừng ở lần trúng hợp lệ đầu tiên.
    pub fn che(&self, s: Vec3, e: Vec3, le: f32) -> bool {
        let d = e - s;
        let mut thu = |o: [i32; 3]| {
            self.luoi.tam_trong_o(o).iter().any(|&t| {
                let [a, b, c] = self.tam[t as usize].map(|i| self.dinh[i as usize]);
                cat(s, d, a, b, c, false).is_some_and(|q| !self.gan_bien(q, le))
            })
        };
        duyet_dda(&self.luoi, s, e, &mut thu)
    }

    /// Tia s + t·d (d đơn vị), t ∈ [t_min, dai] có chạm tam giác nào (HAI mặt, không lề biên)? Cắt tia theo
    /// hộp lưới trước (ngoài hộp không có tam giác) rồi duyệt DDA. Dùng cho kín tầm nhìn (`kin_nhin`).
    pub fn chan(&self, s: Vec3, d: Vec3, t_min: f32, dai: f32) -> bool {
        let lo = self.luoi.goc();
        let hi = lo + Vec3::from_array(self.luoi.so_o().map(|x| x as f32)) * self.luoi.canh_o();
        let (mut t0, mut t1) = (t_min, dai);
        for k in 0..3 {
            if d[k] == 0.0 {
                if s[k] < lo[k] || s[k] > hi[k] {
                    return false;
                }
            } else {
                let (a, b) = ((lo[k] - s[k]) / d[k], (hi[k] - s[k]) / d[k]);
                t0 = t0.max(a.min(b));
                t1 = t1.min(a.max(b));
            }
        }
        if !(t0 <= t1) {
            return false;
        }
        let (a, b) = (s + t0 * d, s + t1 * d);
        let mut thu = |o: [i32; 3]| {
            self.luoi.tam_trong_o(o).iter().any(|&t| {
                let [p, q, r] = self.tam[t as usize].map(|i| self.dinh[i as usize]);
                cat(a, b - a, p, q, r, true).is_some()
            })
        };
        duyet_dda(&self.luoi, a, b, &mut thu)
    }

    /// Gọi `f(x, tam giác, trọng tâm)` cho mọi giao của đoạn s + x·d, x ∈ [a, b] (d đơn vị) với mặt áo, HAI mặt. Tam giác
    /// nằm ở nhiều ô có thể được gọi lặp.
    pub fn giao(&self, s: Vec3, d: Vec3, a: f32, b: f32, mut f: impl FnMut(f32, u32, [f32; 3])) {
        let (dau, dai) = (s + a * d, b - a);
        let mut thu = |o: [i32; 3]| {
            for &t in self.luoi.tam_trong_o(o) {
                let [p, q, r] = self.tam[t as usize].map(|i| self.dinh[i as usize]);
                if let Some((x, w)) = cat_w(dau, dai * d, p, q, r, true) {
                    f(a + x * dai, t, w);
                }
            }
            false
        };
        duyet_dda(&self.luoi, dau, dau + dai * d, &mut thu);
    }

    /// Có đoạn biên nào cách `q` < `r`? Duyệt các ô của hộp [q − r, q + r].
    fn gan_bien(&self, q: Vec3, r: f32) -> bool {
        if self.bien.is_empty() || !(r > 0.0) {
            return false;
        }
        let (lo, hi) = (self.luoi_bien.o_cua(q - r), self.luoi_bien.o_cua(q + r));
        let n = self.luoi_bien.so_o().map(|x| x as i32 - 1);
        let (lo, hi) = ([0, 1, 2].map(|k| lo[k].max(0)), [0, 1, 2].map(|k| hi[k].min(n[k])));
        for z in lo[2]..=hi[2] {
            for y in lo[1]..=hi[1] {
                for x in lo[0]..=hi[0] {
                    for &k in self.luoi_bien.tam_trong_o([x, y, z]) {
                        let (a, b) = (self.bien[2 * k as usize], self.bien[2 * k as usize + 1]);
                        if kc2_doan(q, a, b) < r * r {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

/// Khoảng cách² từ q tới đoạn ab.
fn kc2_doan(q: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let l2 = ab.length_squared();
    let t = if l2 > 0.0 { ((q - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (a + t * ab - q).length_squared()
}

/// Möller–Trumbore trên đoạn s + t·d, t ∈ [0, 1]; `hai_mat` = false → chỉ nhận tam giác có pháp tuyến
/// (b−a)×(c−a) cùng chiều d.
fn cat(s: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3, hai_mat: bool) -> Option<Vec3> {
    cat_w(s, d, a, b, c, hai_mat).map(|(t, _)| s + t * d)
}

/// Như `cat`, trả (t, trọng tâm [a, b, c]).
fn cat_w(s: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3, hai_mat: bool) -> Option<(f32, [f32; 3])> {
    let (e1, e2) = (b - a, c - a);
    if !hai_mat && e1.cross(e2).dot(d) <= 0.0 {
        return None;
    }
    let p = d.cross(e2);
    let det = e1.dot(p);
    if !(det.abs() > 0.0) {
        return None;
    }
    let inv = 1.0 / det;
    let tv = s - a;
    let u = tv.dot(p) * inv;
    let q = tv.cross(e1);
    let v = d.dot(q) * inv;
    let t = e2.dot(q) * inv;
    let trong = u >= -EPS_BARY && v >= -EPS_BARY && u + v <= 1.0 + EPS_BARY && (0.0..=1.0).contains(&t);
    trong.then_some((t, [1.0 - u - v, u, v]))
}

/// DDA qua các ô lưới mà đoạn s → e đi qua (kể cả ô ngoài lưới: `tam_trong_o` trả rỗng). `f(o)` true → dừng.
fn duyet_dda(l: &LuoiBam, s: Vec3, e: Vec3, f: &mut impl FnMut([i32; 3]) -> bool) -> bool {
    let (g, o, d) = (l.goc(), l.canh_o(), e - s);
    let (mut c, cuoi) = (l.o_cua(s), l.o_cua(e));
    let mut buoc = [0i32; 3];
    let (mut t_max, mut t_delta) = ([f32::INFINITY; 3], [f32::INFINITY; 3]);
    for k in 0..3 {
        if d[k] > 0.0 {
            buoc[k] = 1;
            t_max[k] = (g[k] + (c[k] + 1) as f32 * o - s[k]) / d[k];
            t_delta[k] = o / d[k];
        } else if d[k] < 0.0 {
            buoc[k] = -1;
            t_max[k] = (g[k] + c[k] as f32 * o - s[k]) / d[k];
            t_delta[k] = -o / d[k];
        }
    }
    let tran = (0..3).map(|k| (cuoi[k] - c[k]).unsigned_abs()).sum::<u32>() + 3;
    for _ in 0..=tran {
        if f(c) {
            return true;
        }
        if c == cuoi {
            break;
        }
        let k = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] { 0 } else if t_max[1] <= t_max[2] { 1 } else { 2 };
        if t_max[k] > 1.0 {
            break;
        }
        c[k] += buoc[k];
        t_max[k] += t_delta[k];
    }
    false
}
