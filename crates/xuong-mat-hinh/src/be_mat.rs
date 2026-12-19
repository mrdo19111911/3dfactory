//! Bề mặt lưới để chiếu điểm về mặt (MAT-2.3, dùng cho trượt): tam giác quanh đỉnh (CSR), pháp tuyến đỉnh,
//! điểm gần nhất tìm bằng cách đi cục bộ từ một tam giác gợi ý (không quét toàn lưới).

use crate::khung_dinh::phap_tuyen;
use crate::kieu::Vec3;

/// Số bước đi cục bộ tối đa khi tìm tam giác gần nhất.
const SO_BUOC_DI: usize = 256;

/// Một điểm trên mặt: tam giác (chỉ số trong `BeMat::tam`), vị trí, toạ độ trọng tâm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiemMat {
    pub tam: u32,
    pub p: Vec3,
    pub bary: [f32; 3],
}

/// Lưới tĩnh dùng làm mặt dẫn. Tam giác có chỉ số đỉnh ngoài phạm vi bị bỏ.
#[derive(Clone, Debug)]
pub struct BeMat {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    /// Pháp tuyến đỉnh (trọng số diện tích, như `khung_dinh::phap_tuyen`).
    pub phap: Vec<Vec3>,
    /// Độ dài cạnh trung bình (mét) — thước đo bước trượt.
    pub canh_tb: f32,
    con_tro: Vec<u32>,
    quanh: Vec<u32>,
}

impl BeMat {
    /// Dựng từ đỉnh và tam giác.
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> BeMat {
        let n = dinh.len();
        let tam: Vec<[u32; 3]> = tam.iter().copied().filter(|t| t.iter().all(|&v| (v as usize) < n)).collect();
        let mut con_tro = vec![0u32; n + 1];
        for t in &tam {
            for &v in t {
                con_tro[v as usize + 1] += 1;
            }
        }
        for i in 0..n {
            con_tro[i + 1] += con_tro[i];
        }
        let (mut quanh, mut vt) = (vec![0u32; con_tro[n] as usize], con_tro.clone());
        for (k, t) in tam.iter().enumerate() {
            for &v in t {
                quanh[vt[v as usize] as usize] = k as u32;
                vt[v as usize] += 1;
            }
        }
        let (mut tong, mut dem) = (0f64, 0usize);
        for t in &tam {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let l = dinh[a as usize].distance(dinh[b as usize]);
                if l.is_finite() {
                    // Đỉnh NaN không được làm hỏng bước trượt của cả lưới.
                    tong += l as f64;
                    dem += 1;
                }
            }
        }
        let canh_tb = if dem > 0 { (tong / dem as f64) as f32 } else { 0.0 };
        BeMat { dinh: dinh.to_vec(), phap: phap_tuyen(dinh, &tam), tam, canh_tb, con_tro, quanh }
    }

    /// Tam giác chứa đỉnh `i`.
    pub fn tam_quanh(&self, i: usize) -> &[u32] {
        match (self.con_tro.get(i), self.con_tro.get(i + 1)) {
            (Some(&a), Some(&b)) => &self.quanh[a as usize..b as usize],
            _ => &[],
        }
    }

    /// Điểm trên mặt trùng đỉnh `i` (None nếu đỉnh lẻ, không thuộc tam giác nào).
    pub fn diem_dinh(&self, i: usize) -> Option<DiemMat> {
        let &k = self.tam_quanh(i).first()?;
        let t = self.tam[k as usize];
        let bary = t.map(|v| if v as usize == i { 1.0 } else { 0.0 });
        Some(DiemMat { tam: k, p: self.dinh[i], bary })
    }

    /// Điểm gần `p` nhất, đi cục bộ từ tam giác `goi_y` (sang tam giác chung đỉnh cho tới khi không gần hơn).
    pub fn chieu(&self, p: Vec3, goi_y: u32) -> Option<DiemMat> {
        let k0 = if (goi_y as usize) < self.tam.len() { goi_y } else if self.tam.is_empty() { return None } else { 0 };
        let mut tot = self.tren_tam(p, k0);
        for _ in 0..SO_BUOC_DI {
            let truoc = tot.tam;
            for v in self.tam[truoc as usize] {
                for &k in self.tam_quanh(v as usize) {
                    let d = self.tren_tam(p, k);
                    if d.p.distance_squared(p) < tot.p.distance_squared(p) {
                        tot = d;
                    }
                }
            }
            if tot.tam == truoc {
                break;
            }
        }
        Some(tot)
    }

    /// Pháp tuyến nội suy (trọng tâm) tại điểm trên mặt; suy biến → pháp tuyến mặt tam giác.
    pub fn phap_tai(&self, d: &DiemMat) -> Vec3 {
        let t = self.tam[d.tam as usize];
        let n: Vec3 = (0..3).map(|k| self.phap[t[k] as usize] * d.bary[k]).sum();
        n.try_normalize().unwrap_or_else(|| {
            let [a, b, c] = t.map(|v| self.dinh[v as usize]);
            (b - a).cross(c - a).try_normalize().unwrap_or(Vec3::Y)
        })
    }

    /// Điểm gần `p` nhất trên tam giác `k`.
    fn tren_tam(&self, p: Vec3, k: u32) -> DiemMat {
        let [a, b, c] = self.tam[k as usize].map(|v| self.dinh[v as usize]);
        let (q, bary) = gan_nhat_tam(p, a, b, c);
        DiemMat { tam: k, p: q, bary }
    }
}

/// Điểm gần nhất trên tam giác (a, b, c) + toạ độ trọng tâm (Ericson, Real-Time Collision Detection 5.1.5).
pub fn gan_nhat_tam(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, [f32; 3]) {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (b, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (a + ab * v, [1.0 - v, v, 0.0]);
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (c, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (a + ac * w, [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (b + (c - b) * w, [0.0, 1.0 - w, w]);
    }
    let mau = va + vb + vc;
    if mau.abs() < f32::MIN_POSITIVE {
        return (a, [1.0, 0.0, 0.0]);
    }
    let (v, w) = (vb / mau, vc / mau);
    (a + ab * v + ac * w, [1.0 - v - w, v, w])
}
