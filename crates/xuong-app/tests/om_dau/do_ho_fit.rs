//! Thước "lộ da DO ĐẶT TÓC" (ho_fit), thay dải cố định 25–40 mm dưới đỉnh (ăn vào trán khi chân tóc nâng).
//! 1. Trên ĐẦU MẪU (sau M, chưa Δy; tóc đặt bằng M, chưa đẩy): điểm = tâm tam giác da đầu mẫu (trọng số diện tích), pháp tuyến
//!    quay ra xa tâm O; "được che" = trên tia pháp tuyến (≤ 150 mm) có tam giác tóc alpha ≥ 0,5 (đúng phép thử của `do_da_ho`).
//! 2. Mỗi điểm che p → q = điểm gần nhất trên da nhân vật của f(p) (T: f = id; mới: f = dời Δy + chiếu xuyên tâm); pháp tuyến da tại q
//!    = gradient trường da ở q + 2 mm·n_mẫu (ngay trên mặt gradient không xác định).
//! 3. Thử che tại q với tóc ĐÃ đặt xong của biến thể. ho_fit% = diện tích(che trên mẫu, không che trên nv) / diện tích(che trên mẫu).
//! Vùng (a): y > mắt mẫu + 50 % (mắt → đỉnh mẫu); vùng (b): mọi điểm che trên mẫu cao hơn cằm mẫu. ho_mau% = phần KHÔNG che trong (a).
use std::collections::HashMap;
use xuong_kieu::kieu::{AnhRgba8, Vec2, Vec3};
use xuong_va_cham::kieu::TruongKc;

const O: f32 = 0.004;
const TMAX: f32 = 0.15;

/// Lưới tóc để bắn tia (chép logic `thung_toc::Toc`, vì hàm ở đó riêng tư).
pub struct TocFit<'a> {
    p: &'a [Vec3],
    uv: &'a [Vec2],
    tam: &'a [[u32; 3]],
    luoi: HashMap<[i32; 3], Vec<u32>>,
}

fn o(p: Vec3) -> [i32; 3] {
    [(p.x / O).floor() as i32, (p.y / O).floor() as i32, (p.z / O).floor() as i32]
}

impl<'a> TocFit<'a> {
    pub fn moi(p: &'a [Vec3], uv: &'a [Vec2], tam: &'a [[u32; 3]], y_min: f32) -> Self {
        let mut luoi: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, t) in tam.iter().enumerate() {
            let v = t.map(|k| p[k as usize]);
            let (lo, hi) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
            if hi.y < y_min || (hi - lo).max_element() > 0.3 { continue }
            let (a, b) = (o(lo), o(hi));
            for x in a[0]..=b[0] { for y in a[1]..=b[1] { for z in a[2]..=b[2] { luoi.entry([x, y, z]).or_default().push(i as u32) } } }
        }
        TocFit { p, uv, tam, luoi }
    }

    fn alpha(&self, anh: Option<&AnhRgba8>, i: usize, u: f32, v: f32) -> f32 {
        let (Some(a), true) = (anh, !self.uv.is_empty()) else { return 1.0 };
        let [a0, a1, a2] = self.tam[i].map(|k| self.uv[k as usize]);
        let q = a0 * (1.0 - u - v) + a1 * u + a2 * v;
        let (x, y) = ((q.x.rem_euclid(1.0) * a.rong as f32) as usize % a.rong as usize, (q.y.rem_euclid(1.0) * a.cao as f32) as usize % a.cao as usize);
        a.dl[(y * a.rong as usize + x) * 4 + 3] as f32 / 255.0
    }

    /// Có tam giác tóc alpha ≥ 0,5 trên tia a + t·d, t ∈ (0, TMAX]?
    pub fn che(&self, a: Vec3, d: Vec3, anh: Option<&AnhRgba8>) -> bool {
        let mut ung: Vec<u32> = Vec::new();
        let mut t = 0.0;
        while t <= TMAX + O {
            if let Some(v) = self.luoi.get(&o(a + d * t)) { ung.extend(v) }
            t += O * 0.5;
        }
        ung.sort_unstable();
        ung.dedup();
        ung.into_iter().any(|i| {
            let [p0, p1, p2] = self.tam[i as usize].map(|k| self.p[k as usize]);
            let (e1, e2) = (p1 - p0, p2 - p0);
            let h = d.cross(e2);
            let det = e1.dot(h);
            if det.abs() < 1e-14 { return false }
            let (s, inv) = (a - p0, 1.0 / det);
            let (u, q) = (s.dot(h) * inv, s.cross(e1));
            let (v, t) = (d.dot(q) * inv, e2.dot(q) * inv);
            (0.0..=1.0).contains(&u) && v >= 0.0 && u + v <= 1.0 && t > 0.0 && t <= TMAX && self.alpha(anh, i as usize, u, v) >= 0.5
        })
    }
}

/// Điểm mẫu da đầu mẫu: (tâm, pháp tuyến ra ngoài, diện tích, thuộc vùng a). Chỉ tam giác có tâm cao hơn `y_b`.
pub fn diem_mau(p: &[Vec3], tam: &[[u32; 3]], tam_o: Vec3, y_a: f32, y_b: f32) -> Vec<(Vec3, Vec3, f32, bool)> {
    tam.iter()
        .filter_map(|t| {
            let [a, b, c] = t.map(|k| p[k as usize]);
            let cen = (a + b + c) / 3.0;
            if cen.y <= y_b { return None }
            let x = (b - a).cross(c - a);
            let s = 0.5 * x.length();
            if !(s > 0.0) { return None }
            let mut n = x / (2.0 * s);
            if n.dot(cen - tam_o) < 0.0 { n = -n }
            Some((cen, n, s, cen.y > y_a))
        })
        .collect()
}

/// Kết quả một kiểu × biến thể: (ho_fit vùng a %, ho_fit vùng b %, ho_mau vùng a %, diện tích che a, b).
#[derive(Clone, Copy, Debug, Default)]
pub struct KqFit {
    pub fit_a: f32,
    pub fit_b: f32,
    pub ho_mau: f32,
    pub che_a: f32,
    pub che_b: f32,
}

/// `che_mau[i]` = điểm i được che trên đầu mẫu (tính một lần mỗi kiểu); `f` = ánh xạ điểm mẫu sang trước khi chiếu lên da.
pub fn ho_fit(ds: &[(Vec3, Vec3, f32, bool)], che_mau: &[bool], da: &dyn TruongKc, f: &dyn Fn(Vec3) -> Vec3, toc_nv: &TocFit, anh: Option<&AnhRgba8>) -> KqFit {
    let (mut tong_a, mut ho_a, mut che_a, mut che_b, mut mat_a, mut mat_b) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for ((p, nm, s, a), &cm) in ds.iter().zip(che_mau) {
        if *a {
            tong_a += s;
            if !cm { ho_a += s }
        }
        if !cm { continue }
        let x = f(*p);
        let (d, g) = da.kc(x);
        let q = x - g.normalize_or_zero() * d;
        // pháp tuyến da tại q: hướng gradient ở điểm cách da 2 mm (ngay trên da gradient không xác định)
        let n = da.kc(q + *nm * 0.002).1.normalize_or_zero();
        let thay = !toc_nv.che(q, n, anh);
        che_b += s;
        if thay { mat_b += s }
        if *a {
            che_a += s;
            if thay { mat_a += s }
        }
    }
    let pc = |x: f32, y: f32| if y > 0.0 { 100.0 * x / y } else { 0.0 };
    KqFit { fit_a: pc(mat_a, che_a), fit_b: pc(mat_b, che_b), ho_mau: pc(ho_a, tong_a), che_a, che_b }
}
