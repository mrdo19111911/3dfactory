//! Dữ liệu giả để mọi mục chạy/test độc lập (không cần nhân vật thật). Seed cố định → lặp lại bit.
//! Lưới kín: tam giác ngược chiều kim đồng hồ nhìn từ ngoài (pháp tuyến ra ngoài).

use crate::kieu::{BoKhung, BoVaCham, Cau, Da, HinhVaCham, Mat4, Vec3, VienNang};
use xuong_kieu::kieu::{LopXuong, TenVrm, Xuong};

/// Seed mặc định của mọi dữ liệu giả.
pub const SEED: u64 = 0x5EED_2026_1210;

/// Bộ sinh số xorshift64 (Marsaglia), seed cố định → dãy cố định trên mọi máy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XorShift(pub u64);

impl XorShift {
    /// Seed 0 bị thay bằng hằng khác 0 (xorshift không chạy với trạng thái 0).
    pub fn moi(seed: u64) -> Self {
        XorShift(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn tiep(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Số thực trong [0, 1) (24 bit cao → chính xác f32).
    pub fn f32(&mut self) -> f32 {
        (self.tiep() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Số thực trong [a, b].
    pub fn khoang(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }

    /// Điểm trong hộp [lo, hi] (từng trục).
    pub fn vec3(&mut self, lo: Vec3, hi: Vec3) -> Vec3 {
        let x = self.khoang(lo.x, hi.x);
        let y = self.khoang(lo.y, hi.y);
        let z = self.khoang(lo.z, hi.z);
        Vec3::new(x, y, z)
    }

    /// Chỉ số trong [0, n) (n > 0).
    pub fn chi_so(&mut self, n: usize) -> usize {
        (self.tiep() % n as u64) as usize
    }
}

/// Một cầu: xương 0, tâm (0, 0.1, 0), r = 0.08.
pub fn cau_gia() -> Cau {
    Cau { xuong: 0, tam: Vec3::new(0.0, 0.1, 0.0), r: 0.08 }
}

/// Một viên nang: xương 0, a = (0, 0, 0), b = (0, 0.3, 0), r = 0.05.
pub fn vien_nang_gia() -> VienNang {
    VienNang { xuong: 0, a: Vec3::ZERO, b: Vec3::new(0.0, 0.3, 0.0), r: 0.05 }
}

/// Bộ va chạm: hình 0 = `cau_gia`, hình 1 = `vien_nang_gia`; nhóm ("dau", [0]), ("than", [1]).
pub fn bo_va_cham_gia() -> BoVaCham {
    BoVaCham {
        hinh: vec![HinhVaCham::Cau(cau_gia()), HinhVaCham::VienNang(vien_nang_gia())],
        nhom: vec![("dau".into(), vec![0]), ("than".into(), vec![1])],
    }
}

/// Lưới tròn xoay kín quanh trục y qua `tam`: vòng `(y, ρ)` (y TƯƠNG ĐỐI `tam`, tăng dần), `n` đỉnh mỗi vòng
/// (đỉnh `i·n + j` ở góc 2πj/n: x = ρ cos, z = ρ sin), thêm cực dưới (chỉ số R·n, y = `y_day`) và cực trên
/// (R·n + 1, y = `y_dinh`). Kín, hướng ra ngoài.
pub fn luoi_tron_xoay(tam: Vec3, vong: &[(f32, f32)], n: usize, y_day: f32, y_dinh: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let r = vong.len();
    let mut dinh = Vec::with_capacity(r * n + 2);
    for &(y, rho) in vong {
        for j in 0..n {
            let g = std::f32::consts::TAU * j as f32 / n as f32;
            dinh.push(tam + Vec3::new(rho * g.cos(), y, rho * g.sin()));
        }
    }
    let (day, dinh_tren) = ((r * n) as u32, (r * n + 1) as u32);
    dinh.push(tam + Vec3::new(0.0, y_day, 0.0));
    dinh.push(tam + Vec3::new(0.0, y_dinh, 0.0));
    let id = |i: usize, j: usize| (i * n + j % n) as u32;
    let mut tg = Vec::with_capacity(2 * n * r);
    for i in 0..r.saturating_sub(1) {
        for j in 0..n {
            let (a, b, c, d) = (id(i, j), id(i, j + 1), id(i + 1, j), id(i + 1, j + 1));
            tg.push([a, c, b]);
            tg.push([b, c, d]);
        }
    }
    for j in 0..n {
        tg.push([day, id(0, j), id(0, j + 1)]);
        tg.push([dinh_tren, id(r - 1, j + 1), id(r - 1, j)]);
    }
    (dinh, tg)
}

/// Thân trụ giả: lưới, khung 3 xương, da; bán kính trụ `r`.
#[derive(Clone, Debug, PartialEq)]
pub struct ThanGia {
    pub dinh: Vec<Vec3>,
    pub tam: Vec<[u32; 3]>,
    pub khung: BoKhung,
    pub da: Da,
    pub r: f32,
}

/// Ma trận xương → thế giới lúc nghỉ của mọi xương (= `nghi`), dùng làm `mt` cho tư thế nghỉ.
pub fn ma_tran_nghi(k: &BoKhung) -> Vec<Mat4> {
    k.xuong.iter().map(|x| x.nghi).collect()
}

/// Khung 3 xương dọc +y: "hong" (Hips, y 0.9→1.2), "nguc" (Chest, 1.2→1.45), "dau" (Head, 1.45→1.7).
pub fn khung_than_gia() -> BoKhung {
    let xs = [("hong", 0.9f32, 0.3f32), ("nguc", 1.2, 0.25), ("dau", 1.45, 0.25)];
    let xuong = xs
        .iter()
        .enumerate()
        .map(|(i, &(ten, y, dai))| Xuong {
            ten: ten.into(),
            cha: i.checked_sub(1),
            nghi: Mat4::from_translation(Vec3::new(0.0, y, 0.0)),
            dai,
            lop: LopXuong::Chinh,
        })
        .collect();
    let vrm = vec![(TenVrm::Hips, 0), (TenVrm::Chest, 1), (TenVrm::Head, 2)];
    BoKhung::moi(xuong, vrm).expect("khung thân giả hợp lệ")
}

/// Thân trụ kín r = 0.10, y 0.9→1.7, 64 vòng × 32 đỉnh + 2 cực = 2050 đỉnh, 4096 tam giác.
/// Da: theo y, nội suy tuyến tính giữa tâm các xương (1.05, 1.325, 1.575), tối đa 2 xương/đỉnh, giảm dần.
pub fn than_tru_gia() -> ThanGia {
    let r = 0.10f32;
    let vong: Vec<(f32, f32)> = (0..64).map(|i| (0.9 + 0.8 * i as f32 / 63.0, r)).collect();
    let (dinh, tam) = luoi_tron_xoay(Vec3::ZERO, &vong, 32, 0.9, 1.7);
    let tam_xuong = [1.05f32, 1.325, 1.575];
    let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
    for p in &dinh {
        let mut hang: Vec<(u32, f32)> = if p.y <= tam_xuong[0] {
            vec![(0, 1.0)]
        } else if p.y >= tam_xuong[2] {
            vec![(2, 1.0)]
        } else {
            let k = if p.y < tam_xuong[1] { 0 } else { 1 };
            let t = (p.y - tam_xuong[k]) / (tam_xuong[k + 1] - tam_xuong[k]);
            vec![(k as u32, 1.0 - t), (k as u32 + 1, t)]
        };
        hang.retain(|&(_, w)| w > 0.0);
        hang.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (x, w) in hang {
            da.xuong.push(x);
            da.trong_so.push(w);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    ThanGia { dinh, tam, khung: khung_than_gia(), da, r }
}

/// Lưới cầu kín ~2k đỉnh (31 vòng × 64 + 2 cực = 1986 đỉnh, 3968 tam giác), mọi đỉnh cách `tam` đúng `r`.
pub fn luoi_cau_gia(r: f32, tam: Vec3) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let vong: Vec<(f32, f32)> = (1..32)
        .map(|i| {
            let phi = std::f32::consts::PI * (1.0 - i as f32 / 32.0);
            (r * phi.cos(), r * phi.sin())
        })
        .collect();
    luoi_tron_xoay(tam, &vong, 64, -r, r)
}

/// Lưới thân kín ~20k tam giác để đo tốc độ: 100 vòng × 100 đỉnh + 2 cực (10002 đỉnh, 20000 tam giác),
/// y 0.9→1.5, bán kính phình 0.12 + 0.02·sin(πt).
pub fn luoi_than_kin_gia() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let vong: Vec<(f32, f32)> = (0..100)
        .map(|i| {
            let t = i as f32 / 99.0;
            (0.9 + 0.6 * t, 0.12 + 0.02 * (std::f32::consts::PI * t).sin())
        })
        .collect();
    luoi_tron_xoay(Vec3::ZERO, &vong, 100, 0.9, 1.5)
}
