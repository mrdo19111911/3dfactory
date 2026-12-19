//! Chế độ xem "Lệch pháp tuyến": mỗi tam giác t có e_t = trung bình |v_t − v_i|² trên các tam giác i chung cạnh với t
//! (v = pháp tuyến đơn vị của mặt, theo chiều quấn). e = 2 − 2cos θ, trong 0…4; mặt lật chiều cho e ≈ 4.
//! Hàn các đỉnh trùng vị trí trước khi tìm cạnh chung (lưới GLB tách đỉnh ở đường may UV). Bảng kề chỉ dựng khi
//! topology đổi (`BangKe`), phần tính mỗi khung (`Tinh::chay`) chỉ là một lượt qua mặt.
use std::collections::HashMap;
use glam::Vec3;

/// Số bậc màu của thang log (e từ `E_NHO` đến `E_LON`); bậc `SO_BAC` = xám "không xác định".
pub const SO_BAC: usize = 20;
pub const E_NHO: f32 = 1e-3;
pub const E_LON: f32 = 1.0;
/// Hai lần diện tích nhỏ hơn mức này (m²) → tam giác suy biến.
const SUY_BIEN: f32 = 1e-12;

/// Tam giác kề nhau (chung cạnh sau khi hàn đỉnh), dạng CSR; giữ bản `tam` đã dựng để so xem topology có đổi không.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BangKe {
    tam: Vec<[u32; 3]>,
    dau: Vec<u32>,
    ke: Vec<u32>,
}

impl BangKe {
    pub fn dung(vi_tri: &[Vec3], tam: &[[u32; 3]]) -> BangKe {
        let mut hang: HashMap<[i32; 3], u32> = HashMap::with_capacity(vi_tri.len());
        let han: Vec<u32> = vi_tri
            .iter()
            .map(|p| {
                let k = [(p.x * 1e5).round() as i32, (p.y * 1e5).round() as i32, (p.z * 1e5).round() as i32];
                let n = hang.len() as u32;
                *hang.entry(k).or_insert(n)
            })
            .collect();
        let mut canh: Vec<(u64, u32)> = Vec::with_capacity(tam.len() * 3);
        for (t, m) in tam.iter().enumerate() {
            let Some(w) = m.iter().map(|&i| han.get(i as usize).copied()).collect::<Option<Vec<u32>>>() else { continue };
            for k in 0..3 {
                let (a, b) = (w[k], w[(k + 1) % 3]);
                if a != b {
                    canh.push(((a.min(b) as u64) << 32 | a.max(b) as u64, t as u32));
                }
            }
        }
        canh.sort_unstable();
        let mut cap: Vec<(u32, u32)> = Vec::with_capacity(canh.len() * 2);
        for nhom in canh.chunk_by(|x, y| x.0 == y.0) {
            for (_, a) in nhom {
                cap.extend(nhom.iter().filter(|(_, b)| b != a).map(|(_, b)| (*a, *b)));
            }
        }
        cap.sort_unstable();
        cap.dedup();
        let mut dau = vec![0u32; tam.len() + 1];
        for (a, _) in &cap {
            dau[*a as usize + 1] += 1;
        }
        for i in 0..tam.len() {
            dau[i + 1] += dau[i];
        }
        BangKe { tam: tam.to_vec(), dau, ke: cap.into_iter().map(|(_, b)| b).collect() }
    }

    /// Bảng này còn đúng cho `tam` (cùng topology; vị trí đổi theo tư thế không làm bảng sai).
    pub fn dung_cho(&self, tam: &[[u32; 3]]) -> bool {
        self.tam == tam
    }

    /// Các tam giác kề tam giác `t`.
    pub fn ke_cua(&self, t: usize) -> &[u32] {
        &self.ke[self.dau[t] as usize..self.dau[t + 1] as usize]
    }
}

/// Bộ nhớ đệm của phép tính: `e[t]` là độ lệch của tam giác t (NaN = không xác định).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tinh {
    phap: Vec<Vec3>,
    pub e: Vec<f32>,
}

impl Tinh {
    pub fn chay(&mut self, vi_tri: &[Vec3], tam: &[[u32; 3]], b: &BangKe) {
        self.phap.clear();
        self.phap.extend(tam.iter().map(|m| {
            let p = |i: u32| vi_tri.get(i as usize).copied();
            let (Some(a), Some(b), Some(c)) = (p(m[0]), p(m[1]), p(m[2])) else { return Vec3::ZERO };
            let n = (b - a).cross(c - a);
            let d = n.length();
            if d.is_finite() && d > SUY_BIEN { n / d } else { Vec3::ZERO }
        }));
        let phap = &self.phap;
        self.e.clear();
        self.e.extend((0..tam.len()).map(|t| {
            let v = phap[t];
            if v == Vec3::ZERO {
                return f32::NAN;
            }
            let (mut tong, mut dem) = (0.0f32, 0u32);
            for &i in b.ke_cua(t) {
                let w = phap[i as usize];
                if w != Vec3::ZERO {
                    tong += (v - w).length_squared();
                    dem += 1;
                }
            }
            if dem == 0 { f32::NAN } else { tong / dem as f32 }
        }));
    }
}
