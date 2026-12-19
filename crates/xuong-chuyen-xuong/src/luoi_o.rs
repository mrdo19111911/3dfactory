//! Lưới ô đều trên các tam giác của một bề mặt: tìm điểm gần nhất (tam giác + toạ độ trọng tâm), có lọc tam giác.
//!
//! Vì sao không dùng `xuong_va_cham::KcHop`: nó hàn đỉnh + vá lỗ (đổi chỉ số tam giác) và chỉ trả điểm, không trả
//! tam giác / toạ độ trọng tâm, cũng không lọc được theo pháp tuyến. Ở đây mỗi đỉnh mới nằm sát mặt cũ nên tìm
//! theo vành ô quanh điểm chỉ chạm vài ô; dừng ngay khi vành kế tiếp chắc chắn xa hơn kết quả đang có.

use crate::tam_giac;
use glam::Vec3;

/// Tối đa số ô (giới hạn bộ nhớ khi lưới thưa trải rộng).
const O_TOI_DA: f64 = 4.0e6;

/// Một lần trúng: tam giác `tam`, toạ độ trọng tâm theo 3 đỉnh của nó, bình phương khoảng cách.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trung {
    pub tam: u32,
    pub bary: [f32; 3],
    pub d2: f32,
}

/// Lưới ô đều (CSR: ô → danh sách tam giác chạm hộp bao của nó), mượn đỉnh / tam giác của người gọi.
pub struct LuoiO<'a> {
    dinh: &'a [Vec3],
    tam: &'a [[u32; 3]],
    goc: Vec3,
    h: f32,
    n: [i64; 3],
    con_tro: Vec<u32>,
    ds: Vec<u32>,
}

impl<'a> LuoiO<'a> {
    /// Dựng lưới ô; cạnh ô ≈ cỡ trung bình hộp bao tam giác. Tam giác có chỉ số ngoài `dinh` bị bỏ qua.
    pub fn moi(dinh: &'a [Vec3], tam: &'a [[u32; 3]]) -> LuoiO<'a> {
        let n_d = dinh.len();
        let hop_le = |t: &[u32; 3]| t.iter().all(|&i| (i as usize) < n_d);
        let hop = |t: &[u32; 3]| {
            let [a, b, c] = t.map(|i| dinh[i as usize]);
            (a.min(b).min(c), a.max(b).max(c))
        };
        let (mut lo, mut hi, mut tong, mut dem) = (Vec3::INFINITY, Vec3::NEG_INFINITY, 0.0f64, 0usize);
        for t in tam.iter().filter(|t| hop_le(t)) {
            let (a, b) = hop(t);
            lo = lo.min(a);
            hi = hi.max(b);
            tong += (b - a).max_element() as f64;
            dem += 1;
        }
        if dem == 0 {
            return LuoiO { dinh, tam, goc: Vec3::ZERO, h: 1.0, n: [1; 3], con_tro: vec![0, 0], ds: Vec::new() };
        }
        let co = (hi - lo).max(Vec3::splat(1e-6));
        let mut h = ((tong / dem as f64) as f32).max(co.max_element() * 1e-4).max(1e-6);
        while (co / h).ceil().to_array().iter().map(|&x| x as f64 + 1.0).product::<f64>() > O_TOI_DA {
            h *= 1.25;
        }
        let n = (co / h).ceil().to_array().map(|x| (x as i64).max(1));
        let mut lo_o = LuoiO { dinh, tam, goc: lo, h, n, con_tro: Vec::new(), ds: Vec::new() };
        let so_o = (n[0] * n[1] * n[2]) as usize;
        // Hai lượt (đếm rồi điền) theo thứ tự tam giác ⇒ danh sách mỗi ô tăng dần, tất định.
        let mut dem_o = vec![0u32; so_o + 1];
        lo_o.moi_o_cua_tam(|o, _| dem_o[o + 1] += 1);
        for i in 0..so_o {
            dem_o[i + 1] += dem_o[i];
        }
        let mut ds = vec![0u32; dem_o[so_o] as usize];
        let mut dien = dem_o.clone();
        lo_o.moi_o_cua_tam(|o, t| {
            ds[dien[o] as usize] = t;
            dien[o] += 1;
        });
        lo_o.con_tro = dem_o;
        lo_o.ds = ds;
        lo_o
    }

    /// Gọi `f(ô, tam giác)` cho mọi ô mà hộp bao của mỗi tam giác hợp lệ chạm tới.
    fn moi_o_cua_tam(&self, mut f: impl FnMut(usize, u32)) {
        for (ti, t) in self.tam.iter().enumerate() {
            if !t.iter().all(|&i| (i as usize) < self.dinh.len()) {
                continue;
            }
            let [a, b, c] = t.map(|i| self.dinh[i as usize]);
            let (o0, o1) = (self.o_kep(a.min(b).min(c)), self.o_kep(a.max(b).max(c)));
            for z in o0[2]..=o1[2] {
                for y in o0[1]..=o1[1] {
                    for x in o0[0]..=o1[0] {
                        f(self.chi_so(x, y, z), ti as u32);
                    }
                }
            }
        }
    }

    /// Toạ độ ô của `p` (không kẹp: có thể nằm ngoài lưới).
    fn o(&self, p: Vec3) -> [i64; 3] {
        ((p - self.goc) / self.h).floor().to_array().map(|x| x as i64)
    }

    fn o_kep(&self, p: Vec3) -> [i64; 3] {
        let o = self.o(p);
        [0, 1, 2].map(|k| o[k].clamp(0, self.n[k] - 1))
    }

    fn chi_so(&self, x: i64, y: i64, z: i64) -> usize {
        ((z * self.n[1] + y) * self.n[0] + x) as usize
    }

    /// Tam giác gần `p` nhất trong số tam giác thoả `loc`, cách `p` không quá `ban_kinh`; không có → None.
    /// Hoà khoảng cách: giữ tam giác gặp trước (thứ tự duyệt cố định ⇒ tất định).
    pub fn gan_nhat(&self, p: Vec3, ban_kinh: f32, loc: impl Fn(u32) -> bool) -> Option<Trung> {
        let c = self.o(p);
        let r0 = (0..3).map(|k| (-c[k]).max(c[k] - (self.n[k] - 1)).max(0)).max().unwrap_or(0);
        let r_max = (0..3).map(|k| c[k].abs().max((c[k] - (self.n[k] - 1)).abs())).max().unwrap_or(0);
        let r2 = ban_kinh * ban_kinh;
        let mut tot: Option<Trung> = None;
        for r in r0..=r_max {
            // Mọi ô ở vành r cách p ít nhất (r − 1)·h.
            let can = (r - 1).max(0) as f32 * self.h;
            if can > ban_kinh || tot.is_some_and(|t| t.d2 <= can * can) {
                break;
            }
            self.duyet_vanh(c, r, |ti| {
                if !loc(ti) {
                    return;
                }
                let [a, b, cc] = self.tam[ti as usize].map(|i| self.dinh[i as usize]);
                let (d2, bary) = tam_giac::gan_nhat(p, a, b, cc);
                if d2 <= r2 && tot.is_none_or(|t| d2 < t.d2) {
                    tot = Some(Trung { tam: ti, bary, d2 });
                }
            });
        }
        tot
    }

    /// Gọi `f(tam giác)` cho mọi tam giác của các ô có khoảng cách Chebyshev đúng `r` tới ô `c` (đã cắt theo lưới).
    fn duyet_vanh(&self, c: [i64; 3], r: i64, mut f: impl FnMut(u32)) {
        let kep = |k: usize| ((c[k] - r).max(0), (c[k] + r).min(self.n[k] - 1));
        let ((x0, x1), (y0, y1), (z0, z1)) = (kep(0), kep(1), kep(2));
        let mut o = |x: i64, y: i64, z: i64| {
            let i = self.chi_so(x, y, z);
            for &t in &self.ds[self.con_tro[i] as usize..self.con_tro[i + 1] as usize] {
                f(t);
            }
        };
        for y in y0..=y1 {
            for x in x0..=x1 {
                if (x - c[0]).abs() == r || (y - c[1]).abs() == r {
                    for z in z0..=z1 {
                        o(x, y, z);
                    }
                } else {
                    for z in [c[2] - r, c[2] + r] {
                        if (z0..=z1).contains(&z) && (r > 0 || z == c[2]) {
                            o(x, y, z);
                        }
                    }
                }
            }
        }
    }
}
