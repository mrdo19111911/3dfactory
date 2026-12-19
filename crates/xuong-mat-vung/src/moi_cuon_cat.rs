//! Lát cắt mặt môi cho kiểu cuộn (MAT-5.6): đi dọc giao tuyến của da với mặt phẳng x = hằng (khung miệng) xuất phát
//! từ một đỉnh, theo hai chiều. Tam giác dựng lại từ kề đỉnh (`Ke`, chu trình 3 đỉnh) trong một tập đỉnh con nên
//! không cần danh sách tam giác gốc; chiều đi KHÔNG dựa vào chiều quấn tam giác.
//! Dấu phía của đỉnh theo luật x ≥ c (đỉnh nằm đúng mặt phẳng tính phía +) nên mỗi tam giác bị cắt có đúng hai cạnh
//! cắt — đường đi luôn xác định, kể cả khi mặt phẳng đi qua đỉnh.

use crate::kieu::Vec3;
use std::collections::HashMap;
use xuong_mat_hinh::kieu::Ke;

/// Không có tam giác bên kia cạnh.
const KHONG: u32 = u32::MAX;

/// Tam giác của tập đỉnh con + kề cạnh → tam giác + tam giác quanh đỉnh.
pub struct LuoiCat {
    pub tam: Vec<[u32; 3]>,
    canh: HashMap<(u32, u32), [u32; 2]>,
    quanh: HashMap<u32, Vec<u32>>,
}

/// Đường cắt: điểm (điểm đầu = đỉnh xuất phát) và độ dài cung cộng dồn.
#[derive(Clone, Debug, Default)]
pub struct DuongCat {
    pub diem: Vec<Vec3>,
    pub cung: Vec<f32>,
}

impl DuongCat {
    /// Điểm ở độ dài cung `s` (kẹp trong đường).
    pub fn tai(&self, s: f32) -> Vec3 {
        let n = self.cung.len();
        if n == 0 {
            return Vec3::ZERO;
        }
        let k = self.cung.partition_point(|&c| c < s);
        if k == 0 {
            return self.diem[0];
        }
        if k >= n {
            return self.diem[n - 1];
        }
        let (a, b) = (self.cung[k - 1], self.cung[k]);
        let t = if b > a { (s - a) / (b - a) } else { 0.0 };
        self.diem[k - 1].lerp(self.diem[k], t)
    }
}

fn khoa(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

impl LuoiCat {
    /// Tam giác = chu trình 3 đỉnh của `ke` có cả ba đỉnh thuộc `chon`.
    pub fn dung(ke: &Ke, chon: &[bool]) -> LuoiCat {
        let mut tam = Vec::new();
        let mut dau = vec![false; chon.len()];
        for a in (0..chon.len()).filter(|&a| chon[a]) {
            ke.hang(a).iter().for_each(|&b| dau[b as usize] = true);
            for &b in ke.hang(a).iter().filter(|&&b| b as usize > a && chon[b as usize]) {
                for &c in ke.hang(b as usize).iter().filter(|&&c| c > b && chon[c as usize] && dau[c as usize]) {
                    tam.push([a as u32, b, c]);
                }
            }
            ke.hang(a).iter().for_each(|&b| dau[b as usize] = false);
        }
        let mut canh: HashMap<(u32, u32), [u32; 2]> = HashMap::new();
        let mut quanh: HashMap<u32, Vec<u32>> = HashMap::new();
        for (k, t) in tam.iter().enumerate() {
            for j in 0..3 {
                let e = canh.entry(khoa(t[j], t[(j + 1) % 3])).or_insert([KHONG; 2]);
                if e[0] == KHONG {
                    e[0] = k as u32;
                } else if e[1] == KHONG {
                    e[1] = k as u32;
                }
                quanh.entry(t[j]).or_default().push(k as u32);
            }
        }
        LuoiCat { tam, canh, quanh }
    }

    /// Hai đường cắt từ đỉnh `v` theo mặt phẳng x[·] = x[v], mỗi đường dài tới `dai`; dừng ở biên, khi gặp tam giác
    /// `dung(t)` = true, hoặc khi quay lại tam giác quanh `v`.
    pub fn hai_chieu(&self, dinh: &[Vec3], x: &[f32], v: u32, dai: f32, dung: &dyn Fn(&[u32; 3]) -> bool) -> Vec<DuongCat> {
        let c = x[v as usize];
        let duong = |i: u32| x[i as usize] >= c;
        let cat = |(a, b): (u32, u32)| {
            let (xa, xb) = (x[a as usize], x[b as usize]);
            let t = ((c - xa) / (xb - xa)).clamp(0.0, 1.0);
            dinh[a as usize].lerp(dinh[b as usize], t)
        };
        let quanh_v: &[u32] = self.quanh.get(&v).map_or(&[], |q| q.as_slice());
        let mut ra = Vec::new();
        for &k in quanh_v {
            let t = self.tam[k as usize];
            let khac: Vec<u32> = t.iter().copied().filter(|&i| i != v).collect();
            // Đoạn thật từ v: một đỉnh kia phía +, một phía − → ra qua cạnh đối diện v.
            if khac.len() != 2 || duong(khac[0]) == duong(khac[1]) || dung(&t) {
                continue;
            }
            ra.push(self.di(dinh[v as usize], k, khoa(khac[0], khac[1]), dai, quanh_v, &duong, &cat, dung));
            if ra.len() == 2 {
                break;
            }
        }
        ra
    }

    /// Đi từ `p0` trong tam giác `k`, ra qua cạnh `e`.
    #[allow(clippy::too_many_arguments)]
    fn di(&self, p0: Vec3, mut k: u32, mut e: (u32, u32), dai: f32, quanh_v: &[u32], duong: &dyn Fn(u32) -> bool,
        cat: &dyn Fn((u32, u32)) -> Vec3, dung: &dyn Fn(&[u32; 3]) -> bool) -> DuongCat {
        let mut d = DuongCat { diem: vec![p0], cung: vec![0.0] };
        for _ in 0..4096 {
            let p = cat(e);
            let s = d.cung[d.cung.len() - 1] + p.distance(d.diem[d.diem.len() - 1]);
            d.diem.push(p);
            d.cung.push(s);
            if s >= dai {
                break;
            }
            let Some(&[t0, t1]) = self.canh.get(&e) else { break };
            let sau = if t0 == k { t1 } else { t0 };
            if sau == KHONG || quanh_v.contains(&sau) {
                break;
            }
            let t = self.tam[sau as usize];
            if dung(&t) {
                break;
            }
            let ke = (0..3).map(|j| khoa(t[j], t[(j + 1) % 3])).find(|&f| f != e && duong(f.0) != duong(f.1));
            let Some(f) = ke else { break };
            (k, e) = (sau, f);
        }
        d
    }
}
