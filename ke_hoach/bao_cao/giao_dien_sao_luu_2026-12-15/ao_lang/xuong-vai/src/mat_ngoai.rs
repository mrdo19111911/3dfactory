//! Mặt NGOÀI của áo theo HÌNH HỌC (VAI-2.6, thước `anh_da_lo`): không tin chiều quấn tam giác của tệp GLB.
//! Áo thật thường là vỏ dày (lớp ngoài + lớp trong nối ở gấu, chiều quấn nhất quán theo khối → lớp trong có pháp
//! tuyến hướng VÀO thân) hoặc lật chiều từng phần; khi đó "mặt trước theo chiều quấn" ≠ "mặt ngoài áo" và lớp trong
//! nhìn qua cổ/gấu bị tính nhầm là vùng mặt ngoài áo.
//!
//! Luật (mỗi tam giác áo, tư thế đang đo): từ trọng tâm c bắn tia theo +n và −n (n = pháp tuyến theo chiều quấn),
//! dài ≤ `TAM_DO`. e± = khoảng tới chạm ĐẦU TIÊN nếu chạm đó là tam giác THÂN đi từ ngoài VÀO (tia · pháp tuyến
//! thân < 0); chạm áo trước, ra khỏi thân, hay không chạm → không có. Phía +n là phía THÂN (n hướng vào trong)
//! ⇔ có e+ và (không có e− hoặc e+ < e−). Lớp trong của vỏ: +n vào thân qua khe, −n chạm lớp ngoài → lật; lớp
//! ngoài / áo một lớp đúng chiều: +n ra ngoài → không lật; mặt áo dưới tay nhìn sang sườn: −n vào tay gần hơn → không
//! lật; nếp gấp quay về thân: +n chạm áo trước → không lật; áo lún trong thân: +n đi RA khỏi thân → không lật.
//! Lưới băm chung (thân + áo) + DDA theo thứ tự ô, dừng sớm; tuần tự, thứ tự cố định → lặp lại bit.

use crate::anh_da_lo::LuoiMuon;
use crate::kieu::Vec3;
use xuong_va_cham::luoi_bam::LuoiBam;

/// Độ dài tia dò (m).
pub const TAM_DO: f32 = 0.3;
/// Bỏ chạm gần hơn mức này (m) — tránh tự chạm do sai số.
const T_MIN: f32 = 1e-5;

/// Lưới gộp: tam giác [0, so_than) là thân, còn lại là áo (theo thứ tự mảnh).
struct Gop {
    dinh: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    so_than: usize,
    luoi: LuoiBam,
}

/// Möller–Trumbore hai mặt: tham số t của tia s + t·d (d đơn vị) hoặc None.
fn cat_t(s: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if !(det.abs() > 1e-20) {
        return None;
    }
    let inv = 1.0 / det;
    let tv = s - a;
    let u = tv.dot(p) * inv;
    let q = tv.cross(e1);
    let v = d.dot(q) * inv;
    let t = e2.dot(q) * inv;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > T_MIN).then_some(t)
}

impl Gop {
    /// Chạm đầu tiên (t, tam giác) của tia s + t·d, t ∈ (T_MIN, dai], bỏ tam giác `bo`. Hoà → chỉ số nhỏ hơn.
    fn cham_dau(&self, s: Vec3, d: Vec3, dai: f32, bo: usize) -> Option<(f32, usize)> {
        let (g, o, n) = (self.luoi.goc(), self.luoi.canh_o(), self.luoi.so_o());
        // Cắt tia theo hộp lưới.
        let (mut t0, mut t1) = (0.0f32, dai);
        for k in 0..3 {
            let hi = g[k] + n[k] as f32 * o;
            if d[k] == 0.0 {
                if s[k] < g[k] || s[k] > hi {
                    return None;
                }
            } else {
                let (a, b) = ((g[k] - s[k]) / d[k], (hi - s[k]) / d[k]);
                t0 = t0.max(a.min(b));
                t1 = t1.min(a.max(b));
            }
        }
        if !(t0 <= t1) {
            return None;
        }
        let p0 = s + t0 * d;
        let mut c = self.luoi.o_cua(p0).map(|x| x.max(0));
        (0..3).for_each(|k| c[k] = c[k].min(n[k] as i32 - 1));
        let (mut buoc, mut t_max, mut t_delta) = ([0i32; 3], [f32::INFINITY; 3], [f32::INFINITY; 3]);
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
        let mut tot: Option<(f32, usize)> = None;
        loop {
            for &ti in self.luoi.tam_trong_o(c) {
                let ti = ti as usize;
                if ti == bo {
                    continue;
                }
                let [a, b, cc] = self.tam[ti].map(|i| self.dinh[i as usize]);
                if let Some(t) = cat_t(s, d, a, b, cc).filter(|&t| t <= dai) {
                    if tot.is_none_or(|(bt, bi)| t < bt || (t == bt && ti < bi)) {
                        tot = Some((t, ti));
                    }
                }
            }
            let k = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] { 0 } else if t_max[1] <= t_max[2] { 1 } else { 2 };
            // Chạm tốt nhất đã nằm trước biên ra của ô → không ô sau nào gần hơn.
            if tot.is_some_and(|(t, _)| t <= t_max[k]) || t_max[k] > t1 {
                return tot;
            }
            c[k] += buoc[k];
            if c[k] < 0 || c[k] >= n[k] as i32 {
                return tot;
            }
            t_max[k] += t_delta[k];
        }
    }

    /// Khoảng tới chạm đầu nếu đó là tam giác thân đi vào thân; không thì None.
    fn vao_than(&self, s: Vec3, d: Vec3, bo: usize) -> Option<f32> {
        let (t, ti) = self.cham_dau(s, d, TAM_DO, bo)?;
        if ti >= self.so_than {
            return None;
        }
        let [a, b, c] = self.tam[ti].map(|i| self.dinh[i as usize]);
        ((b - a).cross(c - a).dot(d) < 0.0).then_some(t)
    }
}

/// Cờ LẬT mỗi tam giác của mỗi mảnh áo: true = pháp tuyến theo chiều quấn hướng VÀO phía thân (mặt +n là mặt
/// trong). Tam giác suy biến → không lật. Áo rỗng → rỗng.
pub fn co_lat(than: LuoiMuon, ao: &[LuoiMuon]) -> Vec<Vec<bool>> {
    let mut dinh: Vec<Vec3> = than.0.to_vec();
    let mut tam: Vec<[u32; 3]> = than.1.to_vec();
    let mut dau = Vec::with_capacity(ao.len());
    for m in ao {
        let goc = dinh.len() as u32;
        dau.push(tam.len());
        dinh.extend_from_slice(m.0);
        tam.extend(m.1.iter().map(|t| t.map(|i| i + goc)));
    }
    if tam.len() == than.1.len() {
        return ao.iter().map(|m| vec![false; m.1.len()]).collect();
    }
    let luoi = LuoiBam::dung(&dinh, &tam, 0.0);
    let g = Gop { dinh, tam, so_than: than.1.len(), luoi };
    ao.iter()
        .zip(&dau)
        .map(|(m, &d0)| {
            (0..m.1.len())
                .map(|k| {
                    let ti = d0 + k;
                    let [a, b, c] = g.tam[ti].map(|i| g.dinh[i as usize]);
                    let n = (b - a).cross(c - a).normalize_or_zero();
                    if n == Vec3::ZERO {
                        return false;
                    }
                    let tam_c = (a + b + c) / 3.0;
                    match (g.vao_than(tam_c, n, ti), g.vao_than(tam_c, -n, ti)) {
                        (Some(tc), Some(tn)) => tc < tn,
                        (Some(_), None) => true,
                        _ => false,
                    }
                })
                .collect()
        })
        .collect()
}
