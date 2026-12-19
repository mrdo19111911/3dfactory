//! Lưới băm ĐỀU cho tam giác (thay BVH, không crate ngoài) — mục TOC-1.4.
//! Ô lập phương cạnh `o`, gốc `goc` (góc nhỏ của hộp bao), `n` ô mỗi trục. Danh sách tam giác theo ô dạng
//! CSR, ô đánh số `x + n.x·(y + n.y·z)`; trong một ô chỉ số tam giác TĂNG DẦN (không HashMap → lặp lại bit).
//! `KcLuoi` nay dùng cây hộp bao (`cay_bao`); lưới băm giữ làm tiện ích công khai.

use crate::kieu::Vec3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuoiBam {
    goc: Vec3,
    o: f32,
    n: [u32; 3],
    con_tro: Vec<u32>,
    ds: Vec<u32>,
}

/// Cạnh ô tự chọn: 2× cạnh trung bình; hỏng (0/NaN) → cạnh lớn nhất của hộp, hoặc 1.
fn canh_o_tu_chon(dinh: &[Vec3], tam: &[[u32; 3]], co: Vec3) -> f32 {
    let mut tong = 0.0f64;
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        tong += ((b - a).length() + (c - b).length() + (a - c).length()) as f64;
    }
    let o = (2.0 * tong / (3.0 * tam.len() as f64)) as f32;
    if o > 0.0 && o.is_finite() {
        o
    } else if co.max_element() > 0.0 {
        co.max_element()
    } else {
        1.0
    }
}

impl LuoiBam {
    /// Dựng lưới: mỗi tam giác vào mọi ô mà HỘP BAO của nó chạm. `o ≤ 0` → tự chọn cạnh ô (khoảng 2× cạnh
    /// tam giác trung bình, giới hạn tổng số ô). Lưới rỗng → lưới 0 ô (`tam_trong_o` luôn rỗng).
    pub fn dung(dinh: &[Vec3], tam: &[[u32; 3]], o: f32) -> LuoiBam {
        if tam.is_empty() {
            return LuoiBam { o: if o > 0.0 { o } else { 1.0 }, ..Default::default() };
        }
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for t in tam {
            for &i in t {
                lo = lo.min(dinh[i as usize]);
                hi = hi.max(dinh[i as usize]);
            }
        }
        let co = hi - lo;
        let mut o = if o > 0.0 && o.is_finite() { o } else { canh_o_tu_chon(dinh, tam, co) };
        // Giới hạn tổng số ô (tránh bùng bộ nhớ khi tam giác rất nhỏ so với hộp).
        let tran = ((8 * tam.len()) as u64).clamp(64, 1 << 24);
        let so = |o: f32| (co / o).floor().as_uvec3() + 1;
        while { let n = so(o); n.x as u64 * n.y as u64 * n.z as u64 > tran } {
            o *= 1.5;
        }
        let n = so(o).to_array();
        let mut l = LuoiBam { goc: lo, o, n, con_tro: Vec::new(), ds: Vec::new() };
        let tong = n[0] as usize * n[1] as usize * n[2] as usize;
        // Hai lượt CSR: đếm, cộng dồn, rồi rải (tam giác theo thứ tự → chỉ số tăng dần trong ô).
        let mut dem = vec![0u32; tong + 1];
        l.moi_o_cua_tam(dinh, tam, |c, _| dem[c + 1] += 1);
        for i in 0..tong {
            dem[i + 1] += dem[i];
        }
        let mut ds = vec![0u32; dem[tong] as usize];
        let mut vi_tri = dem.clone();
        l.moi_o_cua_tam(dinh, tam, |c, t| {
            ds[vi_tri[c] as usize] = t;
            vi_tri[c] += 1;
        });
        l.con_tro = dem;
        l.ds = ds;
        l
    }

    /// Gọi `f(ô, tam giác)` cho mọi ô mà hộp bao tam giác chạm (theo thứ tự tam giác).
    fn moi_o_cua_tam(&self, dinh: &[Vec3], tam: &[[u32; 3]], mut f: impl FnMut(usize, u32)) {
        for (ti, t) in tam.iter().enumerate() {
            let [a, b, c] = t.map(|i| dinh[i as usize]);
            let (i0, i1) = (self.o_kep(a.min(b).min(c)), self.o_kep(a.max(b).max(c)));
            for z in i0[2]..=i1[2] {
                for y in i0[1]..=i1[1] {
                    for x in i0[0]..=i1[0] {
                        f(self.chi_so_o([x, y, z]), ti as u32);
                    }
                }
            }
        }
    }

    /// Ô chứa `p`, kẹp vào trong lưới.
    fn o_kep(&self, p: Vec3) -> [i32; 3] {
        let q = self.o_cua(p);
        [0, 1, 2].map(|k| q[k].clamp(0, self.n[k] as i32 - 1))
    }

    fn chi_so_o(&self, o: [i32; 3]) -> usize {
        o[0] as usize + self.n[0] as usize * (o[1] as usize + self.n[1] as usize * o[2] as usize)
    }

    /// Góc nhỏ của lưới (hệ thế giới).
    pub fn goc(&self) -> Vec3 { self.goc }

    /// Cạnh ô (mét).
    pub fn canh_o(&self) -> f32 { self.o }

    /// Số ô theo x, y, z.
    pub fn so_o(&self) -> [u32; 3] { self.n }

    /// Ô chứa điểm `p` (có thể nằm ngoài lưới: âm hoặc ≥ n).
    pub fn o_cua(&self, p: Vec3) -> [i32; 3] {
        let q = ((p - self.goc) / self.o).floor();
        [q.x as i32, q.y as i32, q.z as i32]
    }

    /// Các tam giác (tăng dần) trong ô `o`; ô ngoài lưới → rỗng.
    pub fn tam_trong_o(&self, o: [i32; 3]) -> &[u32] {
        if (0..3).any(|k| o[k] < 0 || o[k] >= self.n[k] as i32) {
            return &self.ds[..0];
        }
        let c = self.chi_so_o(o);
        &self.ds[self.con_tro[c] as usize..self.con_tro[c + 1] as usize]
    }

    /// Tìm gần nhất theo VÒNG mở rộng quanh ô (kẹp) chứa `p`. `thu(t)` xét tam giác t, trả khoảng cách²
    /// tốt nhất hiện có; bỏ ô xa hơn, dừng khi mọi ô chưa duyệt xa hơn. Tam giác có thể bị gọi nhiều lần.
    pub fn tim_gan(&self, p: Vec3, mut thu: impl FnMut(u32) -> f32) {
        if self.ds.is_empty() {
            return;
        }
        let c = self.o_kep(p);
        let mut tot = f32::INFINITY;
        for k in 0i32.. {
            let lo = [0, 1, 2].map(|a| (c[a] - k).max(0));
            let hi = [0, 1, 2].map(|a| (c[a] + k).min(self.n[a] as i32 - 1));
            for z in lo[2]..=hi[2] {
                for y in lo[1]..=hi[1] {
                    if (z - c[2]).abs() == k || (y - c[1]).abs() == k {
                        for x in lo[0]..=hi[0] {
                            tot = self.xet_o(p, [x, y, z], tot, &mut thu);
                        }
                        continue;
                    }
                    // Hàng trong lõi (k > 0): chỉ hai ô ở mép x = c ± k (nếu còn trong lưới).
                    if c[0] - k >= 0 {
                        tot = self.xet_o(p, [c[0] - k, y, z], tot, &mut thu);
                    }
                    if c[0] + k <= hi[0] {
                        tot = self.xet_o(p, [c[0] + k, y, z], tot, &mut thu);
                    }
                }
            }
            match self.can_duoi_ngoai(p, c, k) {
                Some(b) if !(tot < b * b) => {}
                _ => return,
            }
        }
    }

    /// Xét một ô: bỏ nếu hộp ô xa hơn `tot`; trả `tot` mới.
    fn xet_o(&self, p: Vec3, o: [i32; 3], tot: f32, thu: &mut impl FnMut(u32) -> f32) -> f32 {
        let ds = self.tam_trong_o(o);
        if ds.is_empty() {
            return tot;
        }
        let lo = self.goc + Vec3::new(o[0] as f32, o[1] as f32, o[2] as f32) * self.o;
        let d = (lo - p).max(p - (lo + self.o)).max(Vec3::ZERO);
        if d.length_squared() > tot {
            return tot;
        }
        let mut t = tot;
        for &i in ds {
            t = thu(i);
        }
        t
    }

    /// Cận dưới khoảng cách từ `p` tới các ô CHƯA duyệt sau vòng `k` (None = đã duyệt hết lưới).
    fn can_duoi_ngoai(&self, p: Vec3, c: [i32; 3], k: i32) -> Option<f32> {
        let (mut b, mut con) = (f32::INFINITY, false);
        for a in 0..3 {
            let g = self.goc[a];
            if c[a] - k > 0 {
                b = b.min((p[a] - (g + (c[a] - k) as f32 * self.o)).max(0.0));
                con = true;
            }
            if c[a] + k < self.n[a] as i32 - 1 {
                b = b.min(((g + (c[a] + k + 1) as f32 * self.o) - p[a]).max(0.0));
                con = true;
            }
        }
        con.then_some(b)
    }
}
