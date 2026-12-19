//! Bộ giải làm trơn trường véc-tơ trên lưới (Laplace + ràng buộc mềm), dùng chung (bám mặt, vải rộng).
//! Giải (L + κ·diag(rang))·D = κ·diag(rang)·δ, L = Laplace đồ thị (trọng số 1, hoặc `dat_trong_so`) trên ĐẠI DIỆN đỉnh trùng
//! (đường may dùng chung một ẩn). CG tiền điều kiện Jacobi, ba thành phần x/y/z chạy song hành (mỗi thành phần có
//! α, β riêng), số học f64, tổng theo thứ tự chỉ số cố định → lặp lại từng bit. `d` vào = khởi động ấm (khung trước).
//! Dừng khi Σ|r|² ≤ `sai_so`·Σ|b|² (từng thành phần) hoặc hết `vong_cg` vòng. Mỗi vòng O(số cạnh).
use crate::kieu::Vec3;
use xuong_kieu::kieu::DVec3;

/// Laplace đồ thị của lưới: CSR kề đỉnh (gộp đại diện đỉnh trùng), bậc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LapLuoi {
    pub n: usize,
    /// `dai[i]` = đại diện của đỉnh i (chính i nếu không gộp).
    dai: Vec<u32>,
    ct: Vec<u32>,
    ke: Vec<u32>,
    /// Trọng số cạnh theo từng ô CSR (rỗng = mọi cạnh 1).
    wk: Vec<f32>,
}

impl LapLuoi {
    /// `tam` = tam giác (chỉ số ngoài [0, n) bị bỏ qua); `dai_dien[i]` = đại diện đỉnh trùng của i.
    pub fn moi(n: usize, tam: &[[u32; 3]], dai_dien: Option<&[u32]>) -> LapLuoi {
        let dai: Vec<u32> = match dai_dien {
            Some(d) if d.len() == n => d.to_vec(),
            _ => (0..n as u32).collect(),
        };
        let mut c: Vec<(u32, u32)> = tam
            .iter()
            .flat_map(|t| (0..3).map(move |k| (t[k], t[(k + 1) % 3])))
            .filter(|e| (e.0 as usize) < n && (e.1 as usize) < n)
            .map(|(a, b)| (dai[a as usize], dai[b as usize]))
            .filter(|e| e.0 != e.1)
            .flat_map(|(a, b)| [(a, b), (b, a)])
            .collect();
        c.sort_unstable();
        c.dedup();
        let mut ct = vec![0u32; n + 1];
        c.iter().for_each(|e| ct[e.0 as usize + 1] += 1);
        (0..n).for_each(|i| ct[i + 1] += ct[i]);
        LapLuoi { n, dai, ct, ke: c.into_iter().map(|e| e.1).collect(), wk: Vec::new() }
    }

    fn ke(&self, i: usize) -> &[u32] {
        &self.ke[self.ct[i] as usize..self.ct[i + 1] as usize]
    }

    /// Các ô CSR (i, j) theo thứ tự lưu — thứ tự của `dat_trong_so`.
    pub fn o(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (0..self.n).flat_map(move |i| self.ke(i).iter().map(move |&j| (i as u32, j)))
    }

    /// Đặt trọng số cạnh: `f(a, b)` (a < b, đối xứng); giá trị không hữu hạn / âm → 0.
    pub fn dat_trong_so(&mut self, f: impl Fn(u32, u32) -> f32) {
        let w: Vec<f32> = self.o().map(|(i, j)| f(i.min(j), i.max(j))).collect();
        self.dat_trong_so_o(w);
    }

    /// Đặt trọng số theo từng ô CSR (thứ tự `o()`, phải đối xứng); không hữu hạn / âm → 0.
    pub fn dat_trong_so_o(&mut self, w: impl IntoIterator<Item = f32>) {
        self.wk.clear();
        self.wk.extend(w.into_iter().map(|w| if w.is_finite() && w > 0.0 { w } else { 0.0 }));
        assert_eq!(self.wk.len(), self.ke.len(), "dat_trong_so_o: số ô khác CSR");
    }

    /// Trọng số các ô kề của i (cùng thứ tự `ke(i)`), None = mọi cạnh 1.
    fn wk(&self, i: usize) -> Option<&[f32]> {
        (!self.wk.is_empty()).then(|| &self.wk[self.ct[i] as usize..self.ct[i + 1] as usize])
    }

    /// Bậc có trọng số của i.
    fn bac(&self, i: usize) -> f64 {
        self.wk(i).map_or(self.ke(i).len() as f64, |w| w.iter().map(|&x| x as f64).sum())
    }

    /// Đại diện đỉnh trùng của từng đỉnh.
    pub fn dai(&self) -> &[u32] {
        &self.dai
    }

    /// Cạnh duy nhất (a < b, trên đại diện), thứ tự tăng — cùng tập cạnh với L.
    pub fn canh(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (0..self.n).flat_map(move |i| self.ke(i).iter().filter(move |&&j| j as usize > i).map(move |&j| (i as u32, j)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoLap {
    pub kappa: f32,
    pub vong_cg: u32,
    pub sai_so: f32,
}

impl Default for ThamSoLap {
    fn default() -> Self {
        ThamSoLap { kappa: 100.0, vong_cg: 40, sai_so: 1e-7 }
    }
}

/// Bộ nhớ tạm (x, b, r, z, p, Ap, đường chéo) — không cấp phát lại giữa các khung.
#[derive(Clone, Debug, Default)]
pub struct NhoLap {
    x: Vec<DVec3>,
    b: Vec<DVec3>,
    r: Vec<DVec3>,
    z: Vec<DVec3>,
    p: Vec<DVec3>,
    ap: Vec<DVec3>,
    cheo: Vec<f64>,
    w: Vec<f64>,
}

/// a/b theo thành phần (b ≤ 0 → 0).
fn chia(a: DVec3, b: DVec3) -> DVec3 {
    let c = |a: f64, b: f64| if b > 0.0 { a / b } else { 0.0 };
    DVec3::new(c(a.x, b.x), c(a.y, b.y), c(a.z, b.z))
}

/// Tổng theo thành phần của a⊙b, thứ tự chỉ số cố định.
fn cham(a: &[DVec3], b: &[DVec3]) -> DVec3 {
    a.iter().zip(b).fold(DVec3::ZERO, |s, (x, y)| s + *x * *y)
}

/// y = (L + diag(w))·x trên đại diện (đỉnh không phải đại diện: 0); `w` đã nhân κ.
fn nhan(l: &LapLuoi, w: &[f64], x: &[DVec3], y: &mut [DVec3]) {
    for i in 0..l.n {
        if l.dai[i] as usize != i {
            y[i] = DVec3::ZERO;
            continue;
        }
        let lg = l.ke(i);
        let s = match l.wk(i) {
            None => lg.iter().fold(DVec3::ZERO, |s, &j| s + x[j as usize]),
            Some(wk) => lg.iter().zip(wk).fold(DVec3::ZERO, |s, (&j, &c)| s + x[j as usize] * c as f64),
        };
        y[i] = x[i] * (l.bac(i) + w[i]) - s;
    }
}

/// Giải (L + κ·diag(rang))·D = κ·diag(rang)·delta cho trường véc-tơ; `d` vào = khởi động ấm. Trả số vòng CG.
/// Không có đỉnh ràng nào (hoặc δ ràng = 0) → D = 0, trả 0.
pub fn giai_man(l: &LapLuoi, rang: &[bool], delta: &[Vec3], ts: &ThamSoLap, d: &mut [Vec3], nho: &mut NhoLap) -> u32 {
    let n = l.n;
    assert!(rang.len() == n && delta.len() == n && d.len() == n, "giai_man: độ dài khác số đỉnh lưới");
    let k = ts.kappa as f64;
    (nho.w.clear(), nho.w.resize(n, 0.0), nho.b.clear(), nho.b.resize(n, DVec3::ZERO));
    // Ràng của nhóm đỉnh trùng gom về đại diện: δ lấy từ đỉnh ràng có chỉ số nhỏ nhất của nhóm.
    for i in 0..n {
        let r = l.dai[i] as usize;
        if rang[i] && nho.w[r] == 0.0 && delta[i].is_finite() {
            nho.w[r] = k;
            nho.b[r] = delta[i].as_dvec3() * k;
        }
    }
    cg(l, ts, d, nho)
}

/// Dạng tổng quát: (L + κ·diag(w))·D = vp, chỉ đọc `w`, `vp` ở đỉnh đại diện. `d` vào = khởi động ấm. Trả số vòng CG.
/// vp = 0 → D = 0, trả 0.
pub fn giai_tq(l: &LapLuoi, w: &[f32], vp: &[Vec3], ts: &ThamSoLap, d: &mut [Vec3], nho: &mut NhoLap) -> u32 {
    let n = l.n;
    assert!(w.len() == n && vp.len() == n && d.len() == n, "giai_tq: độ dài khác số đỉnh lưới");
    let k = ts.kappa as f64;
    let rep = |i: usize| l.dai[i] as usize == i;
    nho.w.clear();
    nho.w.extend((0..n).map(|i| if rep(i) && w[i].is_finite() { w[i].max(0.0) as f64 * k } else { 0.0 }));
    nho.b.clear();
    nho.b.extend((0..n).map(|i| if rep(i) && vp[i].is_finite() { vp[i].as_dvec3() } else { DVec3::ZERO }));
    cg(l, ts, d, nho)
}

/// CG tiền điều kiện Jacobi trên (L + diag(nho.w))·x = nho.b.
fn cg(l: &LapLuoi, ts: &ThamSoLap, d: &mut [Vec3], nho: &mut NhoLap) -> u32 {
    let n = l.n;
    let z0 = DVec3::ZERO;
    for v in [&mut nho.x, &mut nho.r, &mut nho.z, &mut nho.p, &mut nho.ap] {
        (v.clear(), v.resize(n, z0));
    }
    let bb = cham(&nho.b, &nho.b);
    if bb == z0 {
        d.iter_mut().for_each(|x| *x = Vec3::ZERO);
        return 0;
    }
    nho.cheo.clear();
    nho.cheo.extend((0..n).map(|i| {
        let c = l.bac(i) + nho.w[i];
        if c > 0.0 && l.dai[i] as usize == i { 1.0 / c } else { 0.0 }
    }));
    for i in 0..n {
        let x = d[l.dai[i] as usize];
        nho.x[i] = if l.dai[i] as usize == i && x.is_finite() { x.as_dvec3() } else { z0 };
    }
    nhan(l, &nho.w, &nho.x, &mut nho.ap);
    for i in 0..n {
        nho.r[i] = if l.dai[i] as usize == i { nho.b[i] - nho.ap[i] } else { z0 };
        nho.z[i] = nho.r[i] * nho.cheo[i];
    }
    nho.p.copy_from_slice(&nho.z);
    let nguong = bb * ts.sai_so as f64;
    let xong = |rr: DVec3| rr.x <= nguong.x && rr.y <= nguong.y && rr.z <= nguong.z;
    let mut rz = cham(&nho.r, &nho.z);
    let mut vong = 0u32;
    while vong < ts.vong_cg && !xong(cham(&nho.r, &nho.r)) {
        nhan(l, &nho.w, &nho.p, &mut nho.ap);
        let pap = cham(&nho.p, &nho.ap);
        let al = chia(rz, pap);
        for i in 0..n {
            nho.x[i] += al * nho.p[i];
            nho.r[i] -= al * nho.ap[i];
            nho.z[i] = nho.r[i] * nho.cheo[i];
        }
        let rz2 = cham(&nho.r, &nho.z);
        let be = chia(rz2, rz);
        rz = rz2;
        nho.p.iter_mut().zip(&nho.z).for_each(|(p, z)| *p = *z + be * *p);
        vong += 1;
    }
    for i in 0..n {
        d[i] = nho.x[l.dai[i] as usize].as_vec3();
    }
    vong
}

#[cfg(test)]
mod test {
    use super::*;

    /// Dải lưới m×2 hàng (chuỗi tam giác) dọc trục x.
    fn dai_luoi(m: u32) -> (usize, Vec<[u32; 3]>) {
        (2 * m as usize, (0..m - 1).flat_map(|i| [[i, i + 1, m + i + 1], [i, m + i + 1, m + i]]).collect())
    }

    fn ca(m: u32) -> (LapLuoi, Vec<bool>, Vec<Vec3>) {
        let (n, t) = dai_luoi(m);
        let l = LapLuoi::moi(n, &t, None);
        let (mut rang, mut delta, m) = (vec![false; n], vec![Vec3::ZERO; n], m as usize);
        for (i, v) in [(0, 0.09 * Vec3::Z), (m, 0.09 * Vec3::Z), (m - 1, 0.01 * Vec3::X), (2 * m - 1, 0.01 * Vec3::X)] {
            (rang[i], delta[i]) = (true, v);
        }
        (l, rang, delta)
    }

    #[test]
    fn hoi_tu_phan_du_nho_ca_co_trong_so() {
        let m = 20;
        let (mut l, rang, delta) = ca(m);
        for lan in 0..2 {
            if lan == 1 {
                l.dat_trong_so(|a, b| 1.0 + ((a * 7 + b) % 5) as f32);
            }
            let ts = ThamSoLap { kappa: 1e4, vong_cg: 200, sai_so: 1e-20 };
            let mut d = vec![Vec3::ZERO; l.n];
            let v = giai_man(&l, &rang, &delta, &ts, &mut d, &mut NhoLap::default());
            assert!(v > 0 && v < 200, "vong {v}");
            let (x, mut y): (Vec<DVec3>, _) = (d.iter().map(|p| p.as_dvec3()).collect(), vec![DVec3::ZERO; l.n]);
            nhan(&l, &rang.iter().map(|&r| if r { 1e4 } else { 0.0 }).collect::<Vec<_>>(), &x, &mut y);
            for i in 0..l.n {
                let b = if rang[i] { delta[i].as_dvec3() * 1e4 } else { DVec3::ZERO };
                assert!((y[i] - b).length() < 1e-2, "{lan} {i}: {:?} vs {b:?}", y[i]);
            }
            // Nghiệm trơn: đầu ràng gần đúng δ, giữa nằm giữa hai đầu.
            assert!((d[0] - delta[0]).length() < 1e-4 && d[m as usize / 2].z > 0.0 && d[m as usize / 2].z < 0.09);
        }
    }

    #[test]
    fn tat_dinh_tung_bit() {
        let (l, rang, delta) = ca(30);
        let (ts, mut a, mut b) = (ThamSoLap::default(), vec![Vec3::ZERO; l.n], vec![Vec3::ZERO; l.n]);
        let va = giai_man(&l, &rang, &delta, &ts, &mut a, &mut NhoLap::default());
        let vb = giai_man(&l, &rang, &delta, &ts, &mut b, &mut NhoLap::default());
        assert_eq!(va, vb);
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_array().map(f32::to_bits) == y.to_array().map(f32::to_bits)));
    }

    #[test]
    fn khoi_dong_am_giam_so_vong() {
        let (l, rang, mut delta) = ca(60);
        let ts = ThamSoLap { kappa: 100.0, vong_cg: 500, sai_so: 1e-10 };
        let (mut d, mut nho) = (vec![Vec3::ZERO; l.n], NhoLap::default());
        let lanh = giai_man(&l, &rang, &delta, &ts, &mut d, &mut nho);
        delta.iter_mut().for_each(|x| *x *= 1.01);
        let am = giai_man(&l, &rang, &delta, &ts, &mut d, &mut nho);
        assert!(am < lanh, "am {am} lanh {lanh}");
    }

    #[test]
    fn dinh_trung_dung_chung_dai_dien_va_khong_rang_tra_0() {
        // Hai tam giác rời nối qua cặp đỉnh trùng (2 ≡ 3).
        let l = LapLuoi::moi(6, &[[0u32, 1, 2], [3, 4, 5]], Some(&[0u32, 1, 2, 2, 4, 5]));
        let (mut rang, mut delta, mut d) = (vec![false; 6], vec![Vec3::ZERO; 6], vec![Vec3::ZERO; 6]);
        (rang[0], delta[0]) = (true, Vec3::X);
        giai_man(&l, &rang, &delta, &ThamSoLap { kappa: 1e4, vong_cg: 100, sai_so: 1e-16 }, &mut d, &mut NhoLap::default());
        assert_eq!(d[2], d[3]);
        assert!((d[5].x - 1.0).abs() < 1e-3, "{:?}", d[5]);
        let mut e = vec![Vec3::ONE; 6];
        assert_eq!(giai_man(&l, &vec![false; 6], &delta, &ThamSoLap::default(), &mut e, &mut NhoLap::default()), 0);
        assert!(e.iter().all(|x| *x == Vec3::ZERO));
    }
}
